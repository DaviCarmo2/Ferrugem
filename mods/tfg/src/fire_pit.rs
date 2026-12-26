//! A fogueira no mundo.

use mod_api::{
    BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent, BlockPart,
    Host, InteractionResult, LevelRandomHost, PreRemoveSideEffectsEvent, Registrar, ServerHost,
    UseItemOnEvent, UseWithoutItemEvent,
};

use crate::hearth::{self, Items, LIT};
use crate::sim::hearth::{Pit, TickOutcome};
use crate::world::{load, show};

const NAME: &str = "fire_pit";

pub fn register(registrar: &mut dyn Registrar) {
    let pit = FirePit { items: Items::of::<Pit>(registrar) };
    // Ja liga tambem os cliques do bloco: todo BlockEntityPart e um BlockPart. Um block_part a
    // mais faz o jogo recusar o mod por parte repetida.
    let kind = registrar.block_entity_type(NAME).blocks(&[NAME]).build();
    registrar.block_entity_part(&kind, pit).expect("tipo de block entity proprio");
}

struct FirePit {
    items: Items,
}

#[mod_api::horizon_part]
impl BlockPart for FirePit {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let used = self.items.use_on::<Pit>(host, event.click, NAME);
        used.or(Some(InteractionResult::TryWithEmptyHand))
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        let pit = hearth::decode::<Pit>(&load(host, level, event.click.pos)?);
        hearth::tell_status(host, player, NAME, &pit);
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
        let raining = pit.lit
            && level.and_then(|level| level.is_raining_at(host, event.pos)) == Some(true);
        let outcome = pit.tick(raining);
        if outcome == TickOutcome::Idle {
            // Fria e apagada: nao suja o chunk nem reescreve os dados.
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        }
        hearth::encode(&pit, &mut event.entity.nbt);
        if outcome == TickOutcome::WentOut && let Some(level) = level {
            show(host, level, event.pos, LIT, "false");
        }
    }

    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        event.drops.extend(self.items.unburnt::<Pit>(&event.entity.nbt));
    }
}
