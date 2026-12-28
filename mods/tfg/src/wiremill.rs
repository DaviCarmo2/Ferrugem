// SPDX-License-Identifier: LGPL-3.0-only
// Origem: GregTech CEu Modern, https://github.com/GregTechCEu/GregTech-Modern
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! A trefila no mundo: a primeira maquina eletrica. Puxa um lingote de cobre em dois fios.

use mod_api::{
    BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent, BlockPart,
    ClientHost, Compound, Host, ItemKey, ItemStack, MenuButtonEvent, MenuContainer, MenuPart,
    MenuSlotRulesEvent, ModContainer, Registrar, Screen, ScreenClickEvent, ScreenDrawEvent,
    ScreenEvent, ScreenTooltipEvent, ServerHost, Tag,
};

use crate::hearth::LIT;
use crate::panel::{self, Gauge, line};
use crate::pottery::int;
use crate::power;
use crate::sim::power::{LV, Reserve};
use crate::sim::wiremill::{CIRCUITS, Job, RECIPES, Recipe, Wiremill};
use crate::world::show;

const NAME: &str = "wiremill";
const MENU: &str = "tfg:wiremill";
const INPUT: usize = 0;
const OUTPUT: usize = 1;

const JOB: &str = "Recipe";
const PROGRESS: &str = "Progress";
const FAILURES: &str = "Failures";
const WAIT: &str = "Wait";
/// O circuito programado, que se escolhe na tela e nao se gasta.
const CIRCUIT: &str = "Circuit";

/// Botoes do menu.
const NEXT_CIRCUIT: i32 = 0;
const LAST_CIRCUIT: i32 = 1;

pub fn register(registrar: &mut dyn Registrar) {
    let recipes = RECIPES.each_ref().map(|recipe| Known {
        input: registrar.item_key(recipe.input),
        result: registrar.item_key(recipe.result),
        recipe,
    });
    let kind = registrar.block_entity_type(NAME).blocks(&[NAME]).build();
    registrar.block_entity_part(&kind, Mill { recipes }).expect("tipo de block entity proprio");
    let block = registrar.block_key(&format!("tfg:{NAME}"));
    registrar.block_container(
        &block,
        ModContainer {
            slots: 2,
            faces: std::array::from_fn(|_| vec![INPUT, OUTPUT]),
            inputs: vec![INPUT],
            outputs: vec![OUTPUT],
            menu: Some(MENU.into()),
        },
    );
    registrar.menu_part(MENU, Bench);
    panel::describe(registrar, &format!("tfg:{NAME}"), vec![("tfg.wiremill.input", vec![LV])]);
}

pub fn encode(mill: &Wiremill, data: &mut Compound) {
    power::encode(&mill.reserve, data);
    data.remove(&JOB.into());
    if let Some(job) = mill.job {
        data.insert(JOB.into(), Tag::String(job.recipe.id.into()));
    }
    data.insert(PROGRESS.into(), Tag::Int(mill.job.map_or(0, |job| job.progress)));
    data.insert(FAILURES.into(), Tag::Int(mill.failures));
    data.insert(WAIT.into(), Tag::Int(mill.wait));
}

pub fn decode(data: &Compound) -> Wiremill {
    let recipe = match data.get(&JOB.into()) {
        Some(Tag::String(id)) => {
            let id = id.to_string_lossy();
            RECIPES.iter().find(|recipe| recipe.id == id)
        }
        _ => None,
    };
    let progress = |recipe: &Recipe| int(data, PROGRESS).clamp(0, recipe.ticks - 1);
    Wiremill {
        reserve: power::decode(data),
        job: recipe.map(|recipe| Job { recipe, progress: progress(recipe) }),
        failures: int(data, FAILURES).max(0),
        wait: int(data, WAIT).max(0),
    }
}

fn circuit(data: &Compound) -> i32 {
    int(data, CIRCUIT).clamp(0, CIRCUITS)
}

struct Known {
    recipe: &'static Recipe,
    input: ItemKey,
    result: ItemKey,
}

