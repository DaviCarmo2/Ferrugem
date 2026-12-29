// SPDX-License-Identifier: LGPL-3.0-only
// Origem: GregTech CEu Modern, https://github.com/GregTechCEu/GregTech-Modern
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! As maquinas eletricas no mundo: trefila, dobradeira, montadora, extrator, reator quimico e
//! solidificador. A tela e as regras sao as mesmas; muda quantos espacos e tanques cada uma tem e o
//! que ela faz.

use mod_api::{
    BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent, BlockPart,
    ClientHost, Compound, Direction, FluidKey, Host, InteractionResult, ItemKey, ItemStack,
    MenuButtonEvent, MenuContainer, MenuPart, MenuSlotRulesEvent, ModContainer,
    Registrar, Screen, ScreenClickEvent, ScreenDrawEvent, ScreenEvent, ScreenTooltipEvent,
    ServerHost, Tag, UseItemOnEvent, fluid_util,
};

use crate::hearth::LIT;
use crate::panel::{self, Gauge, line};
use crate::pottery::int;
use crate::power::{self, front};
use crate::sim::electric::{
    CIRCUITS, GIVES, Job, KINDS, Kind, Machine, Made, RUBBER, Recipe, TAKES, TANK_MB, Vat,
    recipe_by_id,
};
use crate::sim::grid::{Pos, SIDES};
use crate::sim::pot::VULCANIZED;
use crate::sim::power::{LV, Reserve};
use crate::sim::tap::{LATEX, PITCH};
use crate::tanks::{self, Access, Tank};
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
            result: match recipe.made {
                Made::Items(item, count) => Some((registrar.item_key(item), count)),
                Made::Liquid(..) => None,
            },
        });
        let known = known.collect();
        let pours = kind.gives.iter().map(|fluid| (*fluid, registrar.fluid_key(fluid))).collect();
        let works = Works { kind, known, pours };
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
        let tanks = [(kind.takes, Access::Fill), (kind.gives, Access::Drain)];
        let tanks = tanks.into_iter().filter(|(accepts, _)| !accepts.is_empty());
        let tanks: Vec<_> =
            tanks.map(|(accepts, access)| Tank { capacity: TANK_MB, accepts, access }).collect();
        if !tanks.is_empty() {
            registrar.block_fluids(&block, tanks::declare(&tanks));
        }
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

/// Os tanques que a maquina tem, na ordem em que o mundo os guarda, e o que cabe em cada um.
fn tanks_of(kind: &Kind) -> impl Iterator<Item = (usize, &'static [&'static str])> {
    [(TAKES, kind.takes), (GIVES, kind.gives)].into_iter().filter(|(_, fluids)| !fluids.is_empty())
}

fn encode(kind: &Kind, machine: &Machine, data: &mut Compound) {
    let kept: Vec<_> = tanks_of(kind)
        .map(|(at, _)| (machine.tanks[at].fluid.unwrap_or_default(), machine.tanks[at].mb))
        .collect();
    if !kept.is_empty() {
        tanks::set(data, &kept);
    }
    power::encode(&machine.reserve, data);
    data.remove(&JOB.into());
    if let Some(job) = machine.job {
        data.insert(JOB.into(), Tag::String(job.recipe.id.into()));
    }
    data.insert(PROGRESS.into(), Tag::Int(machine.job.map_or(0, |job| job.progress)));
    data.insert(FAILURES.into(), Tag::Int(machine.failures));
    data.insert(WAIT.into(), Tag::Int(machine.wait));
}

fn decode(kind: &Kind, data: &Compound) -> Machine {
    let mut tanks = [Vat::default(); 2];
    for (saved, (at, fluids)) in tanks_of(kind).enumerate() {
        let there = tanks::fluid(data, saved);
        let fluid = fluids.iter().find(|fluid| there.as_deref() == Some(**fluid));
        tanks[at] = Vat::new(fluid.copied(), tanks::amount(data, saved));
    }
    Machine { tanks, ..decode_work(data) }
}

/// A energia e o trabalho, sem os tanques: o que o fio precisa saber de qualquer maquina.
pub fn decode_work(data: &Compound) -> Machine {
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
        tanks: Default::default(),
    }
}

fn circuit(data: &Compound) -> i32 {
    int(data, CIRCUIT).clamp(0, CIRCUITS)
}

struct Known {
    recipe: &'static Recipe,
    inputs: Vec<ItemKey>,
    /// O item que ela faz, e quantos. Liquido, nenhum.
    result: Option<(ItemKey, u32)>,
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

