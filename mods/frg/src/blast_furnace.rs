// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! O alto-forno no mundo: puxa a carga da chamine, queima coque soprado pela ventaneira e pinga
//! ferro-gusa no cadinho de baixo.

use mod_api::{
    BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent, BlockPart,
    CanPlaceItemEvent, ClientHost, Compound, Host, InteractionResult, ItemKey, ItemStack,
    LevelRandomHost, LevelRef, MenuContainer, MenuPart, MenuSlotRulesEvent, ModContainer,
    PreRemoveSideEffectsEvent, Registrar, Screen, ScreenDrawEvent, ScreenEvent, ScreenTooltipEvent,
    ServerHost, Tag, UseItemOnEvent,
};

use crate::blocks::Blocks;
use crate::chimney::{scorch, show_column, swallow};
use crate::crucible;
use crate::hearth::{AIR, LIT};
use crate::ignition::{Flame, Ignition};
use crate::panel::{self, Gauge, line};
use crate::pottery::{decode_heat, encode_heat, int};
use crate::sim::blast_furnace::{
    BlastFurnace, CHECK_TICKS, Feed, MAX_LEVELS, PER_LEVEL, Part, TANK, feeds, levels,
};
use crate::sim::bloomery::Cell;
use crate::sim::casting::{GEARS, TOOL_METALS};
use crate::sim::fuel::COKE;
use crate::sim::heat::DEGREE;
use crate::sim::metal::Metal;
use crate::world::{above, below, block_at, load, show, store};

const NAME: &str = "blast_furnace";
const MENU: &str = "frg:blast_furnace";
const WALLS: &str = "frg:blast_furnace_insulation";
const FLUX_ITEM: &str = "frg:flux";
const TUYERE: usize = 0;
/// De quantos em quantos ticks a coluna acesa fere quem pisa nela.
const HURT_TICKS: i64 = 10;
/// Fole e coque chegam a 2015 graus.
const HOTTEST: i32 = 2_100;

const TEMPERATURE: &str = "Temperature";
const BURN_TEMPERATURE: &str = "BurnTemperature";
const BURN_TICKS: &str = "BurnTicks";
const IS_LIT: &str = "Lit";
const CHARGE: &str = "Charge";
const COKES: &str = "Coke";
const PIG: &str = "PigIron";
/// Andares da ultima conferencia, para a tela.
const LEVELS: &str = "Levels";

pub fn register(registrar: &mut dyn Registrar, blocks: Blocks, ignition: Ignition) {
    let mut known: Vec<_> =
        feeds().map(|feed| (registrar.item_key(feed.item), Part::Feed(feed))).collect();
    known.push((registrar.item_key(FLUX_ITEM), Part::Flux));
    known.push((registrar.item_key(COKE.item), Part::Coke));
    let tuyeres = GEARS.each_ref().map(|gear| registrar.item_key(gear.tuyere));
    let furnace = Furnace { blocks, ignition, known, tuyeres };
    let kind = registrar.block_entity_type(NAME).blocks(&[NAME]).build();
    registrar.block_entity_part(&kind, furnace).expect("tipo de block entity proprio");
    let block = registrar.block_key(&format!("frg:{NAME}"));
    // A ventaneira entra por qualquer lado, como na referencia.
    registrar.block_container(
        &block,
        ModContainer {
            slots: 1,
            faces: std::array::from_fn(|_| vec![TUYERE]),
            inputs: vec![TUYERE],
            menu: Some(MENU.into()),
            ..ModContainer::default()
        },
    );
    registrar.menu_part(MENU, Port { tuyeres });
}

