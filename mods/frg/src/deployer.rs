// SPDX-License-Identifier: LGPL-3.0-only
// Origem: Create, https://github.com/Creators-of-Create/Create
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! O suporte e o braco mecanico no mundo, e as carcacas que se fazem com uma chapa em uma tora
//! descascada. O braco fica dois blocos acima do suporte.

use mod_api::{
    BlockClick, BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent,
    BlockKey, BlockPart, Compound, Hand, Host, HostSide, InteractionResult, ItemKey, ItemPart,
    ItemStack, LevelRef, ModContainer, Registrar, ServerHost, SoundSource, Tag, Text,
    UseItemOnEvent, UseOnEvent, UseWithoutItemEvent,
};

use crate::blocks::Blocks;
use crate::panel;
use crate::player::{hold, say, spend};
use crate::pottery::{int, number};
use crate::power::front;
use crate::rotation::Spins;
use crate::sim::deployer::{ASSEMBLIES, Assembly, Deployer, Step};
use crate::sim::grid::Pos;
use crate::sim::rotation::{DEPLOYER_LOAD, axis_of, is_end};
use crate::world::{below, block_at, load, place, show, store_items};

const DEPOT: &str = "depot";
const ARM: &str = "deployer";
/// Propriedade do suporte: ha algo em cima.
const FULL: &str = "full";
/// Propriedade do braco: esta esticado.
const DOWN: &str = "down";
const LEFT: &str = "Left";
const RETURNS: &str = "Returns";

/// Cada chapa e a carcaca que ela faz de uma tora descascada.
pub const CASINGS: [(&str, &str); 2] = [
    ("frg:wrought_iron_plate", "frg:andesite_casing"),
    ("frg:black_steel_plate", "frg:shadow_steel_casing"),
];
const STRIPPED: [&str; 12] = [
    "minecraft:stripped_oak_log",
    "minecraft:stripped_spruce_log",
    "minecraft:stripped_birch_log",
    "minecraft:stripped_jungle_log",
    "minecraft:stripped_acacia_log",
    "minecraft:stripped_dark_oak_log",
    "minecraft:stripped_mangrove_log",
    "minecraft:stripped_cherry_log",
    "minecraft:stripped_pale_oak_log",
    "minecraft:stripped_poplar_log",
    "minecraft:stripped_crimson_stem",
    "minecraft:stripped_warped_stem",
];

pub fn register(registrar: &mut dyn Registrar, blocks: Blocks, spins: Spins) {
    for (name, slots) in [(DEPOT, 1), (ARM, 1)] {
        let block = registrar.block_key(&format!("frg:{name}"));
        registrar.block_container(&block, ModContainer { slots, ..ModContainer::default() });
    }
    let kind = registrar.block_entity_type(DEPOT).blocks(&[DEPOT]).build();
    registrar.block_entity_part(&kind, Depot).expect("tipo de block entity proprio");
    let kind = registrar.block_entity_type(ARM).blocks(&[ARM]).build();
    let arm = Arm { depot: blocks.depot, spins, pieces: Pieces::of(registrar) };
    registrar.block_entity_part(&kind, arm).expect("tipo de block entity proprio");
    panel::describe(
        registrar,
        &format!("frg:{ARM}"),
        vec![("frg.rotation.load", vec![DEPLOYER_LOAD]), ("frg.deployer.place", vec![])],
    );
    let stripped = STRIPPED.map(|log| registrar.block_key(log));
    for (plate, casing) in CASINGS {
        let plate = registrar.item_key(plate);
        let casing = registrar.block_key(casing);
        registrar.item_part(plate, Cladding { stripped, casing });
    }
    for assembly in &ASSEMBLIES {
        let unfinished = registrar.item_key(assembly.unfinished);
        registrar.item_part(unfinished, Unfinished(assembly));
    }
}

/// O item que o bloco guarda.
pub fn held(host: &dyn Host, level: LevelRef, pos: Pos) -> Option<ItemStack> {
    host.block_entity(level, pos)?.item_slot(host, 0).ok().flatten()
}

/// Troca o que esta no bloco pelo que esta na mao: ate `most` itens, ou todos de volta.
fn swap(host: &mut dyn ServerHost, click: &BlockClick<'_>, most: u32) -> Option<ItemStack> {
    let player = host.player(click.player)?;
    let level = player.level(host)?;
    let data = load(host, level, click.pos)?;
    let there = held(host, level, click.pos);
    let (kept, left) = match click.stack {
        Some(stack) => {
            let mut kept = stack.clone();
            let moved = stack.count().min(most);
            kept.set_count(moved).ok()?;
            (Some(kept), stack.clone().shrink(moved))
        }
        None => (None, None),
    };
    // Grava antes de entregar: uma falha no meio nunca duplica.
    store_items(host, level, click.pos, data, std::slice::from_ref(&kept))?;
    if click.stack.is_some() {
        hold(host, player, click.hand, left);
    }
    if let Some(there) = there {
        let _ = player.give_stack(host, there);
    }
    kept
}

