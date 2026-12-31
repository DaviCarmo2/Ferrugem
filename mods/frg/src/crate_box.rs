// SPDX-License-Identifier: LGPL-3.0-only
// Origem: GregTech CEu Modern, https://github.com/GregTechCEu/GregTech-Modern
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! O caixote de aco: um bau que qualquer maquina enche e esvazia. A tela e a do bau grande do jogo,
//! com 54 espacos; na referencia sao 72.

use mod_api::{BlockEntityPart, BlockPart, ModContainer, Registrar};

const NAME: &str = "steel_crate";
const SLOTS: usize = 54;

pub fn register(registrar: &mut dyn Registrar) {
    let kind = registrar.block_entity_type(NAME).blocks(&[NAME]).build();
    registrar.block_entity_part(&kind, Crate).expect("tipo de block entity proprio");
    let block = registrar.block_key(&format!("frg:{NAME}"));
    let all = || (0..SLOTS).collect::<Vec<_>>();
    registrar.block_container(
        &block,
        ModContainer {
            slots: SLOTS,
            faces: std::array::from_fn(|_| all()),
            inputs: all(),
            outputs: all(),
            menu: Some("minecraft:generic_9x6".into()),
        },
    );
}

struct Crate;

#[mod_api::horizon_part]
impl BlockPart for Crate {}

#[mod_api::horizon_part]
impl BlockEntityPart for Crate {}
