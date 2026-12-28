// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! O barril no mundo: junta liquido de balde ou de chuva, e fechado trabalha sozinho.
//!
//! Aberto, os itens ficam nos espacos: o da tela e, atras dele, os escondidos, onde o que sobrou
//! de uma receita espera a vez. Assim o proprio jogo os solta quando o bloco quebra. Ao fechar,
//! eles vao para os dados do bloco, de onde ninguem os tira ate abrir de novo.

use mod_api::{
    BlockClick, BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent,
    BlockPart, CanPlaceItemEvent, ClientHost, Compound, Direction, Host, HostBlockStates,
    InteractionResult, ItemKey, ItemStack, LevelRandomHost, LevelRef, MenuButtonEvent,
    MenuContainer, MenuPart, MenuSlotRulesEvent, ModContainer, PreRemoveSideEffectsEvent, Registrar,
    Screen, ScreenClickEvent, ScreenDrawEvent, ScreenEvent, ScreenTooltipEvent, ServerHost, Tag,
    UseItemOnEvent, UseWithoutItemEvent, fluid_util,
};

use crate::kinds::Kind;
use crate::panel::{self, Gauge, line};
use crate::pot::COLORS as SAPS;
use crate::pottery::{int, long};
use crate::sim::barrel::{
    CAPACITY, GATHER_TICKS, Gives, LIMEWATER, RAIN_TICKS, RECIPES, Recipe, WATER, Work,
};
use crate::sim::coke_oven::CREOSOTE;
use crate::sim::pot::VULCANIZED;
use crate::sim::tap::{LATEX, PITCH};
use crate::tanks::{self, Access, Tank};
use crate::world::{load, show, store};

const NAME: &str = "barrel";
const BARREL_ITEM: &str = "tfg:barrel";
const MENU: &str = "tfg:barrel";
/// Os liquidos que ele aceita, na ordem em que a tela os conta.
const FLUIDS: [&str; 6] = [WATER, LIMEWATER, CREOSOTE, LATEX, VULCANIZED, PITCH];
const TANK: Tank = Tank {
    capacity: CAPACITY,
    accepts: &["#minecraft:water", LIMEWATER, CREOSOTE, LATEX, VULCANIZED, PITCH],
    access: Access::Both,
};
const STACK: u32 = 64;
/// O espaco da tela e os escondidos: o que sai de uma pilha inteira, e o resto dela.
const SLOTS: usize = 17;

/// Propriedade do bloco, para a tampa aparecer. A verdade esta nos dados.
const SEALED: &str = "sealed";
const CLOSED: &str = "Sealed";
const RECIPE: &str = "Recipe";
const SINCE: &str = "Since";
/// O que esta guardado fora dos espacos.
const HELD: &str = "Held";
/// Onde o jogo guarda, no item, os dados que o bloco tera ao ser posto.
const KEPT: &str = "minecraft:block_entity_data";
/// Botao do menu: fecha e abre.
const TOGGLE: i32 = 0;

pub fn register(registrar: &mut dyn Registrar) {
    let known = RECIPES.each_ref().map(|recipe| Known {
        recipe,
        input: Kind::of(registrar, recipe.input),
        made: match recipe.gives {
            Gives::Item(item, _) => Some(registrar.item_key(item)),
            Gives::Fluid(..) => None,
        },
    });
    let staves = Staves { item: registrar.item_key(BARREL_ITEM), known };
    let kind = registrar.block_entity_type(NAME).blocks(&[NAME]).build();
    registrar.block_entity_part(&kind, staves).expect("tipo de block entity proprio");
    let block = registrar.block_key(&format!("tfg:{NAME}"));
    // Funil poe por cima e tira por baixo, como na referencia.
    let mut faces: [Vec<usize>; 6] = Default::default();
    faces[0] = vec![0];
    faces[1] = vec![0];
    let container = ModContainer {
        slots: SLOTS,
        faces,
        inputs: vec![0],
        outputs: vec![0],
        menu: Some(MENU.into()),
    };
    registrar.block_container(&block, container);
    registrar.block_fluids(&block, tanks::declare(&[TANK]));
    registrar.menu_part(MENU, Lid);
}

struct Known {
    recipe: &'static Recipe,
    input: Kind,
    made: Option<ItemKey>,
}

struct Staves {
    item: ItemKey,
    known: [Known; RECIPES.len()],
}

