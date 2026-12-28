// SPDX-License-Identifier: LGPL-3.0-only
// Origem: GregTech CEu Modern, https://github.com/GregTechCEu/GregTech-Modern
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! A fornalha de ligas e o compressor a vapor no mundo. O vapor chega da caldeira encostada, e sai
//! pela frente, que precisa estar livre.

use mod_api::{
    BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent, BlockKey,
    BlockPart, ClientHost, Compound, Host, ItemKey, ItemStack, LevelRef, MenuContainer, MenuPart,
    MenuSlotRulesEvent, ModContainer, ParticleKey, ParticleOptions, Registrar, Screen,
    ScreenDrawEvent, ScreenEvent, ScreenTooltipEvent, ServerHost, SoundSource, Tag,
};

use crate::blocks::Blocks;
use crate::hearth::LIT;
use crate::panel::{self, Gauge, line};
use crate::pottery::int;
use crate::power::front;
use crate::sim::grid::{Pos, beside};
use crate::sim::steam_machine::{
    ALLOYS, Event, INPUTS, Job, Machine, PRESSED, Recipe, SCALD, TANK,
};
use crate::tanks::{self, Access, STEAM, Tank};
use crate::world::{block_at, show};

const MENU: &str = "tfg:steam_machine";
const OUTPUT: usize = INPUTS;
const STACK: u32 = 64;

const JOB: &str = "Recipe";
const PROGRESS: &str = "Progress";
const VENTS: &str = "Vents";

/// Cada maquina e o que ela faz.
const MACHINES: [(&str, &[Recipe]); 2] =
    [("steam_alloy_smelter", &ALLOYS), ("steam_compressor", &PRESSED)];

pub fn register(registrar: &mut dyn Registrar, blocks: Blocks) {
    for (name, recipes) in MACHINES {
        let known = recipes
            .iter()
            .map(|recipe| Known {
                recipe,
                inputs: recipe.inputs.iter().map(|input| registrar.item_key(input.item)).collect(),
                result: registrar.item_key(recipe.result),
            })
            .collect();
        let works = Works {
            air: [blocks.air, blocks.cave_air],
            puff: registrar.particle_key("minecraft:cloud"),
            known,
        };
        let kind = registrar.block_entity_type(name).blocks(&[name]).build();
        registrar.block_entity_part(&kind, works).expect("tipo de block entity proprio");
        let block = registrar.block_key(&format!("tfg:{name}"));
        registrar.block_container(
            &block,
            ModContainer {
                slots: INPUTS + 1,
                faces: std::array::from_fn(|_| (0..=OUTPUT).collect()),
                inputs: (0..INPUTS).collect(),
                outputs: vec![OUTPUT],
                menu: Some(MENU.into()),
            },
        );
        let tank = Tank { capacity: TANK, accepts: &[STEAM], access: Access::Fill };
        registrar.block_fluids(&block, tanks::declare(&[tank]));
        panel::describe(
            registrar,
            &format!("tfg:{name}"),
            vec![("tfg.steam_machine.vent", vec![])],
        );
    }
    registrar.menu_part(MENU, Bench);
}

fn encode(machine: &Machine, data: &mut Compound) {
    tanks::set(data, &[(STEAM, machine.steam)]);
    data.remove(&JOB.into());
    if let Some(job) = machine.job {
        data.insert(JOB.into(), Tag::String(job.recipe.id.into()));
    }
    data.insert(PROGRESS.into(), Tag::Int(machine.job.map_or(0, |job| job.progress)));
    data.insert(VENTS.into(), Tag::Int(machine.vents.into()));
}

