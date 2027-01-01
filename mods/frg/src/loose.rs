// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! O que so precisa de chao firme: minerios pequenos, pedra e graveto soltos, o lirio do caulim e
//! o enxofre.

use mod_api::{BlockPart, CanSurviveEvent, CanSurviveV2Event, LevelHost, Registrar, WorldgenHost};

use crate::world::is_supported;

const PIECES: [&str; 19] = [
    "frg:small_native_copper",
    "frg:small_bismuthinite",
    "frg:small_sphalerite",
    "frg:small_hematite",
    "frg:small_limonite",
    "frg:small_magnetite",
    "frg:small_garnierite",
    "frg:small_native_gold",
    "frg:small_native_silver",
    "frg:small_cassiterite",
    "frg:small_cobaltite",
    "frg:small_mica",
    "frg:small_fullers_earth",
    "frg:small_sapphire",
    "frg:small_realgar",
    "frg:loose_rock",
    "frg:loose_stick",
    "frg:blood_lily",
    "frg:sulfur",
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