/// So a mao principal troca o item. Sem isto, a outra mao o traria de volta no mesmo clique.
fn main_hand(click: &BlockClick<'_>) -> bool {
    click.hand == Hand::Main
}

struct Depot;

impl Depot {
    fn click(host: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<InteractionResult> {
        if main_hand(click) {
            swap(host, click, 1);
        }
        Some(InteractionResult::SuccessServer)
    }
}

#[mod_api::horizon_part]
impl BlockPart for Depot {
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
impl BlockEntityPart for Depot {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// So a imagem: se ha algo em cima.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let full = i32::from(event.entity.items.first().is_some_and(Option::is_some));
        if event.entity.data == [full] {
            return;
        }
        event.entity.data = vec![full];
        *event.reply = BlockEntityTickReply::Changed;
        if let Some(level) = host.level(host.dimension()) {
            show(host, level, event.pos, FULL, if full == 1 { "true" } else { "false" });
        }
    }
}

struct Known {
    assembly: &'static Assembly,
    base: ItemKey,
    unfinished: ItemKey,
    /// O item de cada passo, nos que sao do braco.
    steps: Vec<Option<ItemKey>>,
    result: ItemKey,
}

/// As montagens que o braco, a prensa e o bocal conhecem.
pub struct Pieces([Known; ASSEMBLIES.len()]);

impl Pieces {
    pub fn of(registrar: &mut dyn Registrar) -> Self {
        Self(ASSEMBLIES.each_ref().map(|assembly| {
            Known {
                assembly,
                base: registrar.item_key(assembly.base),
                unfinished: registrar.item_key(assembly.unfinished),
                steps: assembly
                    .steps
                    .iter()
                    .map(|step| match step {
                        Step::Item(item) => Some(registrar.item_key(item)),
                        Step::Vacuum(_) | Step::Fill(..) => None,
                    })
                    .collect(),
                result: registrar.item_key(assembly.result),
            }
        }))
    }

    /// No que `piece` vira ao receber `tool`.
    fn applied(&self, piece: &ItemStack, tool: ItemKey) -> Option<ItemStack> {
        self.0.iter().find_map(|known| {
            let done = known.done(piece)?;
            let step = known.steps[done as usize % known.steps.len()];
            (step == Some(tool)).then(|| known.after(done + 1))?
        })
    }

    /// Se falta a `piece` so perder o ar: a duracao disso e no que ela vira.
    pub fn vacuumed(&self, piece: &ItemStack) -> Option<(i32, ItemStack)> {
        self.0.iter().find_map(|known| {
            let done = known.done(piece)?;
            match known.assembly.next(done) {
                Step::Vacuum(duration) => Some((duration, known.after(done + 1)?)),
                Step::Item(_) | Step::Fill(..) => None,
            }
        })
    }

    /// Se falta a `piece` um liquido: qual, quantos mB e no que ela vira.
    pub fn filled(&self, piece: &ItemStack) -> Option<(&'static str, i32, ItemStack)> {
        self.0.iter().find_map(|known| {
            let done = known.done(piece)?;
            match known.assembly.next(done) {
                Step::Fill(fluid, mb) => Some((fluid, mb, known.after(done + 1)?)),
                Step::Item(_) | Step::Vacuum(_) => None,
            }
        })
    }
}

impl Known {
    /// Quantas aplicacoes esta peca ja levou. O que falta fica no desgaste dela, que o jogo mostra
    /// como uma barra.
    fn done(&self, piece: &ItemStack) -> Option<i32> {
        if piece.item() == self.base {
            return Some(0);
        }
        let left = i32::try_from(piece.damage()).ok()?;
        (piece.item() == self.unfinished).then(|| (self.assembly.length() - left).max(0))
    }

    fn after(&self, done: i32) -> Option<ItemStack> {
        if done >= self.assembly.length() {
            return ItemStack::new(self.result, 1);
        }
        let mut piece = ItemStack::new(self.unfinished, 1)?;
        piece.set_damage((self.assembly.length() - done).unsigned_abs());
        Some(piece)
    }
}

struct Arm {
    depot: BlockKey,
    spins: Spins,
    pieces: Pieces,
}

fn encode(arm: &Deployer, data: &mut Compound) {
    data.insert(LEFT.into(), Tag::Int(arm.left));
    data.insert(RETURNS.into(), Tag::Int(arm.returns.into()));
}

fn decode(data: &Compound) -> Deployer {
    Deployer { left: int(data, LEFT).clamp(0, 1_000), returns: int(data, RETURNS) != 0 }
}

impl Arm {
    /// No que a peca do suporte vira ao receber `tool`.
    fn applied(
        &self,
        host: &dyn Host,
        level: LevelRef,
        depot: Pos,
        tool: ItemKey,
    ) -> Option<ItemStack> {
        if block_at(host, level, depot)? != self.depot {
            return None;
        }
        self.pieces.applied(&held(host, level, depot)?, tool)
    }

