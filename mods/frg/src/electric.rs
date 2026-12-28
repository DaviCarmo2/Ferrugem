// SPDX-License-Identifier: LGPL-3.0-only
// Origem: GregTech CEu Modern, https://github.com/GregTechCEu/GregTech-Modern
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! As maquinas eletricas no mundo: trefila, dobradeira e montadora. A tela e as regras sao as
//! mesmas; muda quantos espacos cada uma tem e o que ela faz.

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
use crate::sim::electric::{CIRCUITS, Job, KINDS, Kind, Machine, Recipe, recipe_by_id};
use crate::sim::power::{LV, Reserve};
use crate::world::show;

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
    for kind in &KINDS {
        let known = kind.recipes.iter().map(|recipe| Known {
            recipe,
            inputs: recipe.inputs.iter().map(|(item, _)| registrar.item_key(item)).collect(),
            result: registrar.item_key(recipe.result),
        });
        let works = Works { kind, known: known.collect() };
        let entity = registrar.block_entity_type(kind.name).blocks(&[kind.name]).build();
        registrar.block_entity_part(&entity, works).expect("tipo de block entity proprio");
        let name = format!("frg:{}", kind.name);
        let block = registrar.block_key(&name);
        registrar.block_container(
            &block,
            ModContainer {
                slots: kind.inputs + 1,
                faces: std::array::from_fn(|_| (0..=kind.inputs).collect()),
                inputs: (0..kind.inputs).collect(),
                outputs: vec![kind.inputs],
                menu: Some(menu(kind).into()),
            },
        );
        panel::describe(registrar, &name, vec![("frg.machine.input", vec![LV])]);
    }
    for (menu, output) in [(SMALL_MENU, 1), (LARGE_MENU, LARGE)] {
        registrar.menu_part(menu, Bench { output });
    }
}

/// O menu muda com a quantidade de espacos: um, ou uma grade de tres por tres.
fn menu(kind: &Kind) -> &'static str {
    if kind.inputs == LARGE { LARGE_MENU } else { SMALL_MENU }
}

const SMALL_MENU: &str = "frg:small_machine";
const LARGE_MENU: &str = "frg:large_machine";
const LARGE: usize = 9;

fn encode(machine: &Machine, data: &mut Compound) {
    power::encode(&machine.reserve, data);
    data.remove(&JOB.into());
    if let Some(job) = machine.job {
        data.insert(JOB.into(), Tag::String(job.recipe.id.into()));
    }
    data.insert(PROGRESS.into(), Tag::Int(machine.job.map_or(0, |job| job.progress)));
    data.insert(FAILURES.into(), Tag::Int(machine.failures));
    data.insert(WAIT.into(), Tag::Int(machine.wait));
}

