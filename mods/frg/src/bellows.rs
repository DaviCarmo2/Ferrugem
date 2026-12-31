// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! Fole: cada clique sopra ar nos aparelhos ao lado, na mesma altura ou um bloco abaixo. A forja
//! fica cercada de pedra, entao o fole trabalha de cima da parede dela.
//!
//! Nesta etapa sopra para os quatro lados e sem intervalo entre os cliques. Na referencia, sopra
//! so para a frente e leva 20 ticks por sopro.

use mod_api::{
    BlockPart, Compound, InteractionResult, Registrar, ServerHost, Text, UseWithoutItemEvent,
};

use crate::blast_furnace;
use crate::blocks::Blocks;
use crate::hearth;
use crate::player::say;
use crate::sim::hearth::{Forge, Hearth, Kind, Pit};
use crate::world::{block_at, load, store};

const AIR_PER_PUSH: i32 = 200;

pub fn register(registrar: &mut dyn Registrar, blocks: Blocks) {
    registrar.block_part(blocks.bellows, Bellows { blocks });
}

struct Bellows {
    blocks: Blocks,
}

fn blow<K: Kind>(data: &mut Compound) {
    let mut hearth: Hearth<K> = hearth::decode(data);
    hearth.blow(AIR_PER_PUSH);
    hearth::encode(&hearth, data);
}

#[mod_api::horizon_part]
impl BlockPart for Bellows {
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        let [x, y, z] = event.click.pos;
        let mut reached = false;
        let sides = [y, y - 1]
            .into_iter()
            .flat_map(|y| [[x + 1, y, z], [x - 1, y, z], [x, y, z + 1], [x, y, z - 1]]);
        for pos in sides {
            let block = block_at(host, level, pos);
            if block == Some(self.blocks.blast_furnace) {
                if !blast_furnace::blow(host, level, pos, AIR_PER_PUSH) {
                    say(host, player, Text::translate("frg.blast_furnace.no_tuyere", vec![]));
                }
                reached = true;
                continue;
            }
            let blow = if block == Some(self.blocks.charcoal_forge) {
                blow::<Forge>
            } else if block == Some(self.blocks.fire_pit) {
                blow::<Pit>
            } else {
                continue;
            };
            if let Some(mut data) = load(host, level, pos) {
                blow(&mut data);
                reached |= store(host, level, pos, data);
            }
        }
        if !reached {
            say(host, player, Text::translate("frg.bellows.nothing", vec![]));
        }
        Some(InteractionResult::SuccessServer)
    }
}
