// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! O cadinho no mundo: toma o calor do fogo de baixo, derrete o que se poe nele e enche o molde da
//! saida.

use mod_api::{
    BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent, BlockPart,
    ClientHost, Compound, Host, ItemKey, ItemPart, ItemStack, LevelRandomHost, LevelRef,
    MenuContainer, MenuPart, MenuSlotRulesEvent, ModContainer, PreRemoveSideEffectsEvent,
    Registrar, Screen, ScreenDrawEvent, ScreenEvent, ScreenTooltipEvent, ServerHost, Tag, Text,
    TooltipEvent,
};

use crate::blocks::Blocks;
use crate::hearth;
use crate::metal::{self, Metals};
use crate::panel::{self, Gauge, line};
use crate::pottery::{
    self, VESSEL_ITEM, decode_alloy, encode_alloy, int, long, metal_name, number,
};
use crate::sim::casting::{Cast, LOADS, Load, MOLDS, Turns};
use crate::sim::crucible::{CRUCIBLE_MB, Crucible};
use crate::sim::hearth::{Forge, Pit};
use crate::sim::heat::{DEGREE, MilliC};
use crate::sim::metal::Metal;
use crate::world::{below, block_at, load, lucky, store};

const NAME: &str = "crucible";
pub const CRUCIBLE_ITEM: &str = "frg:crucible";
const MENU: &str = "frg:crucible";
/// Nove entradas e o molde da saida.
const INPUTS: usize = 9;
const OUTPUT: usize = INPUTS;
const SLOTS: usize = INPUTS + 1;

const TEMPERATURE: &str = "Temperature";
const WAIT: &str = "Wait";
/// O tick em que os dados foram gravados. Fora do alcance do jogo, ele esfria pela conta.
const MEASURED: &str = "MeasuredAt";
/// Onde o jogo guarda, no item, os dados que o bloco tera ao ser posto.
const KEPT: &str = "minecraft:block_entity_data";
/// O mais quente que um fogo daqui chega, para o termometro.
const HOTTEST: i32 = 2_000;

pub fn register(registrar: &mut dyn Registrar, blocks: Blocks, metals: Metals) {
    let kinds = Kinds {
        vessel: registrar.item_key(VESSEL_ITEM),
        molds: MOLDS.map(|mold| (registrar.item_key(mold), mold)),
        loads: LOADS.map(|load| (registrar.item_key(load.item), load)),
        metals,
    };
    let item = registrar.item_key(CRUCIBLE_ITEM);
    let pot = Pot { blocks, item, kinds: kinds.clone() };
    let kind = registrar.block_entity_type(NAME).blocks(&[NAME]).build();
    registrar.block_entity_part(&kind, pot).expect("tipo de block entity proprio");
    let block = registrar.block_key(&format!("frg:{NAME}"));
    // Sem faces: funis ainda nao mexem no cadinho.
    let container =
        ModContainer { slots: SLOTS, menu: Some(MENU.into()), ..ModContainer::default() };
    registrar.block_container(&block, container);
    registrar.menu_part(MENU, Rim { kinds });
    registrar.item_part(item, Carried);
}

fn encode(crucible: &Crucible, now: i64, data: &mut Compound) {
    encode_alloy(&crucible.metal, data);
    data.insert(TEMPERATURE.into(), Tag::Int(crucible.temperature));
    data.insert(WAIT.into(), Tag::Int(crucible.wait));
    data.insert(MEASURED.into(), Tag::Long(now));
}

/// O cadinho no tick `now`, um grau mais frio por tick que passou sem ele.
fn decode(data: &Compound, now: i64) -> Crucible {
    let missed = now.saturating_sub(long(data, MEASURED)).saturating_sub(1).clamp(0, 10_000) as i32;
    let saved = int(data, TEMPERATURE).clamp(0, HOTTEST * DEGREE);
    Crucible {
        temperature: (saved - missed * DEGREE).max(0),
        metal: decode_alloy(data, CRUCIBLE_MB),
        wait: int(data, WAIT).max(0),
    }
}