    /// O que fica no espaco de saida com o item que a receita faz. `None` se nao couber.
    fn added_to(&self, output: Option<&ItemStack>) -> Option<ItemStack> {
        let (result, made) = self.result?;
        let Some(output) = output else { return ItemStack::new(result, made) };
        let count = output.count() + made;
        let mut more = output.clone();
        let fits = output.item() == result && count <= STACK;
        (fits && more.set_count(count).is_ok()).then_some(more)
    }

    fn has_room(&self, output: Option<&ItemStack>) -> bool {
        self.result.is_none() || self.added_to(output).is_some()
    }
}

const STACK: u32 = 64;

struct Works {
    kind: &'static Kind,
    known: Vec<Known>,
    /// Os liquidos que ela entrega.
    pours: Vec<(&'static str, FluidKey)>,
}

/// De quantos em quantos ticks ela empurra o liquido que fez.
const PUSH_TICKS: i64 = 5;

impl Works {
    /// Passa o liquido feito aos vizinhos que o aceitarem, menos ao da frente.
    fn push(&self, host: &mut dyn ServerHost, pos: Pos, machine: &mut Machine) {
        let made = machine.tanks[GIVES];
        let pour = self.pours.iter().find(|(fluid, _)| made.fluid == Some(*fluid));
        let (Some((_, key)), Some(level)) = (pour, host.level(host.dimension())) else { return };
        if level.game_time(host).is_none_or(|now| now % PUSH_TICKS != 0) {
            return;
        }
        let ahead = front(&*host, level, pos);
        let sides = (0..SIDES.len()).filter(|side| Some(*side) != ahead);
        let left = tanks::push(host, level, pos, sides, *key, made.mb);
        machine.tanks[GIVES] = made.left(left);
    }

    /// Comeca a primeira receita que serve, e gasta as entradas dela.
    fn begin(&self, machine: &mut Machine, items: &mut [Option<ItemStack>], circuit: i32) {
        let Some((inputs, [output, ..])) = items.split_at_mut_checked(self.kind.inputs) else {
            return;
        };
        let ready = self.known.iter().find_map(|known| {
            let fits = known.recipe.answers(circuit)
                && known.recipe.flows(machine)
                && known.has_room(output.as_ref());
            fits.then(|| Some((known, known.takes(inputs)?)))?
        });
        let Some((known, taken)) = ready else { return };
        for (slot, count) in inputs.iter_mut().zip(taken).filter(|(_, count)| *count > 0) {
            *slot = slot.take().and_then(|stack| stack.shrink(count));
        }
        machine.start(known.recipe);
    }

