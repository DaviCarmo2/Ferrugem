// SPDX-License-Identifier: LGPL-3.0-only
// Origem: GregTech CEu Modern, https://github.com/GregTechCEu/GregTech-Modern
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! A rede eletrica no mundo: os fios, as rotas guardadas por dimensao e a entrega da
//! energia nas maquinas.
//!
//! As rotas e o calor dos fios vivem so na memoria; a energia fica salva nos aparelhos.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use mod_api::{
    BlockPart, BlockState, Compound, EntityInsideEvent, EntityWrite, Host, HostBlockStates,
    InsideEffect, LevelHost, LevelKey, LevelRandomHost, LevelRef, LevelTicksHost, LevelWriteHost,
    NeighborChangedV2Event, Registrar, ServerHost, StateForPlacementEvent, Tag, UpdateShapeEvent,
};

use crate::blocks::Blocks;
use crate::panel::describe;
use crate::pottery::{int, long};
use crate::sim::electric::KINDS;
use crate::sim::electric_blast::feed;
use crate::sim::grid::{CONDUCTORS, Grid, Node, Packets, Pos, SIDES, WINDOW, World, beside};
use crate::sim::power::{LV, Reserve, Tier};
use crate::world::{block_at, burst, load, place, store};
use crate::{electric, transformer};

/// Os lados, como o jogo os chama nas propriedades de um bloco.
pub const NAMES: [&str; SIDES.len()] = ["down", "up", "north", "south", "west", "east"];
/// Propriedade com a frente de uma maquina.
const FACING: &str = "facing";

const ENERGY: &str = "Energy";
const AMPS_AT: &str = "AmpsAt";
const AMPS: &str = "Amps";

/// Dano por ampere em um fio nu, vezes a forca da tensao: 8 na baixa, 12 na media.
const SHOCK: f32 = 4.0;

pub fn register(registrar: &mut dyn Registrar, blocks: Blocks) -> Grids {
    let shared = Shared {
        blocks,
        clock: AtomicI64::default(),
        grids: Mutex::default(),
        changes: Mutex::default(),
    };
    let grids = Grids(Arc::new(shared));
    for (block, (name, conductor)) in blocks.conductors.into_iter().zip(CONDUCTORS) {
        registrar.block_part(block, Wire { blocks, grids: grids.clone(), bare: conductor.bare });
        let mut facts = vec![
            ("frg.wire.limits", vec![conductor.voltage, conductor.amperage]),
            ("frg.wire.loss", vec![conductor.loss]),
        ];
        facts.extend(conductor.bare.then(|| ("frg.wire.bare", vec![])));
        describe(registrar, name, facts);
    }
    grids
}

pub fn encode(reserve: &Reserve, data: &mut Compound) {
    data.insert(ENERGY.into(), Tag::Int(reserve.stored));
    data.insert(AMPS_AT.into(), Tag::Long(reserve.tick));
    data.insert(AMPS.into(), Tag::Int(reserve.amps));
}

pub fn decode(data: &Compound, tier: Tier) -> Reserve {
    let empty = Reserve::empty(tier);
    Reserve {
        stored: int(data, ENERGY).clamp(0, empty.capacity()),
        tick: long(data, AMPS_AT),
        amps: int(data, AMPS).max(0),
        tier,
    }
}

/// Para que lado a maquina em `pos` esta virada.
pub fn front(host: &dyn Host, level: LevelRef, pos: Pos) -> Option<usize> {
    side_of(host, level, pos, FACING)
}

/// O lado que uma propriedade do bloco em `pos` guarda.
pub fn side_of(host: &dyn Host, level: LevelRef, pos: Pos, property: &str) -> Option<usize> {
    let state = level.block_state(host, pos)?;
    let states = host.block_states();
    let side = state.property(&states, property).ok()??;
    NAMES.iter().position(|name| *name == side)
}

/// As redes de cada dimensao.
#[derive(Clone)]
pub struct Grids(Arc<Shared>);

struct Shared {
    blocks: Blocks,
    /// O tick do mundo, para quem encosta no fio: esse evento nao traz a hora.
    clock: AtomicI64,
    grids: Mutex<HashMap<LevelKey, Grid>>,
    /// O que mudou desde o ultimo envio. Fica a parte porque um envio mexe no mundo, e o mundo
    /// avisa de volta.
    changes: Mutex<HashSet<(LevelKey, Pos)>>,
}