/// O barril lido dos dados.
#[derive(Clone, Debug, PartialEq)]
struct Barrel {
    fluid: &'static str,
    amount: i32,
    sealed: bool,
    work: Option<Work>,
    held: Vec<ItemStack>,
}

fn decode(host: &dyn Host, data: &Compound) -> Barrel {
    let saved = tanks::fluid(data, 0);
    let fluid = FLUIDS.into_iter().find(|known| Some(*known) == saved.as_deref());
    let recipe = match data.get(&RECIPE.into()) {
        Some(Tag::String(id)) => {
            let id = id.to_string_lossy();
            RECIPES.iter().find(|recipe| recipe.id == id)
        }
        _ => None,
    };
    let held = match data.get(&HELD.into()) {
        Some(Tag::List(held)) => held
            .iter()
            .filter_map(|item| {
                let Tag::Compound(item) = item else { return None };
                ItemStack::from_saved_nbt(host, item)
            })
            .collect(),
        _ => Vec::new(),
    };
    Barrel {
        fluid: fluid.unwrap_or(WATER),
        amount: if fluid.is_some() { tanks::amount(data, 0).min(CAPACITY) } else { 0 },
        sealed: int(data, CLOSED) != 0,
        work: recipe.map(|recipe| Work { recipe, since: long(data, SINCE) }),
        held,
    }
}

fn encode(host: &dyn Host, barrel: &Barrel, data: &mut Compound) {
    tanks::set(data, &[(barrel.fluid, barrel.amount)]);
    data.insert(CLOSED.into(), Tag::Int(barrel.sealed.into()));
    data.remove(&RECIPE.into());
    if let Some(work) = barrel.work {
        data.insert(RECIPE.into(), Tag::String(work.recipe.id.into()));
        data.insert(SINCE.into(), Tag::Long(work.since));
    }
    let held = barrel.held.iter().filter_map(|stack| stack.to_saved_nbt(host));
    data.insert(HELD.into(), Tag::List(held.map(Tag::Compound).collect()));
}

/// Passa o que estava guardado para os espacos vazios, uma pilha em cada, e adianta a fila. O que
/// nao couber continua guardado.
fn unload(held: &mut Vec<ItemStack>, slots: &mut [Option<ItemStack>]) {
    if let [first @ None, waiting @ ..] = slots {
        *first = waiting.iter_mut().find_map(Option::take);
    }
    for slot in slots.iter_mut().filter(|slot| slot.is_none()) {
        if held.is_empty() {
            break;
        }
        let pile = held.remove(0).split(STACK);
        *slot = pile.taken;
        held.splice(..0, pile.remainder);
    }
}

impl Staves {
    /// A receita que serve para estes itens e este liquido: a que acontece na hora, ou a que
    /// pede o barril fechado.
    fn suits(
        &self,
        host: &dyn Host,
        barrel: &Barrel,
        stack: &ItemStack,
        sealed: bool,
    ) -> Option<&Known> {
        self.known.iter().find(|known| {
            known.recipe.sealed_ticks.is_some() == sealed
                && known.recipe.matches(stack.count(), barrel.fluid, barrel.amount)
                && known.input.holds(host, stack.item())
        })
    }

    /// Faz a receita e devolve o que ficou, primeiro o que saiu dela.
    fn assemble(known: &Known, barrel: &mut Barrel, stack: ItemStack) -> Vec<ItemStack> {
        let after = known.recipe.assemble(stack.count(), barrel.amount);
        (barrel.fluid, barrel.amount) = (after.fluid, after.amount);
        let made = known.made.and_then(|made| ItemStack::new(made, after.made));
        made.into_iter().chain(stack.split(after.left).taken).collect()
    }

    /// Um tick do barril aberto: o que estava guardado volta aos espacos, e o que mistura na hora
    /// mistura.
    fn stand_open(&self, host: &dyn Host, barrel: &mut Barrel, slots: &mut [Option<ItemStack>]) {
        barrel.work = None;
        unload(&mut barrel.held, slots);
        // Uma pilha esperando impede a mistura, como na referencia.
        if let [Some(stack), waiting @ ..] = &*slots
            && waiting.iter().all(Option::is_none)
            && let Some(known) = self.suits(host, barrel, stack, false)
        {
            barrel.held = Self::assemble(known, barrel, stack.clone());
            slots[0] = None;
            unload(&mut barrel.held, slots);
        }
    }

