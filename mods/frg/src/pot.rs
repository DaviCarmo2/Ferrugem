// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! A panela no mundo: posta sobre a fogueira, ferve no fogo dela.
//!
//! O bloco e a propria fogueira com a panela em cima. O combustivel, a chama e a temperatura passam
//! de um para o outro na troca, nos dois sentidos.

use mod_api::{
    BlockClick, BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent,
    BlockFace, BlockKey, BlockPart, CanPlaceItemEvent, ClientHost, Compound, Direction, Host,
    InteractionResult, ItemKey, ItemStack, LevelRandomHost, LevelRef, MenuContainer, MenuPart,
    MenuSlotRulesEvent, ModContainer, PreRemoveSideEffectsEvent, Registrar, Screen,
    ScreenDrawEvent, ScreenEvent, ScreenTooltipEvent, ServerHost, SupportType, Tag, UseItemOnEvent,
    UseWithoutItemEvent, fluid_util,
};

use crate::blocks::Blocks;
use crate::hearth::{self, ASH, FUEL, Fuels, LIT};
use crate::ignition::Ignition;
use crate::panel::{self, Gauge, line};
use crate::player::spend;
use crate::pottery::int;
use crate::sim::barrel::WATER;
use crate::sim::hearth::{FirePit, Kind, Pit, TickOutcome};
use crate::sim::heat::DEGREE;
use crate::sim::pot::{Boil, CAPACITY, Gives, LYE, RECIPES, Recipe, SLOTS, VULCANIZED};
use crate::sim::tap::{LATEX, PITCH};
use crate::tanks::{self, Access, Tank};
use crate::world::{below, load, place_with, show, store};

const NAME: &str = "pot";
const MENU: &str = "frg:pot";
pub const POT_ITEM: &str = "frg:ceramic_pot";
/// A fogueira de onde ela veio, para as mensagens de combustivel.
const PIT_NAME: &str = "fire_pit";
/// Os liquidos que ela aceita, na ordem em que a tela os conta.
const FLUIDS: [&str; 5] = [LATEX, VULCANIZED, PITCH, WATER, LYE];
const TANK: Tank = Tank {
    capacity: CAPACITY,
    accepts: &[LATEX, VULCANIZED, PITCH, "#minecraft:water", LYE],
    access: Access::Both,
};
const WARMING: &str = "Warming";
const BOILING: &str = "Boiling";
/// De quantos em quantos ticks confere o chao.
const FLOOR_TICKS: i64 = 10;
/// Toras de carvalho chegam a 728 graus; o fole leva alem.
const HOTTEST: i32 = 1_000;

pub fn register(registrar: &mut dyn Registrar, blocks: Blocks, ignition: Ignition) {
    let goods = RECIPES.iter().flat_map(|recipe| {
        let made = match recipe.gives {
            Gives::Item(item, _) => Some(item),
            Gives::Fluid(..) => None,
        };
        recipe.items.iter().copied().chain(made)
    });
    let goods: Vec<_> = goods.map(|item| (registrar.item_key(item), item)).collect();
    let pan = Pan {
        fuels: Fuels::of::<Pit>(registrar),
        ignition,
        item: registrar.item_key(POT_ITEM),
        fire_pit: blocks.fire_pit,
        goods,
    };
    let kind = registrar.block_entity_type(NAME).blocks(&[NAME]).build();
    registrar.block_entity_part(&kind, pan).expect("tipo de block entity proprio");
    let block = registrar.block_key(&format!("frg:{NAME}"));
    // Funil poe por cima e tira pelos lados, como na referencia.
    let slots = || (0..SLOTS).collect::<Vec<_>>();
    let mut faces: [Vec<usize>; 6] = std::array::from_fn(|_| slots());
    faces[0].clear();
    let container = ModContainer {
        slots: SLOTS,
        faces,
        inputs: slots(),
        outputs: slots(),
        menu: Some(MENU.into()),
    };
    registrar.block_container(&block, container);
    registrar.block_fluids(&block, tanks::declare(&[TANK]));
    registrar.menu_part(MENU, Rim);
}

