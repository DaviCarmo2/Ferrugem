//! Fogueira: fila de combustivel, chama e temperatura.
//!
//! Referencia de comportamento: `AbstractFirepitBlockEntity` do TerraFirmaCraft 1.20.1 (commit
//! 5170d84). Ainda fora desta etapa: cozimento, cinzas, fumaca (pureza) e o avanco pelo
//! calendario enquanto o chunk esta descarregado.

use super::fuel::Fuel;
use super::heat::{self, MilliC};

/// Espacos de combustivel. Cada um guarda uma tora.
pub const FUEL_SLOTS: usize = 4;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FirePit {
    pub temperature: MilliC,
    pub burn_temperature: MilliC,
    pub burn_ticks: i32,
    pub air_ticks: i32,
    pub lit: bool,
    /// O primeiro e o proximo a queimar.
    pub fuel: Vec<Fuel>,
}

/// O que um tick mudou e o mundo precisa saber.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TickOutcome {
    /// Apagada e fria: nada mudou.
    Idle,
    /// A temperatura ou o combustivel mudou.
    Active,
    /// O combustivel acabou neste tick.
    WentOut,
}

impl FirePit {
    /// Guarda uma tora. Devolve `false`, sem mudar nada, quando nao ha espaco.
    pub fn add_fuel(&mut self, fuel: Fuel) -> bool {
        if self.fuel.len() >= FUEL_SLOTS {
            return false;
        }
        self.fuel.push(fuel);
        true
    }

    /// Tenta acender. Sem combustivel, continua apagada.
    pub fn light(&mut self) -> bool {
        self.lit = self.burn_ticks > 0 || self.consume_fuel();
        self.lit
    }

    fn consume_fuel(&mut self) -> bool {
        if !self.fuel.is_empty() {
            let fuel = self.fuel.remove(0);
            self.burn_ticks += fuel.duration;
            self.burn_temperature = fuel.temperature;
        }
        self.burn_ticks > 0
    }

    fn extinguish(&mut self) {
        self.lit = false;
        self.burn_ticks = 0;
        self.air_ticks = 0;
        self.burn_temperature = 0;
    }

    /// Avanca um tick do servidor.
    pub fn tick(&mut self, raining: bool) -> TickOutcome {
        if !self.lit && self.temperature == 0 && self.air_ticks == 0 {
            return TickOutcome::Idle;
        }
        let mut went_out = false;
        if self.lit {
            // Fole ou chuva dobram o consumo.
            self.burn_ticks -= if self.air_ticks > 0 || raining { 2 } else { 1 };
            if self.burn_ticks <= 0 && !self.consume_fuel() {
                self.extinguish();
                went_out = true;
            }
        }
        self.air_ticks = (self.air_ticks - 1).max(0);
        self.temperature =
            heat::device_step(self.temperature, self.burn_temperature, self.air_ticks, raining);
        if went_out { TickOutcome::WentOut } else { TickOutcome::Active }
    }
}

#[cfg(test)]
mod tests {
    use super::super::fuel::by_item;
    use super::super::heat::DEGREE;
    use super::*;

    fn oak() -> Fuel {
        by_item("minecraft:oak_log").unwrap()
    }

    fn lit_with(logs: usize) -> FirePit {
        let mut pit = FirePit::default();
        for _ in 0..logs {
            assert!(pit.add_fuel(oak()));
        }
        assert!(pit.light());
        pit
    }

    #[test]
    fn does_not_light_without_fuel() {
        let mut pit = FirePit::default();
        assert!(!pit.light());
        assert_eq!(pit, FirePit::default());
        assert_eq!(pit.tick(false), TickOutcome::Idle);
    }

    #[test]
    fn holds_four_logs_and_refuses_the_fifth() {
        let mut pit = FirePit::default();
        assert!((0..FUEL_SLOTS).all(|_| pit.add_fuel(oak())));
        assert!(!pit.add_fuel(oak()));
        assert_eq!(pit.fuel.len(), FUEL_SLOTS);
    }

    #[test]
    fn heats_to_the_fuel_temperature_and_holds_it() {
        let mut pit = lit_with(1);
        for _ in 0..728 {
            pit.tick(false);
        }
        assert_eq!(pit.temperature, 728 * DEGREE);
        pit.tick(false);
        assert_eq!(pit.temperature, 728 * DEGREE);
    }

    #[test]
    fn one_oak_log_lasts_exactly_its_duration() {
        let mut pit = lit_with(1);
        for tick in 1..oak().duration {
            assert_eq!(pit.tick(false), TickOutcome::Active, "tick {tick}");
        }
        assert_eq!(pit.tick(false), TickOutcome::WentOut);
        assert!(!pit.lit);
    }

    #[test]
    fn burns_every_log_then_cools_back_to_zero() {
        let mut pit = lit_with(3);
        let burning = (1..).find(|_| pit.tick(false) == TickOutcome::WentOut).unwrap();
        assert_eq!(burning, 3 * oak().duration);
        // Apagou no pico: o tick em que apaga ja esfria um grau.
        assert_eq!(pit.temperature, 727 * DEGREE);
        let cooling = (1..).find(|_| pit.tick(false) == TickOutcome::Idle).unwrap();
        assert_eq!(cooling, 727 + 1);
        assert_eq!(pit, FirePit::default());
    }

    #[test]
    fn rain_doubles_consumption() {
        let mut pit = lit_with(1);
        let ticks = (1..).find(|_| pit.tick(true) == TickOutcome::WentOut).unwrap();
        assert_eq!(ticks, oak().duration / 2);
    }

    #[test]
    fn the_same_inputs_give_the_same_state() {
        let run = || {
            let mut pit = lit_with(2);
            pit.air_ticks = 40;
            for tick in 0..1_000 {
                pit.tick(tick % 7 == 0);
            }
            pit
        };
        assert_eq!(run(), run());
    }
}