/// Cai 1 mB de `metal` de cima, com o calor do aparelho de onde veio. `false` se nao cabe.
pub fn take_drop(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    metal: Metal,
    temperature: MilliC,
) -> bool {
    let Some(now) = level.game_time(host) else { return false };
    let Some(mut data) = load(host, level, pos) else { return false };
    let mut crucible = decode(&data, now);
    if crucible.room() == 0 {
        return false;
    }
    crucible.melt(metal, 1);
    crucible.temperature = crucible.temperature.max(temperature);
    encode(&crucible, now, &mut data);
    store(host, level, pos, data)
}

/// O que ele sabe esquentar.
#[derive(Clone)]
struct Kinds {
    vessel: ItemKey,
    molds: [(ItemKey, &'static str); MOLDS.len()],
    loads: [(ItemKey, Load); LOADS.len()],
    metals: Metals,
}

impl Kinds {
    fn mold(&self, item: ItemKey) -> Option<&'static str> {
        self.molds.iter().find(|(key, _)| *key == item).map(|(_, mold)| *mold)
    }

    fn load(&self, item: ItemKey) -> Option<Load> {
        self.loads.iter().find(|(key, _)| *key == item).map(|(_, load)| *load)
    }

    /// A capacidade termica e o destino de um item comum.
    fn solid(&self, item: ItemKey) -> Option<(i64, Turns)> {
        let piece = self
            .metals
            .piece(item)
            .map(|piece| (piece.capacity, Turns::Melts(piece.metal, piece.metal_mb)));
        let load = || self.load(item).map(|load| (load.capacity, load.turns));
        piece.or_else(load).filter(|(capacity, _)| *capacity > 0)
    }

    fn goes_in(&self, item: ItemKey) -> bool {
        item == self.vessel || self.mold(item).is_some() || self.solid(item).is_some()
    }
}

struct Pot {
    blocks: Blocks,
    item: ItemKey,
    kinds: Kinds,
}

impl Pot {
    /// A temperatura do fogo de baixo, ou zero.
    fn fire(&self, host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> MilliC {
        let under = below(pos);
        let block = block_at(host, level, under);
        let data = || load(host, level, under);
        let heat = if block == Some(self.blocks.charcoal_forge) {
            data().map(|data| hearth::decode::<Forge>(&data).temperature)
        } else if block == Some(self.blocks.fire_pit) {
            data().map(|data| hearth::decode::<Pit>(&data).temperature)
        } else {
            None
        };
        heat.unwrap_or(0)
    }

    /// Um tick de calor em um espaco da entrada.
    fn warm(
        &self,
        crucible: &mut Crucible,
        slot: &mut Option<ItemStack>,
        now: i64,
        luck: &mut dyn FnMut(i32) -> bool,
    ) {
        let Some(stack) = slot else { return };
        let item = stack.item();
        if item == self.kinds.vessel {
            let mut vessel = pottery::vessel(stack);
            let capacity = vessel.capacity();
            crucible.warm(&mut vessel.heat, now, capacity);
            vessel.turn(luck);
            if let Some(metal) = vessel.molten(now).filter(|_| crucible.takes_drop()) {
                vessel.drip(now);
                crucible.drop_in(metal);
            }
            pottery::set_vessel(stack, vessel);
        } else if self.kinds.mold(item).is_some() {
            let mut mold = pottery::mold(stack);
            let capacity = mold.capacity();
            crucible.warm(&mut mold.heat, now, capacity);
            if let Some(metal) = mold.molten(now).filter(|_| crucible.takes_drop()) {
                mold.drip(now);
                crucible.drop_in(metal);
            }
            pottery::set_mold(stack, mold);
        } else if let Some((capacity, turns)) = self.kinds.solid(item) {
            let mut heat = metal::heat(stack);
            crucible.warm(&mut heat, now, capacity);
            match turns {
                Turns::Melts(metal, metal_mb) if metal.melting_point() <= heat.temperature => {
                    crucible.melt(metal, metal_mb);
                    *slot = None;
                }
                Turns::Bakes(at, into, chance, each) if at <= heat.temperature => {
                    let baked = self.kinds.loads.iter().find(|(_, load)| load.item == into);
                    *slot = baked.filter(|_| luck(chance)).and_then(|(key, _)| {
                        let mut made = ItemStack::of(*key);
                        made.set_count(each.unsigned_abs()).ok().map(|()| made)
                    });
                }
                _ if heat.temperature > 0 => metal::set_heat(stack, heat),
                _ => {}
            }
        }
    }
}

/// O que a tela mostra: graus, mB, o metal da mistura, somado de um, e os mB de cada metal.
fn shown(crucible: &Crucible) -> Vec<i32> {
    let metal = &crucible.metal;
    let index = |metal| Metal::ALL.iter().position(|known| *known == metal);
    let mixed = metal.metal().and_then(index).map_or(0, |at| at as i32 + 1);
    let whole: i64 = metal.parts().iter().map(|(_, weight)| weight).sum();
    let part = |known| {
        let weight = metal.parts().iter().find(|(held, _)| *held == known);
        weight.map_or(0, |(_, weight)| {
            let share = i128::from(*weight) * i128::from(metal.amount());
            (share / i128::from(whole.max(1))) as i32
        })
    };
    let mut data = vec![crucible.temperature / DEGREE, metal.amount(), mixed];
    data.extend(Metal::ALL.map(part));
    data
}

fn metal_at(data: &[i32]) -> Option<Metal> {
    let at = usize::try_from(*data.get(2)? - 1).ok()?;
    Metal::ALL.get(at).copied()
}

fn metal_line(host: &dyn ClientHost, metal: Metal) -> String {
    line(host, &format!("frg.metal.name.{}", metal.name()), &[])
}

#[mod_api::horizon_part]
impl BlockPart for Pot {}

#[mod_api::horizon_part]
impl BlockEntityPart for Pot {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let Some(level) = host.level(host.dimension()) else { return };
        let Some(now) = level.game_time(host) else { return };
        let entity = &mut *event.entity;
        let mut crucible = decode(&entity.nbt, now);
        crucible.settle(self.fire(host, level, event.pos));
        let before = entity.items.clone();
        let mut luck = |chance| lucky(host, level, chance);
        for slot in entity.items.iter_mut().take(INPUTS) {
            self.warm(&mut crucible, slot, now, &mut luck);
        }
        if let (Some(metal), Some(Some(stack))) = (crucible.molten(), entity.items.get_mut(OUTPUT))
            && self.kinds.mold(stack.item()).is_some_and(|name| Cast::of(name, metal).is_some())
        {
            let mut mold = pottery::mold(stack);
            if crucible.pour(now, &mut mold) {
                pottery::set_mold(stack, mold);
            }
        }
        let shown = shown(&crucible);
        if crucible.temperature > 0 || shown != entity.data || entity.items != before {
            encode(&crucible, now, &mut entity.nbt);
            entity.data = shown;
            *event.reply = BlockEntityTickReply::Changed;
        }
    }

