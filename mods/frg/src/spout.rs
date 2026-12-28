// SPDX-License-Identifier: LGPL-3.0-only
// Origem: Create, https://github.com/Creators-of-Create/Create
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! O bocal no mundo, dois blocos acima do suporte. Recebe liquido da bomba ou de um balde.

use mod_api::{
    BlockClick, BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply,
    BlockEntityTicksEvent, BlockKey, BlockPart, Compound, Direction, Host, InteractionResult,
    ItemStack, LevelRef, Registrar, ServerHost, SoundSource, Tag, Text, UseItemOnEvent,
    UseWithoutItemEvent, fluid_util,
};

use crate::blocks::Blocks;
use crate::deployer::{Pieces, held};
use crate::panel;
use crate::player::say;
use crate::pottery::{int, number};
use crate::sim::grid::Pos;
use crate::sim::press::GLUE;
use crate::sim::spout::{CAPACITY, Spout};
use crate::tanks::{self, Access, Tank};
use crate::world::{below, block_at, load, show, store_items};

const NAME: &str = "spout";
/// So a cola tem uso nele, por enquanto.
const TANK: Tank = Tank { capacity: CAPACITY, accepts: &[GLUE], access: Access::Both };
/// Propriedade do bloco: o jato aparece.
const POURS: &str = "pours";
const LEFT: &str = "Left";

pub fn register(registrar: &mut dyn Registrar, blocks: Blocks) {
    let kind = registrar.block_entity_type(NAME).blocks(&[NAME]).build();
    let nozzle = Nozzle { depot: blocks.depot, pieces: Pieces::of(registrar) };
    registrar.block_entity_part(&kind, nozzle).expect("tipo de block entity proprio");
    let block = registrar.block_key(&format!("frg:{NAME}"));
    registrar.block_fluids(&block, tanks::declare(&[TANK]));
    panel::describe(registrar, &format!("frg:{NAME}"), vec![("frg.spout.place", vec![])]);
}

struct Nozzle {
    depot: BlockKey,
    pieces: Pieces,
}

fn decode(data: &Compound) -> Spout {
    Spout { left: int(data, LEFT).clamp(0, 20) }
}

impl Nozzle {
    /// No que a peca do suporte vira com o liquido de `data`, e quanto sobra dele.
    fn filled(
        &self,
        host: &dyn Host,
        level: LevelRef,
        depot: Pos,
        data: &Compound,
    ) -> Option<(ItemStack, i32)> {
        if block_at(host, level, depot)? != self.depot {
            return None;
        }
        let (fluid, mb, made) = self.pieces.filled(&held(host, level, depot)?)?;
        let rest = tanks::amount(data, 0) - mb;
        (rest >= 0 && tanks::fluid(data, 0).as_deref() == Some(fluid)).then_some((made, rest))
    }

    /// Um balde enche ou esvazia. Qualquer outro clique diz quanto ha.
    fn click(host: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<InteractionResult> {
        let player = host.player(click.player)?;
        let level = player.level(host)?;
        let side = Direction::ALL.into_iter().find(|side| side.normal() == click.hit.face);
        let moved = click.stack.is_some()
            && fluid_util::interact_with_fluid_handler(
                host, player, click.hand, level, click.pos, side,
            );
        if !moved {
            let mb = tanks::amount(&load(host, level, click.pos)?, 0);
            say(host, player, Text::translate("frg.spout.status", vec![number(mb)]));
        }
        Some(InteractionResult::SuccessServer)
    }
}

#[mod_api::horizon_part]
impl BlockPart for Nozzle {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        Self::click(host, event.click)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        Self::click(host, event.click)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Nozzle {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let Some(level) = host.level(host.dimension()) else { return };
        let before = decode(&event.entity.nbt);
        let mut spout = before;
        let depot = below(below(event.pos));
        let filled = self.filled(&*host, level, depot, &event.entity.nbt);
        let lands = spout.tick(filled.is_some());
        if spout == before {
            return;
        }
        if before.left == 0 {
            let at = event.pos.map(|axis| f64::from(axis) + 0.5);
            let sound = "minecraft:item.bucket.empty";
            let _ = level.play_sound(host, sound, at, SoundSource::Blocks, 0.6, 1.2);
        }
        if lands
            && let Some((made, rest)) = filled
            && let Some(data) = load(&*host, level, depot)
            && store_items(host, level, depot, data, &[Some(made)]).is_some()
        {
            tanks::set(&mut event.entity.nbt, &[(GLUE, rest)]);
        }
        event.entity.nbt.insert(LEFT.into(), Tag::Int(spout.left));
        *event.reply = BlockEntityTickReply::Changed;
        if spout.pours() != before.pours() {
            show(host, level, event.pos, POURS, if spout.pours() { "true" } else { "false" });
        }
    }
}
