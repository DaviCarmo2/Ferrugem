// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! A pilha de toras no mundo. Agachado, o jogador empilha toras; acesa e coberta, ela vira carvao.

use mod_api::{
    BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent, BlockFace,
    BlockPart, BlockState, BlockUpdateFlags, Compound, Host, HostBlockStates, HostSide,
    InteractionResult, ItemKey, ItemPart, ItemStack, LevelRandomHost, LevelRef, LevelWriteHost,
    NeighborChangedV2Event, PlayerRef, PreRemoveSideEffectsEvent, RandomSource, Registrar,
    ServerHost, SupportType, Tag, Text, UseItemOnEvent, UseOnEvent, UseWithoutItemEvent,
};

use crate::blocks::Blocks;
use crate::charcoal_pile;
use crate::ignition::{Flame, Ignition};
use crate::player::{say, spend};
use crate::sim::log_pile::{self, COLLAPSE_ONE_IN, KINDS, LogPile, ROLL, ROOM, SPREAD_TICKS};
use crate::world::{below, block_at, holds_fire, load, place, show, store};

const NAME: &str = "log_pile";
const STAGE: &str = "stage";
/// Fogo encostado: pega no proximo tick.
const KINDLED: &str = "kindled";
const LIT: &str = "lit";
/// Um tick aleatorio do jogo base: 3 sorteios por tick entre os 4096 blocos da secao.
const CHECK_ONE_IN: i32 = 4_096 / 3;