    /// O que sai com este circuito e o que cada receita pede. Quando a peca so muda de forma, basta
    /// o que sai.
    fn offers(&self, host: &dyn ClientHost, circuit: i32) -> Vec<String> {
        let makes = line(host, "frg.machine.makes", &[]);
        let ready = self.kind.recipes.iter().filter(|recipe| recipe.answers(circuit));
        if self.kind.inputs == 1 && tanks_of(self.kind).next().is_none() {
            let made: Vec<_> = ready.map(|recipe| made_name(host, recipe.made)).collect();
            return made.chunks(3).map(|made| format!("{makes}: {}", made.join(", "))).collect();
        }
        ready
            .flat_map(|recipe| {
                let items = recipe.inputs.iter().map(|(item, count)| amount(host, item, *count));
                let liquid = recipe.liquid.map(|(fluid, mb)| volume(host, fluid, mb));
                let title = match recipe.made {
                    Made::Items(item, count) => amount(host, item, count),
                    Made::Liquid(fluid, mb) => volume(host, fluid, mb),
                };
                wrapped(&title, items.chain(liquid))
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
    tanks: [Vat; 2],
}

/// Os liquidos das maquinas, com a cor na tela.
const LIQUIDS: [(&str, u32); 4] = [
    (RUBBER, 0xFF2B_2B22),
    (LATEX, 0xFFF1_EDE0),
    (VULCANIZED, 0xFFC9_B98C),
    (PITCH, 0xFFC4_8A2C),
];

/// O numero de um liquido na tela. Zero e nenhum.
fn number_of(vat: Vat) -> i32 {
    let at = LIQUIDS.iter().position(|(fluid, _)| vat.fluid == Some(*fluid));
    at.map_or(0, |at| at as i32 + 1)
}

fn liquid_at(number: i32) -> Option<&'static (&'static str, u32)> {
    LIQUIDS.get(usize::try_from(number - 1).ok()?)
}

impl Shown {
    fn of(machine: &Machine, circuit: i32) -> Self {
        Self {
            progress: machine.job.map_or(0, |job| job.progress),
            ticks: machine.job.map_or(0, |job| job.recipe.ticks),
            stored: machine.reserve.stored,
            circuit,
            starved: machine.is_starved(),
            tanks: machine.tanks,
        }
    }

    fn to_data(self) -> Vec<i32> {
        let mut data =
            vec![self.progress, self.ticks, self.stored, self.circuit, self.starved.into()];
        data.extend(self.tanks.iter().flat_map(|vat| [number_of(*vat), vat.mb]));
        data
    }

    fn from_data(data: &[i32]) -> Self {
        let at = |index: usize| data.get(index).copied().unwrap_or(0);
        Self {
            progress: at(0),
            ticks: at(1),
            stored: at(2),
            circuit: at(3),
            starved: at(4) != 0,
            tanks: [5, 7].map(|index| {
                Vat::new(liquid_at(at(index)).map(|(fluid, _)| *fluid), at(index + 1))
            }),
        }
    }
}

#[mod_api::horizon_part]
impl BlockPart for Works {
    /// Balde na mao enche ou esvazia um tanque; com qualquer outra coisa, abre a tela.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        tanks_of(self.kind).next()?;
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
impl BlockEntityPart for Works {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let entity = &mut *event.entity;
        let circuit = circuit(&entity.nbt);
        let before = decode(self.kind, &entity.nbt);
        let mut machine = before;
        if machine.job.is_none() {
            self.begin(&mut machine, &mut entity.items, circuit);
        }
        if let Some(recipe) = machine.tick() {
            self.finish(recipe, &mut entity.items);
            // Emenda na proxima peca, sem apagar entre uma e outra.
            self.begin(&mut machine, &mut entity.items, circuit);
        }
        self.push(host, event.pos, &mut machine);
        let shown = Shown::of(&machine, circuit).to_data();
        if machine != before || shown != entity.data {
            encode(self.kind, &machine, &mut entity.nbt);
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
        } else if let Some(at) = layout.tanks.iter().position(|tank| {
            tank.is_some_and(|tank| tank.holds(event.at))
        }) {
            let Vat { fluid, mb } = shown.tanks[at];
            let values = [mb, TANK_MB];
            event.lines.push(match fluid {
                Some(fluid) => {
                    format!("{}: {}", named(host, fluid), line(host, "frg.gauge.tank", &values))
                }
                None => line(host, "frg.gauge.tank", &values),
            });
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
        for (tank, vat) in layout.tanks.iter().zip(shown.tanks) {
            let color = liquid_at(number_of(vat)).map_or(0, |(_, color)| *color);
            if let Some(tank) = tank {
                Gauge { color, ..*tank }.draw(draw, origin, vat.mb, TANK_MB);
            }
        }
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

/// Uma receita em poucas linhas: o que sai, dois pontos e o que ela pede. A montadora tem sete em um
/// circuito so, e a dica com uma linha para cada duas pecas passava do fim da tela.
fn wrapped(title: &str, asked: impl Iterator<Item = String>) -> Vec<String> {
    let mut lines = vec![format!("{title}:")];
    let mut asked = asked.peekable();
    while let Some(mut part) = asked.next() {
        if asked.peek().is_some() {
            part.push(',');
        }
        let line = lines.last_mut().expect("comeca com o titulo");
        if line.chars().count() + 1 + part.chars().count() > TIP_WIDTH {
            lines.push(format!("  {part}"));
        } else {
            line.push(' ');
            line.push_str(&part);
        }
    }
    lines
}

/// O nome de um item, que pode ser o de um bloco.
fn named(host: &dyn ClientHost, item: &str) -> String {
    let name = item.replace(':', ".");
    let known = ["item", "block"].map(|kind| host.translate(&format!("{kind}.{name}")));
    known.into_iter().flatten().next().unwrap_or(name)
}

fn made_name(host: &dyn ClientHost, made: Made) -> String {
    let (Made::Items(name, _) | Made::Liquid(name, _)) = made;
    named(host, name)
}

fn amount(host: &dyn ClientHost, item: &str, count: u32) -> String {
    format!("{count}x {}", named(host, item))
}

fn volume(host: &dyn ClientHost, fluid: &str, mb: i32) -> String {
    format!("{mb} mB {}", named(host, fluid))
}

/// Onde fica cada coisa na tela.
struct Layout {
    /// As entradas e, por ultimo, a saida.
    slots: Vec<[f32; 2]>,
    work: Gauge,
    /// O botao do circuito.
    dial: Gauge,
    /// O tanque do que ela gasta e o do que ela entrega, se houver.
    tanks: [Option<Gauge>; 2],
    /// O meio do espaco livre, onde vai o aviso.
    middle: f32,
}

impl Layout {
    fn of(kind: &Kind) -> Self {
        let work = Gauge { at: [67.0, 39.0], size: [42.0, 8.0], color: panel::WORK };
        let dial = Gauge { at: [80.0, 53.0], size: [16.0, 16.0], color: 0xFF2E_5E3A };
        let tank = |fluids: &[&str], x| {
            (!fluids.is_empty()).then_some(Gauge { at: [x, 17.0], size: [12.0, 52.0], color: 0 })
        };
        if kind.inputs == 1 {
            let tanks = [tank(kind.takes, 24.0), tank(kind.gives, 136.0)];
            let slots = vec![[44.0, 35.0], [116.0, 35.0]];
            return Self { slots, work, dial, tanks, middle: 88.0 };
        }
        let cell = |at: usize| [20.0 + 18.0 * (at % 3) as f32, 17.0 + 18.0 * (at / 3) as f32];
        Self {
            slots: (0..kind.inputs).map(cell).chain([[118.0, 35.0]]).collect(),
            work: Gauge { at: [79.0, 39.0], size: [34.0, 8.0], ..work },
            dial: Gauge { at: [88.0, 53.0], ..dial },
            tanks: [tank(kind.takes, 5.0), tank(kind.gives, 138.0)],
            middle: 112.0,
        }
    }
}

const RESERVE: Gauge = Gauge { at: [152.0, 17.0], size: [12.0, 52.0], color: panel::ENERGY };
const STARVED_Y: f32 = 20.0;
/// Letras em uma linha da dica. Na menor tela que o jogo escolhe sozinho cabem perto de 80.
const TIP_WIDTH: usize = 72;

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
            tanks: Default::default(),
        };
        let mut data = Compound::new();
        encode(&KINDS[0], &machine, &mut data);
        assert_eq!(decode(&KINDS[0], &data), machine);
        data.insert(PROGRESS.into(), Tag::Int(900));
        assert_eq!(decode(&KINDS[0], &data).job.unwrap().progress, 62);
        data.insert(JOB.into(), Tag::String("frg:gone".into()));
        assert_eq!(decode(&KINDS[0], &data).job, None);
        encode(&KINDS[0], &Machine::default(), &mut data);
        assert_eq!(decode(&KINDS[0], &data), Machine::default());
    }

    #[test]
    fn a_long_recipe_wraps_and_a_short_one_stays_on_a_line() {
        let parts = |count: usize| std::iter::repeat_n("2x Tin Cable".to_owned(), count);
        assert_eq!(wrapped("1x Motor", parts(2)), ["1x Motor: 2x Tin Cable, 2x Tin Cable"]);
        let long = wrapped("1x Motor", parts(9));
        assert_eq!(long.len(), 2);
        assert!(long.iter().all(|line| line.len() <= TIP_WIDTH), "{long:?}");
        assert!(long[1].starts_with("  2x") && !long[1].ends_with(','));
    }

    #[test]
    fn each_machine_keeps_its_tanks_apart() {
        for kind in &KINDS {
            let vat = |fluids: &[&'static str], mb| Vat::new(fluids.first().copied(), mb);
            let tanks = [vat(kind.takes, 700), vat(kind.gives, 90)];
            let machine = Machine { tanks, ..Machine::default() };
            let mut data = Compound::new();
            encode(kind, &machine, &mut data);
            assert_eq!(decode(kind, &data), machine, "{}", kind.name);
            for fluid in kind.takes.iter().chain(kind.gives) {
                assert!(LIQUIDS.iter().any(|(known, _)| known == fluid), "{fluid}");
            }
        }
        // Um liquido que a maquina nao usa some, em vez de travar o tanque.
        let mut data = Compound::new();
        tanks::set(&mut data, &[("frg:creosote", 500)]);
        assert_eq!(decode(&KINDS[2], &data), Machine::default());
    }

    #[test]
    fn what_the_screen_shows_survives_the_menu() {
        let tanks = [Vat::new(Some(LATEX), 1_250), Vat::new(Some(RUBBER), 144)];
        let shown =
            Shown { progress: 3, ticks: 63, stored: 2_048, circuit: 32, starved: true, tanks };
        assert_eq!(Shown::from_data(&shown.to_data()), shown);
        assert_eq!(Shown::from_data(&[]), Shown::default());
    }

    #[test]
    fn nothing_on_the_screen_overlaps() {
        for kind in &KINDS {
            assert!([1, LARGE].contains(&kind.inputs), "{} nao tem menu", kind.name);
            let layout = Layout::of(kind);
            let gauges = [layout.work, RESERVE, layout.dial];
            let gauges = gauges.iter().chain(layout.tanks.iter().flatten());
            let boxes: Vec<_> = gauges.map(Gauge::bounds).collect();
            // O aviso corre acima da barra.
            let warning = [layout.middle - 35.0, STARVED_Y, 70.0, 9.0];
            panel::assert_apart(&layout.slots, &[&boxes[..], &[warning]].concat());
        }
    }
}