impl Known {
    /// O que fica no espaco de saida com o que a receita faz. `None` se nao couber.
    fn added_to(&self, output: Option<&ItemStack>) -> Option<ItemStack> {
        let Some(output) = output else {
            return ItemStack::new(self.result, self.recipe.count);
        };
        let count = output.count() + self.recipe.count;
        let mut more = output.clone();
        let fits = output.item() == self.result && count <= STACK;
        (fits && more.set_count(count).is_ok()).then_some(more)
    }
}

const STACK: u32 = 64;

struct Mill {
    recipes: [Known; RECIPES.len()],
}

impl Mill {
    /// Comeca a primeira receita que serve, e gasta a entrada dela.
    fn begin(&self, mill: &mut Wiremill, items: &mut [Option<ItemStack>], circuit: i32) {
        let [input, output, ..] = items else { return };
        let Some(stack) = input else { return };
        let known = self.recipes.iter().find(|known| {
            known.input == stack.item()
                && known.recipe.circuit == circuit
                && known.added_to(output.as_ref()).is_some()
        });
        if let Some(known) = known {
            mill.start(known.recipe);
            *input = stack.clone().shrink(1);
        }
    }

    fn finish(&self, recipe: &Recipe, items: &mut [Option<ItemStack>]) {
        let known = self.recipes.iter().find(|known| known.recipe == recipe);
        if let (Some(known), Some(output)) = (known, items.get_mut(OUTPUT))
            && let Some(more) = known.added_to(output.as_ref())
        {
            *output = Some(more);
        }
    }
}

/// O que a tela mostra.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Shown {
    progress: i32,
    ticks: i32,
    stored: i32,
    circuit: i32,
    starved: bool,
}

impl Shown {
    fn of(mill: &Wiremill, circuit: i32) -> Self {
        Self {
            progress: mill.job.map_or(0, |job| job.progress),
            ticks: mill.job.map_or(0, |job| job.recipe.ticks),
            stored: mill.reserve.stored,
            circuit,
            starved: mill.is_starved(),
        }
    }

    fn to_data(self) -> Vec<i32> {
        vec![self.progress, self.ticks, self.stored, self.circuit, self.starved.into()]
    }

    fn from_data(data: &[i32]) -> Self {
        let at = |index: usize| data.get(index).copied().unwrap_or(0);
        Self {
            progress: at(0),
            ticks: at(1),
            stored: at(2),
            circuit: at(3),
            starved: at(4) != 0,
        }
    }
}

#[mod_api::horizon_part]
impl BlockPart for Mill {}

#[mod_api::horizon_part]
impl BlockEntityPart for Mill {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let entity = &mut *event.entity;
        let circuit = circuit(&entity.nbt);
        let before = decode(&entity.nbt);
        let mut mill = before;
        if mill.job.is_none() {
            self.begin(&mut mill, &mut entity.items, circuit);
        }
        if let Some(recipe) = mill.tick() {
            self.finish(recipe, &mut entity.items);
            // Emenda na proxima peca, sem apagar entre uma e outra.
            self.begin(&mut mill, &mut entity.items, circuit);
        }
        let shown = Shown::of(&mill, circuit).to_data();
        if mill != before || shown != entity.data {
            encode(&mill, &mut entity.nbt);
            entity.data = shown;
            *event.reply = BlockEntityTickReply::Changed;
        }
        let works = |mill: &Wiremill| mill.job.is_some() && !mill.is_starved();
        let (lit, was_lit) = (works(&mill), works(&before));
        if lit != was_lit
            && let Some(level) = host.level(host.dimension())
        {
            show(host, level, event.pos, LIT, if lit { "true" } else { "false" });
        }
    }

    fn menu_button(&self, _: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        let nbt = &mut event.entity.nbt;
        let step = match event.context.id {
            NEXT_CIRCUIT => 1,
            LAST_CIRCUIT => -1,
            _ => return,
        };
        let circuit = (circuit(nbt) + step).rem_euclid(CIRCUITS + 1);
        nbt.insert(CIRCUIT.into(), Tag::Int(circuit));
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(panel::screen(&SLOTS_AT.map(Some)))
    }

    fn screen_click(&self, _: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        let id = if event.right { LAST_CIRCUIT } else { NEXT_CIRCUIT };
        DIAL.holds(event.at).then_some(id)
    }

    fn screen_tooltip(&self, host: &dyn ClientHost, event: &mut ScreenTooltipEvent<'_>) {
        let shown = Shown::from_data(event.data);
        if RESERVE.holds(event.at) {
            let values = [shown.stored, Reserve::CAPACITY];
            event.lines.push(line(host, "tfg.gauge.energy", &values));
        } else if WORK.holds(event.at) && shown.ticks > 0 {
            let percent = 100 * shown.progress / shown.ticks;
            event.lines.push(line(host, "tfg.wiremill.progress", &[percent]));
        } else if DIAL.holds(event.at) {
            event.lines.push(line(host, "tfg.wiremill.circuit", &[shown.circuit]));
            for recipe in RECIPES.iter().filter(|recipe| recipe.circuit == shown.circuit) {
                let name = format!("block.{}", recipe.result.replace(':', "."));
                let result = line(host, &name, &[]);
                event.lines.push(format!("{}: {result}", line(host, "tfg.wiremill.makes", &[])));
            }
            event.lines.push(line(host, "tfg.wiremill.turn", &[]));
        }
    }

    fn screen_draw(&self, host: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        let shown = Shown::from_data(event.data);
        let origin = event.origin;
        let draw = &mut *event.draw;
        WORK.draw(draw, origin, shown.progress, shown.ticks);
        RESERVE.draw(draw, origin, shown.stored, Reserve::CAPACITY);
        DIAL.draw(draw, origin, 1, 1);
        let number = shown.circuit.to_string();
        let left = ((DIAL.size[0] - draw.text_width(&number)) / 2.0).ceil();
        let at = [origin[0] + DIAL.at[0] + left, origin[1] + DIAL.at[1] + 4.0];
        draw.text(&number, at, 0xFFFF_FFFF, true);
        if shown.starved {
            let text = line(host, "tfg.wiremill.starved", &[]);
            panel::centered(draw, origin, &text, STARVED_Y, panel::WARNING);
        }
    }
}