pub fn encode(furnace: &BlastFurnace, data: &mut Compound) {
    let charge = furnace.charge.iter().map(|(feed, heat)| {
        let mut saved = encode_heat(*heat);
        saved.insert("Item".into(), Tag::String(feed.item.into()));
        Tag::Compound(saved)
    });
    for (name, value) in [
        (TEMPERATURE, Tag::Int(furnace.temperature)),
        (BURN_TEMPERATURE, Tag::Int(furnace.burn_temperature)),
        (BURN_TICKS, Tag::Int(furnace.burn_ticks)),
        (AIR, Tag::Int(furnace.air_ticks)),
        (IS_LIT, Tag::Byte(i8::from(furnace.lit))),
        (CHARGE, Tag::List(charge.collect())),
        (COKES, Tag::Int(furnace.coke)),
        (PIG, Tag::Int(furnace.pig_mb)),
    ] {
        data.insert(name.into(), value);
    }
}

pub fn decode(data: &Compound) -> BlastFurnace {
    const MOST: i32 = MAX_LEVELS * PER_LEVEL;
    let feed = |saved: &Tag| {
        let Tag::Compound(saved) = saved else { return None };
        let Some(Tag::String(item)) = saved.get(&"Item".into()) else { return None };
        let item = item.to_string_lossy();
        Some((feeds().find(|feed| feed.item == item)?, decode_heat(saved)))
    };
    BlastFurnace {
        temperature: int(data, TEMPERATURE).clamp(0, HOTTEST * DEGREE),
        burn_temperature: int(data, BURN_TEMPERATURE).max(0),
        burn_ticks: int(data, BURN_TICKS).max(0),
        air_ticks: int(data, AIR).max(0),
        lit: matches!(data.get(&IS_LIT.into()), Some(Tag::Byte(1))),
        charge: match data.get(&CHARGE.into()) {
            Some(Tag::List(saved)) => saved.iter().filter_map(feed).take(MOST as usize).collect(),
            _ => Vec::new(),
        },
        coke: int(data, COKES).clamp(0, MOST),
        pig_mb: int(data, PIG).clamp(0, TANK),
    }
}

/// O que a tela mostra: metais, coques, quanto cabe de cada, graus, mB de gusa.
fn shown(furnace: &BlastFurnace, levels: i32) -> Vec<i32> {
    vec![
        furnace.charge.len() as i32,
        furnace.coke,
        levels * PER_LEVEL,
        furnace.temperature / DEGREE,
        furnace.pig_mb,
    ]
}

/// Acende se houver coque.
pub fn light(host: &mut dyn ServerHost, blocks: &Blocks, level: LevelRef, pos: [i32; 3]) -> Flame {
    const EMPTY: Flame = Flame::Refused("frg.blast_furnace.no_coke");
    let Some(mut data) = load(host, level, pos) else { return EMPTY };
    let mut furnace = decode(&data);
    if furnace.lit {
        return Flame::Burning;
    }
    if !furnace.light() {
        return EMPTY;
    }
    encode(&furnace, &mut data);
    if !store(host, level, pos, data) {
        return EMPTY;
    }
    show(host, level, pos, LIT, "true");
    show_column(host, blocks, level, above(pos), &furnace.column(), true);
    Flame::Lit
}

/// Ar de um fole. So entra com uma ventaneira no lugar.
pub fn blow(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], ticks: i32) -> bool {
    let has_tuyere = host
        .block_entity(level, pos)
        .and_then(|entity| entity.item_slot(host, TUYERE as u32).ok().flatten())
        .is_some();
    let Some(mut data) = load(host, level, pos).filter(|_| has_tuyere) else { return false };
    let mut furnace = decode(&data);
    furnace.blow(ticks);
    encode(&furnace, &mut data);
    store(host, level, pos, data)
}

struct Furnace {
    blocks: Blocks,
    ignition: Ignition,
    known: Vec<(ItemKey, Part)>,
    tuyeres: [ItemKey; TOOL_METALS],
}

impl Furnace {
    fn part(&self, item: ItemKey) -> Option<Part> {
        self.known.iter().find(|(key, _)| *key == item).map(|(_, part)| *part)
    }

    fn stack(&self, part: Part, count: i32) -> Option<ItemStack> {
        let (key, _) = self.known.iter().find(|(_, known)| *known == part)?;
        ItemStack::new(*key, u32::try_from(count).ok()?)
    }

