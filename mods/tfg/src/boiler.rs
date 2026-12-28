// SPDX-License-Identifier: LGPL-3.0-only
// Origem: GregTech CEu Modern, https://github.com/GregTechCEu/GregTech-Modern
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! A caldeira solida de alta pressao no mundo: queima carvao vegetal ou toras, recebe agua de
//! balde e empurra vapor para o que encosta nela.

use std::convert::Infallible;

use mod_api::{
    BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent, BlockKey,
    BlockPart, CanPlaceItemEvent, ClientHost, Compound, Direction, ExplosionInteraction,
    ExplosionSettings, FLUIDS, FluidKey, FluidResource, FluidStack, Host, HostTransaction,
    InteractionResult, ItemKey, ItemStack, LevelRef, MenuContainer, MenuPart, MenuSlotRulesEvent,
    ModContainer, ParticleKey, ParticleOptions, Registrar, Screen, ScreenDrawEvent, ScreenEvent,
    ScreenTooltipEvent, ServerHost, SoundSource, Tag, UseItemOnEvent, fluid_util,
};

use crate::blocks::Blocks;
use crate::hearth::LIT;
use crate::panel::{self, Gauge, line};
use crate::pottery::int;
use crate::power::front;
use crate::sim::boiler::{Boiler, CHARCOAL_TICKS, HOTTEST, LOG_TICKS, Outcome, TANK};
use crate::sim::grid::{Pos, SIDES, beside};
use crate::sim::log_pile::KINDS;
use crate::tanks::{self, Access, STEAM, Tank, WATER};
use crate::world::{place, show};

const NAME: &str = "steam_boiler";
const MENU: &str = "tfg:steam_boiler";
const TANKS: [Tank; 2] = [
    Tank { capacity: TANK, accepts: &["#minecraft:water"], access: Access::Fill },
    Tank { capacity: TANK, accepts: &[STEAM], access: Access::Drain },
];
const FUEL: usize = 0;

const TEMPERATURE: &str = "Temperature";
const BURN_LEFT: &str = "BurnLeft";
const BURN_TOTAL: &str = "BurnTotal";
const COOLDOWN: &str = "Cooldown";
const DRY: &str = "Dry";

/// De quantos em quantos ticks o vapor passa para os vizinhos.
const PUSH_TICKS: i64 = 5;
const DOWN: usize = 0;
const BLAST: f32 = 2.0;

pub fn register(registrar: &mut dyn Registrar, blocks: Blocks) {
    let mut fuels = vec![(registrar.item_key("minecraft:charcoal"), CHARCOAL_TICKS)];
    fuels.extend(KINDS.map(|log| (registrar.item_key(log), LOG_TICKS)));
    let furnace = Furnace {
        steam: registrar.declare_fluid("steam"),
        puff: registrar.particle_key("minecraft:cloud"),
        air: blocks.air,
        fuels: fuels.clone(),
    };
    let kind = registrar.block_entity_type(NAME).blocks(&[NAME]).build();
    registrar.block_entity_part(&kind, furnace).expect("tipo de block entity proprio");
    let block = registrar.block_key(&format!("tfg:{NAME}"));
    registrar.block_container(
        &block,
        ModContainer {
            slots: 1,
            faces: std::array::from_fn(|_| vec![FUEL]),
            inputs: vec![FUEL],
            menu: Some(MENU.into()),
            ..ModContainer::default()
        },
    );
    registrar.block_fluids(&block, tanks::declare(&TANKS));
    registrar.menu_part(MENU, Grate { fuels });
}

fn encode(boiler: &Boiler, data: &mut Compound) {
    tanks::set(data, &[(WATER, boiler.water), (STEAM, boiler.steam)]);
    data.insert(TEMPERATURE.into(), Tag::Int(boiler.temperature));
    data.insert(BURN_LEFT.into(), Tag::Int(boiler.burn_left));
    data.insert(BURN_TOTAL.into(), Tag::Int(boiler.burn_total));
    data.insert(COOLDOWN.into(), Tag::Int(boiler.cooldown));
    data.insert(DRY.into(), Tag::Int(boiler.dry.into()));
}