const SLOTS_AT: [[f32; 2]; 2] = [[44.0, 35.0], [116.0, 35.0]];
const WORK: Gauge = Gauge { at: [67.0, 39.0], size: [42.0, 8.0], color: panel::WORK };
const RESERVE: Gauge = Gauge { at: [152.0, 17.0], size: [12.0, 52.0], color: panel::ENERGY };
/// O botao do circuito.
const DIAL: Gauge = Gauge { at: [80.0, 53.0], size: [16.0, 16.0], color: 0xFF2E_5E3A };
const STARVED_Y: f32 = 20.0;

/// Nada entra pela saida.
struct Bench;

#[mod_api::horizon_part]
impl MenuPart for Bench {
    fn menu_slot_rules(&self, _: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        event.may_place &= event.container != MenuContainer::Main || event.slot == INPUT;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wiremill_survives_a_round_trip_and_damaged_data() {
        let mill = Wiremill {
            reserve: Reserve { stored: 640, tick: 5, amps: 1 },
            job: Some(Job { recipe: &RECIPES[0], progress: 30 }),
            failures: 2,
            wait: 61,
        };
        let mut data = Compound::new();
        encode(&mill, &mut data);
        assert_eq!(decode(&data), mill);
        data.insert(PROGRESS.into(), Tag::Int(900));
        assert_eq!(decode(&data).job.unwrap().progress, 62);
        data.insert(JOB.into(), Tag::String("tfg:gone".into()));
        assert_eq!(decode(&data).job, None);
        encode(&Wiremill::default(), &mut data);
        assert_eq!(decode(&data), Wiremill::default());
    }

    #[test]
    fn what_the_screen_shows_survives_the_menu() {
        let shown = Shown { progress: 3, ticks: 63, stored: 2_048, circuit: 32, starved: true };
        assert_eq!(Shown::from_data(&shown.to_data()), shown);
        assert_eq!(Shown::from_data(&[]), Shown::default());
    }

    #[test]
    fn nothing_on_the_screen_overlaps() {
        let boxes = [WORK, RESERVE, DIAL].each_ref().map(Gauge::bounds);
        panel::assert_apart(&SLOTS_AT, &boxes);
        // O aviso corre no meio, acima dos espacos.
        let warning = [40.0, STARVED_Y, 96.0, 9.0];
        panel::assert_apart(&SLOTS_AT, &[&boxes[..], &[warning]].concat());
    }
}
