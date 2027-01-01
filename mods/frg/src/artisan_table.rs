// SPDX-License-Identifier: LGPL-3.0-only
// Origem: TerraFirmaGreg Core, https://github.com/TerraFirmaGreg-Team/Core-Modern
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! A mesa de artesao no mundo e na tela.
//!
//! O desenho fica salvo no bloco e a tela e dirigida pelo servidor. O resultado nao e um item em um
//! espaco: e um botao, e so o clique nele gasta os materiais e entrega a peca. Assim quebrar a mesa
//! com um desenho pronto nao devolve a peca e os materiais juntos.

use mod_api::{
    BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent, BlockPart,
    ClientHost, Compound, Host, ItemKey, ItemStack, LevelRef, MenuButtonEvent, MenuContainer,
    MenuPart, MenuSlotRulesEvent, ModContainer, PlayerRef, Registrar, Screen, ScreenClickEvent,
    ScreenDrawEvent, ScreenEvent, ScreenTooltipEvent, ServerHost, SoundSource, Tag,
};

use crate::pottery::long;
use crate::sim::artisan::{CELLS, CRAFTS, Craft, Grid, PAIR, Recipe, SIDE};

const BLOCK: &str = "artisan_table";
const MENU: &str = "frg:artisan_table";
/// Dois materiais e, depois deles, duas ferramentas.
const SLOTS: usize = 2 * PAIR;
/// O botao do resultado, depois dos das celulas.
const TAKE: i32 = CELLS as i32;

const GRID: &str = "Pattern";
const OPEN: &str = "Craft";

pub fn register(registrar: &mut dyn Registrar) {
    let mut known = Vec::new();
    for craft in CRAFTS {
        let materials = craft.inputs.iter().map(|(item, _)| (*item, Place::Material));
        let tools = craft.tools.into_iter().map(|tool| (tool, Place::Tool));
        let made = craft.recipes.iter().map(|recipe| (recipe.result, Place::Result));
        for (item, place) in materials.chain(tools).chain(made) {
            known.push(Known { key: registrar.item_key(item), item, place });
        }
    }
    let kind = registrar.block_entity_type(BLOCK).blocks(&[BLOCK]).build();
    let items = Items(known);
    registrar.block_entity_part(&kind, items.clone()).expect("tipo de block entity proprio");
    let block = registrar.block_key(&format!("frg:{BLOCK}"));
    registrar.block_container(
        &block,
        ModContainer {
            slots: SLOTS,
            faces: Default::default(),
            inputs: vec![],
            outputs: vec![],
            menu: Some(MENU.into()),
        },
    );
    registrar.menu_part(MENU, items);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Place {
    Material,
    Tool,
    Result,
}

#[derive(Clone, Copy)]
struct Known {
    key: ItemKey,
    item: &'static str,
    place: Place,
}

/// O que a mesa conhece.
#[derive(Clone)]
struct Items(Vec<Known>);

type Slots = [Option<ItemStack>];

impl Items {
    fn name(&self, stack: &ItemStack, place: Place) -> Option<&'static str> {
        let known = self.0.iter().find(|known| known.key == stack.item() && known.place == place);
        known.map(|known| known.item)
    }

    fn key(&self, item: &str) -> Option<ItemKey> {
        self.0.iter().find(|known| known.item == item).map(|known| known.key)
    }

    fn materials(&self, items: &Slots) -> [Option<(&'static str, u32)>; PAIR] {
        std::array::from_fn(|slot| {
            let stack = items.get(slot)?.as_ref()?;
            Some((self.name(stack, Place::Material)?, stack.count()))
        })
    }

    /// O que os itens postos abrem.
    fn craft(&self, items: &Slots) -> Option<&'static Craft> {
        let tools =
            std::array::from_fn(|slot| self.name(items.get(PAIR + slot)?.as_ref()?, Place::Tool));
        Craft::of(self.materials(items), tools)
    }

    /// Abre a grade quando os itens batem, e a apaga quando deixam de bater.
    fn settle(&self, items: &Slots, nbt: &mut Compound) -> Shown {
        let craft = self.craft(items).and_then(place_of);
        let mut shown = Shown::load(nbt);
        if shown.craft != craft {
            shown = Shown { craft, grid: Grid::default() };
        }
        shown.save(nbt);
        shown
    }

    /// Entrega a peca do desenho, gasta os materiais e um uso de cada ferramenta.
    fn take(
        &self,
        host: &mut dyn ServerHost,
        (player, level): (PlayerRef, LevelRef),
        items: &mut Slots,
        shown: Shown,
    ) -> bool {
        let Some((craft, recipe)) = shown.recipe() else { return false };
        let made = self.key(recipe.result).map(ItemStack::of);
        let (Some(made), Some(spent)) = (made, craft.spends(self.materials(items))) else {
            return false;
        };
        for (slot, spent) in items.iter_mut().zip(spent) {
            if spent > 0 {
                *slot = slot.take().and_then(|stack| stack.shrink(spent));
            }
        }
        if player.has_infinite_materials(host) != Some(true) {
            for tool in items.iter_mut().skip(PAIR).take(PAIR) {
                let Some(held) = tool else { continue };
                if let Ok(worn) = held.hurt_and_break(host, level, 1, Some(player)) {
                    *tool = worn;
                }
            }
        }
        let _ = player.give_stack(host, made);
        true
    }
}