fn decode(data: &Compound) -> Machine {
    let recipe = match data.get(&JOB.into()) {
        Some(Tag::String(id)) => {
            let id = id.to_string_lossy();
            ALLOYS.iter().chain(&PRESSED).find(|recipe| recipe.id == id)
        }
        _ => None,
    };
    let job = |recipe: &'static Recipe| Job {
        recipe,
        progress: int(data, PROGRESS).clamp(0, recipe.ticks - 1),
    };
    Machine {
        steam: tanks::amount(data, 0).min(TANK),
        job: recipe.map(job),
        vents: int(data, VENTS) != 0,
    }
}

struct Known {
    recipe: &'static Recipe,
    inputs: Vec<ItemKey>,
    result: ItemKey,
}

impl Known {
    /// De que espacos saem as entradas.
    fn takes(&self, items: &[Option<ItemStack>]) -> Option<Vec<usize>> {
        let name = |stack: &ItemStack| {
            let at = self.inputs.iter().position(|input| *input == stack.item())?;
            Some((self.recipe.inputs[at].item, stack.count()))
        };
        let held = std::array::from_fn(|slot| items.get(slot)?.as_ref().and_then(name));
        self.recipe.takes(held)
    }

    /// O espaco de saida com mais um. `None` se nao couber.
    fn added(&self, output: Option<&ItemStack>) -> Option<ItemStack> {
        let Some(output) = output else { return ItemStack::new(self.result, 1) };
        let mut more = output.clone();
        let fits = output.item() == self.result && output.count() < STACK;
        (fits && more.set_count(output.count() + 1).is_ok()).then_some(more)
    }
}

struct Works {
    air: [BlockKey; 2],
    puff: ParticleKey,
    known: Vec<Known>,
}

impl Works {
    /// Comeca a primeira receita que serve, e gasta o que ela gasta.
    fn begin(&self, machine: &mut Machine, items: &mut [Option<ItemStack>]) {
        let ready = self.known.iter().find_map(|known| {
            known.added(items.get(OUTPUT)?.as_ref())?;
            Some((known, known.takes(items)?))
        });
        let Some((known, slots)) = ready else { return };
        for (input, slot) in known.recipe.inputs.iter().zip(slots) {
            if !input.is_kept {
                items[slot] = items[slot].take().and_then(|stack| stack.shrink(input.count));
            }
        }
        machine.start(known.recipe);
    }

    fn finish(&self, recipe: &Recipe, items: &mut [Option<ItemStack>]) {
        let known = self.known.iter().find(|known| known.recipe == recipe);
        if let (Some(known), Some(output)) = (known, items.get_mut(OUTPUT))
            && let Some(more) = known.added(output.as_ref())
        {
            *output = Some(more);
        }
    }

    /// Solta o vapor usado pela frente e fere quem estiver la. Com algo no caminho, nao solta.
    fn vent(&self, host: &mut dyn ServerHost, level: LevelRef, pos: Pos) -> bool {
        let Some(ahead) = front(&*host, level, pos).map(|side| beside(pos, side)) else {
            return false;
        };
        if !block_at(&*host, level, ahead).is_some_and(|block| self.air.contains(&block)) {
            return false;
        }
        let min = ahead.map(f64::from);
        for entity in level.entities_in(host, min, min.map(|at| at + 1.0)).unwrap_or_default() {
            if host.living(entity).is_some() {
                let _ = entity.hurt(host, "minecraft:hot_floor", SCALD, None, None);
            }
        }
        let at = min.map(|at| at + 0.5);
        let sound = "minecraft:block.fire.extinguish";
        let _ = level.play_sound(host, sound, at, SoundSource::Blocks, 0.5, 1.0);
        let puff = ParticleOptions::simple(self.puff);
        level.send_particles(host, &puff, None, at, [0.2; 3], 0.05, 12);
        true
    }
}

/// O que a tela mostra: progresso, prazo, vapor, falta de vapor e saida tampada.
fn shown(machine: &Machine, starved: bool) -> Vec<i32> {
    let job = machine.job.map_or([0, 0], |job| [job.progress, job.recipe.ticks]);
    vec![job[0], job[1], machine.steam, starved.into(), machine.vents.into()]
}

