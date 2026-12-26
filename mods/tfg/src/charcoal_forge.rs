//! A forja de carvao vegetal no mundo: queima carvao e aquece o vaso posto dentro dela.
//!
//! Nesta etapa a forja e um bloco comum. Na referencia ela nasce de uma pilha de carvao com sete
//! camadas cercada de blocos isolantes, e aceita cinco itens e quatro recipientes.

use mod_api::{
    BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent, BlockPart,
    Compound, Host, InteractionResult, ItemKey, ItemStack, LevelRandomHost,
    PreRemoveSideEffectsEvent, Registrar, ServerHost, Tag, UseItemOnEvent, UseWithoutItemEvent,
};

use crate::hearth::{self, Items, LIT};
use crate::player::hold;
use crate::pottery::{self, VESSEL_ITEM};
use crate::sim::hearth::{Forge, TickOutcome};
use crate::sim::item_heat::from_device;
use crate::world::{load, show, store};

const NAME: &str = "charcoal_forge";
/// A pilha do vaso, como o jogo salva qualquer item, dentro dos dados da forja.
const VESSEL: &str = "Vessel";

pub fn register(registrar: &mut dyn Registrar) {
    let forge = CharcoalForge {
        items: Items::of::<Forge>(registrar),
        vessel: registrar.item_key(VESSEL_ITEM),
    };
    let kind = registrar.block_entity_type(NAME).blocks(&[NAME]).build();
    registrar.block_entity_part(&kind, forge).expect("tipo de block entity proprio");
}

struct CharcoalForge {
    items: Items,
    vessel: ItemKey,
}

impl CharcoalForge {
    /// O vaso guardado, com nome, calor e metal. Dispensa o `Host`, que falta ao remover o bloco.
    fn vessel_in(&self, data: &Compound) -> Option<ItemStack> {
        let Tag::Compound(saved) = data.get(&VESSEL.into())? else { return None };
        let mut stack = ItemStack::of(self.vessel);
        if let Some(Tag::Compound(components)) = saved.get(&"components".into()) {
            let _ = stack.set_components(components.clone());
        }
        Some(stack)
    }
}

#[mod_api::horizon_part]
impl BlockPart for CharcoalForge {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let stack = click.stack?;
        if stack.item() != self.vessel {
            let used = self.items.use_on::<Forge>(host, click, NAME);
            return used.or(Some(InteractionResult::TryWithEmptyHand));
        }
        let player = host.player(click.player)?;
        let level = player.level(host)?;
        let mut data = load(host, level, click.pos)?;
        if data.contains_key(&VESSEL.into()) {
            return Some(InteractionResult::TryWithEmptyHand);
        }
        data.insert(VESSEL.into(), Tag::Compound(stack.to_nbt(host)?));
        if !store(host, level, click.pos, data) {
            return Some(InteractionResult::Fail);
        }
        // O vaso e unico: sai da mao mesmo no modo criativo, para nao duplicar o metal.
        hold(host, player, click.hand, None);
        Some(InteractionResult::SuccessServer)
    }

    /// De mao vazia, retira o vaso. Com qualquer outro item, so mostra o estado.
    ///
    /// Agachar nao serve de gesto: com algo na outra mao, o jogo base nem consulta o bloco.
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        let pos = event.click.pos;
        let mut data = load(host, level, pos)?;
        let vessel = self.vessel_in(&data);
        let empty_handed = event.click.stack.is_none();
        if empty_handed && let Some(vessel) = &vessel {
            data.remove(&VESSEL.into());
            // Tira da forja antes de entregar: uma falha no meio nunca duplica o metal.
            if !store(host, level, pos, data) {
                return Some(InteractionResult::Fail);
            }
            pottery::tell_vessel(host, player, vessel);
            let _ = player.give_stack(host, vessel.clone());
            return Some(InteractionResult::SuccessServer);
        }
        hearth::tell_status(host, player, NAME, &hearth::decode::<Forge>(&data));
        if let Some(vessel) = vessel {
            pottery::tell_vessel(host, player, &vessel);
        }
        Some(InteractionResult::SuccessServer)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for CharcoalForge {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let level = host.level(host.dimension());
        let mut forge = hearth::decode::<Forge>(&event.entity.nbt);
        let raining = forge.lit
            && level.and_then(|level| level.is_raining_at(host, event.pos)) == Some(true);
        let outcome = forge.tick(raining);
        if outcome == TickOutcome::Idle {
            // Fria: o vaso esfria sozinho pela conta do item, sem tick.
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        }
        hearth::encode(&forge, &mut event.entity.nbt);
        let Some(level) = level else { return };
        if let Some(now) = level.game_time(host)
            && let Some(mut stack) = self.vessel_in(&event.entity.nbt)
        {
            let mut vessel = pottery::vessel(&stack);
            vessel.warm(now, from_device(forge.temperature));
            pottery::set_vessel(&mut stack, vessel);
            if let Some(saved) = stack.to_nbt(host) {
                event.entity.nbt.insert(VESSEL.into(), Tag::Compound(saved));
            }
        }
        if outcome == TickOutcome::WentOut {
            show(host, level, event.pos, LIT, "false");
        }
    }

    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        event.drops.extend(self.items.unburnt::<Forge>(&event.entity.nbt));
        event.drops.extend(self.vessel_in(&event.entity.nbt));
    }
}