/// O que a tela mostra.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Shown {
    /// Em `CRAFTS`. `None` com a grade fechada.
    craft: Option<usize>,
    grid: Grid,
}

fn place_of(craft: &'static Craft) -> Option<usize> {
    CRAFTS.iter().position(|other| *other == craft)
}

impl Shown {
    fn load(nbt: &Compound) -> Self {
        let craft = usize::try_from(long(nbt, OPEN) - 1).ok().filter(|at| *at < CRAFTS.len());
        let grid = craft.map(|_| Grid::from_bits(long(nbt, GRID) as u64));
        Self { craft, grid: grid.unwrap_or_default() }
    }

    fn save(self, nbt: &mut Compound) {
        nbt.remove(&OPEN.into());
        nbt.remove(&GRID.into());
        if let Some(craft) = self.craft {
            nbt.insert(OPEN.into(), Tag::Long(craft as i64 + 1));
            nbt.insert(GRID.into(), Tag::Long(self.grid.bits() as i64));
        }
    }

    fn to_data(self) -> Vec<i32> {
        let craft = self.craft.map_or(0, |craft| craft as i32 + 1);
        std::iter::once(craft).chain(self.grid.rows()).collect()
    }

    fn from_data(data: &[i32]) -> Self {
        let at = |index: usize| data.get(index).copied().unwrap_or(0);
        let craft = usize::try_from(at(0) - 1).ok().filter(|craft| *craft < CRAFTS.len());
        let grid = craft.map(|_| Grid::from_rows(std::array::from_fn(|row| at(row + 1))));
        Self { craft, grid: grid.unwrap_or_default() }
    }

    fn recipe(self) -> Option<(&'static Craft, &'static Recipe)> {
        let craft = CRAFTS[self.craft?];
        Some((craft, craft.result(self.grid)?))
    }
}

#[mod_api::horizon_part]
impl BlockPart for Items {}

#[mod_api::horizon_part]
impl BlockEntityPart for Items {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// Acompanha o que se poe e se tira: o menu nao avisa quando os itens mudam.
    fn block_entity_tick(&self, _: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let entity = &mut *event.entity;
        let mut nbt = entity.nbt.clone();
        let shown = self.settle(&entity.items, &mut nbt).to_data();
        if shown != entity.data || nbt != entity.nbt {
            (entity.nbt, entity.data) = (nbt, shown);
            *event.reply = BlockEntityTickReply::Changed;
        }
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        let context = event.context;
        let Some(player) = host.player(context.player) else { return };
        let Some(level) = player.level(host) else { return };
        let entity = &mut *event.entity;
        // Os itens podem ter saido no mesmo tick: a grade de antes ja nao vale.
        let mut shown = self.settle(&entity.items, &mut entity.nbt);
        let sound = if context.id == TAKE {
            if !self.take(host, (player, level), &mut entity.items, shown) {
                return;
            }
            // Ainda com material, a grade recomeca cheia.
            shown = Shown::default();
            shown.save(&mut entity.nbt);
            "minecraft:block.smithing_table.use"
        } else {
            let cell = usize::try_from(context.id).ok().filter(|_| shown.craft.is_some());
            if !cell.is_some_and(|cell| shown.grid.remove(cell)) {
                return;
            }
            shown.save(&mut entity.nbt);
            "minecraft:block.copper.hit"
        };
        let at = context.pos.map(|axis| f64::from(axis) + 0.5);
        let _ = level.play_sound(host, sound, at, SoundSource::Blocks, 0.6, 1.6);
        entity.data = self.settle(&entity.items, &mut entity.nbt).to_data();
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(Screen {
            width: SCREEN[0],
            height: SCREEN[1],
            slots: SLOTS_AT.map(Some).to_vec(),
            inventory_x: INVENTORY_AT[0],
            inventory_y: INVENTORY_AT[1],
            own_labels: true,
            ..Screen::default()
        })
    }