    fn levels(&self, host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<i32> {
        levels(pos, |at| {
            let block = block_at(host, level, at)?;
            let hollow = [self.blocks.air, self.blocks.cave_air, self.blocks.molten];
            Some(if hollow.contains(&block) {
                Cell::Hollow
            } else if host.block_in_tag(block, WALLS) == Some(true) {
                Cell::Wall
            } else {
                Cell::Other
            })
        })
    }
}

#[mod_api::horizon_part]
impl BlockPart for Furnace {
    /// O isqueiro acende; com qualquer outra coisa, abre a tela.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        self.ignition.strike(host, event.click).map(|_| InteractionResult::SuccessServer)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Furnace {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let pos = event.pos;
        let Some(level) = host.level(host.dimension()) else { return };
        let Some(now) = level.game_time(host) else { return };
        let mut furnace = decode(&event.entity.nbt);
        let before = furnace.clone();
        let mut height = int(&event.entity.nbt, LEVELS);
        if now % CHECK_TICKS == 0
            && let Some(levels) = self.levels(host, level, pos)
        {
            height = levels;
            for (part, count) in furnace.spill(levels) {
                if let Some(stack) = self.stack(part, count) {
                    let [x, y, z] = pos.map(f64::from);
                    let _ = level.spawn_item_with_motion(
                        host,
                        x + 0.5,
                        y + 1.5,
                        z + 0.5,
                        stack,
                        [0.0; 3],
                        10,
                    );
                }
            }
            if levels > 0 {
                let part = |_: &dyn Host, stack: &ItemStack| self.part(stack.item());
                let entered = swallow(host, level, pos, levels + 2, part, |heaps| {
                    furnace.wanted(heaps, levels)
                });
                for (part, count) in entered {
                    furnace.add(now, part, count);
                }
            }
            // Refeita a cada conferida, para voltar se algo a apagou.
            let lit = furnace.lit;
            show_column(host, &self.blocks, level, above(pos), &furnace.column(), lit);
        }
        if furnace.lit && now % HURT_TICKS == 0 {
            scorch(host, level, above(pos), &furnace.column());
        }
        if !furnace.is_idle() {
            let tick = furnace.tick(now);
            if tick.wears
                && let Some(Some(tuyere)) = event.entity.items.get(TUYERE).cloned()
            {
                let left = tuyere.hurt_and_break(host, level, 1, None).ok().flatten();
                event.entity.items[TUYERE] = left;
            }
            if furnace.pig_mb > 0
                && block_at(host, level, below(pos)) == Some(self.blocks.crucible)
                && crucible::take_drop(host, level, below(pos), Metal::PigIron, furnace.temperature)
            {
                furnace.pig_mb -= 1;
            }
        }
        let shown = shown(&furnace, height);
        if furnace == before && shown == event.entity.data {
            return;
        }
        if before.lit && !furnace.lit {
            show(host, level, pos, LIT, "false");
            show_column(host, &self.blocks, level, above(pos), &furnace.column(), false);
        }
        encode(&furnace, &mut event.entity.nbt);
        event.entity.nbt.insert(LEVELS.into(), Tag::Int(height));
        event.entity.data = shown;
        *event.reply = BlockEntityTickReply::Changed;
    }

