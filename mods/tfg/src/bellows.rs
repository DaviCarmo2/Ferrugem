//! Fole: cada clique sopra ar nos aparelhos encostados.
//!
//! Nesta etapa sopra para os quatro lados e sem intervalo entre os cliques. Na referencia, sopra
//! so para a frente e leva 20 ticks por sopro.

use mod_api::{
    BlockKey, BlockPart, InteractionResult, Registrar, ServerHost, Text, UseWithoutItemEvent,
};

use crate::hearth;
use crate::player::say;
use crate::sim::hearth::{Forge, Hearth, Kind, Pit};
use crate::world::{load, store};

const AIR_PER_PUSH: i32 = 200;

pub fn register(registrar: &mut dyn Registrar) {
    let bellows = Bellows {
        fire_pit: registrar.block_key("tfg:fire_pit"),
        forge: registrar.block_key("tfg:charcoal_forge"),
    };
    let block = registrar.block_key("tfg:bellows");
    registrar.block_part(block, bellows);
}

struct Bellows {
    fire_pit: BlockKey,
    forge: BlockKey,
}

fn blow<K: Kind>(data: &mut mod_api::Compound) {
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
        for pos in [[x + 1, y, z], [x - 1, y, z], [x, y, z + 1], [x, y, z - 1]] {
            let Some(block) = level.block_state(host, pos).map(|state| state.block()) else {
                continue;
            };
            let blow = if block == self.forge {
                blow::<Forge>
            } else if block == self.fire_pit {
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
            say(host, player, Text::translate("tfg.bellows.nothing", vec![]));
        }
        Some(InteractionResult::SuccessServer)
    }
}
