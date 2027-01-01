// SPDX-License-Identifier: LGPL-3.0-only
// Origem: GregTech CEu Modern, https://github.com/GregTechCEu/GregTech-Modern
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! As turbinas a vapor, de baixa e de media tensao: 2 mB de vapor por EU nas duas.
//!
//! Referencia de comportamento: `SimpleGeneratorMachine` e a receita `steam` de `FuelRecipes` do
//! GregTech CEu Modern 7.5.3. Ainda fora desta etapa: a agua destilada que sobra, que a
//! referencia tambem deixa perder.

use super::power::{LV, Reserve, Tier};

/// Capacidade do tanque de vapor, em mB.
pub const fn tank(tier: Tier) -> i32 {
    match tier {
        Tier::Low => 16_000,
        Tier::Medium => 32_000,
    }
}

/// O vapor de uma queima, que faz um pacote de baixa tensao por tick. A turbina de media tensao faz
/// ate quatro queimas juntas, conforme o vapor que tiver.
const STEAM_PER_RUN: i32 = 640;
const RUN_TICKS: i32 = 10;
/// Quantos pacotes saem por tick.
pub const AMPS: i32 = 1;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Turbine {
    pub steam: i32,
    pub reserve: Reserve,
    /// Ticks de energia que faltam do vapor ja gasto, e de quantas queimas juntas ele era.
    pub run_left: i32,
    pub runs: i32,
}

impl Turbine {
    /// Gera a energia de um tick. Com a reserva cheia, espera sem perder vapor. Diz se gerou.
    pub fn tick(&mut self) -> bool {
        self.start();
        let made = self.run_left > 0 && self.reserve.fill(LV * self.runs.max(1));
        if made {
            self.run_left -= 1;
            // Com vapor, emenda uma na outra: a turbina nao apaga no meio do trabalho.
            self.start();
        }
        made
    }

    fn start(&mut self) {
        if self.run_left == 0 && self.steam >= STEAM_PER_RUN {
            self.runs = (self.steam / STEAM_PER_RUN).min(self.volts() / LV);
            self.steam -= self.runs * STEAM_PER_RUN;
            self.run_left = RUN_TICKS;
        }
    }

    /// O tamanho do pacote que sai.
    pub fn volts(&self) -> i32 {
        self.reserve.tier.volts()
    }

    /// Quantos pacotes inteiros pode mandar agora.
    pub fn ready(&self) -> i32 {
        (self.reserve.stored / self.volts()).min(AMPS)
    }

    /// Desconta os pacotes que alguem aceitou.
    pub fn sent(&mut self, amps: i32) {
        self.reserve.spend(amps * self.volts());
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
        let full = Reserve { stored: Reserve::default().capacity() - LV, ..Reserve::default() };
        let mut turbine = Turbine { steam: 1_280, reserve: full, ..Turbine::default() };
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

    /// Com vapor de sobra, a de media tensao faz 128 EU por tick. Com pouco, faz o que der, e o
    /// pacote so sai inteiro.
    #[test]
    fn the_medium_turbine_burns_as_much_steam_as_it_has() {
        let with =
            |steam| Turbine { steam, reserve: Reserve::empty(Tier::Medium), ..Turbine::default() };
        let mut rich = with(4 * 640 + 100);
        assert_eq!((0..50).filter(|_| rich.tick()).count(), 10);
        assert_eq!((rich.steam, rich.reserve.stored), (100, 1_280));
        let mut poor = with(2 * 640 + 100);
        assert!(poor.tick());
        assert_eq!((poor.reserve.stored, poor.ready()), (64, 0));
        assert!(poor.tick());
        assert_eq!((poor.reserve.stored, poor.ready()), (128, 1));
        poor.sent(1);
        assert_eq!(poor.reserve.stored, 0);
    }

    /// Uma caldeira no topo faz 15 mB por tick. Cabem cinco em volta da turbina, e ela pede 256.
    #[test]
    fn five_boilers_reach_less_than_a_third_of_the_medium_turbine() {
        let mut turbine = Turbine { reserve: Reserve::empty(Tier::Medium), ..Turbine::default() };
        let mut sent = 0;
        for _ in 0..10_000 {
            turbine.steam = (turbine.steam + 5 * 15).min(tank(Tier::Medium));
            turbine.tick();
            let ready = turbine.ready();
            turbine.sent(ready);
            sent += ready * turbine.volts();
        }
        assert!((370_000..=375_000).contains(&sent), "{sent}");
    }
}