fn decode(data: &Compound) -> Boiler {
    Boiler {
        water: tanks::amount(data, 0).min(TANK),
        steam: tanks::amount(data, 1).min(TANK),
        temperature: int(data, TEMPERATURE).clamp(0, HOTTEST),
        burn_left: int(data, BURN_LEFT).max(0),
        burn_total: int(data, BURN_TOTAL).max(0),
        cooldown: int(data, COOLDOWN).max(0),
        dry: int(data, DRY) != 0,
    }
}

/// O que a tela mostra, na ordem dos medidores.
fn shown(boiler: &Boiler) -> Vec<i32> {
    vec![
        boiler.water,
        boiler.temperature,
        boiler.steam,
        boiler.burn_left,
        boiler.burn_total.max(1),
    ]
}

struct Furnace {
    fuels: Vec<(ItemKey, i32)>,
    steam: FluidKey,
    puff: ParticleKey,
    air: BlockKey,
}

fn burn_time(fuels: &[(ItemKey, i32)], item: ItemKey) -> Option<i32> {
    fuels.iter().find(|(key, _)| *key == item).map(|(_, ticks)| *ticks)
}

impl Furnace {
    /// Sem fogo, acende uma unidade do combustivel guardado.
    fn refuel(&self, boiler: &mut Boiler, items: &mut [Option<ItemStack>]) {
        if !boiler.is_burning()
            && let Some(slot) = items.get_mut(FUEL)
            && let Some(stack) = slot.take()
        {
            match burn_time(&self.fuels, stack.item()) {
                Some(ticks) => {
                    boiler.stoke(ticks);
                    *slot = stack.shrink(1);
                }
                None => *slot = Some(stack),
            }
        }
    }

    /// Passa vapor aos vizinhos, menos ao da frente e ao de baixo. Devolve o que sobrou.
    fn push(&self, host: &mut dyn ServerHost, level: LevelRef, pos: Pos, mut steam: i32) -> i32 {
        let ahead = front(&*host, level, pos);
        let resource = FluidResource::of(&FluidStack::new(self.steam, 1));
        for side in (0..SIDES.len()).filter(|side| *side != DOWN && Some(*side) != ahead) {
            let back = Direction::ALL[side ^ 1];
            let Some(tank) = level.capability(host, &FLUIDS, beside(pos, side), Some(back)) else {
                continue;
            };
            let offered = steam.max(0) as u32;
            let moved = host.transaction(|host, tx| {
                Ok::<_, Infallible>(tank.insert_any(host, tx, &resource, offered))
            });
            steam -= moved.map_or(0, |moved| moved as i32);
        }
        steam
    }

    fn vent(&self, host: &mut dyn ServerHost, level: LevelRef, pos: Pos) {
        let ahead = front(&*host, level, pos).map_or(pos, |side| beside(pos, side));
        let at = ahead.map(|axis| f64::from(axis) + 0.5);
        let sound = "minecraft:block.fire.extinguish";
        let _ = level.play_sound(host, sound, at, SoundSource::Blocks, 1.0, 1.0);
        let puff = ParticleOptions::simple(self.puff);
        level.send_particles(host, &puff, None, at, [0.2; 3], 0.05, 20);
    }

    fn explode(&self, host: &mut dyn ServerHost, level: LevelRef, pos: Pos) {
        place(host, level, pos, self.air);
        let at = pos.map(|axis| f64::from(axis) + 0.5);
        let settings = ExplosionSettings::default();
        let _ = level.explode(host, None, at, BLAST, false, ExplosionInteraction::Block, settings);
    }
}

