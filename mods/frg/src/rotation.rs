// SPDX-License-Identifier: LGPL-3.0-only
// Origem: Create, https://github.com/Creators-of-Create/Create
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! A forca de eixo no mundo: a manivela, o eixo, a roda dentada e as maquinas que eles movem.
//!
//! So a manivela em uso faz a conta da rede, e avisa as pecas que giraram naquele tick. Parada, a
//! rede nao custa nada. O aviso vive so na memoria: a manivela gira por dez ticks de cada vez.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use mod_api::{
    BlockClick, BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply,
    BlockEntityTicksEvent, BlockPart, BlockState, Host, HostBlockStates, InteractionResult,
    LevelKey, LevelRef, Registrar, ServerHost, SoundSource, Tag, Text, UseItemOnEvent,
    UseWithoutItemEvent,
};

use crate::blocks::Blocks;
use crate::player::say;
use crate::pottery::int;
use crate::power::front;
use crate::sim::grid::Pos;
use crate::sim::rotation::{
    DEPLOYER_LOAD, PRESS_LOAD, PUMP_LOAD, PUSH_TICKS, Part, UPRIGHT, axis_of, follow,
};
use crate::world::{block_at, load, show, store};

const NAME: &str = "hand_crank";
/// Quantos ticks a manivela ainda gira.
const IN_USE: &str = "InUse";
/// Propriedade das pecas, que troca a imagem parada pela que gira.
const TURNING: &str = "turning";
/// Os eixos do jogo, na ordem de [`axis_of`].
const AXES: [&str; 3] = ["y", "z", "x"];

pub fn register(registrar: &mut dyn Registrar, blocks: Blocks) -> Spins {
    let spins = Spins::default();
    let crank = Crank { blocks, spins: spins.clone() };
    let kind = registrar.block_entity_type(NAME).blocks(&[NAME]).build();
    registrar.block_entity_part(&kind, crank).expect("tipo de block entity proprio");
    spins
}

/// O ultimo tick em que cada peca girou, por dimensao.
#[derive(Clone, Default)]
pub struct Spins(Arc<Mutex<HashMap<(LevelKey, Pos), i64>>>);

impl Spins {
    fn hold(&self) -> MutexGuard<'_, HashMap<(LevelKey, Pos), i64>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Se a peca em `pos` gira agora. A manivela pode vir antes ou depois dela no mesmo tick.
    pub fn turns(&self, host: &dyn Host, now: i64, pos: Pos) -> bool {
        let Ok(level) = LevelKey::parse(host.dimension()) else { return false };
        self.hold().get(&(level, pos)).is_some_and(|last| (0..=1).contains(&(now - last)))
    }

    /// Esquece tudo. O que gira nao pode passar de um mundo para outro.
    pub fn clear(&self) {
        self.hold().clear();
    }
}

#[derive(Clone)]
struct Crank {
    blocks: Blocks,
    spins: Spins,
}

/// O valor de uma propriedade do bloco.
fn property(host: &dyn Host, state: BlockState, name: &str) -> Option<String> {
    Some(state.property(&host.block_states(), name).ok()??.to_string())
}

impl Crank {
    /// A manivela em `pos`. Ela olha para longe do que move.
    fn own(host: &dyn Host, level: LevelRef, pos: Pos, turns: bool) -> Option<Part> {
        Some(Part::crank(front(host, level, pos)? ^ 1, turns))
    }

    fn part(&self, host: &dyn Host, level: LevelRef, pos: Pos) -> Option<Part> {
        let state = level.block_state(host, pos)?;
        let block = state.block();
        let axis = || {
            let axis = property(host, state, "axis")?;
            AXES.iter().position(|name| *name == axis)
        };
        if block == self.blocks.shaft {
            Some(Part::shaft(axis()?))
        } else if block == self.blocks.cogwheel {
            Some(Part::cogwheel(axis()?))
        } else if block == self.blocks.hand_crank {
            Self::own(host, level, pos, int(&load(host, level, pos)?, IN_USE) > 0)
        } else if block == self.blocks.vacuum_chamber {
            Some(Part { teeth: Some(UPRIGHT), load: PRESS_LOAD, ..Part::default() })
        } else if block == self.blocks.deployer {
            let axis = axis_of(front(host, level, pos)?);
            Some(Part { load: DEPLOYER_LOAD, ..Part::shaft(axis) })
        } else if block == self.blocks.pump {
            let axis = axis_of(front(host, level, pos)?);
            Some(Part { teeth: Some(axis), load: PUMP_LOAD, ..Part::default() })
        } else {
            None
        }
    }

    fn push(
        &self,
        host: &mut dyn ServerHost,
        click: &BlockClick<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(click.player)?;
        let level = player.level(host)?;
        let mut data = load(host, level, click.pos)?;
        let starts = int(&data, IN_USE) == 0;
        data.insert(IN_USE.into(), Tag::Int(PUSH_TICKS));
        store(host, level, click.pos, data);
        if starts {
            let network = follow(click.pos, |at| self.part(&*host, level, at));
            if network.is_overloaded() {
                say(host, player, Text::translate("frg.rotation.overloaded", vec![]));
            }
            let at = click.pos.map(|axis| f64::from(axis) + 0.5);
            let sound = "minecraft:block.wooden_trapdoor.open";
            let _ = level.play_sound(host, sound, at, SoundSource::Blocks, 0.3, 0.7);
        }
        Some(InteractionResult::SuccessServer)
    }

    /// Mostra girando, ou parado, o que tem essa imagem.
    fn animate(&self, host: &mut dyn ServerHost, level: LevelRef, pos: Pos, turns: bool) {
        let Some(block) = block_at(host, level, pos) else { return };
        if ![self.blocks.shaft, self.blocks.cogwheel, self.blocks.hand_crank].contains(&block) {
            return;
        }
        let value = if turns { "true" } else { "false" };
        let state = level.block_state(host, pos);
        if state.and_then(|state| property(host, state, TURNING)).is_some_and(|now| now != value) {
            show(host, level, pos, TURNING, value);
        }
    }
}

#[mod_api::horizon_part]
impl BlockPart for Crank {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        self.push(host, event.click)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        self.push(host, event.click)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Crank {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let left = int(&event.entity.nbt, IN_USE);
        if left <= 0 {
            return;
        }
        let Some(level) = host.level(host.dimension()) else { return };
        let Some(now) = level.game_time(host) else { return };
        let Ok(key) = LevelKey::parse(host.dimension()) else { return };
        // No proprio tick ela nao acha os seus dados no mundo.
        let network = follow(event.pos, |at| {
            if at == event.pos {
                Self::own(&*host, level, at, true)
            } else {
                self.part(&*host, level, at)
            }
        });
        let turns = !network.is_overloaded();
        if turns {
            self.spins.hold().extend(network.parts.iter().map(|part| ((key, *part), now)));
        }
        event.entity.nbt.insert(IN_USE.into(), Tag::Int(left - 1));
        *event.reply = BlockEntityTickReply::Changed;
        for part in network.parts {
            self.animate(host, level, part, turns && left > 1);
        }
    }
}
