//! O que uma peca de metal leva consigo: o calor do fogo e o bonus de forja.
//!
//! Os dois ficam em componentes da pilha, entao acompanham o item. A montagem os copia da cabeca
//! para a ferramenta. Ao esfriar, a peca perde o componente de calor e volta a empilhar.

use mod_api::{
    ClientHost, Component, DamageItemEvent, Flow, Hand, Host, HostSide, HostTransaction,
    InventoryTickEvent, ItemKey, ItemPart, ItemPlace, ItemStack, PlayerBreakSpeedEvent,
    RandomSource, Registrar, ServerHost, Tag, Text, TooltipEvent,
};

use crate::crafting::{SAW, SCREWDRIVER, WIRE_CUTTER, WRENCH};
use crate::pottery::{decode_heat, degrees, encode_heat};
use crate::sim::casting::{LOADS, PIECES, Piece};
use crate::sim::forging::Bonus;
use crate::sim::item_heat::{Capacity, ItemHeat, MicroC};
use crate::sim::metal::Metal;

/// Ferramentas montadas com uma cabeca de metal, com a capacidade dela.
const TOOLS: [&str; 20] = [
    "tfg:copper_pickaxe",
    "tfg:copper_axe",
    "tfg:copper_shovel",
    "tfg:copper_hoe",
    SCREWDRIVER,
    WIRE_CUTTER,
    WRENCH,
    SAW,
    "tfg:bismuth_bronze_pickaxe",
    "tfg:bismuth_bronze_axe",
    "tfg:bismuth_bronze_shovel",
    "tfg:bismuth_bronze_hoe",
    "tfg:wrought_iron_pickaxe",
    "tfg:wrought_iron_axe",
    "tfg:wrought_iron_shovel",
    "tfg:wrought_iron_hoe",
    "tfg:steel_pickaxe",
    "tfg:steel_axe",
    "tfg:steel_shovel",
    "tfg:steel_hoe",
];
const TOOL_CAPACITY: Capacity = 1_429_000;

/// Cores da dica, em ABGR: a API troca vermelho e azul em relacao ao desenho das telas.
const ORANGE: u32 = 0xFF00_AAFF;
const GREEN: u32 = 0xFF55_FF55;

pub const COMPONENTS: [&str; 2] = [HeatData::ID, BonusData::ID];

struct HeatData;
struct BonusData;

impl HeatData {
    const ID: &str = "tfg:heat";
}

impl BonusData {
    const ID: &str = "tfg:forging_bonus";
}

impl Component for HeatData {
    type Value = ItemHeat;

    fn id(&self) -> &str {
        Self::ID
    }

    fn decode(&self, value: &Tag) -> Option<ItemHeat> {
        let Tag::Compound(data) = value else { return None };
        Some(decode_heat(data))
    }

    fn encode(&self, heat: ItemHeat) -> Tag {
        Tag::Compound(encode_heat(heat))
    }
}

impl Component for BonusData {
    type Value = Bonus;

    fn id(&self) -> &str {
        Self::ID
    }

    fn decode(&self, value: &Tag) -> Option<Bonus> {
        let Tag::Int(level) = value else { return None };
        Bonus::by_level(*level)
    }

    fn encode(&self, bonus: Bonus) -> Tag {
        Tag::Int(bonus.level())
    }
}

pub fn heat(stack: &ItemStack) -> ItemHeat {
    stack.get(&HeatData).unwrap_or_default()
}

pub fn set_heat(stack: &mut ItemStack, heat: ItemHeat) {
    let _ = stack.set(&HeatData, heat);
}

pub fn set_bonus(stack: &mut ItemStack, bonus: Bonus) {
    let _ = stack.set(&BonusData, bonus);
}

/// Passa o calor e o bonus de `from` para `to`.
pub fn inherit(to: &mut ItemStack, from: &ItemStack) {
    if let Some(heat) = from.get(&HeatData) {
        set_heat(to, heat);
    }
    if let Some(bonus) = from.get(&BonusData) {
        set_bonus(to, bonus);
    }
}

/// As pecas de metal conhecidas.
#[derive(Clone)]
pub struct Metals(Vec<(ItemKey, Piece)>);

impl Metals {
    pub fn piece(&self, item: ItemKey) -> Option<Piece> {
        self.0.iter().find(|(key, _)| *key == item).map(|(_, piece)| *piece)
    }

    pub fn key(&self, item: &str) -> Option<ItemKey> {
        self.0.iter().find(|(_, piece)| piece.item == item).map(|(key, _)| *key)
    }
}

