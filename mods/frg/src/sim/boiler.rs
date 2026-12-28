// SPDX-License-Identifier: LGPL-3.0-only
// Origem: GregTech CEu Modern, https://github.com/GregTechCEu/GregTech-Modern
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! Caldeira solida de alta pressao: queima combustivel e transforma agua em vapor.
//!
//! Referencia de comportamento: `SteamBoilerMachine` e `SteamSolidBoilerMachine` do GregTech CEu
//! Modern 7.5.3, com os numeros do TerraFirmaGreg (`gtceu.yaml`, `recipes.boiler.js`). Ainda fora
//! desta etapa: a cinza e os outros combustiveis.

/// Quanto dura cada combustivel aqui. A alta pressao queima na metade do tempo da receita.
pub const CHARCOAL_TICKS: i32 = 1_200 / 2;
pub const LOG_TICKS: i32 = 300 / 2;

/// Capacidade de cada tanque, em mB.
pub const TANK: i32 = 16_000;
/// Em graus Celsius.
pub const HOTTEST: i32 = 1_000;
const BOILING: i32 = 100;
/// Vapor por segundo na temperatura maxima.
const STEAM_PER_SECOND: i32 = 300;
/// Quanto sai de uma vez quando o vapor nao cabe mais.
const VENT: i32 = 4_000;
const HEATING_TICKS: i64 = 12;
const COOLING_TICKS: i32 = 40;
const BOILING_TICKS: i64 = 10;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Boiler {
    pub water: i32,
    pub steam: i32,
    pub temperature: i32,
    /// O que resta do combustivel aceso, de quanto ele durava.
    pub burn_left: i32,
    pub burn_total: i32,
    /// Ticks ate cair mais um grau, com o fogo apagado.
    pub cooldown: i32,
    /// Ferveu a seco: a proxima agua explode.
    pub dry: bool,
}

/// O que o mundo precisa saber de um tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Quiet,
    /// Soltou vapor pela frente.
    Vented,
    Exploded,
}

impl Boiler {
    pub fn is_burning(&self) -> bool {
        self.burn_left > 0
    }

    /// Acende uma unidade de combustivel que dura `ticks`.
    pub fn stoke(&mut self, ticks: i32) {
        (self.burn_left, self.burn_total) = (ticks, ticks);
    }

    pub fn tick(&mut self, now: i64) -> Outcome {
        if self.is_burning() {
            self.burn_left -= 1;
            self.temperature = self.temperature.max(1);
            if now % HEATING_TICKS == 0 && self.temperature < HOTTEST {
                self.temperature += 1;
            }
        } else if self.cooldown > 0 {
            self.cooldown -= 1;
        } else if self.temperature > 0 {
            self.temperature -= 1;
            self.cooldown = COOLING_TICKS;
        }
        if now % BOILING_TICKS != 0 {
            return Outcome::Quiet;
        }
        if self.temperature < BOILING {
            self.dry = false;
            return Outcome::Quiet;
        }
        if self.water == 0 {
            self.dry = true;
            return Outcome::Quiet;
        }
        self.water -= 1;
        if self.dry {
            return Outcome::Exploded;
        }
        if self.steam == TANK {
            self.steam -= VENT;
            return Outcome::Vented;
        }
        let made = STEAM_PER_SECOND * self.temperature / HOTTEST / 2;
        self.steam = (self.steam + made).min(TANK);
        Outcome::Quiet
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Roda `ticks` com o fogo alimentado e agua de sobra. Devolve o vapor feito.
    fn run(boiler: &mut Boiler, from: i64, ticks: i64) -> i32 {
        let mut made = 0;
        for now in from..from + ticks {
            if !boiler.is_burning() {
                boiler.stoke(CHARCOAL_TICKS);
            }
            boiler.water = TANK;
            assert_eq!(boiler.tick(now), Outcome::Quiet);
            made += std::mem::take(&mut boiler.steam);
        }
        made
    }

    #[test]
    fn it_takes_ten_minutes_to_reach_the_top() {
        let mut boiler = Boiler::default();
        run(&mut boiler, 1, 12 * 99);
        assert_eq!(boiler.temperature, 100);
        run(&mut boiler, 1 + 12 * 99, 12 * 900);
        assert_eq!(boiler.temperature, HOTTEST);
        run(&mut boiler, 1, 1_200);
        assert_eq!(boiler.temperature, HOTTEST);
    }

    #[test]
    fn at_the_top_it_makes_15_mb_of_steam_per_tick() {
        let mut boiler = Boiler { temperature: HOTTEST, ..Boiler::default() };
        assert_eq!(run(&mut boiler, 1, 1_000), 15 * 1_000);
        let mut cooler = Boiler { temperature: 500, ..Boiler::default() };
        // Longe do tick em que ela esquenta.
        assert_eq!(run(&mut cooler, 1, 10), 75);
    }

    #[test]
    fn ten_ticks_of_steam_cost_one_mb_of_water() {
        let mut boiler =
            Boiler { temperature: HOTTEST, water: 5, burn_left: 999, ..Boiler::default() };
        (1..=30).for_each(|now| _ = boiler.tick(now));
        assert_eq!((boiler.water, boiler.steam), (2, 450));
    }

    #[test]
    fn below_100_degrees_the_water_stays() {
        let mut boiler =
            Boiler { temperature: 98, water: 5, burn_left: 11, ..Boiler::default() };
        (1..=11).for_each(|now| _ = boiler.tick(now));
        assert_eq!((boiler.water, boiler.steam), (5, 0));
    }

    #[test]
    fn without_fire_it_loses_a_degree_every_41_ticks() {
        let mut boiler = Boiler { temperature: 50, ..Boiler::default() };
        (1..=41 * 10).for_each(|now| _ = boiler.tick(now));
        assert_eq!(boiler.temperature, 40);
        (1..=41 * 60).for_each(|now| _ = boiler.tick(now));
        assert_eq!(boiler.temperature, 0);
    }

    #[test]
    fn full_of_steam_it_vents() {
        let mut boiler =
            Boiler { temperature: 500, water: 9, steam: TANK, burn_left: 99, ..Boiler::default() };
        assert_eq!(boiler.tick(10), Outcome::Vented);
        assert_eq!((boiler.water, boiler.steam), (8, TANK - 4_000));
    }

    #[test]
    fn water_on_a_dry_hot_boiler_explodes_it() {
        let mut boiler = Boiler { temperature: 500, burn_left: 99, ..Boiler::default() };
        assert_eq!(boiler.tick(10), Outcome::Quiet);
        boiler.water = 1_000;
        assert_eq!(boiler.tick(11), Outcome::Quiet);
        assert_eq!(boiler.tick(20), Outcome::Exploded);
    }

    #[test]
    fn a_dry_boiler_that_cooled_down_is_safe_again() {
        let mut boiler = Boiler { temperature: 100, ..Boiler::default() };
        assert_eq!(boiler.tick(1), Outcome::Quiet);
        boiler.dry = true;
        boiler.tick(10);
        boiler.water = 1_000;
        boiler.temperature = 100;
        assert_eq!(boiler.tick(20), Outcome::Quiet);
    }
}
