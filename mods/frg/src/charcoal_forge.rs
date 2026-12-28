// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! A forja de carvao vegetal no mundo: queima carvao e aquece o vaso posto dentro dela.
//!
//! Nasce de uma pilha de carvao com sete camadas ou mais, cercada de pedra e sob o ceu aberto.
//! Aqui aceita cinco pecas de metal e um vaso; na referencia, cinco itens e quatro recipientes.
//! A peca que chega ao ponto de fusao escorre para o vaso, e sem ele se perde.

use mod_api::{
    BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent, BlockPart,
    Compound, Host, InteractionResult, ItemKey, ItemStack, LevelRandomHost, LevelRef,
    PreRemoveSideEffectsEvent, Registrar, ServerHost, Tag, Text, UseItemOnEvent,
    UseWithoutItemEvent,
};

use crate::blocks::Blocks;
use crate::charcoal_pile;
use crate::hearth::{self, Fuels, LIT};
use crate::ignition::{Flame, Ignition};
use crate::metal::{self, Metals};
use crate::player::{hold, say, spend};
use crate::pottery::{self, VESSEL_ITEM, degrees, number};
use crate::sim::hearth::{CharcoalForge as Fire, Forge, TickOutcome};
use crate::sim::item_heat::{MicroC, from_device};
use crate::world::{above, block_at, load, lucky, place, show, store, walls_and_floor};

const NAME: &str = "charcoal_forge";
/// A pilha do vaso, como o jogo salva qualquer item, dentro dos dados da forja.
const VESSEL: &str = "Vessel";
/// As pecas de metal, salvas do mesmo jeito, da primeira a ultima posta.
const PIECES: &str = "Pieces";
const ROOM: usize = 5;
/// Blocos que servem de parede e de chao.
const INSULATION: &str = "frg:forge_insulation";
/// Camadas de carvao que a pilha precisa ter para virar forja.
const PILE_LAYERS: usize = 7;
const OPEN: &str = "frg.charcoal_forge.open";
const NO_FUEL: &str = "frg.charcoal_forge.no_fuel";

pub fn register(
    registrar: &mut dyn Registrar,
    blocks: Blocks,
    ignition: Ignition,
    metals: Metals,
) {
    let forge = CharcoalForge {
        blocks,
        ignition,
        fuels: Fuels::of::<Forge>(registrar),
        vessel: registrar.item_key(VESSEL_ITEM),
        metals,
    };
    let kind = registrar.block_entity_type(NAME).blocks(&[NAME]).build();
    registrar.block_entity_part(&kind, forge).expect("tipo de block entity proprio");
}

/// Pedra nos lados e embaixo, ar, um cadinho ou uma bacia em cima, e uma saida para o ceu a ate
/// dois blocos.
fn is_enclosed(host: &dyn Host, blocks: &Blocks, level: LevelRef, pos: [i32; 3]) -> bool {
    let insulated = |pos| {
        block_at(host, level, pos).and_then(|block| host.block_in_tag(block, INSULATION))
            == Some(true)
    };
    let [x, y, z] = above(pos);
    let mut chimney = [[x, y, z]].into_iter().chain((1..=2).flat_map(|out| {
        [[x + out, y, z], [x - out, y, z], [x, y, z + out], [x, y, z - out]]
    }));
    let over = block_at(host, level, [x, y, z]);
    walls_and_floor(pos).into_iter().all(insulated)
        && over.is_some_and(|over| [blocks.air, blocks.crucible, blocks.basin].contains(&over))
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
        return Flame::Refused("frg.charcoal_pile.too_low");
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
    metals: Metals,
}

/// O que esta no fogo.
struct Contents {
    vessel: Option<ItemStack>,
    pieces: Vec<ItemStack>,
}

impl Contents {
    /// `None` quando o jogo nao consegue salvar um dos itens.
    fn save(&self, host: &dyn Host, data: &mut Compound) -> Option<()> {
        data.remove(&VESSEL.into());
        data.remove(&PIECES.into());
        if let Some(vessel) = &self.vessel {
            data.insert(VESSEL.into(), Tag::Compound(vessel.to_nbt(host)?));
        }
        if !self.pieces.is_empty() {
            let saved = self.pieces.iter().map(|piece| piece.to_nbt(host).map(Tag::Compound));
            data.insert(PIECES.into(), Tag::List(saved.collect::<Option<_>>()?));
        }
        Some(())
    }
}

impl CharcoalForge {
    /// Os itens guardados, com nome, calor e metal. Dispensa o `Host`, que falta ao remover o
    /// bloco.
    fn contents(&self, data: &Compound) -> Contents {
        let restore = |item: ItemKey, saved: &Compound| {
            let mut stack = ItemStack::of(item);
            if let Some(Tag::Compound(components)) = saved.get(&"components".into()) {
                let _ = stack.set_components(components.clone());
            }
            stack
        };
        let piece = |saved: &Tag| {
            let Tag::Compound(saved) = saved else { return None };
            let Some(Tag::String(id)) = saved.get(&"id".into()) else { return None };
            Some(restore(self.metals.key(&id.to_string_lossy())?, saved))
        };
        Contents {
            vessel: match data.get(&VESSEL.into()) {
                Some(Tag::Compound(saved)) => Some(restore(self.vessel, saved)),
                _ => None,
            },
            pieces: match data.get(&PIECES.into()) {
                Some(Tag::List(saved)) => saved.iter().filter_map(piece).collect(),
                _ => Vec::new(),
            },
        }
    }