/// Poe no lugar da fogueira a panela que esta na mao.
pub fn set_on(host: &mut dyn ServerHost, blocks: &Blocks, click: &BlockClick<'_>) -> Option<()> {
    let stack = click.stack?;
    let player = host.player(click.player)?;
    let level = player.level(host)?;
    swap(host, level, click.pos, blocks.pot)?;
    spend(host, player, click.hand, stack, 1);
    Some(())
}

/// Troca a fogueira pela panela, ou de volta, sem soltar o combustivel nem apagar o fogo.
fn swap(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], block: BlockKey) -> Option<()> {
    let mut data = load(host, level, pos)?;
    let pit = hearth::decode::<Pit>(&data);
    // O bloco que sai solta o combustivel e a cinza que tiver. Sem nenhum, nao solta, e o novo os
    // recebe. O que ha nos espacos da panela cai pelo proprio jogo.
    data.remove(&FUEL.into());
    data.remove(&ASH.into());
    store(host, level, pos, data).then_some(())?;
    let lit = if pit.lit { "true" } else { "false" };
    place_with(host, level, pos, block, &[(LIT, lit)]);
    let mut data = Compound::new();
    hearth::encode(&pit, &mut data);
    store(host, level, pos, data).then_some(())
}

struct Pan {
    fuels: Fuels,
    ignition: Ignition,
    item: ItemKey,
    fire_pit: BlockKey,
    /// O que entra nas receitas e o que sai delas.
    goods: Vec<(ItemKey, &'static str)>,
}

/// A panela lida dos dados. Os itens ficam nos espacos do bloco.
#[derive(Clone, Debug, PartialEq)]
struct Pot {
    pit: FirePit,
    boil: Boil,
    fluid: &'static str,
    amount: i32,
}

fn decode(data: &Compound) -> Pot {
    let saved = tanks::fluid(data, 0);
    let fluid = FLUIDS.into_iter().find(|known| Some(*known) == saved.as_deref());
    Pot {
        pit: hearth::decode::<Pit>(data),
        boil: Boil {
            warming: int(data, WARMING).max(0),
            boiling: int(data, BOILING).max(0),
        },
        fluid: fluid.unwrap_or(LATEX),
        amount: if fluid.is_some() { tanks::amount(data, 0).min(CAPACITY) } else { 0 },
    }
}

fn encode(pot: &Pot, data: &mut Compound) {
    hearth::encode(&pot.pit, data);
    tanks::set(data, &[(pot.fluid, pot.amount)]);
    data.insert(WARMING.into(), Tag::Int(pot.boil.warming));
    data.insert(BOILING.into(), Tag::Int(pot.boil.boiling));
}

/// O que a tela mostra: graus, toras, qual liquido e quanto, e quanto da receita ja foi.
fn shown(pot: &Pot, recipe: Option<&Recipe>) -> Vec<i32> {
    let fluid = FLUIDS.iter().position(|known| *known == pot.fluid).unwrap_or(0);
    vec![
        pot.pit.temperature / DEGREE,
        pot.pit.fuel.len() as i32,
        fluid as i32,
        pot.amount,
        pot.boil.boiling,
        recipe.map_or(0, |recipe| recipe.ticks),
    ]
}

impl Pan {
    fn recipe(&self, items: &[Option<ItemStack>], pot: &Pot) -> Option<&'static Recipe> {
        let name = |stack: &ItemStack| {
            let known = self.goods.iter().find(|(key, _)| *key == stack.item());
            known.filter(|_| stack.count() == 1).map_or("", |(_, name)| *name)
        };
        let items: Vec<_> = items.iter().flatten().map(name).collect();
        Recipe::of(&items, pot.fluid, pot.amount)
    }

    /// Gasta os ingredientes e deixa o que saiu.
    fn finish(&self, recipe: &Recipe, pot: &mut Pot, items: &mut [Option<ItemStack>]) {
        items.fill(None);
        (pot.fluid, pot.amount) = recipe.left(pot.amount);
        if let Gives::Item(made, count) = recipe.gives
            && let Some((key, _)) = self.goods.iter().find(|(_, name)| *name == made)
            && let Some(first) = items.first_mut()
        {
            *first = ItemStack::new(*key, count);
        }
    }