    /// O metal vai com o cadinho. O que esta nos espacos cai, como em qualquer bloco com itens.
    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        let mut stack = ItemStack::of(self.item);
        let mut kept = event.entity.nbt.clone();
        if int(&kept, "Metal") > 0 {
            kept.insert("id".into(), Tag::String(CRUCIBLE_ITEM.into()));
            let components = Compound::from([(KEPT.into(), Tag::Compound(kept))]);
            let _ = stack.set_components(components);
        }
        event.drops.push(stack);
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(panel::screen(&slots_at().map(Some)))
    }

    fn screen_tooltip(&self, host: &dyn ClientHost, event: &mut ScreenTooltipEvent<'_>) {
        let at = |index: usize| event.data.get(index).copied().unwrap_or(0);
        if THERMOMETER.holds(event.at) {
            event.lines.push(line(host, "frg.crucible.temperature", &[at(0)]));
        } else if POOL.holds(event.at) {
            event.lines.push(line(host, "frg.crucible.holds", &[at(1), CRUCIBLE_MB]));
            for (index, metal) in Metal::ALL.into_iter().enumerate() {
                let part = at(3 + index);
                if part > 0 {
                    let percent = 100 * part / at(1).max(1);
                    event.lines.push(format!("{} {percent}%", metal_line(host, metal)));
                }
            }
        }
    }