#[mod_api::horizon_part]
impl BlockPart for Works {}

#[mod_api::horizon_part]
impl BlockEntityPart for Works {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let Some(level) = host.level(host.dimension()) else { return };
        let before = decode(&event.entity.nbt);
        let mut machine = before;
        if machine.vents && self.vent(host, level, event.pos) {
            machine.vents = false;
        }
        if machine.job.is_none() && !machine.vents {
            self.begin(&mut machine, &mut event.entity.items);
        }
        let done = machine.tick();
        if let Event::Finished(recipe) = done {
            self.finish(recipe, &mut event.entity.items);
        }
        let shown = shown(&machine, done == Event::Starved);
        if machine != before || shown != event.entity.data {
            encode(&machine, &mut event.entity.nbt);
            event.entity.data = shown;
            *event.reply = BlockEntityTickReply::Changed;
        }
        let (lit, was_lit) = (machine.job.is_some(), before.job.is_some());
        if lit != was_lit {
            show(host, level, event.pos, LIT, if lit { "true" } else { "false" });
        }
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(panel::screen(&SLOTS_AT.map(Some)))
    }

    fn screen_tooltip(&self, host: &dyn ClientHost, event: &mut ScreenTooltipEvent<'_>) {
        let at = |index: usize| event.data.get(index).copied().unwrap_or(0);
        if TANK_AT.holds(event.at) {
            event.lines.push(line(host, "tfg.gauge.steam", &[at(2), TANK]));
        } else if WORK.holds(event.at) && at(1) > 0 {
            event.lines.push(line(host, "tfg.wiremill.progress", &[100 * at(0) / at(1)]));
        }
    }

    fn screen_draw(&self, host: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        let at = |index: usize| event.data.get(index).copied().unwrap_or(0);
        WORK.draw(event.draw, event.origin, at(0), at(1));
        TANK_AT.draw(event.draw, event.origin, at(2), TANK);
        let warning = if at(4) != 0 {
            "tfg.steam_machine.blocked"
        } else if at(3) != 0 {
            "tfg.steam_machine.starved"
        } else {
            return;
        };
        let text = line(host, warning, &[]);
        panel::centered(event.draw, event.origin, &text, WARNING_Y, panel::WARNING);
    }
}

const SLOTS_AT: [[f32; 2]; INPUTS + 1] = [[35.0, 34.0], [53.0, 34.0], [116.0, 34.0]];
const WORK: Gauge = Gauge { at: [76.0, 38.0], size: [34.0, 8.0], color: panel::WORK };
const TANK_AT: Gauge = Gauge { at: [12.0, 17.0], size: [12.0, 52.0], color: panel::STEAM };
const WARNING_Y: f32 = 57.0;

/// Nada entra pela saida.
struct Bench;

#[mod_api::horizon_part]
impl MenuPart for Bench {
    fn menu_slot_rules(&self, _: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        event.may_place &= event.container != MenuContainer::Main || event.slot != OUTPUT;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_machine_survives_a_round_trip_and_damaged_data() {
        let job = Job { recipe: &ALLOYS[2], progress: 90 };
        let machine = Machine { steam: 4_000, job: Some(job), vents: true };
        let mut data = Compound::new();
        encode(&machine, &mut data);
        assert_eq!(decode(&data), machine);
        data.insert(PROGRESS.into(), Tag::Int(900));
        assert_eq!(decode(&data).job.unwrap().progress, 159);
        data.insert(JOB.into(), Tag::String("tfg:gone".into()));
        assert_eq!(decode(&data).job, None);
        assert_eq!(decode(&Compound::new()), Machine::default());
    }

    #[test]
    fn nothing_on_the_screen_overlaps() {
        let warning = [28.0, WARNING_Y, 120.0, 9.0];
        panel::assert_apart(&SLOTS_AT, &[WORK.bounds(), TANK_AT.bounds(), warning]);
    }
}