    /// Mesmo acesa, a carga volta inteira. O ferro-gusa que nao pingou se perde.
    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        let furnace = decode(&event.entity.nbt);
        let flux = (Part::Flux, furnace.charge.len() as i32);
        let feeds = furnace.charge.iter().map(|(feed, _): &(Feed, _)| (Part::Feed(*feed), 1));
        let parts = feeds.chain([flux, (Part::Coke, furnace.coke)]);
        event.drops.extend(
            parts
                .filter(|(_, count)| *count > 0)
                .filter_map(|(part, count)| self.stack(part, count)),
        );
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        Some(self.tuyeres.contains(&event.stack.item()))
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(panel::screen(&[Some(TUYERE_AT)]))
    }

    fn screen_tooltip(&self, host: &dyn ClientHost, event: &mut ScreenTooltipEvent<'_>) {
        let at = |index: usize| event.data.get(index).copied().unwrap_or(0);
        for (gauge, key, values) in [
            (THERMOMETER, "frg.crucible.temperature", vec![at(3)]),
            (METALS, "frg.blast_furnace.metals", vec![at(0), at(2)]),
            (COALS, "frg.blast_furnace.coke", vec![at(1), at(2)]),
            (POOL, "frg.blast_furnace.pig_iron", vec![at(4), TANK]),
        ] {
            if gauge.holds(event.at) {
                event.lines.push(line(host, key, &values));
            }
        }
    }

    fn screen_draw(&self, host: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        let at = |index: usize| event.data.get(index).copied().unwrap_or(0);
        let origin = event.origin;
        THERMOMETER.draw(event.draw, origin, at(3), HOTTEST);
        METALS.draw(event.draw, origin, at(0), at(2));
        COALS.draw(event.draw, origin, at(1), at(2));
        POOL.draw(event.draw, origin, at(4), TANK);
        if at(2) == 0 {
            let text = line(host, "frg.blast_furnace.not_formed", &[]);
            panel::centered(event.draw, origin, &text, WARNING_Y, panel::WARNING);
        }
    }
}

const TUYERE_AT: [f32; 2] = [152.0, 17.0];
const THERMOMETER: Gauge = Gauge { at: [8.0, 17.0], size: [12.0, 52.0], color: panel::HEAT };
const METALS: Gauge = Gauge { at: [44.0, 28.0], size: [12.0, 41.0], color: 0xFF8F_959C };
const COALS: Gauge = Gauge { at: [62.0, 28.0], size: [12.0, 41.0], color: 0xFF2B_2B30 };
const POOL: Gauge = Gauge { at: [98.0, 28.0], size: [30.0, 41.0], color: 0xFFC2_5A2E };
const WARNING_Y: f32 = 18.0;

/// So uma ventaneira.
struct Port {
    tuyeres: [ItemKey; TOOL_METALS],
}

#[mod_api::horizon_part]
impl MenuPart for Port {
    fn menu_slot_rules(&self, _: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container == MenuContainer::Main {
            event.may_place &= self.tuyeres.contains(&event.stack.item());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::item_heat::ItemHeat;

    #[test]
    fn a_furnace_survives_a_round_trip_and_damaged_data() {
        let mut furnace = BlastFurnace {
            temperature: 1_500 * DEGREE,
            burn_temperature: COKE.temperature,
            burn_ticks: 900,
            air_ticks: 40,
            lit: true,
            charge: feeds()
                .zip((1..).map(|now| ItemHeat { temperature: 9, measured_at: now }))
                .collect(),
            coke: 5,
            pig_mb: 320,
        };
        furnace.charge.truncate(20);
        let mut data = Compound::new();
        encode(&furnace, &mut data);
        assert_eq!(decode(&data), furnace);
        data.insert(PIG.into(), Tag::Int(i32::MAX));
        data.insert(COKES.into(), Tag::Int(-4));
        data.insert(CHARGE.into(), Tag::List(vec![Tag::Int(1), Tag::Compound(Compound::new())]));
        let damaged = decode(&data);
        assert_eq!((damaged.pig_mb, damaged.coke, damaged.charge.len()), (TANK, 0, 0));
        assert_eq!(decode(&Compound::new()), BlastFurnace::default());
    }

    #[test]
    fn nothing_on_the_screen_overlaps() {
        let mut boxes = [THERMOMETER, METALS, COALS, POOL].each_ref().map(Gauge::bounds).to_vec();
        boxes.push([24.0, WARNING_Y, 124.0, 9.0]);
        panel::assert_apart(&[TUYERE_AT], &boxes);
    }
}
