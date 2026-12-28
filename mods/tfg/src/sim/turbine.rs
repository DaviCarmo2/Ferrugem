// SPDX-License-Identifier: LGPL-3.0-only
// Origem: GregTech CEu Modern, https://github.com/GregTechCEu/GregTech-Modern
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! Turbina a vapor de baixa tensao: 2 mB de vapor por EU.
//!
//! Referencia de comportamento: `SimpleGeneratorMachine` e a receita `steam` de `FuelRecipes` do
//! GregTech CEu Modern 7.5.3. Ainda fora desta etapa: a agua destilada que sobra, que a
//! referencia tambem deixa perder.

use super::power::{LV, Reserve};

/// Capacidade do tanque de vapor, em mB.
pub const TANK: i32 = 16_000;
const STEAM_PER_RUN: i32 = 640;
const RUN_TICKS: i32 = 10;
/// Quantos pacotes saem por tick.
pub const AMPS: i32 = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Turbine {
    pub steam: i32,
    pub reserve: Reserve,
    /// Ticks de energia que faltam do vapor ja gasto.
    pub run_left: i32,
}

impl Turbine {
    /// Gera a energia de um tick. Com a reserva cheia, espera sem perder vapor. Diz se gerou.
    pub fn tick(&mut self) -> bool {
        self.start();
        let made = self.run_left > 0 && self.reserve.fill(LV);
        if made {
            self.run_left -= 1;
            // Com vapor, emenda uma na outra: a turbina nao apaga no meio do trabalho.
            self.start();
        }
        made
    }

    fn start(&mut self) {
        if self.run_left == 0 && self.steam >= STEAM_PER_RUN {
            self.steam -= STEAM_PER_RUN;
            self.run_left = RUN_TICKS;
        }
    }

    /// Quantos pacotes inteiros pode mandar agora.
    pub fn ready(&self) -> i32 {
        (self.reserve.stored / LV).min(AMPS)
    }

    /// Desconta os pacotes que alguem aceitou.
    pub fn sent(&mut self, amps: i32) {
        self.reserve.spend(amps * LV);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_run_turns_640_mb_into_320_eu() {
        let mut turbine = Turbine { steam: 640 + 639, ..Turbine::default() };
        let worked = (0..50).filter(|_| turbine.tick()).count();
        assert_eq!(worked, 10);
        assert_eq!((turbine.steam, turbine.reserve.stored), (639, 320));
    }

    #[test]
    fn with_steam_to_spare_it_never_stops_between_runs() {
        let mut turbine = Turbine { steam: 640 * 3, ..Turbine::default() };
        let running = (0..40).take_while(|_| turbine.tick() && turbine.run_left > 0).count();
        assert_eq!(running, 29);
    }

    #[test]
    fn a_full_reserve_pauses_the_turbine_without_waste() {
        let full = Reserve { stored: Reserve::CAPACITY - LV, ..Reserve::default() };
        let mut turbine = Turbine { steam: 1_280, reserve: full, run_left: 0 };
        assert!(turbine.tick());
        assert!((0..100).all(|_| !turbine.tick()));
        assert_eq!((turbine.steam, turbine.run_left), (640, 9));
        turbine.sent(turbine.ready());
        assert!(turbine.tick());
    }

    #[test]
    fn it_only_sends_whole_packets_one_per_tick() {
        let with = |stored| Turbine {
            reserve: Reserve { stored, ..Reserve::default() },
            ..Turbine::default()
        };
        assert_eq!([with(31).ready(), with(32).ready(), with(2_048).ready()], [0, 1, 1]);
    }
}