    fn click(
        &self,
        host: &mut dyn ServerHost,
        click: &BlockClick<'_>,
    ) -> Option<InteractionResult> {
        if self.ignition.strike(host, click).is_some()
            || self.fuels.add::<Pit>(host, click, PIT_NAME).is_some()
        {
            return Some(InteractionResult::SuccessServer);
        }
        let player = host.player(click.player)?;
        let level = player.level(host)?;
        let busy = decode(&load(host, level, click.pos)?).boil.is_busy();
        if busy {
            return None;
        }
        if click.stack.is_none() {
            // Agachado e de mao vazia, tira a cinza; sem ela, leva a panela e deixa a fogueira.
            player.entity().is_shift_key_down(host).filter(|crouches| *crouches)?;
            if self.fuels.rake(host, click.player, click.pos).is_some() {
                return Some(InteractionResult::SuccessServer);
            }
            swap(host, level, click.pos, self.fire_pit)?;
            let _ = player.give_stack(host, ItemStack::of(self.item));
            return Some(InteractionResult::SuccessServer);
        }
        let side = Direction::ALL.into_iter().find(|side| side.normal() == click.hit.face);
        let moved = fluid_util::interact_with_fluid_handler(
            host, player, click.hand, level, click.pos, side,
        );
        moved.then_some(InteractionResult::SuccessServer)
    }
}

#[mod_api::horizon_part]
impl BlockPart for Pan {
    /// Isqueiro, tora e balde agem na panela; com qualquer outra coisa, abre a tela.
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
impl BlockEntityPart for Pan {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let pos = event.pos;
        let Some(level) = host.level(host.dimension()) else { return };
        let now = level.game_time(host).unwrap_or(0);
        if now % FLOOR_TICKS == 0
            && level.block_face_sturdy(host, below(pos), BlockFace::Up, SupportType::Full)
                == Some(false)
        {
            let _ = level.destroy_block(host, pos, true, None, false);
            return;
        }
        let before = decode(&event.entity.nbt);
        let mut pot = before.clone();
        let raining = pot.pit.lit && level.is_raining_at(host, pos) == Some(true);
        let outcome = pot.pit.tick(raining);
        hearth::settle(host, Some(level), &mut pot.pit);
        let recipe = self.recipe(&event.entity.items, &pot);
        if pot.boil.tick(recipe, pot.pit.temperature)
            && let Some(recipe) = recipe
        {
            self.finish(recipe, &mut pot, &mut event.entity.items);
        }
        let shown = shown(&pot, recipe);
        if pot != before || shown != event.entity.data {
            encode(&pot, &mut event.entity.nbt);
            event.entity.data = shown;
            *event.reply = BlockEntityTickReply::Changed;
        }
        if outcome == TickOutcome::WentOut {
            show(host, level, pos, LIT, "false");
        }
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        let slot = event.entity.items.get(event.slot as usize)?;
        Some(slot.is_none() && !decode(&event.entity.nbt).boil.is_busy())
    }

    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        event.drops.extend(self.fuels.leftovers::<Pit>(&event.entity.nbt));
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(panel::screen(&SLOTS_AT.map(Some)))
    }

    fn screen_tooltip(&self, host: &dyn ClientHost, event: &mut ScreenTooltipEvent<'_>) {
        let at = |index: usize| event.data.get(index).copied().unwrap_or(0);
        if BROTH.holds(event.at) {
            if at(3) > 0 {
                event.lines.push(line(host, FLUID_NAMES[fluid_index(at(2))], &[]));
            }
            event.lines.push(line(host, "frg.barrel.amount", &[at(3), CAPACITY]));
        } else if THERMOMETER.holds(event.at) {
            event.lines.push(line(host, "frg.crucible.temperature", &[at(0)]));
        } else if LOGS.holds(event.at) {
            event.lines.push(line(host, "frg.pot.logs", &[at(1), Pit::SLOTS as i32]));
        } else if BOILED.holds(event.at) && at(5) > 0 {
            event.lines.push(line(host, "frg.barrel.left", &[(at(5) - at(4) + 19) / 20]));
        }
    }

    fn screen_draw(&self, _: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        let at = |index: usize| event.data.get(index).copied().unwrap_or(0);
        let origin = event.origin;
        THERMOMETER.draw(event.draw, origin, at(0), HOTTEST);
        LOGS.draw(event.draw, origin, at(1), Pit::SLOTS as i32);
        let broth = Gauge { color: COLORS[fluid_index(at(2))], ..BROTH };
        broth.draw(event.draw, origin, at(3), CAPACITY);
        BOILED.draw(event.draw, origin, at(4), at(5));
    }
}