    fn screen_draw(&self, host: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        let at = |index: usize| event.data.get(index).copied().unwrap_or(0);
        THERMOMETER.draw(event.draw, event.origin, at(0), HOTTEST);
        let metal = metal_at(event.data);
        let pool = Gauge { color: metal.map_or(POOL.color, color), ..POOL };
        pool.draw(event.draw, event.origin, at(1), CRUCIBLE_MB);
        let Some(metal) = metal else { return };
        let mut lines = wrap(&metal_line(host, metal), &|text| event.draw.text_width(text));
        lines.push(format!("{} mB", at(1)));
        for (row, text) in lines.iter().enumerate() {
            let [x, y] = [event.origin[0] + NAME_AT[0], event.origin[1] + NAME_AT[1]];
            event.draw.text(text, [x, y + row as f32 * ROW], INK, false);
        }
    }
}

/// Quebra o nome do metal em linhas que cabem ao lado do medidor.
fn wrap(text: &str, width: &dyn Fn(&str) -> f32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in text.split(' ') {
        match lines.last_mut() {
            Some(last) if width(&format!("{last} {word}")) <= NAME_WIDTH => {
                last.push(' ');
                last.push_str(word);
            }
            _ => lines.push(word.into()),
        }
    }
    lines
}

fn color(metal: Metal) -> u32 {
    match metal {
        Metal::Copper => 0xFFD3_754F,
        Metal::Bismuth => 0xFF85_A99C,
        Metal::Zinc => 0xFFA8_B2BE,
        Metal::Brass => 0xFFD9_B041,
        Metal::BismuthBronze => 0xFFA9_8F5C,
        Metal::CastIron | Metal::WroughtIron => 0xFF8F_959C,
        Metal::PigIron => 0xFF6E_6462,
        Metal::HighCarbonSteel => 0xFF5C_6068,
        Metal::Steel => 0xFF7C_8894,
        Metal::Nickel => 0xFFCF_C79A,
        Metal::Gold => 0xFFF2_C53D,
        Metal::Silver => 0xFFD3_D9E3,
        Metal::Tin => 0xFFB9_C6CC,
        Metal::Bronze => 0xFFC2_7F3D,
        Metal::BlackBronze => 0xFF6D_4C64,
        Metal::WeakSteel => 0xFF78_7D67,
        Metal::HighCarbonBlackSteel => 0xFF45_3D37,
        Metal::BlackSteel => 0xFF3A_3D45,
        Metal::RoseGold => 0xFFE3_9A72,
        Metal::WeakRedSteel => 0xFF8F_5F58,
        Metal::HighCarbonRedSteel => 0xFF5C_3230,
        Metal::RedSteel => 0xFFA1_3B34,
        Metal::TinAlloy => 0xFFA5_B0AE,
        Metal::SterlingSilver => 0xFFD8_C7C4,
        Metal::WeakBlueSteel => 0xFF6C_7A94,
        Metal::HighCarbonBlueSteel => 0xFF33_4560,
        Metal::BlueSteel => 0xFF3F_6FA8,
        Metal::Redstone => 0xFFB0_1E1A,
        Metal::RedAlloy => 0xFFB4_3A24,
        Metal::Cobalt => 0xFF7F_9FD6,
        Metal::AluminiumSilicate => 0xFFA9_B8DE,
        Metal::CobaltBrass => 0xFF9D_BB7C,
        Metal::Cupronickel => 0xFFD0_9A6E,
        Metal::Invar => 0xFFB9_BFB0,
        Metal::Unknown => 0xFF5E_5567,
    }
}

const INK: u32 = 0xFF40_4040;
const ROW: f32 = 10.0;
const THERMOMETER: Gauge = Gauge { at: [8.0, 17.0], size: [12.0, 54.0], color: panel::HEAT };
const POOL: Gauge = Gauge { at: [84.0, 17.0], size: [12.0, 54.0], color: 0xFFD3_754F };
const NAME_AT: [f32; 2] = [100.0, 18.0];
const NAME_WIDTH: f32 = 68.0;
const OUTPUT_AT: [f32; 2] = [152.0, 53.0];

/// Tres por tres a esquerda, e o molde a direita.
fn slots_at() -> [[f32; 2]; SLOTS] {
    std::array::from_fn(|slot| match slot {
        OUTPUT => OUTPUT_AT,
        _ => [26.0 + 18.0 * (slot % 3) as f32, 18.0 + 18.0 * (slot / 3) as f32],
    })
}

/// Um item por espaco, e na saida so molde.
struct Rim {
    kinds: Kinds,
}

