// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! A fogueira no mundo. Nasce do acendedor, sobre gravetos e uma tora.

use mod_api::{
    BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent, BlockPart,
    Compound, Host, InteractionResult, ItemKey, LevelRandomHost, LevelRef, LevelWriteHost,
    NeighborChangedV2Event, PreRemoveSideEffectsEvent, Registrar, ServerHost, UseItemOnEvent,
    UseWithoutItemEvent,
};

use crate::blocks::Blocks;
use crate::hearth::{self, Fuels, LIT};
use crate::ignition::{Flame, Ignition};
use crate::pot::{self, POT_ITEM};
use crate::sim::fuel::Fuel;
use crate::sim::hearth::{Pit, TickOutcome};
use crate::world::{fall_without_floor, place, show};

const NAME: &str = "fire_pit";
const NO_FUEL: &str = "frg.fire_pit.no_fuel";

pub fn register(registrar: &mut dyn Registrar, blocks: Blocks, ignition: Ignition) {
    let pot = registrar.item_key(POT_ITEM);
    let pit = FirePit { fuels: Fuels::of::<Pit>(registrar), ignition, blocks, pot };
    // Ja liga tambem os cliques do bloco: todo BlockEntityPart e um BlockPart. Um block_part a
    // mais faz o jogo recusar o mod por parte repetida.
    let kind = registrar.block_entity_type(NAME).blocks(&[NAME]).build();
    registrar.block_entity_part(&kind, pit).expect("tipo de block entity proprio");
}

/// Uma fogueira nova, ja acesa com `log`.
pub fn start(
    host: &mut dyn ServerHost,
    blocks: &Blocks,
    level: LevelRef,
    pos: [i32; 3],
    log: Fuel,
) {
    let mut pit = hearth::decode::<Pit>(&Compound::new());
    pit.add_fuel(log);
    pit.light();
    let mut data = Compound::new();
    hearth::encode(&pit, &mut data);
    place(host, level, pos, blocks.fire_pit);
    let _ = hearth::kindle(host, level, pos, data, NO_FUEL);
}

pub fn light(host: &mut dyn ServerHost, _: &Blocks, level: LevelRef, pos: [i32; 3]) -> Flame {
    hearth::light::<Pit>(host, level, pos, NO_FUEL)
}

struct FirePit {
    fuels: Fuels,
    ignition: Ignition,
    blocks: Blocks,
    pot: ItemKey,
}

#[mod_api::horizon_part]
impl BlockPart for FirePit {
    fn neighbor_changed_v2(
        &self,
        level: &mut dyn LevelWriteHost,
        event: &mut NeighborChangedV2Event,
    ) {
        fall_without_floor(level, event);
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        match self.ignition.strike(host, click) {
            Some(true) => hearth::tell::<Pit>(host, click.player, click.pos, NAME),
            Some(false) => {}
            None if self.fuels.add::<Pit>(host, click, NAME).is_some() => {}
            None if click.stack.is_some_and(|stack| stack.item() == self.pot) => {
                let _ = pot::set_on(host, &self.blocks, click);
            }
            None => return Some(InteractionResult::TryWithEmptyHand),
        }
        Some(InteractionResult::SuccessServer)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        if self.fuels.rake(host, event.click.player, event.click.pos).is_none() {
            hearth::tell::<Pit>(host, event.click.player, event.click.pos, NAME);
        }
        Some(InteractionResult::SuccessServer)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for FirePit {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let level = host.level(host.dimension());
        let mut pit = hearth::decode::<Pit>(&event.entity.nbt);
        let raining =
            pit.lit && level.and_then(|level| level.is_raining_at(host, event.pos)) == Some(true);
        let outcome = pit.tick(raining);
        hearth::settle(host, level, &mut pit);
        if outcome == TickOutcome::Idle {
            // Fria e apagada: nao suja o chunk nem reescreve os dados.
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        }
        hearth::encode(&pit, &mut event.entity.nbt);
        if outcome == TickOutcome::WentOut
            && let Some(level) = level
        {
            show(host, level, event.pos, LIT, "false");
        }
    }

    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        event.drops.extend(self.fuels.leftovers::<Pit>(&event.entity.nbt));
    }
}
