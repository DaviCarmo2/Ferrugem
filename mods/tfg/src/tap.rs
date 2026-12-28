// SPDX-License-Identifier: EUPL-1.2
// Origem: ArborFirmaCraft, https://github.com/Therighthon/ArborFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! A torneira no mundo: presa ao tronco, pinga no que aceitar liquido logo abaixo.

use std::convert::Infallible;

use mod_api::{
    BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent, BlockKey,
    BlockMetadata, BlockPart, BlockState, CanSurviveEvent, CanSurviveV2Event, Direction, FLUIDS,
    FluidKey, FluidResource, FluidStack, Host, HostBlockStates, HostTransaction, LevelHost,
    LevelRef, Registrar, ServerHost, SoundSource, WorldgenHost,
};

use crate::sim::tap::{Cell, DRIP_TICKS, SAPS, Sap, drips, is_living};
use crate::world::{below, block_at};

const NAME: &str = "tree_tap";
const LEAVES: &str = "minecraft:leaves";

pub fn register(registrar: &mut dyn Registrar) {
    let spout = Spout {
        block: registrar.block_key(&format!("tfg:{NAME}")),
        saps: SAPS.map(|sap| (registrar.block_key(sap.log), registrar.fluid_key(sap.fluid), sap)),
    };
    let kind = registrar.block_entity_type(NAME).blocks(&[NAME]).build();
    registrar.block_entity_part(&kind, spout).expect("tipo de block entity proprio");
}

struct Spout {
    block: BlockKey,
    saps: [(BlockKey, FluidKey, Sap); SAPS.len()],
}

/// A tora em que a torneira esta presa.
fn trunk(states: &dyn BlockMetadata, state: BlockState, [x, y, z]: [i32; 3]) -> Option<[i32; 3]> {
    // A torneira olha para longe do tronco.
    Some(match state.property(states, "facing").ok().flatten()?.as_ref() {
        "north" => [x, y, z + 1],
        "south" => [x, y, z - 1],
        "west" => [x + 1, y, z],
        "east" => [x - 1, y, z],
        _ => return None,
    })
}

fn has(states: &dyn BlockMetadata, state: BlockState, name: &str, value: &str) -> bool {
    state.property(states, name).ok().flatten().is_some_and(|seen| seen == value)
}

impl Spout {
    fn sap(&self, log: BlockKey) -> Option<&(BlockKey, FluidKey, Sap)> {
        self.saps.iter().find(|(known, ..)| *known == log)
    }

    fn cell(host: &dyn Host, level: LevelRef, log: BlockKey, pos: [i32; 3]) -> Cell {
        let Some(state) = level.block_state(host, pos) else { return Cell::Other };
        let states = host.block_states();
        if state.block() == log && has(&states, state, "axis", "y") {
            Cell::Trunk
        } else if host.block_in_tag(state.block(), LEAVES) == Some(true)
            && has(&states, state, "persistent", "false")
        {
            Cell::Leaves
        } else {
            Cell::Other
        }
    }

    /// Um pingo, se a arvore der e couber embaixo.
    fn drip(&self, host: &mut dyn ServerHost, pos: [i32; 3]) -> Option<()> {
        let level = host.level(host.dimension())?;
        let now = level.game_time(host)?;
        if now % DRIP_TICKS != 0 {
            return None;
        }
        let state = level.block_state(host, pos)?;
        let log = trunk(&host.block_states(), state, pos)?;
        let (block, fluid, sap) = self.sap(block_at(host, level, log)?)?;
        let [x, y, z] = log;
        let sides = [[x + 1, y, z], [x - 1, y, z], [x, y, z + 1], [x, y, z - 1]];
        let taps = sides.iter().filter(|side| block_at(host, level, **side) == Some(self.block));
        if !drips(now, taps.count()) {
            return None;
        }
        // Um barril fechado nao recebe nada.
        let under = level.block_state(host, below(pos))?;
        if has(&host.block_states(), under, "sealed", "true") {
            return None;
        }
        let tank = level.capability(host, &FLUIDS, below(pos), Some(Direction::Up))?;
        if Self::cell(host, level, *block, log) != Cell::Trunk
            || !is_living(log, |at| Self::cell(host, level, *block, at))
        {
            return None;
        }
        let resource = FluidResource::of(&FluidStack::new(*fluid, 1));
        let poured = host.transaction(|host, tx| {
            Ok::<_, Infallible>(tank.insert_any(host, tx, &resource, sap.mb.unsigned_abs()))
        });
        if poured.is_ok_and(|poured| poured > 0) {
            let at = pos.map(|axis| f64::from(axis) + 0.5);
            let sound = "minecraft:block.beehive.drip";
            let _ = level.play_sound(host, sound, at, SoundSource::Blocks, 0.6, 1.0);
        }
        Some(())
    }
}

#[mod_api::horizon_part]
impl BlockPart for Spout {
    /// So fica presa a uma tora que da seiva. Sem ela, o jogo a solta.
    fn can_survive(&self, level: &dyn LevelHost, event: &mut CanSurviveEvent) -> Option<bool> {
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let log = trunk(&level.block_states(), event.state, pos)?;
        Some(self.sap(level.block_state(log)?.block()).is_some())
    }

    fn can_survive_v2(&self, _: &dyn WorldgenHost, _: &mut CanSurviveV2Event) -> Option<bool> {
        Some(true)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Spout {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let _ = self.drip(host, event.pos);
    }
}
