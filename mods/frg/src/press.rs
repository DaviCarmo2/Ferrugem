// SPDX-License-Identifier: LGPL-3.0-only
// Origem: Create: Vintage Improvements, https://github.com/SSWTLZZ69/Create-Vintage-Improvements
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! A bacia e a prensa no mundo. A prensa fica dois blocos acima da bacia, e a bacia em cima da
//! forja, que a aquece.

use mod_api::{
    BlockClick, BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply,
    BlockEntityTicksEvent, BlockPart, Compound, Direction, Host, InteractionResult, ItemKey,
    ItemStack, LevelRef, ModContainer, Registrar, ServerHost, SoundSource, Tag, Text,
    UseItemOnEvent, UseWithoutItemEvent, fluid_util,
};

use crate::blocks::Blocks;
use crate::crafting::WRENCH;
use crate::deployer::{Pieces, held};
use crate::panel;
use crate::player::{say, spend, wear};
use crate::pottery::{int, number};
use crate::rotation::Spins;
use crate::sim::grid::Pos;
use crate::sim::pot::VULCANIZED;
use crate::sim::press::{GLUE, HEATED, MELTS, Melt, Press, RECIPES, Recipe, work_ticks};
use crate::sim::rotation::PRESS_LOAD;
use crate::tanks::{self, Access, Tank};
use crate::world::{below, block_at, load, show, store_items};

const BASIN: &str = "basin";
const PRESS: &str = "vacuum_chamber";
const CAPACITY: i32 = 1_000;
const TANK: Tank =
    Tank { capacity: CAPACITY, accepts: &[VULCANIZED, GLUE], access: Access::Both };
const STACK: u32 = 64;
/// Propriedade da bacia: de 0 a 4 quartos de liquido.
const LEVEL: &str = "level";
/// Propriedade da prensa: a cabeca esta embaixo.
const DOWN: &str = "down";

const PRESSES: &str = "Presses";
const DEPTH: &str = "Depth";
const LEFT: &str = "Left";
const RISES: &str = "Rises";

pub fn register(registrar: &mut dyn Registrar, blocks: Blocks, spins: Spins) {
    let kind = registrar.block_entity_type(BASIN).blocks(&[BASIN]).build();
    let melts = MELTS.each_ref().map(|melt| (registrar.item_key(melt.item), melt));
    let basin = Basin { pieces: Pieces::of(registrar), melts };
    registrar.block_entity_part(&kind, basin).expect("tipo de block entity proprio");
    let block = registrar.block_key(&format!("frg:{BASIN}"));
    // Nada entra por funil.
    let container = ModContainer {
        slots: 1,
        faces: std::array::from_fn(|_| vec![0]),
        outputs: vec![0],
        ..ModContainer::default()
    };
    registrar.block_container(&block, container);
    registrar.block_fluids(&block, tanks::declare(&[TANK]));
    let head = Head {
        blocks,
        spins,
        pieces: Pieces::of(registrar),
        melts,
        wrench: registrar.item_key(WRENCH),
        results: RECIPES.each_ref().map(|recipe| registrar.item_key(recipe.result)),
    };
    let kind = registrar.block_entity_type(PRESS).blocks(&[PRESS]).build();
    registrar.block_entity_part(&kind, head).expect("tipo de block entity proprio");
    panel::describe(
        registrar,
        &format!("frg:{PRESS}"),
        vec![("frg.rotation.load", vec![PRESS_LOAD]), ("frg.press.place", vec![])],
    );
}

fn encode(press: &Press, data: &mut Compound) {
    data.insert(PRESSES.into(), Tag::Int(press.presses.into()));
    data.insert(DEPTH.into(), Tag::Int(press.depth));
    data.insert(LEFT.into(), Tag::Int(press.left));
    data.insert(RISES.into(), Tag::Int(press.rises.into()));
}

fn decode(data: &Compound) -> Press {
    Press {
        presses: int(data, PRESSES) != 0,
        depth: int(data, DEPTH).clamp(0, 20),
        left: int(data, LEFT).clamp(0, 512),
        rises: int(data, RISES) != 0,
    }
}