    /// Um tick do barril fechado. O relogio do mundo conta tambem o tempo fora do alcance.
    fn stand_sealed(
        &self,
        host: &dyn Host,
        barrel: &mut Barrel,
        slots: &mut [Option<ItemStack>],
        now: i64,
    ) {
        barrel.held.splice(..0, slots.iter_mut().filter_map(Option::take));
        let Some(stack) = barrel.held.first().cloned() else {
            barrel.work = None;
            return;
        };
        match barrel.work {
            Some(work) if work.is_done(now) => {
                barrel.work = None;
                let known = self.suits(host, barrel, &stack, true);
                if let Some(known) = known.filter(|known| known.recipe == work.recipe) {
                    let left = Self::assemble(known, barrel, stack);
                    barrel.held.splice(..1, left);
                }
            }
            Some(_) => {}
            None => {
                let known = self.suits(host, barrel, &stack, true);
                barrel.work = known.map(|known| Work { recipe: known.recipe, since: now });
            }
        }
    }

    fn click(
        &self,
        host: &mut dyn ServerHost,
        click: &BlockClick<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(click.player)?;
        let level = player.level(host)?;
        let mut data = load(host, level, click.pos)?;
        let sealed = int(&data, CLOSED) != 0;
        if click.stack.is_none() {
            let crouches = player.entity().is_shift_key_down(host) == Some(true);
            return crouches.then(|| {
                data.insert(CLOSED.into(), Tag::Int((!sealed).into()));
                store(host, level, click.pos, data);
                InteractionResult::SuccessServer
            });
        }
        if sealed {
            return None;
        }
        let side = Direction::ALL.into_iter().find(|side| side.normal() == click.hit.face);
        let moved = fluid_util::interact_with_fluid_handler(
            host, player, click.hand, level, click.pos, side,
        );
        moved.then_some(InteractionResult::SuccessServer)
    }

    /// O que a chuva e o que cai dentro trazem.
    fn gather(
        &self,
        host: &mut dyn ServerHost,
        level: LevelRef,
        pos: [i32; 3],
        barrel: &mut Barrel,
        slots: &mut [Option<ItemStack>],
        now: i64,
    ) {
        let takes_water = barrel.amount == 0 || barrel.fluid == WATER;
        if now % RAIN_TICKS == 0
            && takes_water
            && barrel.amount < CAPACITY
            && level.is_raining_at(host, crate::world::above(pos)) == Some(true)
        {
            (barrel.fluid, barrel.amount) = (WATER, barrel.amount + 1);
        }
        let [slot, waiting @ ..] = slots else { return };
        if now % GATHER_TICKS != 0 || waiting.iter().any(Option::is_some) {
            return;
        }
        let there = slot.clone();
        let fits =
            |stack: &ItemStack| there.as_ref().is_none_or(|held| held.is_stackable_with(stack));
        let entered = crate::chimney::swallow(
            host,
            level,
            pos,
            1,
            |host, stack| {
                let limit = host.max_stack_size(stack.item()).unwrap_or(STACK);
                fits(stack).then(|| (stack.clone(), limit.min(STACK)))
            },
            |heaps| {
                // So a primeira pilha que cabe: o espaco leva um item de cada vez.
                let Some(((kind, full), _)) = heaps.first() else { return Vec::new() };
                let held = there.as_ref().map_or(0, ItemStack::count);
                let mut room = full.saturating_sub(held).cast_signed();
                let take = |((stack, _), count): &((ItemStack, u32), i32)| {
                    let taken = if stack.is_stackable_with(kind) { room.min(*count) } else { 0 };
                    room -= taken;
                    taken
                };
                heaps.iter().map(take).collect()
            },
        );
        let count: i32 = entered.iter().map(|(_, count)| count).sum();
        if let Some(((mut stack, _), _)) = entered.into_iter().next() {
            let there = there.map_or(0, |held| held.count());
            let _ = stack.set_count(there + count.unsigned_abs());
            *slot = Some(stack);
        }
    }
}

/// O que a tela mostra.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Shown {
    fluid: i32,
    amount: i32,
    sealed: bool,
    held: i32,
    /// A receita em andamento, somada de um, e quantos segundos faltam.
    recipe: i32,
    seconds: i32,
}