    fn click(
        &self,
        host: &mut dyn ServerHost,
        click: &BlockClick<'_>,
    ) -> Option<InteractionResult> {
        // Nas pontas do eixo se prendem outras pecas: ali o clique e do item.
        let level = host.player(click.player)?.level(host)?;
        let axis = axis_of(front(host, level, click.pos)?);
        if click.stack.is_some() && is_end(axis, click.hit.face) {
            return None;
        }
        if main_hand(click) {
            let player = host.player(click.player)?;
            let kept = swap(host, click, 64);
            let count = kept.map_or(0, |kept| kept.count());
            say(host, player, Text::translate("frg.deployer.status", vec![number(count)]));
        }
        Some(InteractionResult::SuccessServer)
    }
}

#[mod_api::horizon_part]
impl BlockPart for Arm {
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
impl BlockEntityPart for Arm {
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
        let mut arm = before;
        let depot = below(below(event.pos));
        let tool = event.entity.items.first().and_then(Option::as_ref).map(ItemStack::item);
        let made = tool.and_then(|tool| self.applied(&*host, level, depot, tool));
        if arm.tick(made.is_some())
            && let Some(made) = made
            && let Some(data) = load(&*host, level, depot)
            && store_items(host, level, depot, data, &[Some(made)]).is_some()
        {
            let slot = &mut event.entity.items[0];
            *slot = slot.take().and_then(|tool| tool.shrink(1));
            let at = depot.map(|axis| f64::from(axis) + 0.5);
            let sound = "minecraft:block.copper.place";
            let _ = level.play_sound(host, sound, at, SoundSource::Blocks, 0.7, 1.3);
        }
        if arm == before {
            return;
        }
        encode(&arm, &mut event.entity.nbt);
        *event.reply = BlockEntityTickReply::Changed;
        // Metade do caminho: na ida, falta menos dela; na volta, falta mais.
        let is_down = |arm: &Deployer| arm.left > 0 && arm.returns == (arm.left > 500);
        if is_down(&arm) != is_down(&before) {
            show(host, level, event.pos, DOWN, if is_down(&arm) { "true" } else { "false" });
        }
    }
}

/// Uma chapa que reveste a tora descascada.
struct Cladding {
    stripped: [BlockKey; STRIPPED.len()],
    casing: BlockKey,
}

#[mod_api::horizon_part]
impl ItemPart for Cladding {
    fn use_on(&self, host: HostSide<'_>, event: &mut UseOnEvent<'_>) -> Option<InteractionResult> {
        let look = |host: &dyn Host| {
            let level = host.player(event.player)?.level(host)?;
            let block = block_at(host, level, event.pos)?;
            self.stripped.contains(&block).then_some(level)
        };
        match host {
            HostSide::Client(host) => look(host).map(|_| InteractionResult::Consume),
            HostSide::Server(host) => {
                let level = look(host)?;
                let player = host.player(event.player)?;
                place(host, level, event.pos, self.casing);
                spend(host, player, event.hand, event.stack, 1);
                let at = event.pos.map(|axis| f64::from(axis) + 0.5);
                let sound = "minecraft:block.copper.place";
                let _ = level.play_sound(host, sound, at, SoundSource::Blocks, 1.0, 0.8);
                Some(InteractionResult::SuccessServer)
            }
        }
    }
}

/// Diz o que falta fazer na peca.
struct Unfinished(&'static Assembly);

#[mod_api::horizon_part]
impl ItemPart for Unfinished {
    fn tooltip(&self, _: &dyn mod_api::ClientHost, event: &mut mod_api::TooltipEvent<'_>) {
        let left = i32::try_from(event.stack.damage()).unwrap_or(0);
        let next = match self.0.next(self.0.length() - left) {
            Step::Item(item) => format!("item.{}", item.replace(':', ".")),
            Step::Vacuum(_) => "frg.deployer.vacuum".into(),
            Step::Fill(fluid, _) => format!("block.{}", fluid.replace(':', ".")),
        };
        let line = vec![Text::translate(&next, vec![]), number(left)];
        event.lines.push((Text::translate("frg.deployer.next", line), 0xFFAA_AAAA));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_arm_survives_a_round_trip_and_damaged_data() {
        let arm = Deployer { left: 424, returns: true };
        let mut data = Compound::new();
        encode(&arm, &mut data);
        assert_eq!(decode(&data), arm);
        data.insert(LEFT.into(), Tag::Int(-5));
        assert_eq!(decode(&data).left, 0);
        assert_eq!(decode(&Compound::new()), Deployer::default());
    }
}