    /// Um tick de fogo a `target`. As pecas derretidas escorrem para o vaso ou se perdem.
    fn heat(
        &self,
        contents: &mut Contents,
        now: i64,
        target: MicroC,
        luck: &mut dyn FnMut(i32) -> bool,
    ) {
        let mut vessel = contents.vessel.as_ref().map(pottery::vessel);
        if let Some(vessel) = &mut vessel {
            vessel.warm(now, target, luck);
        }
        contents.pieces.retain_mut(|stack| {
            let Some(piece) = self.metals.piece(stack.item()) else { return true };
            let mut heat = metal::heat(stack);
            heat.warm(now, piece.capacity, target);
            if heat.temperature < piece.metal.melting_point() {
                metal::set_heat(stack, heat);
                return true;
            }
            if let Some(vessel) = &mut vessel {
                vessel.receive(now, heat.temperature, piece.metal, piece.metal_mb);
            }
            false
        });
        if let (Some(stack), Some(vessel)) = (&mut contents.vessel, vessel) {
            pottery::set_vessel(stack, vessel);
        }
    }

    /// Conta o fogo, as pecas e o vaso.
    fn tell_all(
        &self,
        host: &mut dyn ServerHost,
        uuid: u128,
        level: LevelRef,
        pos: [i32; 3],
        contents: &Contents,
    ) {
        tell(host, uuid, pos);
        let Some(player) = host.player(uuid) else { return };
        let now = level.game_time(host).unwrap_or(0);
        let heats = contents.pieces.iter().filter_map(|stack| {
            let piece = self.metals.piece(stack.item())?;
            Some(metal::heat(stack).at(now, piece.capacity))
        });
        if let Some(hottest) = heats.max() {
            let values = vec![number(contents.pieces.len()), number(ROOM), degrees(hottest)];
            say(host, player, Text::translate("frg.charcoal_forge.pieces", values));
        }
        if let Some(vessel) = &contents.vessel {
            pottery::tell_vessel(host, player, vessel);
        }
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
        let is_vessel = stack.item() == self.vessel;
        if !is_vessel && self.metals.piece(stack.item()).is_none() {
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
        let mut contents = self.contents(&data);
        let has_room = if is_vessel {
            contents.vessel.is_none()
        } else {
            contents.pieces.len() < ROOM
        };
        if !has_room {
            return Some(InteractionResult::TryWithEmptyHand);
        }
        let mut one = stack.clone();
        one.set_count(1).ok()?;
        if is_vessel {
            contents.vessel = Some(one);
        } else {
            contents.pieces.push(one);
        }
        contents.save(host, &mut data)?;
        if !store(host, level, click.pos, data) {
            return Some(InteractionResult::Fail);
        }
        if is_vessel {
            // O vaso e unico: sai da mao mesmo no modo criativo, para nao duplicar o metal.
            hold(host, player, click.hand, None);
        } else {
            spend(host, player, click.hand, stack, 1);
        }
        Some(InteractionResult::SuccessServer)
    }

    /// De mao vazia, retira a ultima peca e, depois delas, o vaso. Com qualquer outro item, so
    /// mostra o estado.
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
        let mut contents = self.contents(&data);
        let taken = match event.click.stack {
            None => contents.pieces.pop().or_else(|| contents.vessel.take()),
            Some(_) => None,
        };
        let Some(taken) = taken else {
            self.tell_all(host, event.click.player, level, pos, &contents);
            return Some(InteractionResult::SuccessServer);
        };
        contents.save(host, &mut data)?;
        // Tira da forja antes de entregar: uma falha no meio nunca duplica o metal.
        if !store(host, level, pos, data) {
            return Some(InteractionResult::Fail);
        }
        if taken.item() == self.vessel {
            pottery::tell_vessel(host, player, &taken);
        }
        let _ = player.give_stack(host, taken);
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
            // Fria: o que esta nela esfria sozinho pela conta do item, sem tick.
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        }
        hearth::encode(&forge, &mut event.entity.nbt);
        let Some(level) = level else { return };
        let mut contents = self.contents(&event.entity.nbt);
        if let Some(now) = level.game_time(host)
            && (contents.vessel.is_some() || !contents.pieces.is_empty())
        {
            let mut luck = |chance| lucky(host, level, chance);
            self.heat(&mut contents, now, from_device(forge.temperature), &mut luck);
            let mut data = event.entity.nbt.clone();
            if contents.save(host, &mut data).is_some() {
                event.entity.nbt = data;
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
        event.drops.extend(self.fuels.leftovers::<Forge>(&event.entity.nbt));
        let Contents { vessel, pieces } = self.contents(&event.entity.nbt);
        event.drops.extend(vessel);
        event.drops.extend(pieces);
    }
}