    fn screen_click(&self, _: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        let shown = Shown::from_data(event.data);
        if event.right || shown.craft.is_none() {
            return None;
        }
        if on_result(event.at) {
            return shown.recipe().map(|_| TAKE);
        }
        cell_at(event.at).filter(|cell| shown.grid.is_kept(*cell)).map(|cell| cell as i32)
    }

    fn screen_tooltip(&self, host: &dyn ClientHost, event: &mut ScreenTooltipEvent<'_>) {
        let shown = Shown::from_data(event.data);
        let say = |key: &str| host.translate(key).unwrap_or_else(|| key.into());
        if on_result(event.at) {
            if let Some((_, recipe)) = shown.recipe() {
                event.lines.push(say(&format!("item.{}", recipe.result.replace(':', "."))));
                event.lines.push(say("frg.artisan_table.take"));
            }
        } else if shown.craft.is_none() && cell_at(event.at).is_some() {
            event.lines.push(say("frg.artisan_table.closed"));
        }
    }

    fn screen_draw(&self, _: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        let shown = Shown::from_data(event.data);
        let origin = event.origin;
        let draw = &mut *event.draw;
        let at = |[x, y]: [f32; 2]| [origin[0] + x, origin[1] + y];
        let [left, top] = at(GRID_AT);
        let side = CELL * SIDE as f32;
        draw.fill([left - 1.0, top - 1.0, side + 2.0, side + 2.0], FRAME);
        let [dark, light, base, below] = shown.craft.map_or(CLOSED, |craft| LOOKS[craft]);
        draw.fill([left, top, side, side], below);
        for cell in (0..CELLS).filter(|cell| shown.grid.is_kept(*cell)) {
            let x = left + (cell % SIDE) as f32 * CELL;
            let y = top + (cell / SIDE) as f32 * CELL;
            draw.fill([x, y, CELL, CELL], dark);
            draw.fill([x, y, CELL - 1.0, CELL - 1.0], light);
            draw.fill([x + 1.0, y + 1.0, CELL - 2.0, CELL - 2.0], base);
        }
        let [x, y] = at(RESULT_AT);
        draw.fill([x - 1.0, y - 1.0, SLOT + 2.0, SLOT + 2.0], FRAME);
        draw.fill([x, y, SLOT, SLOT], HOLLOW);
        let made = shown.recipe().and_then(|(_, recipe)| self.key(recipe.result));
        if let Some(made) = made {
            draw.fill([x, y, SLOT, SLOT], READY);
            draw.item(made, [x, y], SLOT);
        }
    }
}

#[mod_api::horizon_part]
impl MenuPart for Items {
    /// So entra o que a mesa conhece, cada coisa no seu lugar, e nada enquanto a grade esta aberta.
    fn menu_slot_rules(&self, _: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container != MenuContainer::Main {
            return;
        }
        let place = if event.slot < PAIR { Place::Material } else { Place::Tool };
        let held = event.context.slots.first().map_or(&[][..], |slots| slots);
        event.may_place &= self.name(event.stack, place).is_some() && self.craft(held).is_none();
        if place == Place::Tool {
            event.max_stack = 1;
        }
    }
}

const SCREEN: [f32; 2] = [176.0, 204.0];
const INVENTORY_AT: [f32; 2] = [8.0, 122.0];
const CELL: f32 = 16.0;
const SLOT: f32 = 16.0;
const GRID_AT: [f32; 2] = [12.0, 12.0];
/// Os materiais em cima, as ferramentas embaixo deles.
const SLOTS_AT: [[f32; 2]; SLOTS] = [[122.0, 14.0], [144.0, 14.0], [122.0, 38.0], [144.0, 38.0]];
const RESULT_AT: [f32; 2] = [133.0, 76.0];

