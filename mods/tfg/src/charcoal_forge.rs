//! A forja de carvao vegetal no mundo: queima carvao e aquece o vaso posto dentro dela.
//!
//! Nasce de uma pilha de carvao com sete camadas ou mais, cercada de pedra e sob o ceu aberto.
//! Aqui aceita um vaso; na referencia, cinco itens e quatro recipientes.

use mod_api::{
    BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent, BlockPart,
    Compound, Host, InteractionResult, ItemKey, ItemStack, LevelRandomHost, LevelRef,
    PreRemoveSideEffectsEvent, Registrar, ServerHost, Tag, UseItemOnEvent, UseWithoutItemEvent,
};

use crate::blocks::Blocks;
use crate::charcoal_pile;
use crate::hearth::{self, Fuels, LIT};
use crate::ignition::{Flame, Ignition};
use crate::player::hold;
use crate::pottery::{self, VESSEL_ITEM};
use crate::sim::hearth::{CharcoalForge as Fire, Forge, TickOutcome};
use crate::sim::item_heat::from_device;
use crate::world::{above, block_at, load, place, show, store, walls_and_floor};

const NAME: &str = "charcoal_forge";
/// A pilha do vaso, como o jogo salva qualquer item, dentro dos dados da forja.
const VESSEL: &str = "Vessel";
/// Blocos que servem de parede e de chao.
const INSULATION: &str = "tfg:forge_insulation";
/// Camadas de carvao que a pilha precisa ter para virar forja.
const PILE_LAYERS: usize = 7;
const OPEN: &str = "tfg.charcoal_forge.open";
const NO_FUEL: &str = "tfg.charcoal_forge.no_fuel";

pub fn register(registrar: &mut dyn Registrar, blocks: Blocks, ignition: Ignition) {
    let forge = CharcoalForge {
        blocks,
        ignition,
        fuels: Fuels::of::<Forge>(registrar),
        vessel: registrar.item_key(VESSEL_ITEM),
    };
    let kind = registrar.block_entity_type(NAME).blocks(&[NAME]).build();
    registrar.block_entity_part(&kind, forge).expect("tipo de block entity proprio");
}

/// Pedra nos lados e embaixo, ar em cima e uma saida para o ceu a ate dois blocos.
fn is_enclosed(host: &dyn Host, blocks: &Blocks, level: LevelRef, pos: [i32; 3]) -> bool {
    let insulated = |pos| {
        block_at(host, level, pos).and_then(|block| host.block_in_tag(block, INSULATION))
            == Some(true)
    };
    let [x, y, z] = above(pos);
    let mut chimney = [[x, y, z]].into_iter().chain((1..=2).flat_map(|out| {
        [[x + out, y, z], [x - out, y, z], [x, y, z + out], [x, y, z - out]]
    }));
    walls_and_floor(pos).into_iter().all(insulated)
        && block_at(host, level, [x, y, z]) == Some(blocks.air)
        && chimney.any(|pos| level.can_see_sky(host, pos) == Some(true))
}

pub fn light(host: &mut dyn ServerHost, blocks: &Blocks, level: LevelRef, pos: [i32; 3]) -> Flame {
    if !is_enclosed(host, blocks, level, pos) {
        return Flame::Refused(OPEN);
    }
    hearth::light::<Forge>(host, level, pos, NO_FUEL)
}

/// A pilha de carvao acesa vira a forja, com uma chama curta e sem combustivel.
pub fn light_pile(
    host: &mut dyn ServerHost,
    blocks: &Blocks,
    level: LevelRef,
    pos: [i32; 3],
) -> Flame {
    if charcoal_pile::layers(host, level, pos, blocks) < PILE_LAYERS {
        return Flame::Refused("tfg.charcoal_pile.too_low");
    }
    if !is_enclosed(host, blocks, level, pos) {
        return Flame::Refused(OPEN);
    }
    let mut data = Compound::new();
    hearth::encode(&Fire::from_pile(), &mut data);
    place(host, level, pos, blocks.charcoal_forge);
    hearth::kindle(host, level, pos, data, OPEN)
}

pub fn tell(host: &mut dyn ServerHost, player: u128, pos: [i32; 3]) {
    hearth::tell::<Forge>(host, player, pos, NAME);
}

struct CharcoalForge {
    blocks: Blocks,
    ignition: Ignition,
    fuels: Fuels,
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
            match self.ignition.strike(host, click) {
                Some(true) => tell(host, click.player, click.pos),
                Some(false) => {}
                None if self.fuels.add::<Forge>(host, click, NAME).is_some() => {}
                None => return Some(InteractionResult::TryWithEmptyHand),
            }
            return Some(InteractionResult::SuccessServer);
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
        tell(host, event.click.player, pos);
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
        let smothered = forge.lit
            && level.is_some_and(|level| !is_enclosed(host, &self.blocks, level, event.pos));
        if smothered {
            forge.extinguish();
        }
        let outcome = forge.tick(raining);
        if outcome == TickOutcome::Idle && !smothered {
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
        if smothered || outcome == TickOutcome::WentOut {
            show(host, level, event.pos, LIT, "false");
        }
    }

    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        event.drops.extend(self.fuels.unburnt::<Forge>(&event.entity.nbt));
        event.drops.extend(self.vessel_in(&event.entity.nbt));
    }
}
