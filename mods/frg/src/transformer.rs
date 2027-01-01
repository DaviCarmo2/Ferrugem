// SPDX-License-Identifier: LGPL-3.0-only
// Origem: GregTech CEu Modern, https://github.com/GregTechCEu/GregTech-Modern
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! O transformador no mundo. O sentido fica no proprio bloco, porque muda o desenho dele.

use mod_api::{
    BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent, BlockPart,
    Compound, Host, HostBlockStates, InteractionResult, ItemKey, LevelRef, LevelWriteHost,
    NeighborChangedV2Event, Registrar, ServerHost, SoundSource, Text, UseItemOnEvent,
};

use crate::crafting::SCREWDRIVER;
use crate::panel;
use crate::player::{say, wear};
use crate::power::{self, Grids, front};
use crate::sim::grid::{Packets, Pos, SIDES};
use crate::sim::power::{LV, Tier};
use crate::sim::transformer::{AMPS, Transformer};
use crate::world::show;

const NAME: &str = "lv_transformer";
/// A propriedade do bloco com o sentido.
const UP: &str = "up";

pub fn register(registrar: &mut dyn Registrar, grids: Grids) {
    let part = Coils { grids, screwdriver: registrar.item_key(SCREWDRIVER) };
    let kind = registrar.block_entity_type(NAME).blocks(&[NAME]).build();
    registrar.block_entity_part(&kind, part).expect("tipo de block entity proprio");
    panel::describe(
        registrar,
        &format!("frg:{NAME}"),
        vec![
            ("frg.transformer.sides", vec![Tier::Medium.volts(), LV, AMPS]),
            ("frg.transformer.tool", vec![]),
        ],
    );
}

pub fn is_up(host: &dyn Host, level: LevelRef, pos: Pos) -> bool {
    let Some(state) = level.block_state(host, pos) else { return false };
    matches!(state.property(&host.block_states(), UP), Ok(Some("true")))
}

pub fn decode(data: &Compound, up: bool) -> Transformer {
    Transformer { reserve: power::decode(data, Tier::Low), up }
}

struct Coils {
    grids: Grids,
    screwdriver: ItemKey,
}

#[mod_api::horizon_part]
impl BlockPart for Coils {
    /// A chave de fenda troca o sentido.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        click.stack.filter(|stack| stack.item() == self.screwdriver)?;
        let player = host.player(click.player)?;
        let level = player.level(host)?;
        let up = !is_up(&*host, level, click.pos);
        show(host, level, click.pos, UP, if up { "true" } else { "false" });
        wear(host, player, click.hand);
        let middle = click.pos.map(|axis| f64::from(axis) + 0.5);
        let sound = "minecraft:block.iron_trapdoor.open";
        let _ = level.play_sound(host, sound, middle, SoundSource::Blocks, 1.0, 1.2);
        let text = if up { "frg.transformer.up" } else { "frg.transformer.down" };
        let values = [Tier::Medium.volts(), LV, AMPS].map(|value| Text::literal(value.to_string()));
        say(host, player, Text::translate(text, values.to_vec()));
        Some(InteractionResult::SuccessServer)
    }

    fn neighbor_changed_v2(&self, _: &mut dyn LevelWriteHost, event: &mut NeighborChangedV2Event) {
        self.grids.disturb_around(event);
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Coils {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let Some(level) = host.level(host.dimension()) else { return };
        let Some(now) = level.game_time(host) else { return };
        let Some(ahead) = front(&*host, level, event.pos) else { return };
        let before = decode(&event.entity.nbt, is_up(&*host, level, event.pos));
        let mut state = before;
        let volts = state.gives().volts;
        // O limite vale para todos os lados juntos.
        let mut left = state.ready();
        for side in (0..SIDES.len()).filter(|side| !before.is_inlet(*side == ahead)) {
            if left == 0 {
                break;
            }
            let packets = Packets { volts, amps: left };
            let taken = self.grids.send(host, level, now, (event.pos, side), packets);
            state.sent(taken);
            left -= taken;
        }
        // Uma explosao ao lado pode ter levado este tambem.
        if state != before && front(&*host, level, event.pos).is_some() {
            power::encode(&state.reserve, &mut event.entity.nbt);
            *event.reply = BlockEntityTickReply::Changed;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_transformer_survives_a_round_trip() {
        let mut state = Transformer { up: true, ..Transformer::default() };
        state.receive(7, state.takes());
        let mut data = Compound::new();
        power::encode(&state.reserve, &mut data);
        assert_eq!(decode(&data, true), state);
        assert_eq!(decode(&Compound::new(), false), Transformer::default());
    }
}