fn hold<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Grids {
    /// As rotas que passam por `pos` precisam ser refeitas.
    fn disturb(&self, level: LevelKey, pos: Pos) {
        hold(&self.0.changes).insert((level, pos));
    }

    /// Algo mudou ao lado da turbina: a rede dela comeca no que ha a frente.
    pub fn disturb_ahead(&self, level: &dyn LevelHost, event: &NeighborChangedV2Event) {
        let facing = level.state_property(event.state, FACING);
        if let Some(side) = NAMES.iter().position(|name| Some(*name) == facing) {
            let pos = [event.pos.x, event.pos.y, event.pos.z];
            self.disturb(event.dimension.key(), beside(pos, side));
        }
    }

    /// O mesmo, para o aparelho que manda energia por qualquer lado.
    pub fn disturb_around(&self, event: &NeighborChangedV2Event) {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        for side in 0..SIDES.len() {
            self.disturb(event.dimension.key(), beside(pos, side));
        }
    }

    pub fn set_clock(&self, now: i64) {
        self.0.clock.store(now, Ordering::Relaxed);
    }

    /// Esquece tudo. As redes nao podem passar de um mundo para outro.
    pub fn clear(&self) {
        hold(&self.0.changes).clear();
        hold(&self.0.grids).clear();
    }

    fn settled(&self) -> MutexGuard<'_, HashMap<LevelKey, Grid>> {
        let mut grids = hold(&self.0.grids);
        for (level, pos) in hold(&self.0.changes).drain() {
            if let Some(grid) = grids.get_mut(&level) {
                grid.disturb(pos);
            }
        }
        grids
    }

    /// Manda os pacotes de `pos` para o que ha do lado `side` e devolve quantos foram aceitos. Os
    /// fios que derretem viram fogo, e o aparelho que nao aguenta a tensao explode.
    pub fn send(
        &self,
        host: &mut dyn ServerHost,
        level: LevelRef,
        now: i64,
        (pos, side): (Pos, usize),
        packets: Packets,
    ) -> i32 {
        let Ok(key) = LevelKey::parse(host.dimension()) else { return 0 };
        let blocks = self.0.blocks;
        let entry = (beside(pos, side), side ^ 1);
        let mut live =
            Live { host: &mut *host, level, now, blocks, source: pos, burst: Vec::new() };
        let sent = {
            let mut grids = self.settled();
            grids.entry(key).or_default().send(now, entry, packets, &mut live)
        };
        // So depois de soltar as redes: a explosao mexe no mundo, e o mundo avisa de volta.
        let overloaded = live.burst;
        for pos in sent.melted {
            place(host, level, pos, blocks.fire);
        }
        for (pos, volts) in overloaded {
            burst(host, level, pos, blocks.air, f32::from(Tier::of(volts).force()));
        }
        sent.amps
    }

    fn recent(&self, level: LevelKey, pos: Pos) -> Option<Packets> {
        let now = self.0.clock.load(Ordering::Relaxed);
        Some(self.settled().get_mut(&level)?.recent(now, pos))
    }
}

/// O mundo do jogo, para quem segue os fios.
struct Live<'a> {
    host: &'a mut dyn ServerHost,
    level: LevelRef,
    now: i64,
    blocks: Blocks,
    /// Quem manda a energia. Um transformador com um fio de um lado ao outro nao se alimenta.
    source: Pos,
    /// O que recebeu tensao demais, e quanta.
    burst: Vec<(Pos, i32)>,
}

impl Live<'_> {
    /// Anota o aparelho que nao aguenta estes pacotes.
    fn overloads(&mut self, machine: Pos, packets: Packets, most: i32) -> bool {
        let is_over = packets.volts > most;
        if is_over {
            self.burst.push((machine, packets.volts));
        }
        is_over
    }
}

