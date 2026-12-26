//! Combustiveis da fogueira.
//!
//! Valores de `data/tfc/tfc/fuels/*_log.json` do TerraFirmaCraft 1.20.1 (commit 5170d84). So
//! entram as especies que existem tanto no jogo base quanto no TFC; carvalho-escuro, selva,
//! cerejeira e outras nao tem equivalente na referencia e por isso sao recusadas.

use super::heat::{DEGREE, MilliC};

/// Um combustivel: quanto dura e a que temperatura queima.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fuel {
    /// Item do jogo base que o representa nesta etapa. Tambem e a chave salva no mundo.
    pub item: &'static str,
    pub duration: i32,
    pub temperature: MilliC,
}

const fn log(item: &'static str, duration: i32, celsius: i32) -> Fuel {
    Fuel { item, duration, temperature: celsius * DEGREE }
}

pub const FIRE_PIT_FUELS: [Fuel; 5] = [
    log("minecraft:oak_log", 2_250, 728),
    log("minecraft:birch_log", 1_750, 652),
    log("minecraft:spruce_log", 1_500, 608),
    log("minecraft:acacia_log", 1_000, 650),
    log("minecraft:mangrove_log", 1_000, 655),
];

pub fn by_item(item: &str) -> Option<Fuel> {
    FIRE_PIT_FUELS.into_iter().find(|fuel| fuel.item == item)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_reference_species_burn() {
        assert_eq!(by_item("minecraft:oak_log").unwrap().temperature, 728 * DEGREE);
        assert_eq!(by_item("minecraft:dark_oak_log"), None);
        assert_eq!(by_item("minecraft:coal"), None);
    }

    #[test]
    fn no_fire_pit_fuel_reaches_the_melting_point_of_copper() {
        // Cobre funde a 1.080 graus na referencia: a fogueira sozinha nao basta.
        assert!(FIRE_PIT_FUELS.iter().all(|fuel| fuel.temperature < 1_080 * DEGREE));
    }
}