pub fn decode(data: &Compound) -> Machine {
    let recipe = match data.get(&JOB.into()) {
        Some(Tag::String(id)) => recipe_by_id(&id.to_string_lossy()),
        _ => None,
    };
    let progress = |recipe: &Recipe| int(data, PROGRESS).clamp(0, recipe.ticks - 1);
    Machine {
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
    inputs: Vec<ItemKey>,
    result: ItemKey,
}

impl Known {
    /// Quantos itens saem de cada espaco de entrada.
    fn takes(&self, items: &[Option<ItemStack>]) -> Option<Vec<u32>> {
        let name = |stack: &ItemStack| {
            let at = self.inputs.iter().position(|input| *input == stack.item())?;
            Some((self.recipe.inputs[at].0, stack.count()))
        };
        let held: Vec<_> = items.iter().map(|item| item.as_ref().and_then(name)).collect();
        self.recipe.takes(&held)
    }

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

struct Works {
    kind: &'static Kind,
    known: Vec<Known>,
}

impl Works {
    /// Comeca a primeira receita que serve, e gasta as entradas dela.
    fn begin(&self, machine: &mut Machine, items: &mut [Option<ItemStack>], circuit: i32) {
        let Some((inputs, [output, ..])) = items.split_at_mut_checked(self.kind.inputs) else {
            return;
        };
        let ready = self.known.iter().find_map(|known| {
            let fits = known.recipe.answers(circuit) && known.added_to(output.as_ref()).is_some();
            fits.then(|| Some((known, known.takes(inputs)?)))?
        });
        let Some((known, taken)) = ready else { return };
        for (slot, count) in inputs.iter_mut().zip(taken).filter(|(_, count)| *count > 0) {
            *slot = slot.take().and_then(|stack| stack.shrink(count));
        }
        machine.start(known.recipe);
    }

    /// O que sai com este circuito. Com varias entradas, tambem o que cada receita pede.
    fn offers(&self, host: &dyn ClientHost, circuit: i32) -> Vec<String> {
        let makes = line(host, "frg.machine.makes", &[]);
        let ready = self.kind.recipes.iter().filter(|recipe| recipe.answers(circuit));
        if self.kind.inputs == 1 {
            let made: Vec<_> = ready.map(|recipe| named(host, recipe.result)).collect();
            return made.chunks(3).map(|made| format!("{makes}: {}", made.join(", "))).collect();
        }
        ready
            .flat_map(|recipe| {
                let asked = recipe.inputs.chunks(2).map(|pair| {
                    let pile = pair.iter().map(|(item, count)| (count, named(host, item)));
                    let pile = pile.map(|(count, name)| format!("{count}x {name}"));
                    format!("  {}", pile.collect::<Vec<_>>().join(", "))
                });
                let title = format!("{makes}: {}x {}", recipe.count, named(host, recipe.result));
                std::iter::once(title).chain(asked).collect::<Vec<_>>()
            })
            .collect()
    }

    fn finish(&self, recipe: &Recipe, items: &mut [Option<ItemStack>]) {
        let known = self.known.iter().find(|known| known.recipe == recipe);
        if let (Some(known), Some(output)) = (known, items.get_mut(self.kind.inputs))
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
    fn of(machine: &Machine, circuit: i32) -> Self {
        Self {
            progress: machine.job.map_or(0, |job| job.progress),
            ticks: machine.job.map_or(0, |job| job.recipe.ticks),
            stored: machine.reserve.stored,
            circuit,
            starved: machine.is_starved(),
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
impl BlockPart for Works {}

#[mod_api::horizon_part]
impl BlockEntityPart for Works {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let entity = &mut *event.entity;
        let circuit = circuit(&entity.nbt);
        let before = decode(&entity.nbt);
        let mut machine = before;
        if machine.job.is_none() {
            self.begin(&mut machine, &mut entity.items, circuit);
        }
        if let Some(recipe) = machine.tick() {
            self.finish(recipe, &mut entity.items);
            // Emenda na proxima peca, sem apagar entre uma e outra.
            self.begin(&mut machine, &mut entity.items, circuit);
        }
        let shown = Shown::of(&machine, circuit).to_data();
        if machine != before || shown != entity.data {
            encode(&machine, &mut entity.nbt);
            entity.data = shown;
            *event.reply = BlockEntityTickReply::Changed;
        }
        let works = |machine: &Machine| machine.job.is_some() && !machine.is_starved();
        let (lit, was_lit) = (works(&machine), works(&before));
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
        let slots = Layout::of(self.kind).slots.into_iter().map(Some);
        Some(panel::screen(&slots.collect::<Vec<_>>()))
    }

    fn screen_click(&self, _: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        let id = if event.right { LAST_CIRCUIT } else { NEXT_CIRCUIT };
        Layout::of(self.kind).dial.holds(event.at).then_some(id)
    }

    fn screen_tooltip(&self, host: &dyn ClientHost, event: &mut ScreenTooltipEvent<'_>) {
        let shown = Shown::from_data(event.data);
        let layout = Layout::of(self.kind);
        if RESERVE.holds(event.at) {
            let values = [shown.stored, Reserve::CAPACITY];
            event.lines.push(line(host, "frg.gauge.energy", &values));
        } else if layout.work.holds(event.at) && shown.ticks > 0 {
            let percent = 100 * shown.progress / shown.ticks;
            event.lines.push(line(host, "frg.machine.progress", &[percent]));
        } else if layout.dial.holds(event.at) {
            event.lines.push(line(host, "frg.machine.circuit", &[shown.circuit]));
            event.lines.extend(self.offers(host, shown.circuit));
            event.lines.push(line(host, "frg.machine.turn", &[]));
        }
    }

    fn screen_draw(&self, host: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        let shown = Shown::from_data(event.data);
        let layout = Layout::of(self.kind);
        let origin = event.origin;
        let draw = &mut *event.draw;
        layout.work.draw(draw, origin, shown.progress, shown.ticks);
        RESERVE.draw(draw, origin, shown.stored, Reserve::CAPACITY);
        let dial = layout.dial;
        dial.draw(draw, origin, 1, 1);
        let number = shown.circuit.to_string();
        let left = ((dial.size[0] - draw.text_width(&number)) / 2.0).ceil();
        let at = [origin[0] + dial.at[0] + left, origin[1] + dial.at[1] + 4.0];
        draw.text(&number, at, 0xFFFF_FFFF, true);
        if shown.starved {
            let text = line(host, "frg.machine.starved", &[]);
            let left = (layout.middle - draw.text_width(&text) / 2.0).floor();
            let at = [origin[0] + left, origin[1] + STARVED_Y];
            draw.text(&text, at, panel::WARNING, false);
        }
    }
}

/// O nome de um item, que pode ser o de um bloco.
fn named(host: &dyn ClientHost, item: &str) -> String {
    let name = item.replace(':', ".");
    let known = ["item", "block"].map(|kind| host.translate(&format!("{kind}.{name}")));
    known.into_iter().flatten().next().unwrap_or(name)
}

/// Onde fica cada coisa na tela.
struct Layout {
    /// As entradas e, por ultimo, a saida.
    slots: Vec<[f32; 2]>,
    work: Gauge,
    /// O botao do circuito.
    dial: Gauge,
    /// O meio do espaco livre, onde vai o aviso.
    middle: f32,
}

impl Layout {
    fn of(kind: &Kind) -> Self {
        let work = Gauge { at: [67.0, 39.0], size: [42.0, 8.0], color: panel::WORK };
        let dial = Gauge { at: [80.0, 53.0], size: [16.0, 16.0], color: 0xFF2E_5E3A };
        if kind.inputs == 1 {
            return Self { slots: vec![[44.0, 35.0], [116.0, 35.0]], work, dial, middle: 88.0 };
        }
        let cell = |at: usize| [20.0 + 18.0 * (at % 3) as f32, 17.0 + 18.0 * (at / 3) as f32];
        Self {
            slots: (0..kind.inputs).map(cell).chain([[118.0, 35.0]]).collect(),
            work: Gauge { at: [79.0, 39.0], size: [34.0, 8.0], ..work },
            dial: Gauge { at: [88.0, 53.0], ..dial },
            middle: 112.0,
        }
    }
}

const RESERVE: Gauge = Gauge { at: [152.0, 17.0], size: [12.0, 52.0], color: panel::ENERGY };
const STARVED_Y: f32 = 20.0;

/// Nada entra pela saida.
struct Bench {
    output: usize,
}

#[mod_api::horizon_part]
impl MenuPart for Bench {
    fn menu_slot_rules(&self, _: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        event.may_place &= event.container != MenuContainer::Main || event.slot != self.output;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_machine_survives_a_round_trip_and_damaged_data() {
        let machine = Machine {
            reserve: Reserve { stored: 640, tick: 5, amps: 1 },
            job: Some(Job { recipe: &KINDS[0].recipes[0], progress: 30 }),
            failures: 2,
            wait: 61,
        };
        let mut data = Compound::new();
        encode(&machine, &mut data);
        assert_eq!(decode(&data), machine);
        data.insert(PROGRESS.into(), Tag::Int(900));
        assert_eq!(decode(&data).job.unwrap().progress, 62);
        data.insert(JOB.into(), Tag::String("frg:gone".into()));
        assert_eq!(decode(&data).job, None);
        encode(&Machine::default(), &mut data);
        assert_eq!(decode(&data), Machine::default());
    }

    #[test]
    fn what_the_screen_shows_survives_the_menu() {
        let shown = Shown { progress: 3, ticks: 63, stored: 2_048, circuit: 32, starved: true };
        assert_eq!(Shown::from_data(&shown.to_data()), shown);
        assert_eq!(Shown::from_data(&[]), Shown::default());
    }

    #[test]
    fn nothing_on_the_screen_overlaps() {
        for kind in &KINDS {
            assert!([1, LARGE].contains(&kind.inputs), "{} nao tem menu", kind.name);
            let layout = Layout::of(kind);
            let boxes = [layout.work, RESERVE, layout.dial].each_ref().map(Gauge::bounds);
            // O aviso corre acima da barra.
            let warning = [layout.middle - 35.0, STARVED_Y, 70.0, 9.0];
            panel::assert_apart(&layout.slots, &[&boxes[..], &[warning]].concat());
        }
    }
}