type Melts = [(ItemKey, &'static Melt); MELTS.len()];

struct Basin {
    pieces: Pieces,
    melts: Melts,
}

impl Basin {
    /// Quantos itens de `stack` entram com o que ja ha: uma peca a que so falta perder o ar, em uma
    /// bacia vazia, ou uma pilha do que derrete.
    fn takes(&self, stack: &ItemStack, there: Option<&ItemStack>) -> u32 {
        if self.pieces.vacuumed(stack).is_some() {
            return u32::from(there.is_none());
        }
        if !self.melts.iter().any(|(item, _)| *item == stack.item()) {
            return 0;
        }
        match there {
            Some(there) if there.item() != stack.item() => 0,
            Some(there) => stack.count().min(STACK - there.count().min(STACK)),
            None => stack.count(),
        }
    }

    fn click(
        &self,
        host: &mut dyn ServerHost,
        click: &BlockClick<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(click.player)?;
        let level = player.level(host)?;
        let side = Direction::ALL.into_iter().find(|side| side.normal() == click.hit.face);
        let moved = click.stack.is_some()
            && fluid_util::interact_with_fluid_handler(
                host, player, click.hand, level, click.pos, side,
            );
        if !moved {
            let data = load(host, level, click.pos)?;
            let mb = tanks::amount(&data, 0);
            let there = held(host, level, click.pos);
            let taken = click.stack.map_or(0, |stack| self.takes(stack, there.as_ref()));
            if let Some(stack) = click.stack.filter(|_| taken > 0) {
                let mut pile = stack.clone();
                pile.set_count(there.as_ref().map_or(0, ItemStack::count) + taken).ok()?;
                store_items(host, level, click.pos, data, &[Some(pile)])?;
                spend(host, player, click.hand, stack, taken);
            } else if let Some(taken) = there.filter(|_| click.stack.is_none()) {
                store_items(host, level, click.pos, data, &[None])?;
                let _ = player.give_stack(host, taken);
            } else {
                let line = Text::translate("frg.basin.status", vec![number(mb)]);
                say(host, player, line);
            }
        }
        Some(InteractionResult::SuccessServer)
    }
}

#[mod_api::horizon_part]
impl BlockPart for Basin {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        self.click(host, event.click)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        self.click(host, event.click)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Basin {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// So a imagem: quanto liquido ha.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let quarters = (tanks::amount(&event.entity.nbt, 0) + 249) / 250;
        if event.entity.data == [quarters] {
            return;
        }
        event.entity.data = vec![quarters];
        *event.reply = BlockEntityTickReply::Changed;
        if let Some(level) = host.level(host.dimension()) {
            show(host, level, event.pos, LEVEL, &quarters.clamp(0, 4).to_string());
        }
    }
}

struct Head {
    blocks: Blocks,
    spins: Spins,
    pieces: Pieces,
    melts: Melts,
    wrench: ItemKey,
    results: [ItemKey; RECIPES.len()],
}

/// Um trabalho pronto para comecar.
struct Job {
    ticks: i32,
    /// O que fica na bacia no fim.
    pile: Option<ItemStack>,
    /// O liquido que fica, quando o trabalho gasta ou faz algum.
    fluid: Option<(String, i32)>,
}

impl Head {
    /// O que ha a fazer na bacia em `basin`, com lugar para o que sai.
    fn ready(&self, host: &dyn Host, level: LevelRef, basin: Pos, presses: bool) -> Option<Job> {
        if block_at(host, level, basin)? != self.blocks.basin {
            return None;
        }
        let there = held(host, level, basin);
        if !presses
            && let Some((duration, pile)) =
                there.as_ref().and_then(|piece| self.pieces.vacuumed(piece))
        {
            return Some(Job { ticks: work_ticks(duration), pile: Some(pile), fluid: None });
        }
        let under = below(basin);
        let is_forge = block_at(host, level, under)? == self.blocks.charcoal_forge;
        if !is_forge || int(&load(host, level, under)?, "Temperature") < HEATED {
            return None;
        }
        let data = load(host, level, basin)?;
        let (fluid, mb) = (tanks::fluid(&data, 0), tanks::amount(&data, 0));
        if !presses {
            let there = there?;
            let (_, melt) = self.melts.iter().find(|(item, _)| *item == there.item())?;
            let is_free = fluid.is_none_or(|fluid| fluid == GLUE) && mb + melt.mb <= CAPACITY;
            return is_free.then(|| Job {
                ticks: melt.ticks(),
                pile: there.shrink(1),
                fluid: Some((GLUE.into(), mb + melt.mb)),
            });
        }
        let fluid = fluid?;
        let recipe = Recipe::of(&fluid, mb)?;
        let result = self.results[RECIPES.iter().position(|known| known == recipe)?];
        let pile = match there {
            Some(pile) if pile.item() != result || pile.count() >= STACK => return None,
            Some(mut pile) => {
                pile.set_count(pile.count() + 1).ok()?;
                pile
            }
            None => ItemStack::new(result, 1)?,
        };
        let fluid = Some((fluid, mb - recipe.mb));
        Some(Job { ticks: recipe.ticks(), pile: Some(pile), fluid })
    }

    /// Troca o liquido, se for o caso, e deixa na bacia o que saiu.
    fn apply(
        &self,
        host: &mut dyn ServerHost,
        level: LevelRef,
        basin: Pos,
        presses: bool,
    ) -> Option<()> {
        let job = self.ready(&*host, level, basin, presses)?;
        let mut data = load(host, level, basin)?;
        if let Some((fluid, mb)) = &job.fluid {
            tanks::set(&mut data, &[(fluid, *mb)]);
        }
        store_items(host, level, basin, data, &[job.pile])
    }
}

#[mod_api::horizon_part]
impl BlockPart for Head {
    /// A chave de boca troca entre puxar o ar e apertar.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        click.stack.filter(|stack| stack.item() == self.wrench)?;
        let player = host.player(click.player)?;
        let level = player.level(host)?;
        let mut data = load(host, level, click.pos)?;
        let mut press = decode(&data);
        if press.switch() {
            encode(&press, &mut data);
            crate::world::store(host, level, click.pos, data);
            wear(host, player, click.hand);
            let at = click.pos.map(|axis| f64::from(axis) + 0.5);
            let sound = "minecraft:block.iron_trapdoor.open";
            let _ = level.play_sound(host, sound, at, SoundSource::Blocks, 1.0, 1.2);
        }
        let key = if press.presses { "frg.press.presses" } else { "frg.press.pulls" };
        say(host, player, Text::translate(key, vec![]));
        Some(InteractionResult::SuccessServer)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Head {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let Some(level) = host.level(host.dimension()) else { return };
        let Some(now) = level.game_time(host) else { return };
        if !self.spins.turns(&*host, now, event.pos) {
            return;
        }
        let before = decode(&event.entity.nbt);
        let mut press = before;
        let basin = below(below(event.pos));
        let job = press.is_idle().then(|| self.ready(&*host, level, basin, press.presses));
        if press.tick(job.flatten().map(|job| job.ticks)) {
            let _ = self.apply(host, level, basin, press.presses);
        }
        if press == before {
            return;
        }
        encode(&press, &mut event.entity.nbt);
        *event.reply = BlockEntityTickReply::Changed;
        let is_down = |press: &Press| press.depth >= 10;
        if is_down(&press) != is_down(&before) {
            show(host, level, event.pos, DOWN, if is_down(&press) { "true" } else { "false" });
        }
        if press.depth == 20 && press.left % 40 == 0 {
            let at = basin.map(|axis| f64::from(axis) + 0.5);
            let sound = "minecraft:block.bubble_column.whirlpool_ambient";
            let _ = level.play_sound(host, sound, at, SoundSource::Blocks, 0.75, 0.75);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_press_survives_a_round_trip_and_damaged_data() {
        let press = Press { presses: true, depth: 20, left: 77, rises: false };
        let mut data = Compound::new();
        encode(&press, &mut data);
        assert_eq!(decode(&data), press);
        data.insert(DEPTH.into(), Tag::Int(900));
        assert_eq!(decode(&data).depth, 20);
        assert_eq!(decode(&Compound::new()), Press::default());
    }
}