impl Shown {
    fn of(barrel: &Barrel, now: i64) -> Self {
        let index = |at: Option<usize>| at.map_or(0, |at| at as i32);
        let recipe = |work: Work| RECIPES.iter().position(|recipe| recipe == work.recipe);
        let left = barrel.work.map_or(0, |work| work.left(now));
        Self {
            fluid: index(FLUIDS.iter().position(|known| *known == barrel.fluid)),
            amount: barrel.amount,
            sealed: barrel.sealed,
            held: barrel.held.iter().map(|stack| stack.count().cast_signed()).sum(),
            recipe: barrel.work.and_then(recipe).map_or(0, |at| at as i32 + 1),
            seconds: i32::try_from((left + 19) / 20).unwrap_or(i32::MAX),
        }
    }

    fn to_data(self) -> Vec<i32> {
        vec![self.fluid, self.amount, self.sealed.into(), self.held, self.recipe, self.seconds]
    }

    fn from_data(data: &[i32]) -> Self {
        let at = |index: usize| data.get(index).copied().unwrap_or(0);
        Self {
            fluid: at(0),
            amount: at(1),
            sealed: at(2) != 0,
            held: at(3),
            recipe: at(4),
            seconds: at(5),
        }
    }

    fn work(self) -> Option<&'static Recipe> {
        usize::try_from(self.recipe - 1).ok().and_then(|at| RECIPES.get(at))
    }

    fn fluid_index(self) -> usize {
        usize::try_from(self.fluid).unwrap_or(0).min(FLUIDS.len() - 1)
    }
}

fn dotted(id: &str) -> String {
    id.replace(':', ".")
}

#[mod_api::horizon_part]
impl BlockPart for Staves {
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
impl BlockEntityPart for Staves {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let Some(level) = host.level(host.dimension()) else { return };
        let Some(now) = level.game_time(host) else { return };
        let entity = &mut *event.entity;
        let slots = entity.items.as_mut_slice();
        let before = decode(host, &entity.nbt);
        let had = slots.to_vec();
        let mut barrel = before.clone();
        if barrel.sealed {
            self.stand_sealed(host, &mut barrel, slots, now);
        } else {
            self.gather(host, level, event.pos, &mut barrel, slots, now);
            self.stand_open(host, &mut barrel, slots);
        }
        let shown = Shown::of(&barrel, now).to_data();
        if barrel != before || *slots != *had || shown != entity.data {
            encode(host, &barrel, &mut entity.nbt);
            entity.data = shown;
            *event.reply = BlockEntityTickReply::Changed;
        }
        let value = if barrel.sealed { "true" } else { "false" };
        let state = level.block_state(host, event.pos);
        let differs = state.is_some_and(|state| {
            let states = host.block_states();
            state.property(&states, SEALED).ok().flatten().is_some_and(|seen| seen != value)
        });
        if differs {
            show(host, level, event.pos, SEALED, value);
        }
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        Some(int(&event.entity.nbt, CLOSED) == 0)
    }

    /// Fechado, o barril leva tudo. Aberto, os espacos caem pelo proprio jogo e o liquido se perde.
    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        let mut stack = ItemStack::of(self.item);
        // Aberto neste mesmo tick, o que estava guardado ainda nao passou aos espacos.
        let held = event.entity.nbt.get(&HELD.into());
        let guards = matches!(held, Some(Tag::List(held)) if !held.is_empty());
        if guards || int(&event.entity.nbt, CLOSED) != 0 {
            let mut kept = event.entity.nbt.clone();
            kept.insert("id".into(), Tag::String(BARREL_ITEM.into()));
            let components = Compound::from([(KEPT.into(), Tag::Compound(kept))]);
            let _ = stack.set_components(components);
        }
        event.drops.push(stack);
    }

    fn menu_button(&self, _: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        if event.context.id == TOGGLE {
            let sealed = int(&event.entity.nbt, CLOSED) != 0;
            event.entity.nbt.insert(CLOSED.into(), Tag::Int((!sealed).into()));
        }
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        let mut slots = [None; SLOTS];
        slots[0] = Some(SLOT_AT);
        Some(panel::screen(&slots))
    }

    fn screen_click(&self, _: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        SEAL.holds(event.at).then_some(TOGGLE)
    }

    fn screen_tooltip(&self, host: &dyn ClientHost, event: &mut ScreenTooltipEvent<'_>) {
        let shown = Shown::from_data(event.data);
        if VAT.holds(event.at) {
            if shown.amount > 0 {
                event.lines.push(line(host, FLUID_NAMES[shown.fluid_index()], &[]));
            }
            event.lines.push(line(host, "tfg.barrel.amount", &[shown.amount, CAPACITY]));
        } else if SEAL.holds(event.at) {
            let key = if shown.sealed { "tfg.barrel.open" } else { "tfg.barrel.seal" };
            event.lines.push(line(host, key, &[]));
        }
    }

    fn screen_draw(&self, host: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        let shown = Shown::from_data(event.data);
        let origin = event.origin;
        let draw = &mut *event.draw;
        let vat = Gauge { color: COLORS[shown.fluid_index()], ..VAT };
        vat.draw(draw, origin, shown.amount, CAPACITY);
        SEAL.draw(draw, origin, i32::from(shown.sealed), 1);
        let mut lines = Vec::new();
        if shown.sealed {
            lines.push(line(host, "tfg.barrel.sealed", &[]));
            if shown.held > 0 {
                lines.push(line(host, "tfg.barrel.held", &[shown.held]));
            }
        }
        if let Some(recipe) = shown.work() {
            let name = match recipe.gives {
                Gives::Item(item, _) => format!("item.{}", dotted(item)),
                Gives::Fluid(fluid, _) => format!("block.{}", dotted(fluid)),
            };
            lines.push(line(host, &name, &[]));
            lines.push(line(host, "tfg.barrel.left", &[shown.seconds]));
        }
        for (row, text) in lines.iter().enumerate() {
            let at = [origin[0] + TEXT_AT[0], origin[1] + TEXT_AT[1] + 11.0 * row as f32];
            draw.text(text, at, INK, false);
        }
    }
}