impl World for Live<'_> {
    fn node(&mut self, pos: Pos) -> Node {
        let Some(state) = self.level.block_state(&*self.host, pos) else { return Node::Unloaded };
        let block = state.block();
        let others = [self.blocks.energy_hatch, self.blocks.transformer];
        if self.blocks.electric.contains(&block) || others.contains(&block) {
            return Node::Machine;
        }
        let Some(conductor) = self.blocks.conductor(state.block()) else { return Node::Nothing };
        let states = self.host.block_states();
        let joined = |name| matches!(state.property(&states, name), Ok(Some("true")));
        Node::Wire(conductor, NAMES.map(joined))
    }

    fn deliver(&mut self, machine: Pos, face: usize, packets: Packets) -> i32 {
        if machine == self.source {
            return 0;
        }
        let Some(mut data) = load(&*self.host, self.level, machine) else { return 0 };
        let Some(block) = block_at(&*self.host, self.level, machine) else { return 0 };
        let is_front = front(&*self.host, self.level, machine) == Some(face);
        let (reserve, taken) = if block == self.blocks.energy_hatch {
            // A porta so recebe pela frente.
            if !is_front {
                return 0;
            }
            if self.overloads(machine, packets, LV) {
                return 1;
            }
            let mut reserve = decode(&data, Tier::Low);
            let taken = feed(&mut reserve, self.now, packets.volts, packets.amps);
            (reserve, taken)
        } else if block == self.blocks.transformer {
            let up = transformer::is_up(&*self.host, self.level, machine);
            let mut state = transformer::decode(&data, up);
            if !state.is_inlet(is_front) {
                return 0;
            }
            if self.overloads(machine, packets, state.takes().volts) {
                return 1;
            }
            let taken = state.receive(self.now, packets);
            (state.reserve, taken)
        } else {
            let kind = self.blocks.electric.iter().position(|known| *known == block);
            let Some(kind) = kind.map(|at| &KINDS[at]) else { return 0 };
            if self.overloads(machine, packets, kind.tier.volts()) {
                return 1;
            }
            let mut state = electric::decode_work(&data, kind.tier);
            let Packets { volts, amps } = packets;
            let taken = state.reserve.receive(self.now, volts, amps, state.amperage());
            (state.reserve, taken)
        };
        if taken == 0 {
            return 0;
        }
        encode(&reserve, &mut data);
        if store(self.host, self.level, machine, data) { taken } else { 0 }
    }
}

/// Um fio. Liga-se a qualquer outro, a uma maquina eletrica, ao transformador e a frente da turbina e
/// da porta de energia.
struct Wire {
    blocks: Blocks,
    grids: Grids,
    bare: bool,
}

impl Wire {
    /// Se o fio se liga ao que ha do seu lado `side`.
    fn joins(&self, level: &dyn LevelHost, neighbour: BlockState, side: usize) -> bool {
        let block = neighbour.block();
        if self.blocks.steam_turbines.contains(&block) || block == self.blocks.energy_hatch {
            // Os lados vem em pares opostos.
            return level.state_property(neighbour, FACING) == Some(NAMES[side ^ 1]);
        }
        self.blocks.electric.contains(&block)
            || block == self.blocks.transformer
            || self.blocks.conductor(block).is_some()
    }

    fn joined(
        &self,
        level: &dyn LevelHost,
        wire: BlockState,
        neighbour: BlockState,
        side: usize,
    ) -> Option<BlockState> {
        let value = if self.joins(level, neighbour, side) { "true" } else { "false" };
        level.state_with_property(wire, NAMES[side], value)
    }
}

#[mod_api::horizon_part]
impl BlockPart for Wire {
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let at = event.context.pos;
        let mut state = event.state;
        for side in 0..SIDES.len() {
            let neighbour = level.block_state(beside([at.x, at.y, at.z], side))?;
            state = self.joined(level, state, neighbour, side)?;
        }
        Some(Some(state))
    }

    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        self.joined(&*level, event.state, event.neighbour, event.direction as usize)
    }

    fn neighbor_changed_v2(&self, _: &mut dyn LevelWriteHost, event: &mut NeighborChangedV2Event) {
        self.grids.disturb(event.dimension.key(), [event.pos.x, event.pos.y, event.pos.z]);
    }

    /// O fio nu da choque em quem encosta, na medida da corrente do ultimo segundo.
    fn entity_inside(&self, _: &mut dyn LevelRandomHost, event: &mut EntityInsideEvent<'_>) {
        if !self.bare {
            return;
        }
        let Ok(key) = LevelKey::parse(event.dimension) else { return };
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let Some(Packets { volts, amps }) = self.grids.recent(key, pos) else { return };
        if amps > 0 {
            let force = f32::from(Tier::of(volts).force());
            let amount = SHOCK * force * amps as f32 / WINDOW as f32;
            event
                .effects
                .run_before(InsideEffect::ClearFreeze, EntityWrite::Hurt { source: None, amount });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reserve_survives_a_round_trip_and_damaged_data() {
        for tier in [Tier::Low, Tier::Medium] {
            let reserve = Reserve { stored: 1_234, tick: 99, amps: 2, tier };
            let mut data = Compound::new();
            encode(&reserve, &mut data);
            assert_eq!(decode(&data, tier), reserve);
            data.insert(ENERGY.into(), Tag::Int(i32::MAX));
            assert_eq!(decode(&data, tier).stored, reserve.capacity());
            assert_eq!(decode(&Compound::new(), tier), Reserve::empty(tier));
        }
    }

    #[test]
    fn sides_come_in_opposite_pairs() {
        for side in 0..SIDES.len() {
            assert_eq!(beside(beside([1, 2, 3], side), side ^ 1), [1, 2, 3], "{}", NAMES[side]);
        }
    }
}
