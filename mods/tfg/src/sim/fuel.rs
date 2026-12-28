// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! Combustiveis de cada aparelho.
//!
//! Valores de `data/tfc/tfc/fuels/*.json` do TerraFirmaCraft embutido no TerraFirmaGreg Core
//! 0.9.38. Das toras, so entram as especies que existem tanto no jogo base quanto no TFC;
//! carvalho-escuro, selva, cerejeira e outras nao tem equivalente e por isso sao recusadas.

use super::heat::{DEGREE, MilliC};

/// Um combustivel: quanto dura e a que temperatura queima.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Fuel {
    /// Item do jogo base que o representa nesta etapa. Tambem e a chave salva no mundo.
    pub item: &'static str,
    pub duration: i32,
    pub temperature: MilliC,
}

const fn fuel(item: &'static str, duration: i32, celsius: i32) -> Fuel {
    Fuel { item, duration, temperature: celsius * DEGREE }
}

pub const FIRE_PIT_FUELS: [Fuel; 5] = [
    fuel("minecraft:oak_log", 2_250, 728),
    fuel("minecraft:birch_log", 1_750, 652),
    fuel("minecraft:spruce_log", 1_500, 608),
    fuel("minecraft:acacia_log", 1_000, 650),
    fuel("minecraft:mangrove_log", 1_000, 655),
];

pub const FORGE_FUELS: [Fuel; 1] = [fuel("minecraft:charcoal", 1_800, 1_350)];

/// O combustivel do alto-forno. Passa do ponto de fusao do cobre, mas nao do ferro: falta o fole.
pub const COKE: Fuel = fuel("tfg:coke", 4_400, 1_415);

#[cfg(test)]
mod tests {
    use super::super::item_heat::from_device;
    use super::super::metal::Metal;
    use super::*;

    #[test]
    fn only_the_forge_reaches_the_melting_point_of_copper() {
        let melts = |fuel: &Fuel| from_device(fuel.temperature) >= Metal::Copper.melting_point();
        assert!(!FIRE_PIT_FUELS.iter().any(melts));
        assert!(FORGE_FUELS.iter().all(melts));
    }
}