fn fluid_index(index: i32) -> usize {
    usize::try_from(index).unwrap_or(0).min(FLUIDS.len() - 1)
}

const FLUID_NAMES: [&str; FLUIDS.len()] = [
    "block.frg.latex",
    "block.frg.vulcanized_latex",
    "block.frg.conifer_pitch",
    "block.minecraft.water",
    "block.frg.lye",
];
pub const COLORS: [u32; FLUIDS.len()] =
    [0xFFF1_EDE0, 0xFFC9_B98C, 0xFFC4_8A2C, panel::WATER, 0xFFC9_D6C0];
const SLOTS_AT: [[f32; 2]; SLOTS] =
    [[62.0, 26.0], [80.0, 26.0], [98.0, 26.0], [71.0, 44.0], [89.0, 44.0]];
const THERMOMETER: Gauge = Gauge { at: [8.0, 17.0], size: [12.0, 52.0], color: panel::HEAT };
const LOGS: Gauge = Gauge { at: [28.0, 17.0], size: [12.0, 52.0], color: 0xFF8A_5A2B };
const BROTH: Gauge = Gauge { at: [130.0, 17.0], size: [18.0, 52.0], color: COLORS[0] };
const BOILED: Gauge = Gauge { at: [156.0, 17.0], size: [8.0, 52.0], color: panel::WORK };

/// Um item por espaco.
struct Rim;

#[mod_api::horizon_part]
impl MenuPart for Rim {
    fn menu_slot_rules(&self, host: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container != MenuContainer::Main {
            return;
        }
        event.max_stack = 1;
        let busy = || {
            let level = host.player(event.context.player?)?.level(host)?;
            Some(decode(&load(host, level, event.context.pos?)?).boil.is_busy())
        };
        event.may_place &= busy() != Some(true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pot_survives_a_round_trip_and_damaged_data() {
        let mut pit = FirePit::default();
        assert!(pit.add_fuel(Pit::FUELS[0]) && pit.add_fuel(Pit::FUELS[1]) && pit.light());
        pit.temperature = 480 * DEGREE;
        let boil = Boil { warming: 100, boiling: 37 };
        let pot = Pot { pit, boil, fluid: VULCANIZED, amount: 800 };
        let mut data = Compound::new();
        encode(&pot, &mut data);
        assert_eq!(decode(&data), pot);
        tanks::set(&mut data, &[("minecraft:lava", 900)]);
        data.insert(BOILING.into(), Tag::Int(-3));
        let damaged = decode(&data);
        assert_eq!((damaged.amount, damaged.boil.boiling), (0, 0));
        // Uma fogueira que acabou de receber a panela.
        assert_eq!(decode(&Compound::new()).pit, FirePit::default());
    }

    #[test]
    fn every_recipe_uses_fluids_the_pot_holds() {
        for recipe in &RECIPES {
            assert!(FLUIDS.contains(&recipe.fluid), "{}", recipe.id);
            assert!(FLUIDS.contains(&recipe.left(CAPACITY).0), "{}", recipe.id);
        }
    }

    #[test]
    fn nothing_on_the_screen_overlaps() {
        let gauges = [THERMOMETER, LOGS, BROTH, BOILED].each_ref().map(Gauge::bounds);
        panel::assert_apart(&SLOTS_AT, &gauges);
    }
}