type Known = [(ItemKey, &'static str); KINDS.len()];

pub fn register(registrar: &mut dyn Registrar, blocks: Blocks, ignition: Ignition) {
    let logs = KINDS.map(|kind| (registrar.item_key(kind), kind));
    for (key, log) in logs {
        registrar.item_part(key, Log { blocks, log });
    }
    let kind = registrar.block_entity_type(NAME).blocks(&[NAME]).build();
    let part = Pile { logs, blocks, ignition };
    registrar.block_entity_part(&kind, part).expect("tipo de block entity proprio");
}

fn sides([x, y, z]: [i32; 3]) -> [[i32; 3]; 6] {
    [
        [x, y - 1, z],
        [x, y + 1, z],
        [x + 1, y, z],
        [x - 1, y, z],
        [x, y, z + 1],
        [x, y, z - 1],
    ]
}

fn stage_is(host: &dyn Host, state: BlockState, stage: &str) -> bool {
    state.property(&host.block_states(), STAGE).ok().flatten() == Some(stage)
}

/// Se ha uma pilha acesa em `pos`.
fn is_burning(host: &dyn Host, blocks: &Blocks, level: LevelRef, pos: [i32; 3]) -> bool {
    level
        .block_state(host, pos)
        .is_some_and(|state| state.block() == blocks.log_pile && stage_is(host, state, LIT))
}

fn one_in(host: &mut dyn ServerHost, level: LevelRef, bound: i32) -> bool {
    matches!(level.with_random(host, |random| random.next_int_bound(bound)), Some(Ok(0)))
}

pub fn light(host: &mut dyn ServerHost, blocks: &Blocks, level: LevelRef, pos: [i32; 3]) -> Flame {
    const EMPTY: Flame = Flame::Refused("tfg.log_pile.empty");
    let Some(mut pile) = load(host, level, pos).map(|data| decode(&data)) else { return EMPTY };
    let Some(now) = level.game_time(host) else { return EMPTY };
    if pile.is_lit(now) {
        return Flame::Burning;
    }
    pile.light(now);
    if !store(host, level, pos, encode(&pile)) {
        return EMPTY;
    }
    show(host, level, pos, STAGE, LIT);
    spread(host, blocks, level, pos, now);
    Flame::Lit
}

/// Leva o fogo as pilhas vizinhas e confere a tampa. Onde ha ar, sai fogo; onde a tampa nao
/// serve, a pilha pode se perder.
fn spread(
    host: &mut dyn ServerHost,
    blocks: &Blocks,
    level: LevelRef,
    pos: [i32; 3],
    now: i64,
) {
    for side in sides(pos) {
        let Some(block) = block_at(host, level, side) else { continue };
        if block == blocks.log_pile {
            let Some(mut pile) = load(host, level, side).map(|data| decode(&data)) else {
                continue;
            };
            if pile.light(now + SPREAD_TICKS) {
                store(host, level, side, encode(&pile));
            }
        } else if block == blocks.air {
            place(host, level, side, blocks.fire);
        } else if block != blocks.charcoal_pile
            && !holds_fire(host, level, side)
            && one_in(host, level, COLLAPSE_ONE_IN)
        {
            place(host, level, pos, blocks.fire);
            return;
        }
    }
}

/// Fim da queima. A pilha de cima de uma coluna resolve a coluna inteira. `logs` sao as toras
/// dela: durante o proprio tick, os dados de um bloco nao estao no mundo para ler.
fn char_column(
    host: &mut dyn ServerHost,
    blocks: &Blocks,
    level: LevelRef,
    [x, top, z]: [i32; 3],
    mut logs: usize,
) {
    let above = [x, top + 1, z];
    if block_at(host, level, above) == Some(blocks.charcoal_pile)
        || is_burning(host, blocks, level, above)
    {
        return;
    }
    let mut charcoal = 0;
    let mut bottom = top;
    while is_burning(host, blocks, level, [x, bottom, z]) {
        if bottom != top {
            logs = load(host, level, [x, bottom, z]).map_or(0, |data| decode(&data).logs.len());
        }
        let roll = level.with_random(host, |random| random.next_int_bound(ROLL));
        charcoal += log_pile::charcoal(logs, roll.and_then(Result::ok).unwrap_or(0));
        bottom -= 1;
    }
    let floor = [x, bottom, z];
    let below = Some(charcoal_pile::layers(host, level, floor, blocks)).filter(|have| *have > 0);
    let height = usize::try_from(top - bottom).unwrap_or(0);
    let (onto, layers) = log_pile::settle(charcoal, below, height);
    if onto > 0 {
        charcoal_pile::heap(host, level, floor, blocks, below.unwrap_or(0) + onto);
    }
    for (y, layers) in (bottom + 1..).zip(layers) {
        if layers > 0 {
            charcoal_pile::heap(host, level, [x, y, z], blocks, layers);
        } else {
            place(host, level, [x, y, z], blocks.air);
        }
    }
}

fn status(pile: &LogPile, now: i64) -> Text {
    if pile.is_lit(now) {
        let progress = Text::literal(pile.progress(now).to_string());
        return Text::translate("tfg.log_pile.burning", vec![progress]);
    }
    let counts = [pile.logs.len(), ROOM].map(|count| Text::literal(count.to_string()));
    Text::translate("tfg.log_pile.status", counts.to_vec())
}

struct Pile {
    logs: Known,
    blocks: Blocks,
    ignition: Ignition,
}

impl Pile {
    fn stack(&self, log: &str) -> Option<ItemStack> {
        self.logs.iter().find(|(_, kind)| *kind == log).map(|(key, _)| ItemStack::of(*key))
    }
}

struct Click {
    player: PlayerRef,
    level: LevelRef,
    now: i64,
    pile: LogPile,
}

fn look(host: &dyn Host, player: u128, pos: [i32; 3]) -> Option<Click> {
    let player = host.player(player)?;
    let level = player.level(host)?;
    let pile = decode(&load(host, level, pos)?);
    Some(Click { player, level, now: level.game_time(host)?, pile })
}

#[mod_api::horizon_part]
impl BlockPart for Pile {
    /// Fogo encostado acende a pilha. Aqui so da para marcar o bloco: o tick dele faz o resto.
    fn neighbor_changed_v2(
        &self,
        level: &mut dyn LevelWriteHost,
        event: &mut NeighborChangedV2Event,
    ) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let near_fire = sides(pos).into_iter().any(|side| {
            level.block_state(side).is_some_and(|state| state.block() == self.blocks.fire)
        });
        let states = level.block_states();
        let stacked = level.block_state(pos).and_then(|state| {
            let stage = state.property(&states, STAGE).ok().flatten()?;
            Some(stage != LIT && stage != KINDLED)
        });
        if near_fire && stacked == Some(true) {
            let flags = BlockUpdateFlags::CLIENTS;
            let _ = level.set_block_property(pos, STAGE, KINDLED, flags.bits() as i32);
        }
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        if let Some(lit) = self.ignition.strike(host, click) {
            let seen = look(host, click.player, click.pos).filter(|_| lit);
            if let Some(Click { player, now, pile, .. }) = seen {
                say(host, player, status(&pile, now));
            }
            return Some(InteractionResult::SuccessServer);
        }
        let stack = click.stack?;
        let known = self.logs.iter().find(|(key, _)| *key == stack.item());
        let Some((_, log)) = known else { return Some(InteractionResult::TryWithEmptyHand) };
        let Click { player, level, now, mut pile } = look(host, click.player, click.pos)?;
        if pile.add(log, 1) > 0 {
            if !store(host, level, click.pos, encode(&pile)) {
                return Some(InteractionResult::Fail);
            }
            spend(host, player, click.hand, stack, 1);
        }
        say(host, player, status(&pile, now));
        Some(InteractionResult::SuccessServer)
    }

    /// De mao vazia, tira a ultima tora. Com qualquer outro item, so mostra o estado.
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let pos = event.click.pos;
        let Click { player, level, now, mut pile } = look(host, event.click.player, pos)?;
        if event.click.stack.is_none() && let Some(log) = pile.take() {
            // Salva a retirada antes de entregar: uma falha no meio nunca duplica a tora.
            if !store(host, level, pos, encode(&pile)) {
                return Some(InteractionResult::Fail);
            }
            if pile.logs.is_empty() {
                place(host, level, pos, self.blocks.air);
            }
            if let Some(stack) = self.stack(log) {
                let _ = player.give_stack(host, stack);
            }
        }
        say(host, player, status(&pile, now));
        Some(InteractionResult::SuccessServer)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Pile {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let pos = event.pos;
        let Some(level) = host.level(host.dimension()) else { return };
        let Some(state) = level.block_state(host, pos) else { return };
        let Some(now) = level.game_time(host) else { return };
        let mut pile = decode(&event.entity.nbt);
        if stage_is(host, state, LIT) {
            if pile.is_done(now) {
                char_column(host, &self.blocks, level, pos, pile.logs.len());
            } else if one_in(host, level, CHECK_ONE_IN) {
                spread(host, &self.blocks, level, pos, now);
            }
            return;
        }
        if stage_is(host, state, KINDLED) && pile.light(now) {
            event.entity.nbt = encode(&pile);
            *event.reply = BlockEntityTickReply::Changed;
        }
        if pile.is_lit(now) {
            show(host, level, pos, STAGE, LIT);
            spread(host, &self.blocks, level, pos, now);
        }
    }

    /// Acesa, as toras se perdem.
    fn pre_remove_side_effects(
        &self,
        level: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        let states = level.block_states();
        let stage = event.state.property(&states, STAGE).ok().flatten();
        if stage != Some(LIT) {
            let pile = decode(&event.entity.nbt);
            event.drops.extend(pile.logs.into_iter().filter_map(|log| self.stack(log)));
        }
    }
}

/// Uma tora na mao. Agachado, o clique empilha em vez de colocar o bloco.
struct Log {
    blocks: Blocks,
    log: &'static str,
}

impl Log {
    /// Onde uma pilha nova caberia: no lugar do que se substitui, como capim, ou ao lado. Nao cabe
    /// sem chao firme nem em cima de alguem.
    fn room(&self, host: &dyn Host, level: LevelRef, event: &UseOnEvent<'_>) -> Option<[i32; 3]> {
        let [x, y, z] = event.pos;
        let [dx, dy, dz] = event.face;
        let replaceable = |pos: &[i32; 3]| {
            let state = level.block_state(host, *pos);
            state.and_then(|state| host.block_states().replaceable(state)) == Some(true)
        };
        let pile = BlockState::of(&host.block_states(), self.blocks.log_pile, &[]).ok()?;
        [[x, y, z], [x + dx, y + dy, z + dz]].into_iter().find(replaceable).filter(|pos| {
            let floor = below(*pos);
            level.block_face_sturdy(host, floor, BlockFace::Up, SupportType::Full) == Some(true)
                && level.is_unobstructed(host, *pos, pile) != Ok(false)
        })
    }
}

#[mod_api::horizon_part]
impl ItemPart for Log {
    fn use_on(
        &self,
        host: HostSide<'_>,
        event: &mut UseOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let look = |host: &dyn Host| {
            let player = host.player(event.player)?;
            let level = player.level(host)?;
            let on_pile = block_at(host, level, event.pos) == Some(self.blocks.log_pile);
            let room = self.room(host, level, event);
            let stacks = player.is_secondary_use_active(host) == Some(true);
            (stacks && (on_pile || room.is_some())).then_some((player, level, on_pile, room))
        };
        let seen = match &host {
            HostSide::Server(host) => look(&**host),
            HostSide::Client(host) => look(&**host),
        };
        let (player, level, on_pile, room) = seen?;
        let HostSide::Server(host) = host else { return Some(InteractionResult::Consume) };

        if on_pile {
            let mut pile = decode(&load(host, level, event.pos)?);
            let held = usize::try_from(event.stack.count()).unwrap_or(ROOM);
            let moved = pile.add(self.log, held);
            if moved > 0 {
                if !store(host, level, event.pos, encode(&pile)) {
                    return Some(InteractionResult::Fail);
                }
                spend(host, player, event.hand, event.stack, moved as u32);
                return Some(InteractionResult::SuccessServer);
            }
        }
        // Chao comum, ou uma pilha cheia: comeca outra.
        let Some(pos) = room else { return Some(InteractionResult::Fail) };
        place(host, level, pos, self.blocks.log_pile);
        let pile = LogPile { logs: vec![self.log], fire_at: None };
        if !store(host, level, pos, encode(&pile)) {
            return Some(InteractionResult::Fail);
        }
        spend(host, player, event.hand, event.stack, 1);
        Some(InteractionResult::SuccessServer)
    }
}

const DATA_VERSION: i32 = 1;

fn encode(pile: &LogPile) -> Compound {
    let logs = pile.logs.iter().map(|log| Tag::String((*log).into()));
    let mut data = Compound::from([
        ("DataVersion".into(), Tag::Int(DATA_VERSION)),
        ("Logs".into(), Tag::List(logs.collect())),
    ]);
    if let Some(fire_at) = pile.fire_at {
        data.insert("FireAt".into(), Tag::Long(fire_at));
    }
    data
}

/// Le a pilha salva. O que for desconhecido ou passar do limite fica de fora.
fn decode(data: &Compound) -> LogPile {
    let logs = match data.get(&"Logs".into()) {
        Some(Tag::List(saved)) => saved.as_slice(),
        _ => &[],
    };
    let log = |tag: &Tag| match tag {
        Tag::String(item) => log_pile::kind_by_item(&item.to_string_lossy()),
        _ => None,
    };
    LogPile {
        logs: logs.iter().filter_map(log).take(ROOM).collect(),
        fire_at: match data.get(&"FireAt".into()) {
            Some(Tag::Long(tick)) => Some(*tick),
            _ => None,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_saved_pile_comes_back_the_same() {
        let mut pile = LogPile::default();
        pile.add(KINDS[1], 3);
        pile.add(KINDS[8], 2);
        assert_eq!(decode(&encode(&pile)), pile);
        pile.light(77);
        assert_eq!(decode(&encode(&pile)), pile);
    }

    #[test]
    fn damaged_data_becomes_an_empty_pile() {
        let damaged = Compound::from([
            ("Logs".into(), Tag::List(vec![Tag::Int(3), Tag::String("minecraft:dirt".into())])),
            ("FireAt".into(), Tag::Int(1)),
        ]);
        assert_eq!(decode(&damaged), LogPile::default());
        assert_eq!(decode(&Compound::new()), LogPile::default());
    }
}
