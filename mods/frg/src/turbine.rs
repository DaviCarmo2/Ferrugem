// SPDX-License-Identifier: LGPL-3.0-only
// Origem: GregTech CEu Modern, https://github.com/GregTechCEu/GregTech-Modern
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! As turbinas a vapor no mundo: gastam o vapor do tanque e mandam energia so pela frente.

use mod_api::{
    BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent, BlockPart,
    ClientHost, Compound, Host, LevelWriteHost, MenuContainer, MenuPart, MenuSlotRulesEvent,
    ModContainer, NeighborChangedV2Event, Registrar, Screen, ScreenDrawEvent, ScreenEvent,
    ScreenTooltipEvent, ServerHost, Tag,
};

use crate::hearth::LIT;
use crate::panel::{self, Gauge, line};
use crate::pottery::int;
use crate::power::{self, Grids, front};
use crate::sim::grid::Packets;
use crate::sim::power::{Reserve, Tier};
use crate::sim::turbine::{AMPS, Turbine, tank};
use crate::tanks::{self, Access, STEAM, Tank};
use crate::world::show;

const KINDS: [(&str, Tier); 2] = [("steam_turbine", Tier::Low), ("mv_steam_turbine", Tier::Medium)];
const MENU: &str = "frg:steam_turbine";
const RUN_LEFT: &str = "RunLeft";
const RUNS: &str = "Runs";

pub fn register(registrar: &mut dyn Registrar, grids: &Grids) {
    for (name, tier) in KINDS {
        let kind = registrar.block_entity_type(name).blocks(&[name]).build();
        let part = Generator { name, tier, grids: grids.clone() };
        registrar.block_entity_part(&kind, part).expect("tipo de block entity proprio");
        let block = registrar.block_key(&format!("frg:{name}"));
        // Todo menu precisa de um espaco. O da turbina fica escondido e nao aceita nada.
        let menu = Some(MENU.into());
        registrar
            .block_container(&block, ModContainer { slots: 1, menu, ..ModContainer::default() });
        let steam = Tank { capacity: tank(tier), accepts: &[STEAM], access: Access::Fill };
        registrar.block_fluids(&block, tanks::declare(&[steam]));
        let output = ("frg.steam_turbine.output", vec![tier.volts(), AMPS]);
        panel::describe(registrar, &format!("frg:{name}"), vec![output]);
    }
    registrar.menu_part(MENU, Closed);
}

fn encode(turbine: &Turbine, data: &mut Compound) {
    tanks::set(data, &[(STEAM, turbine.steam)]);
    power::encode(&turbine.reserve, data);
    data.insert(RUN_LEFT.into(), Tag::Int(turbine.run_left));
    data.insert(RUNS.into(), Tag::Int(turbine.runs));
}

fn decode(data: &Compound, tier: Tier) -> Turbine {
    Turbine {
        steam: tanks::amount(data, 0).min(tank(tier)),
        reserve: power::decode(data, tier),
        run_left: int(data, RUN_LEFT).max(0),
        runs: int(data, RUNS).clamp(0, tier.volts() / Tier::Low.volts()),
    }
}

struct Generator {
    name: &'static str,
    tier: Tier,
    grids: Grids,
}

impl Generator {
    /// Vapor e energia, com o texto e o maximo de cada um.
    fn labels(&self) -> [(&'static str, i32); 2] {
        let full = Reserve::empty(self.tier).capacity();
        [("frg.gauge.steam", tank(self.tier)), ("frg.gauge.energy", full)]
    }
}

#[mod_api::horizon_part]
impl BlockPart for Generator {
    fn neighbor_changed_v2(
        &self,
        level: &mut dyn LevelWriteHost,
        event: &mut NeighborChangedV2Event,
    ) {
        self.grids.disturb_ahead(&*level, event);
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Generator {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let Some(level) = host.level(host.dimension()) else { return };
        let Some(now) = level.game_time(host) else { return };
        let before = decode(&event.entity.nbt, self.tier);
        let mut turbine = before;
        turbine.tick();
        if turbine.ready() > 0
            && let Some(side) = front(&*host, level, event.pos)
        {
            let packets = Packets { volts: turbine.volts(), amps: turbine.ready() };
            turbine.sent(self.grids.send(host, level, now, (event.pos, side), packets));
            // O que estava na frente pode ter explodido, e a turbina junto.
            if front(&*host, level, event.pos).is_none() {
                return;
            }
        }
        let shown = vec![turbine.steam, turbine.reserve.stored];
        if turbine != before || shown != event.entity.data {
            encode(&turbine, &mut event.entity.nbt);
            event.entity.data = shown;
            *event.reply = BlockEntityTickReply::Changed;
        }
        let (runs, ran) = (turbine.run_left > 0, before.run_left > 0);
        if runs != ran {
            show(host, level, event.pos, LIT, if runs { "true" } else { "false" });
        }
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(panel::labelled(&[None]))
    }

    fn screen_tooltip(&self, host: &dyn ClientHost, event: &mut ScreenTooltipEvent<'_>) {
        for (index, (gauge, (label, full))) in GAUGES.iter().zip(self.labels()).enumerate() {
            if gauge.holds(event.at) {
                let value = event.data.get(index).copied().unwrap_or(0);
                event.lines.push(line(host, label, &[value, full]));
            }
        }
    }

    fn screen_draw(&self, host: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        panel::labels(host, event.draw, event.origin, self.name);
        for (index, (gauge, (_, full))) in GAUGES.iter().zip(self.labels()).enumerate() {
            let value = event.data.get(index).copied().unwrap_or(0);
            gauge.draw(event.draw, event.origin, value, full);
        }
    }
}

/// Vapor e energia.
const GAUGES: [Gauge; 2] = [
    Gauge { at: [66.0, 17.0], size: [12.0, 52.0], color: panel::STEAM },
    Gauge { at: [98.0, 17.0], size: [12.0, 52.0], color: panel::ENERGY },
];

struct Closed;

#[mod_api::horizon_part]
impl MenuPart for Closed {
    fn menu_slot_rules(&self, _: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        event.may_place &= event.container != MenuContainer::Main;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_turbine_survives_a_round_trip() {
        for (_, tier) in KINDS {
            let reserve = Reserve { stored: 320, tick: 5, amps: 1, tier };
            let turbine = Turbine { steam: 700, reserve, run_left: 4, runs: 1 };
            let mut data = Compound::new();
            encode(&turbine, &mut data);
            assert_eq!(decode(&data, tier), turbine);
            let empty = Turbine { reserve: Reserve::empty(tier), ..Turbine::default() };
            assert_eq!(decode(&Compound::new(), tier), empty);
        }
    }

    #[test]
    fn nothing_on_the_screen_overlaps() {
        panel::assert_apart(&[], &GAUGES.each_ref().map(Gauge::bounds));
    }
}