pub fn register(registrar: &mut dyn Registrar) -> Metals {
    let pieces = PIECES.map(|piece| (registrar.item_key(piece.item), piece));
    for (key, piece) in pieces {
        registrar.item_part(key, Hot { capacity: piece.capacity, works: Some(piece.metal) });
    }
    // Minerio e argila esquentam no cadinho, um a um.
    for load in LOADS.into_iter().filter(|load| load.capacity > 0) {
        let key = registrar.item_key(load.item);
        registrar.item_part(key, Hot { capacity: load.capacity, works: None });
    }
    for tool in TOOLS {
        let key = registrar.item_key(tool);
        registrar.item_part(key, Hot { capacity: TOOL_CAPACITY, works: None });
    }
    Metals(pieces.to_vec())
}

/// Uma ferramenta bem forjada quebra blocos mais depressa. Vale nos dois lados.
pub fn hasten(host: HostSide<'_>, event: &mut PlayerBreakSpeedEvent) {
    let look = |host: &dyn Host| {
        let living = host.living(host.entity(event.player)?)?;
        living.hand_item(host, Hand::Main)?.get(&BonusData)
    };
    let bonus = match &host {
        HostSide::Server(host) => look(&**host),
        HostSide::Client(host) => look(&**host),
    };
    if let Some(bonus) = bonus {
        event.new_speed *= bonus.speed();
    }
}

/// Um item que esquenta.
struct Hot {
    capacity: Capacity,
    /// O metal que a bigorna trabalha. Ela nao aceita ferramentas prontas.
    works: Option<Metal>,
}

impl Hot {
    /// O que a temperatura permite fazer.
    fn stage(&self, temperature: MicroC) -> &'static str {
        match self.works {
            Some(metal) if temperature >= metal.welding_point() => "tfg.metal.weldable",
            Some(metal) if temperature >= metal.forging_point() => "tfg.metal.forgeable",
            _ => "tfg.metal.hot",
        }
    }
}

#[mod_api::horizon_part]
impl ItemPart for Hot {
    fn tooltip(&self, host: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        let now = host
            .local_player()
            .and_then(|player| player.level(host))
            .and_then(|level| level.game_time(host));
        let temperature = now.map_or(0, |now| heat(event.stack).at(now, self.capacity));
        if temperature > 0 {
            let line = Text::translate(self.stage(temperature), vec![degrees(temperature)]);
            event.lines.push((line, ORANGE));
        }
        if let Some(bonus) = event.stack.get(&BonusData) {
            let name = format!("tfg.forging_bonus.{}", bonus.level());
            event.lines.push((Text::translate(&name, vec![]), GREEN));
        }
    }

    fn inventory_tick(&self, host: &mut dyn ServerHost, event: &mut InventoryTickEvent<'_>) {
        let Some(heat) = event.stack.get(&HeatData) else { return };
        let Some(player) = host.players().acting_player() else { return };
        let now = player.level(host).and_then(|level| level.game_time(host));
        if now.is_none_or(|now| heat.at(now, self.capacity) > 0) {
            return;
        }
        let place = ItemPlace::PlayerSlot { player: player.uuid(), slot: event.slot };
        let _: Result<(), ()> = host.transaction(|host, tx| {
            place.edit(host, tx, |stack| stack.remove(&HeatData)).then_some(()).ok_or(())
        });
    }

    /// A ferramenta bem forjada poupa parte do desgaste.
    fn damage_item(&self, host: &mut dyn ServerHost, event: &mut DamageItemEvent<'_>) -> Flow {
        let Some(bonus) = event.stack.get(&BonusData) else { return Flow::Continue };
        let Some(level) = host.level(host.dimension()) else { return Flow::Continue };
        let roll = level.with_random(host, |random| random.next_int_bound(Bonus::WEAR_ROLLS));
        match roll {
            Some(Ok(roll)) if roll < bonus.spared() => Flow::Cancel,
            _ => Flow::Continue,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tooltip_says_what_the_heat_allows() {
        for metal in [Metal::Copper, Metal::BismuthBronze, Metal::WroughtIron] {
            let piece = Hot { capacity: TOOL_CAPACITY, works: Some(metal) };
            assert_eq!(piece.stage(metal.forging_point() - 1), "tfg.metal.hot");
            assert_eq!(piece.stage(metal.forging_point()), "tfg.metal.forgeable");
            assert_eq!(piece.stage(metal.welding_point() - 1), "tfg.metal.forgeable");
            assert_eq!(piece.stage(metal.welding_point()), "tfg.metal.weldable");
        }
        let tool = Hot { capacity: TOOL_CAPACITY, works: None };
        assert_eq!(tool.stage(Metal::Copper.welding_point()), "tfg.metal.hot");
    }

    #[test]
    fn an_unknown_bonus_is_no_bonus() {
        assert_eq!(BonusData.decode(&Tag::Int(4)).map(Bonus::level), Some(4));
        assert_eq!(BonusData.decode(&Tag::Int(5)), None);
        assert_eq!(BonusData.decode(&Tag::Int(0)), None);
    }
}
