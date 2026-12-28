// SPDX-License-Identifier: LGPL-3.0-only
// Origem: Create, https://github.com/Creators-of-Create/Create
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! A bomba mecanica: girando, leva liquido do bloco de tras para o da frente.
//!
//! Referencia de comportamento: `PumpBlock` e `FluidNetwork` do Create. Uma diferenca: ainda nao ha
//! canos, entao ela encosta nos dois tanques.

use mod_api::{
    BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent, BlockPart,
    Direction, FLUIDS, FluidResource, Host, HostBlockStates, HostTransaction, InteractionResult,
    ItemKey, LevelRef, Registrar, ServerHost, SoundSource, UseItemOnEvent, move_resources,
};

use crate::crafting::WRENCH;
use crate::panel;
use crate::player::wear;
use crate::power::{NAMES, front};
use crate::rotation::Spins;
use crate::sim::grid::{Pos, SIDES, beside};
use crate::sim::rotation::{PUMP_LOAD, PUMP_MB};
use crate::world::show;

const NAME: &str = "steel_mechanical_pump";

pub fn register(registrar: &mut dyn Registrar, spins: Spins) {
    let kind = registrar.block_entity_type(NAME).blocks(&[NAME]).build();
    let pump = Pump { spins, wrench: registrar.item_key(WRENCH) };
    registrar.block_entity_part(&kind, pump).expect("tipo de block entity proprio");
    panel::describe(
        registrar,
        &format!("frg:{NAME}"),
        vec![("frg.rotation.load", vec![PUMP_LOAD]), ("frg.pump.place", vec![])],
    );
}

struct Pump {
    spins: Spins,
    wrench: ItemKey,
}

fn direction(side: usize) -> Option<Direction> {
    Direction::ALL.into_iter().find(|direction| direction.normal() == SIDES[side])
}

/// Um barril fechado nao da nem recebe.
fn is_sealed(host: &dyn Host, level: LevelRef, pos: Pos) -> bool {
    let state = level.block_state(host, pos);
    let sealed = state.and_then(|state| {
        Some(state.property(&host.block_states(), "sealed").ok()?? == "true")
    });
    sealed == Some(true)
}

impl Pump {
    /// Passa o que um tick leva.
    fn pump(host: &mut dyn ServerHost, level: LevelRef, pos: Pos) -> Option<()> {
        let ahead = front(&*host, level, pos)?;
        let (from, to) = (beside(pos, ahead ^ 1), beside(pos, ahead));
        if is_sealed(&*host, level, from) || is_sealed(&*host, level, to) {
            return None;
        }
        let source = level.capability(host, &FLUIDS, from, direction(ahead))?;
        let target = level.capability(host, &FLUIDS, to, direction(ahead ^ 1))?;
        let _ = host.transaction(|host, tx| {
            let any = |_: &FluidResource| true;
            move_resources(host, &source, &target, any, PUMP_MB.unsigned_abs(), tx)
        });
        Some(())
    }
}

#[mod_api::horizon_part]
impl BlockPart for Pump {
    /// A chave de boca vira a bomba ao contrario.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        click.stack.filter(|stack| stack.item() == self.wrench)?;
        let player = host.player(click.player)?;
        let level = player.level(host)?;
        let back = front(&*host, level, click.pos)? ^ 1;
        show(host, level, click.pos, "facing", NAMES[back]);
        wear(host, player, click.hand);
        let at = click.pos.map(|axis| f64::from(axis) + 0.5);
        let sound = "minecraft:block.iron_trapdoor.open";
        let _ = level.play_sound(host, sound, at, SoundSource::Blocks, 1.0, 1.2);
        Some(InteractionResult::SuccessServer)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Pump {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let Some(level) = host.level(host.dimension()) else { return };
        let Some(now) = level.game_time(host) else { return };
        if self.spins.turns(&*host, now, event.pos) {
            let _ = Self::pump(host, level, event.pos);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_side_of_the_grid_is_a_direction() {
        assert!((0..SIDES.len()).all(|side| direction(side).is_some()));
    }
}