const VAT: Gauge = Gauge { at: [16.0, 17.0], size: [18.0, 52.0], color: panel::WATER };
const COLORS: [u32; FLUIDS.len()] =
    [panel::WATER, 0xFFB9_C7B8, 0xFF5A_3A12, SAPS[0], SAPS[1], SAPS[2]];
const FLUID_NAMES: [&str; FLUIDS.len()] = [
    "block.minecraft.water",
    "block.tfg.limewater",
    "block.tfg.creosote",
    "block.tfg.latex",
    "block.tfg.vulcanized_latex",
    "block.tfg.conifer_pitch",
];
const SLOT_AT: [f32; 2] = [48.0, 26.0];
/// O botao que fecha e abre.
const SEAL: Gauge = Gauge { at: [47.0, 50.0], size: [18.0, 12.0], color: 0xFF8A_5A2B };
const TEXT_AT: [f32; 2] = [74.0, 20.0];
const INK: u32 = 0xFF40_4040;

/// Fechado, nada entra pela tela. O que esta dentro ja saiu do espaco.
struct Lid;

#[mod_api::horizon_part]
impl MenuPart for Lid {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container != MenuContainer::Main {
            return;
        }
        let sealed = || {
            let level = host.player(event.context.player?)?.level(host)?;
            Some(int(&load(host, level, event.context.pos?)?, CLOSED) != 0)
        };
        event.may_place &= event.slot == 0 && sealed() != Some(true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_the_screen_shows_survives_the_menu() {
        let shown =
            Shown { fluid: 1, amount: 900, sealed: true, held: 64, recipe: 2, seconds: 400 };
        assert_eq!(Shown::from_data(&shown.to_data()), shown);
        assert_eq!(shown.work(), Some(&RECIPES[1]));
        assert_eq!(Shown::from_data(&[]), Shown::default());
        assert_eq!(Shown { fluid: 99, ..shown }.fluid_index(), FLUIDS.len() - 1);
    }

    #[test]
    fn every_recipe_uses_a_fluid_the_barrel_holds() {
        for recipe in &RECIPES {
            assert!(FLUIDS.contains(&recipe.fluid), "{}", recipe.id);
            if let Gives::Fluid(fluid, _) = recipe.gives {
                assert!(FLUIDS.contains(&fluid), "{}", recipe.id);
            }
        }
    }

    #[test]
    fn what_any_recipe_leaves_fits_the_slots() {
        for recipe in &RECIPES {
            for items in 1..=STACK {
                for amount in (recipe.amount..=CAPACITY).step_by(100) {
                    let after = recipe.assemble(items, amount);
                    let piles = after.made.div_ceil(STACK) + after.left.div_ceil(STACK);
                    assert!(piles as usize <= SLOTS, "{} com {items} e {amount} mB", recipe.id);
                }
            }
        }
    }

    #[test]
    fn nothing_on_the_screen_overlaps() {
        let text = [TEXT_AT[0], TEXT_AT[1], 94.0, 44.0];
        panel::assert_apart(&[SLOT_AT], &[VAT.bounds(), SEAL.bounds(), text]);
    }
}
