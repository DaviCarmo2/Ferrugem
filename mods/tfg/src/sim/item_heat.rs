// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! Calor em itens: resfria sozinho com o tempo e aquece dentro de um aparelho.
//!
//! Referencia de comportamento: `HeatHandler` e `HeatCapability` do TerraFirmaCraft embutido no
//! TerraFirmaGreg Core 0.9.38, com `itemCoolingModifier = 0.5` e `itemHeatingModifier = 1.0`
//! (`defaultconfigs/tfc-server.toml:657-661`). Implementacao propria, em aritmetica inteira.
//!
//! O item nao precisa de tick para esfriar: guarda a temperatura e quando ela foi medida, e a
//! atual sai da conta. Por isso um item quente em um bau esfria de graca.

use super::heat::MilliC;

/// Temperatura em milionesimos de grau. Um item pesado ganha menos de um milesimo de grau por
/// arredondamento a cada tick, o que somaria varios ticks de erro ate a fusao.
pub type MicroC = i64;
/// Capacidade termica em milionesimos da unidade da referencia. Maior aquece mais devagar.
pub type Capacity = i64;

pub const MICRO_DEGREE: MicroC = 1_000_000;
/// Uma unidade de capacidade termica.
pub const UNIT: Capacity = 1_000_000;

/// Energia perdida por tick, em milionesimos de grau por unidade de capacidade.
const COOLING: i64 = 500_000;
/// Energia ganha por tick em um aparelho. Na referencia, 3 mais o resfriamento menos 1.
const HEATING: i64 = 2_500_000;

pub const fn from_device(temperature: MilliC) -> MicroC {
    temperature as i64 * 1_000
}

/// `energy * ticks / capacity`, sem estourar com itens esquecidos por muito tempo.
fn change(energy: i64, ticks: i64, capacity: Capacity) -> MicroC {
    let total = i128::from(energy) * i128::from(ticks) * i128::from(UNIT) / i128::from(capacity);
    i64::try_from(total).unwrap_or(i64::MAX)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ItemHeat {
    pub temperature: MicroC,
    /// Tick do mundo em que `temperature` foi medida.
    pub measured_at: i64,
}

impl ItemHeat {
    /// Temperatura no tick `now`. Um relogio que voltou no tempo nao esfria nem aquece.
    pub fn at(self, now: i64, capacity: Capacity) -> MicroC {
        let ticks = now.saturating_sub(self.measured_at);
        if ticks <= 0 {
            return self.temperature;
        }
        self.temperature.saturating_sub(change(COOLING, ticks, capacity)).max(0)
    }

    pub fn set(&mut self, now: i64, temperature: MicroC) {
        *self = Self { temperature: temperature.max(0), measured_at: now };
    }

    /// Um tick dentro de um aparelho a `target`. Nunca esfria o item: acima do alvo, so vale o
    /// resfriamento natural.
    pub fn warm(&mut self, now: i64, capacity: Capacity, target: MicroC) {
        self.warm_by(now, capacity, target, HEATING);
    }

    /// Como [`ItemHeat::warm`], em um aparelho que da `energy` por tick, em milionesimos.
    pub fn warm_by(&mut self, now: i64, capacity: Capacity, target: MicroC, energy: i64) {
        let current = self.at(now, capacity);
        self.set(now, target.min(current + change(energy, 1, capacity)).max(current));
    }

    /// Recebe algo a `temperature`: media ponderada pelas capacidades termicas.
    pub fn mix(&mut self, now: i64, own: Capacity, temperature: MicroC, added: Capacity) {
        let energy = i128::from(self.at(now, own)) * i128::from(own)
            + i128::from(temperature) * i128::from(added);
        let mixed = energy / (i128::from(own) + i128::from(added));
        self.set(now, i64::try_from(mixed).unwrap_or(i64::MAX));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Vetores `passive_cooling`, perfil `tfg`, de `docs/reference/copper_chain.json`.
    #[test]
    fn cools_as_the_reference_vectors() {
        for (start, capacity, ticks, expected) in [
            (1_080, 2_857_000, 100, 1_062_499_100),
            (1_080, 1_429_000, 100, 1_045_010_500),
            (1_399, 1_200_000, 1_000, 982_333_300),
            (500, 1_143_000, 2_000, 0),
        ] {
            let heat = ItemHeat { temperature: start * MICRO_DEGREE, measured_at: 40 };
            let error = heat.at(40 + ticks, capacity) - expected;
            assert!(error.abs() <= 100, "{start} {capacity}: erro {error}");
        }
    }

    /// Vetores `add_temp_single_tick`, perfil `tfg`, com o modificador 3 da forja.
    #[test]
    fn warms_as_the_reference_vectors() {
        for (start, capacity, expected) in [
            (100_000_000, 1_429_000, 101_749_500),
            (100_000_000, 2_857_000, 100_875_000),
            (1_349_900_000, 1_143_000, 1_350_000_000),
        ] {
            let mut heat = ItemHeat { temperature: start, measured_at: 7 };
            heat.warm(7, capacity, 1_350 * MICRO_DEGREE);
            let error = heat.temperature - expected;
            assert!(error.abs() <= 100, "{start} {capacity}: erro {error}");
        }
    }

    #[test]
    fn a_cooler_device_never_pulls_the_item_down() {
        let mut heat = ItemHeat { temperature: 900 * MICRO_DEGREE, measured_at: 0 };
        heat.warm(1, UNIT, 300 * MICRO_DEGREE);
        assert_eq!(heat.temperature, 899_500_000);
    }

    #[test]
    fn a_clock_that_went_back_changes_nothing() {
        let heat = ItemHeat { temperature: 5 * MICRO_DEGREE, measured_at: 1_000 };
        assert_eq!(heat.at(10, UNIT), 5 * MICRO_DEGREE);
    }

    #[test]
    fn an_item_forgotten_forever_is_cold_and_does_not_overflow() {
        let heat = ItemHeat { temperature: 1_500 * MICRO_DEGREE, measured_at: i64::MIN };
        assert_eq!(heat.at(i64::MAX, 1), 0);
    }
}