const FRAME: u32 = 0xFF37_3737;
const HOLLOW: u32 = 0xFF8B_8B8B;
const READY: u32 = 0xFFA9_C99A;
/// Sombra, luz e meio da celula, e o que aparece quando ela sai. Na ordem de `CRAFTS`.
const LOOKS: [[u32; 4]; CRAFTS.len()] = [
    [0xFF5A_5F66, 0xFFC9_CFD6, 0xFF9A_A1A9, 0xFF43_474D],
    [0xFF4A_2C14, 0xFF9C_6A3A, 0xFF7A_4C25, 0xFFD9_7F4A],
    [0xFF6B_3A0A, 0xFFC9_8138, 0xFFA3_5E1C, 0xFFD5_DCE6],
];
const CLOSED: [u32; 4] = [0xFF7E_7E7E, 0xFFA6_A6A6, 0xFF94_9494, 0xFF6B_6B6B];

fn inside([left, top]: [f32; 2], side: f32, [x, y]: [f32; 2]) -> bool {
    (left..left + side).contains(&x) && (top..top + side).contains(&y)
}

fn on_result(at: [f32; 2]) -> bool {
    inside(RESULT_AT, SLOT, at)
}

fn cell_at(at: [f32; 2]) -> Option<usize> {
    let [column, row] = [0, 1].map(|axis| ((at[axis] - GRID_AT[axis]) / CELL) as usize);
    inside(GRID_AT, CELL * SIDE as f32, at).then_some(row * SIDE + column)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown() -> Shown {
        Shown { craft: Some(1), grid: CRAFTS[1].recipes[0].drawn(false) }
    }

    #[test]
    fn clicks_map_to_the_cell_under_them() {
        let at =
            |column: f32, row: f32| cell_at([GRID_AT[0] + column * CELL, GRID_AT[1] + row * CELL]);
        assert_eq!(at(0.0, 0.0), Some(0));
        assert_eq!(at(5.99, 0.0), Some(5));
        assert_eq!(at(0.5, 5.5), Some(30));
        assert_eq!(at(5.99, 5.99), Some(35));
        for outside in [at(-0.01, 0.0), at(6.0, 0.0), at(0.0, -0.01), at(0.0, 6.0)] {
            assert_eq!(outside, None);
        }
        assert!(on_result(RESULT_AT) && !on_result(GRID_AT));
    }

    #[test]
    fn the_screen_reads_what_the_server_sends_and_the_block_what_it_saved() {
        let mut nbt = Compound::new();
        for shown in [shown(), Shown { grid: Grid::default(), ..shown() }, Shown::default()] {
            assert_eq!(Shown::from_data(&shown.to_data()), shown);
            shown.save(&mut nbt);
            assert_eq!(Shown::load(&nbt), shown);
        }
        assert!(nbt.is_empty(), "a mesa fechada nao guarda nada");
        assert_eq!(Shown::from_data(&[]), Shown::default());
        nbt.insert(OPEN.into(), Tag::Long(99));
        assert_eq!(Shown::load(&nbt), Shown::default());
    }

    /// O que passar do numero declarado o jogo corta, sem avisar.
    #[test]
    fn the_menu_declares_every_number_the_screen_needs() {
        let menu = include_str!("../data/frg/horizon/menu/artisan_table.json");
        let numbers = shown().to_data().len();
        for declared in [format!("\"slots\": {SLOTS},"), format!("\"data_slots\": {numbers},")] {
            assert!(menu.contains(&declared), "{menu}");
        }
    }

    /// Nada na tela cobre outra coisa.
    #[test]
    fn slots_and_grid_do_not_overlap() {
        for slot in SLOTS_AT.into_iter().chain([RESULT_AT]) {
            assert_eq!(cell_at(slot), None);
            assert!(slot[0] + SLOT <= SCREEN[0] && slot[1] + SLOT < INVENTORY_AT[1]);
        }
        assert!(GRID_AT[1] + CELL * SIDE as f32 <= INVENTORY_AT[1]);
    }
}