#[mod_api::horizon_part]
impl MenuPart for Rim {
    fn menu_slot_rules(&self, _: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container != MenuContainer::Main {
            return;
        }
        event.max_stack = 1;
        let item = event.stack.item();
        event.may_place &= match event.slot {
            OUTPUT => self.kinds.mold(item).is_some(),
            _ => self.kinds.goes_in(item),
        };
    }
}

/// O cadinho na mao: a dica conta o metal que ficou nele.
struct Carried;

const GRAY: u32 = 0xFFAA_AAAA;

#[mod_api::horizon_part]
impl ItemPart for Carried {
    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let kept = event.stack.components().and_then(|kept| kept.as_nbt().get(&KEPT.into()));
        let Some(Tag::Compound(data)) = kept else { return };
        let metal = decode_alloy(data, CRUCIBLE_MB);
        if let Some(name) = metal.metal() {
            let values = vec![number(metal.amount()), metal_name(name)];
            event.lines.push((Text::translate("frg.crucible.carries", values), GRAY));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::casting::load_by_item;
    use crate::sim::metal::Alloy;

    fn bronze() -> Crucible {
        let mut metal = Alloy::of(Metal::Copper, 864);
        metal.add(Metal::Bismuth, 288);
        metal.add(Metal::Zinc, 288);
        Crucible { temperature: 1_200 * DEGREE, metal, wait: 3 }
    }

    #[test]
    fn a_crucible_survives_a_round_trip_and_cools_while_away() {
        let mut data = Compound::new();
        encode(&bronze(), 500, &mut data);
        assert_eq!(decode(&data, 501), bronze());
        assert_eq!(decode(&data, 601).temperature, 1_100 * DEGREE);
        assert_eq!(decode(&data, i64::MAX).temperature, 0);
        // Um relogio que voltou nao esquenta nada.
        assert_eq!(decode(&data, 0), bronze());
    }

    #[test]
    fn damaged_data_never_creates_metal() {
        assert_eq!(decode(&Compound::new(), 0), Crucible::default());
        let mut data = Compound::new();
        encode(&bronze(), 0, &mut data);
        data.insert("Metal".into(), Tag::Int(i32::MAX));
        assert_eq!(decode(&data, 0).metal.amount(), CRUCIBLE_MB);
        data.insert("Parts".into(), Tag::Int(3));
        assert_eq!(decode(&data, 0).metal.parts(), [(Metal::Copper, 4_608_000_000)]);
        data.insert("Parts".into(), Tag::List(Vec::new()));
        assert_eq!(decode(&data, 0).metal, Alloy::default());
    }

    #[test]
    fn the_screen_knows_the_alloy_and_each_part() {
        let data = shown(&bronze());
        assert_eq!(metal_at(&data), Some(Metal::BismuthBronze));
        assert_eq!(data[..6], [1_200, 1_440, 5, 864, 288, 288]);
        assert_eq!(metal_at(&shown(&Crucible::default())), None);
        assert_eq!(metal_at(&[]), None);
        // O menu precisa levar todos os numeros: cada metal novo pede mais um.
        let menu = include_str!("../data/frg/horizon/menu/crucible.json");
        assert!(menu.contains(&format!("\"data_slots\": {},", data.len())), "{}", data.len());
    }

    #[test]
    fn nothing_on_the_screen_overlaps() {
        let name = [NAME_AT[0], NAME_AT[1], NAME_WIDTH, 3.0 * ROW];
        panel::assert_apart(&slots_at(), &[THERMOMETER.bounds(), POOL.bounds(), name]);
    }

    #[test]
    fn a_long_name_breaks_between_words() {
        let width = |text: &str| text.len() as f32 * 6.0;
        assert_eq!(wrap("Cobre", &width), ["Cobre"]);
        assert_eq!(wrap("Bronze de bismuto", &width), ["Bronze de", "bismuto"]);
    }

    /// Cada coisa que o cadinho sabe assar vira algo que ele tambem conhece.
    #[test]
    fn what_bakes_turns_into_something_known() {
        for load in LOADS {
            if let Turns::Bakes(_, into, ..) = load.turns {
                assert!(load_by_item(into).is_some());
            }
        }
    }
}
