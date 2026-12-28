// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! O que so precisa de chao firme: minerios pequenos, pedra e graveto soltos, o lirio do caulim e
//! o enxofre.

use mod_api::{
    BlockPart, CanSurviveEvent, CanSurviveV2Event, LevelHost, Registrar, WorldgenHost,
};

use crate::world::is_supported;

const PIECES: [&str; 14] = [
    "tfg:small_native_copper",
    "tfg:small_bismuthinite",
    "tfg:small_sphalerite",
    "tfg:small_hematite",
    "tfg:small_limonite",
    "tfg:small_magnetite",
    "tfg:small_garnierite",
    "tfg:small_native_gold",
    "tfg:small_native_silver",
    "tfg:small_cassiterite",
    "tfg:loose_rock",
    "tfg:loose_stick",
    "tfg:blood_lily",
    "tfg:sulfur",
];

pub fn register(registrar: &mut dyn Registrar) {
    for piece in PIECES {
        let piece = registrar.block_key(piece);
        registrar.block_part(piece, Loose);
    }
}

struct Loose;

#[mod_api::horizon_part]
impl BlockPart for Loose {
    /// Sem chao firme, o jogo quebra o bloco e devolve o item.
    fn can_survive(&self, level: &dyn LevelHost, event: &mut CanSurviveEvent) -> Option<bool> {
        is_supported(level, event)
    }

    /// Na geracao do mundo nao ha como ler o chao daqui: quem confere e o `placed_feature`.
    fn can_survive_v2(&self, _: &dyn WorldgenHost, _: &mut CanSurviveV2Event) -> Option<bool> {
        Some(true)
    }
}