#[mod_api::horizon_part]
impl BlockPart for Furnace {
    /// Balde na mao enche o tanque; com qualquer outra coisa, abre a tela.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let player = host.player(click.player)?;
        let level = player.level(host)?;
        let side = Direction::ALL.into_iter().find(|side| side.normal() == click.hit.face);
        let hand = click.hand;
        let moved =
            fluid_util::interact_with_fluid_handler(host, player, hand, level, click.pos, side);
        moved.then_some(InteractionResult::SuccessServer)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Furnace {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let Some(level) = host.level(host.dimension()) else { return };
        let Some(now) = level.game_time(host) else { return };
        let before = decode(&event.entity.nbt);
        let mut boiler = before;
        self.refuel(&mut boiler, &mut event.entity.items);
        let outcome = boiler.tick(now);
        // Emenda no proximo combustivel, sem apagar entre um e outro.
        self.refuel(&mut boiler, &mut event.entity.items);
        match outcome {
            Outcome::Quiet => {}
            Outcome::Vented => self.vent(host, level, event.pos),
            Outcome::Exploded => return self.explode(host, level, event.pos),
        }
        if boiler.steam > 0 && now % PUSH_TICKS == 0 {
            boiler.steam = self.push(host, level, event.pos, boiler.steam);
        }
        let shown = shown(&boiler);
        if boiler != before || shown != event.entity.data {
            encode(&boiler, &mut event.entity.nbt);
            event.entity.data = shown;
            *event.reply = BlockEntityTickReply::Changed;
        }
        if boiler.is_burning() != before.is_burning() {
            let lit = if boiler.is_burning() { "true" } else { "false" };
            show(host, level, event.pos, LIT, lit);
        }
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        Some(burn_time(&self.fuels, event.stack.item()).is_some())
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(panel::screen(&[Some(FUEL_AT)]))
    }

    fn screen_tooltip(&self, host: &dyn ClientHost, event: &mut ScreenTooltipEvent<'_>) {
        let at = |index: usize| event.data.get(index).copied().unwrap_or(0);
        let over = GAUGES.iter().zip(LABELS).enumerate().find(|(_, (gauge, _))| {
            gauge.holds(event.at)
        });
        if let Some((index, (_, (label, full)))) = over {
            event.lines.push(line(host, label, &[at(index), full]));
        } else if FLAME.holds(event.at) {
            // Em segundos, arredondados para cima.
            event.lines.push(line(host, "tfg.steam_boiler.burning", &[(at(3) + 19) / 20]));
        }
    }

    fn screen_draw(&self, _: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        let at = |index: usize| event.data.get(index).copied().unwrap_or(0);
        let origin = event.origin;
        for (index, (gauge, (_, full))) in GAUGES.iter().zip(LABELS).enumerate() {
            gauge.draw(event.draw, origin, at(index), full);
        }
        FLAME.draw(event.draw, origin, at(3), at(4));
    }
}

const FUEL_AT: [f32; 2] = [44.0, 53.0];
const FLAME: Gauge = Gauge { at: [46.0, 35.0], size: [12.0, 14.0], color: panel::HEAT };
const GAUGE: [f32; 2] = [12.0, 52.0];
/// Agua, temperatura e vapor.
const GAUGES: [Gauge; 3] = [
    Gauge { at: [84.0, 17.0], size: GAUGE, color: panel::WATER },
    Gauge { at: [102.0, 17.0], size: GAUGE, color: panel::HEAT },
    Gauge { at: [120.0, 17.0], size: GAUGE, color: panel::STEAM },
];
const LABELS: [(&str, i32); 3] = [
    ("tfg.gauge.water", TANK),
    ("tfg.gauge.temperature", HOTTEST),
    ("tfg.gauge.steam", TANK),
];

/// O espaco de combustivel so aceita o que queima.
struct Grate {
    fuels: Vec<(ItemKey, i32)>,
}

#[mod_api::horizon_part]
impl MenuPart for Grate {
    fn menu_slot_rules(&self, _: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container == MenuContainer::Main {
            event.may_place &= burn_time(&self.fuels, event.stack.item()).is_some();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_boiler_survives_a_round_trip_and_damaged_data() {
        let boiler = Boiler {
            water: 1_000,
            steam: 150,
            temperature: 480,
            burn_left: 12,
            burn_total: CHARCOAL_TICKS,
            cooldown: 7,
            dry: true,
        };
        let mut data = Compound::new();
        encode(&boiler, &mut data);
        assert_eq!(decode(&data), boiler);
        data.insert(TEMPERATURE.into(), Tag::Int(i32::MAX));
        assert_eq!(decode(&data).temperature, HOTTEST);
        assert_eq!(decode(&Compound::new()), Boiler::default());
    }

    #[test]
    fn nothing_on_the_screen_overlaps() {
        let gauges: Vec<_> = GAUGES.iter().chain([&FLAME]).map(Gauge::bounds).collect();
        panel::assert_apart(&[FUEL_AT], &gauges);
    }
}
