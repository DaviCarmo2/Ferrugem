// SPDX-License-Identifier: LGPL-3.0-only
// Origem: GregTech CEu Modern, https://github.com/GregTechCEu/GregTech-Modern
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! O alto-forno eletrico no mundo: o controlador trabalha enquanto a estrutura esta inteira, com a
//! energia e os itens das portas dela.

use mod_api::{
    BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent, BlockKey,
    BlockPart, ClientHost, Compound, Host, HostTransaction, InteractionResult, ItemKey, ItemPlace,
    ItemResource, ItemStack, LevelRef, MenuContainer, MenuPart, MenuSlotRulesEvent, ModContainer,
    ParticleKey, ParticleOptions, PlayerRef, RandomSource, Registrar, Screen, ScreenDrawEvent,
    ScreenEvent, ScreenTooltipEvent, ServerHost, SoundSource, Tag, Text, UseItemOnEvent,
    UseWithoutItemEvent,
};

use crate::blocks::Blocks;
use crate::electric::{Known, decode_work, encode_work, is_push_time, pass_on, spend};
use crate::hearth::LIT;
use crate::panel::{self, Gauge, line};
use crate::player::say;
use crate::pottery::int;
use crate::power::{self, front};
use crate::sim::electric::{Machine, Recipe};
use crate::sim::electric_blast::{
    Asked, BLASTED, BUS_SLOTS, Cell, FLOORS, Flaw, HATCH_AMPS, HATCH_CAPACITY, HATCHES, HEAT, Port,
    Ports, REPAIRS, SOUND, WEAR_ODDS, WEAR_TICKS, inspect, place, unfixed,
};
use crate::sim::grid::{Pos, SIDES};
use crate::sim::power::{LV, Tier};
use crate::world::{above, block_at, load, show, store, store_items};

const NAME: &str = "electric_blast_furnace";
const MENU: &str = "frg:electric_blast_furnace";
const ENERGY: &str = "lv_energy_hatch";
const MAINTENANCE: &str = "maintenance_hatch";
/// A porta de entrada e a de saida, com o menu de cada uma.
const BUSES: [(&str, &str); 2] =
    [("lv_input_bus", "frg:input_bus"), ("lv_output_bus", "frg:output_bus")];

/// A falha da ultima conferencia, em numero. Zero com a estrutura inteira.
const FLAW: &str = "Flaw";
/// Falta conferir pela primeira vez.
const UNSEEN: i32 = -1;
/// Os consertos que faltam, um bit para cada, e se algo tampa o abafador.
const BROKEN: &str = "Broken";
const COVERED: &str = "Covered";
/// Em que casas estao as portas de energia, uma em cada seis bits.
const HATCHES_AT: &str = "Hatches";
/// Ticks de trabalho desde a ultima vez que algo podia quebrar.
const WORKED: &str = "Worked";
/// Na porta de manutencao, os consertos feitos.
const FIXED: &str = "Fixed";
/// De quantos em quantos ticks a estrutura e conferida, e o forno parado procura trabalho.
const CHECK_TICKS: i64 = 20;
const SMOKE_TICKS: i64 = 5;

pub fn register(registrar: &mut dyn Registrar, blocks: Blocks) {
    let furnace = Furnace {
        blocks,
        casing: registrar.block_key("frg:heatproof_machine_casing"),
        coil: registrar.block_key("frg:cupronickel_coil"),
        muffler: registrar.block_key("frg:lv_muffler_hatch"),
        smoke: registrar.particle_key("minecraft:large_smoke"),
        known: Known::of(registrar, BLASTED.iter()),
    };
    let kind = registrar.block_entity_type(NAME).blocks(&[NAME]).build();
    registrar.block_entity_part(&kind, furnace).expect("tipo de block entity proprio");
    let block = registrar.block_key(&format!("frg:{NAME}"));
    // Todo menu precisa de um espaco. O do controlador fica escondido e nao aceita nada.
    let container = ModContainer { slots: 1, menu: Some(MENU.into()), ..ModContainer::default() };
    registrar.block_container(&block, container);
    registrar.menu_part(MENU, Closed);

    let kind = registrar.block_entity_type(ENERGY).blocks(&[ENERGY]).build();
    registrar.block_entity_part(&kind, Quiet).expect("tipo de block entity proprio");
    let facts = vec![
        ("frg.energy_hatch.input", vec![LV, HATCH_AMPS]),
        ("frg.energy_hatch.capacity", vec![HATCH_CAPACITY]),
    ];
    panel::describe(registrar, &format!("frg:{ENERGY}"), facts);

    for (port, (name, menu)) in [Port::Input, Port::Output].into_iter().zip(BUSES) {
        let kind = registrar.block_entity_type(name).blocks(&[name]).build();
        let bus = Bus { gives: port == Port::Output };
        registrar.block_entity_part(&kind, bus).expect("tipo de block entity proprio");
        let block = registrar.block_key(&format!("frg:{name}"));
        let all = || (0..BUS_SLOTS).collect::<Vec<_>>();
        let takes = port == Port::Input;
        registrar.block_container(
            &block,
            ModContainer {
                slots: BUS_SLOTS,
                faces: std::array::from_fn(|_| all()),
                inputs: if takes { all() } else { vec![] },
                outputs: if takes { vec![] } else { all() },
                menu: Some(menu.into()),
            },
        );
        if takes {
            registrar.menu_part(menu, Open);
        } else {
            registrar.menu_part(menu, Closed);
        }
    }

    let kind = registrar.block_entity_type(MAINTENANCE).blocks(&[MAINTENANCE]).build();
    let hatch = Maintenance { tools: REPAIRS.map(|tool| registrar.item_key(tool)) };
    registrar.block_entity_part(&kind, hatch).expect("tipo de block entity proprio");
    let facts = vec![("frg.maintenance.hint", vec![])];
    panel::describe(registrar, &format!("frg:{MAINTENANCE}"), facts);
    let facts = vec![("frg.muffler.hint", vec![])];
    panel::describe(registrar, "frg:lv_muffler_hatch", facts);
    let facts = vec![
        ("frg.blast.shape.shell", vec![]),
        ("frg.blast.shape.coils", vec![]),
        ("frg.blast.shape.ports", vec![HATCHES as i32]),
    ];
    panel::describe(registrar, &format!("frg:{NAME}"), facts);
}

/// O que o controlador guarda alem do trabalho.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct State {
    flaw: i32,
    broken: i32,
    covered: bool,
    hatches: i32,
    worked: i32,
}

impl State {
    fn encode(&self, data: &mut Compound) {
        for (name, value) in [
            (FLAW, self.flaw),
            (BROKEN, self.broken),
            (COVERED, self.covered.into()),
            (HATCHES_AT, self.hatches),
            (WORKED, self.worked),
        ] {
            data.insert(name.into(), Tag::Int(value));
        }
    }

    fn decode(data: &Compound) -> Self {
        let is_new = !data.contains_key(&FLAW.into());
        Self {
            flaw: if is_new { UNSEEN } else { int(data, FLAW) },
            broken: int(data, BROKEN) & SOUND,
            covered: int(data, COVERED) != 0,
            hatches: int(data, HATCHES_AT),
            worked: int(data, WORKED).clamp(0, WEAR_TICKS),
        }
    }

    fn is_ready(&self) -> bool {
        self.flaw == 0 && self.broken == 0 && !self.covered
    }
}

/// Junta as casas das portas de energia em um numero. Uma casa vai de 1 a 36; zero e nenhuma.
fn packed(cells: impl Iterator<Item = i32>) -> i32 {
    cells.take(HATCHES).enumerate().map(|(at, cell)| (cell + 1) << (6 * at)).sum()
}

fn unpacked(saved: i32) -> impl Iterator<Item = [i32; 2]> {
    let cells = (0..HATCHES).map(move |at| ((saved >> (6 * at)) & 63) - 1);
    cells.filter(|cell| (0..FLOORS * 9).contains(cell)).map(|cell| [cell / 9, cell % 9])
}

/// Tira `spent` das reservas, da primeira para a ultima, e devolve o que sobra em cada uma.
fn drawn(stored: &[i32], mut spent: i32) -> Vec<i32> {
    let left = stored.iter().map(|stored| {
        let taken = spent.min(*stored);
        spent -= taken;
        stored - taken
    });
    left.collect()
}

struct Furnace {
    blocks: Blocks,
    casing: BlockKey,
    coil: BlockKey,
    muffler: BlockKey,
    smoke: ParticleKey,
    known: Vec<Known>,
}

/// Os itens de uma porta, com o lugar dela.
type Shelf = (Pos, Vec<Option<ItemStack>>);

fn shelf(host: &dyn Host, level: LevelRef, pos: Pos) -> Option<Shelf> {
    let entity = host.block_entity(level, pos)?;
    let items = (0..BUS_SLOTS as u32).map(|slot| entity.item_slot(host, slot).ok());
    Some((pos, items.collect::<Option<_>>()?))
}

fn put_back(host: &mut dyn ServerHost, level: LevelRef, (pos, items): &Shelf) -> Option<()> {
    let data = load(&*host, level, *pos)?;
    store_items(host, level, *pos, data, items)
}

impl Furnace {
    fn cell(&self, block: BlockKey) -> Cell {
        let ports = [
            (self.blocks.energy_hatch, Port::Energy),
            (self.blocks.buses[0], Port::Input),
            (self.blocks.buses[1], Port::Output),
            (self.blocks.maintenance_hatch, Port::Maintenance),
        ];
        if let Some((_, port)) = ports.iter().find(|(known, _)| *known == block) {
            return Cell::Port(*port);
        }
        if block == self.casing {
            Cell::Casing
        } else if block == self.coil {
            Cell::Coil
        } else if block == self.muffler {
            Cell::Muffler
        } else if [self.blocks.air, self.blocks.cave_air].contains(&block) {
            Cell::Air
        } else {
            Cell::Other
        }
    }

    /// Confere a estrutura e as portas e guarda o que achou. `None` com parte dela fora do alcance.
    fn look(
        &self,
        host: &dyn Host,
        level: LevelRef,
        pos: Pos,
        state: &mut State,
    ) -> Option<Option<Ports>> {
        let out = SIDES[front(host, level, pos)?];
        let found = inspect(pos, out, |at| Some(self.cell(block_at(host, level, at)?)))?;
        let ports = match found {
            Ok(ports) => ports,
            Err(flaw) => {
                *state = State { flaw: flaw.code(), broken: 0, covered: false, ..*state };
                return Some(None);
            }
        };
        let chimney = above(place(pos, out, FLOORS - 1, 4));
        let fixed = ports
            .of(Port::Maintenance)
            .next()
            .and_then(|hatch| load(host, level, hatch))
            .map_or(0, |data| int(&data, FIXED));
        let energy: Vec<_> = ports.of(Port::Energy).collect();
        let is_energy = |cell: &i32| energy.contains(&place(pos, out, cell / 9, cell % 9));
        *state = State {
            flaw: 0,
            broken: SOUND & !fixed,
            covered: self.cell(block_at(host, level, chimney)?) != Cell::Air,
            hatches: packed((0..FLOORS * 9).filter(is_energy)),
            ..*state
        };
        Some(Some(ports))
    }

    /// As portas de energia, com os dados de cada uma.
    fn hatches(
        &self,
        host: &dyn Host,
        level: LevelRef,
        pos: Pos,
        state: &State,
    ) -> Vec<(Pos, Compound)> {
        let Some(side) = front(host, level, pos) else { return Vec::new() };
        let hatch = Some(self.blocks.energy_hatch);
        let cells = unpacked(state.hatches);
        let cells = cells.map(|[floor, spot]| place(pos, SIDES[side], floor, spot));
        let hatches = cells.filter(|at| block_at(host, level, *at) == hatch);
        hatches.filter_map(|at| Some((at, load(host, level, at)?))).collect()
    }

    /// Comeca a primeira receita que serve, com os itens de todas as portas de entrada.
    fn begin(
        &self,
        host: &mut dyn ServerHost,
        level: LevelRef,
        ports: &Ports,
        machine: &mut Machine,
    ) {
        let shelves = |port| -> Vec<Shelf> {
            ports.of(port).filter_map(|at| shelf(&*host, level, at)).collect()
        };
        let (mut inputs, outputs) = (shelves(Port::Input), shelves(Port::Output));
        let items: Vec<_> = inputs.iter().flat_map(|(_, items)| items.clone()).collect();
        let ready = self.known.iter().find_map(|known| {
            let mut slots = outputs.iter().flat_map(|(_, items)| items);
            let taken = known.takes(&items)?;
            slots.any(|slot| known.has_room(slot.as_ref())).then_some((known, taken))
        });
        let Some((known, taken)) = ready else { return };
        for (shelf, taken) in inputs.iter_mut().zip(taken.chunks(BUS_SLOTS)) {
            if taken.iter().any(|count| *count > 0) {
                spend(&mut shelf.1, taken.to_vec());
                if put_back(host, level, shelf).is_none() {
                    return;
                }
            }
        }
        machine.start(known.recipe);
    }

    /// Poe o que ela fez no primeiro espaco de saida em que couber.
    fn finish(&self, host: &mut dyn ServerHost, level: LevelRef, ports: &Ports, recipe: &Recipe) {
        let Some(known) = self.known.iter().find(|known| known.recipe == recipe) else { return };
        let outputs: Vec<Pos> = ports.of(Port::Output).collect();
        for at in outputs {
            let Some(mut shelf) = shelf(&*host, level, at) else { continue };
            let slot = shelf.1.iter_mut().find_map(|slot| {
                let more = known.added_to(slot.as_ref())?;
                Some((slot, more))
            });
            if let Some((slot, more)) = slot {
                *slot = Some(more);
                put_back(host, level, &shelf);
                return;
            }
        }
    }

    /// Um tick de trabalho, com a energia das portas. Devolve a receita que terminou, e deixa em
    /// `machine` a energia que sobrou nelas.
    fn work(
        &self,
        host: &mut dyn ServerHost,
        level: LevelRef,
        pos: Pos,
        state: &State,
        machine: &mut Machine,
    ) -> Option<&'static Recipe> {
        let mut hatches = self.hatches(&*host, level, pos, state);
        let stored: Vec<_> =
            hatches.iter().map(|(_, data)| power::decode(data, Tier::Low).stored).collect();
        let full = stored.iter().sum();
        machine.reserve.stored = full;
        let done = machine.tick();
        let spent = full - machine.reserve.stored;
        let left = drawn(&stored, spent);
        for (((at, data), had), left) in hatches.iter_mut().zip(stored).zip(left) {
            if left != had {
                let mut reserve = power::decode(data, Tier::Low);
                reserve.stored = left;
                power::encode(&reserve, data);
                store(host, level, *at, std::mem::take(data));
            }
        }
        done
    }

    /// De mil em mil ticks de trabalho, algo pode quebrar.
    fn wear(&self, host: &mut dyn ServerHost, level: LevelRef, ports: &Ports) {
        let rolled = level.with_random(host, |random| {
            let breaks = random.next_int_bound(WEAR_ODDS) == Ok(0);
            breaks.then(|| random.next_int_bound(REPAIRS.len() as i32))
        });
        let Some(Some(Ok(problem))) = rolled else { return };
        let Some(hatch) = ports.of(Port::Maintenance).next() else { return };
        let Some(mut data) = load(&*host, level, hatch) else { return };
        let fixed = int(&data, FIXED) & !(1 << problem);
        data.insert(FIXED.into(), Tag::Int(fixed));
        if store(host, level, hatch, data) {
            show(host, level, hatch, LIT, "false");
        }
    }

    /// A fumaca que sai do abafador, e o som do fogo.
    fn puff(&self, host: &mut dyn ServerHost, level: LevelRef, pos: Pos, now: i64) {
        let Some(side) = front(&*host, level, pos) else { return };
        let top = above(place(pos, SIDES[side], FLOORS - 1, 4));
        let at = [0, 1, 2].map(|axis| f64::from(top[axis]) + if axis == 1 { 0.2 } else { 0.5 });
        let smoke = ParticleOptions::simple(self.smoke);
        let _ = level.send_particles(host, &smoke, None, at, [0.15, 0.1, 0.15], 0.02, 2);
        if now % 40 == 0 {
            let at = pos.map(|axis| f64::from(axis) + 0.5);
            let sound = "minecraft:block.blastfurnace.fire_crackle";
            let _ = level.play_sound(host, sound, at, SoundSource::Blocks, 1.0, 1.0);
        }
    }
}

/// O que a tela mostra: progresso, prazo, energia, falha, consertos, abafador, falta de energia.
fn shown(machine: &Machine, state: &State) -> Vec<i32> {
    let job = machine.job.map_or([0, 0], |job| [job.progress, job.recipe.ticks]);
    let starved = machine.job.is_some() && machine.is_starved();
    let energy = machine.reserve.stored;
    vec![job[0], job[1], energy, state.flaw, state.broken, state.covered.into(), starved.into()]
}

#[mod_api::horizon_part]
impl BlockPart for Furnace {}

#[mod_api::horizon_part]
impl BlockEntityPart for Furnace {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let Some(level) = host.level(host.dimension()) else { return };
        let Some(now) = level.game_time(host) else { return };
        let (pos, entity) = (event.pos, &mut *event.entity);
        let before = (decode_work(&entity.nbt, Tier::Low), State::decode(&entity.nbt));
        let (mut machine, mut state) = before;
        let is_time = now % CHECK_TICKS == 0 || state.flaw == UNSEEN;
        let mut ports = None;
        if is_time {
            // Com parte dela fora do alcance, o forno espera como esta.
            let Some(found) = self.look(&*host, level, pos, &mut state) else { return };
            ports = found;
        }
        if state.flaw != 0 {
            // Aberto, o que estava derretendo se perde, como na referencia.
            machine.job = None;
        }
        if machine.job.is_none()
            && state.is_ready()
            && let Some(ports) = &ports
        {
            self.begin(host, level, ports, &mut machine);
        }
        let was_working = machine.job.is_some() && !machine.is_starved();
        if let Some(recipe) = self.work(host, level, pos, &state, &mut machine)
            && let Some(Some(ports)) = self.look(&*host, level, pos, &mut state)
        {
            self.finish(host, level, &ports, recipe);
            // Emenda no proximo, sem apagar entre um e outro.
            if state.is_ready() {
                self.begin(host, level, &ports, &mut machine);
            }
        }
        let works = machine.job.is_some() && !machine.is_starved();
        if was_working {
            state.worked += 1;
        }
        if state.worked >= WEAR_TICKS
            && let Some(ports) = &ports
        {
            state.worked = 0;
            self.wear(host, level, ports);
        }
        let shown = shown(&machine, &state);
        if (machine, state) != before || shown != entity.data {
            encode_work(&machine, &mut entity.nbt);
            state.encode(&mut entity.nbt);
            entity.data = shown;
            *event.reply = BlockEntityTickReply::Changed;
        }
        let worked = before.0.job.is_some() && !before.0.is_starved();
        if works != worked {
            show(host, level, pos, LIT, if works { "true" } else { "false" });
        }
        if works && now % SMOKE_TICKS == 0 {
            self.puff(host, level, pos, now);
        }
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(panel::screen(&[None]))
    }

    fn screen_tooltip(&self, host: &dyn ClientHost, event: &mut ScreenTooltipEvent<'_>) {
        let at = |index: usize| event.data.get(index).copied().unwrap_or(0);
        if POWER.holds(event.at) {
            event.lines.push(line(host, "frg.gauge.energy", &[at(2), FULL]));
        } else if WORK.holds(event.at) && at(1) > 0 {
            event.lines.push(line(host, "frg.machine.progress", &[100 * at(0) / at(1)]));
        }
    }

    fn screen_draw(&self, host: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        let at = |index: usize| event.data.get(index).copied().unwrap_or(0);
        POWER.draw(event.draw, event.origin, at(2), FULL);
        WORK.draw(event.draw, event.origin, at(0), at(1));
        let (text, color) = status(host, event.data);
        panel::paragraph(event.draw, event.origin, &text, STATUS_AT, STATUS_WIDTH, color);
    }
}

const FULL: i32 = HATCHES as i32 * HATCH_CAPACITY;
const POWER: Gauge = Gauge { at: [8.0, 17.0], size: [12.0, 52.0], color: panel::ENERGY };
const WORK: Gauge = Gauge { at: [26.0, 61.0], size: [142.0, 8.0], color: panel::HEAT };
const STATUS_AT: [f32; 2] = [26.0, 18.0];
const STATUS_WIDTH: f32 = 142.0;

/// O que a tela diz: a primeira coisa que impede o trabalho, ou a que calor ele esta.
fn status(host: &dyn ClientHost, data: &[i32]) -> (String, u32) {
    let at = |index: usize| data.get(index).copied().unwrap_or(0);
    let warning = |text| (text, panel::WARNING);
    if at(3) == UNSEEN || data.is_empty() {
        return (String::new(), panel::WARNING);
    }
    if let Some(flaw) = Flaw::of(at(3)) {
        return warning(explain(host, flaw));
    }
    if at(4) != 0 {
        let tools: Vec<_> = unfixed(SOUND & !at(4))
            .map(|tool| line(host, &format!("frg.maintenance.tool.{tool}"), &[]))
            .collect();
        let text = line(host, "frg.blast.maintenance", &[]);
        return warning(format!("{text} {}", tools.join(", ")));
    }
    if at(5) != 0 {
        return warning(line(host, "frg.blast.covered", &[]));
    }
    if at(6) != 0 {
        return warning(line(host, "frg.machine.starved", &[]));
    }
    let key = if at(1) > 0 { "frg.blast.working" } else { "frg.blast.ready" };
    (line(host, key, &[HEAT]), panel::WORK)
}

fn explain(host: &dyn ClientHost, flaw: Flaw) -> String {
    let port_name = |port: Port| {
        let name = match port {
            Port::Energy => "energy",
            Port::Input => "input",
            Port::Output => "output",
            Port::Maintenance => "maintenance",
        };
        line(host, &format!("frg.blast.port.{name}"), &[])
    };
    match flaw {
        Flaw::Place { asked, floor, spot } => {
            let name = match asked {
                Asked::Shell => "shell",
                Asked::Coil => "coil",
                Asked::Air => "air",
                Asked::Muffler => "muffler",
            };
            let spot = line(host, &format!("frg.blast.spot.{spot}"), &[]);
            let asked = line(host, &format!("frg.blast.asked.{name}"), &[]);
            let text = line(host, "frg.blast.place", &[floor + 1]);
            text.replacen("%s", &spot, 1).replacen("%s", &asked, 1)
        }
        Flaw::TooFew(port) => {
            line(host, "frg.blast.too_few", &[]).replacen("%s", &port_name(port), 1)
        }
        Flaw::TooMany(port) => {
            line(host, "frg.blast.too_many", &[]).replacen("%s", &port_name(port), 1)
        }
        Flaw::FewCasings => line(host, "frg.blast.few_casings", &[]),
    }
}

/// Um menu em que nada entra.
struct Closed;

#[mod_api::horizon_part]
impl MenuPart for Closed {
    fn menu_slot_rules(&self, _: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        event.may_place &= event.container != MenuContainer::Main;
    }
}

struct Open;

#[mod_api::horizon_part]
impl MenuPart for Open {}

/// A porta de energia: so guarda o que o fio traz e o controlador gasta.
struct Quiet;

#[mod_api::horizon_part]
impl BlockPart for Quiet {}

#[mod_api::horizon_part]
impl BlockEntityPart for Quiet {}

/// Uma porta de itens. A de saida passa o que tem ao que houver na frente dela.
struct Bus {
    gives: bool,
}

const BUS_AT: [[f32; 2]; BUS_SLOTS] = [[71.0, 26.0], [89.0, 26.0], [71.0, 44.0], [89.0, 44.0]];

#[mod_api::horizon_part]
impl BlockPart for Bus {}

#[mod_api::horizon_part]
impl BlockEntityPart for Bus {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = self.gives;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let items = &mut event.entity.items;
        let Some(level) = host.level(host.dimension()) else { return };
        if items.iter().all(Option::is_none) || !is_push_time(host, level) {
            return;
        }
        let Some(side) = front(&*host, level, event.pos) else { return };
        let count =
            |items: &[Option<ItemStack>]| items.iter().flatten().map(ItemStack::count).sum::<u32>();
        let before = count(items);
        for slot in items.iter_mut() {
            pass_on(host, level, event.pos, side, slot);
        }
        if count(items) != before {
            *event.reply = BlockEntityTickReply::Changed;
        }
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(panel::labelled(&BUS_AT.map(Some)))
    }

    fn screen_draw(&self, host: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        let (name, _) = BUSES[usize::from(self.gives)];
        panel::labels(host, event.draw, event.origin, name);
    }
}

/// A porta de manutencao. Nova, ela tem os seis problemas, e um clique com as ferramentas no
/// inventario conserta o que elas servirem.
struct Maintenance {
    tools: [ItemKey; REPAIRS.len()],
}

/// Espacos do inventario do jogador, com a barra.
const POCKETS: i32 = 36;

impl Maintenance {
    fn mend(
        &self,
        host: &mut dyn ServerHost,
        player: PlayerRef,
        pos: Pos,
    ) -> Option<InteractionResult> {
        let level = player.level(host)?;
        let mut data = load(&*host, level, pos)?;
        let before = int(&data, FIXED) & SOUND;
        let is_free = player.has_infinite_materials(host) == Some(true);
        let mut fixed = if is_free { SOUND } else { before };
        for problem in unfixed(fixed) {
            if wear_from_pockets(host, player, self.tools[problem]) {
                fixed |= 1 << problem;
            }
        }
        if fixed != before {
            data.insert(FIXED.into(), Tag::Int(fixed));
            if !store(host, level, pos, data) {
                return Some(InteractionResult::Fail);
            }
            let at = pos.map(|axis| f64::from(axis) + 0.5);
            let sound = "minecraft:block.anvil.use";
            let _ = level.play_sound(host, sound, at, SoundSource::Blocks, 0.5, 1.4);
        }
        show(host, level, pos, LIT, if fixed == SOUND { "true" } else { "false" });
        let missing: Vec<_> = unfixed(fixed)
            .map(|tool| Text::translate(format!("frg.maintenance.tool.{tool}"), vec![]))
            .collect();
        let text = if missing.is_empty() {
            Text::translate("frg.maintenance.sound", vec![])
        } else {
            Text::translate(format!("frg.maintenance.missing.{}", missing.len()), missing)
        };
        say(host, player, text);
        Some(InteractionResult::SuccessServer)
    }
}

/// Gasta um ponto da primeira ferramenta destas no inventario. Diz se havia uma.
fn wear_from_pockets(host: &mut dyn ServerHost, player: PlayerRef, tool: ItemKey) -> bool {
    let most = host.max_damage(tool).unwrap_or(0);
    for slot in 0..POCKETS {
        let pocket = ItemPlace::PlayerSlot { player: player.uuid(), slot };
        let Some(stack) = pocket.stack(host).filter(|stack| stack.item() == tool) else { continue };
        let worn = stack.damage() + 1;
        let done = host.transaction(|host, tx| {
            let done = if worn >= most {
                pocket.extract(host, tx, &ItemResource::of(&stack), 1) == 1
            } else {
                pocket.edit(host, tx, |stack| stack.set_damage(worn))
            };
            if done { Ok::<_, ()>(()) } else { Err(()) }
        });
        if done.is_ok() {
            return true;
        }
    }
    false
}

#[mod_api::horizon_part]
impl BlockPart for Maintenance {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        event.click.stack?;
        let player = host.player(event.click.player)?;
        self.mend(host, player, event.click.pos)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        self.mend(host, player, event.click.pos)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Maintenance {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_controller_survives_a_round_trip_and_damaged_data() {
        assert_eq!(State::decode(&Compound::new()).flaw, UNSEEN);
        let state = State { flaw: 0, broken: 5, covered: true, hatches: 777, worked: 12 };
        let mut data = Compound::new();
        state.encode(&mut data);
        assert_eq!(State::decode(&data), state);
        assert!(!state.is_ready());
        assert!(State { broken: 0, covered: false, ..state }.is_ready());
        data.insert(WORKED.into(), Tag::Int(-4));
        data.insert(BROKEN.into(), Tag::Int(-1));
        let damaged = State::decode(&data);
        assert_eq!((damaged.worked, damaged.broken), (0, SOUND));
    }

    #[test]
    fn the_energy_hatches_fit_in_one_number() {
        let cells = |saved| unpacked(saved).collect::<Vec<_>>();
        assert_eq!(cells(packed([0, 35].into_iter())), [[0, 0], [3, 8]]);
        assert_eq!(cells(packed([13].into_iter())), [[1, 4]]);
        assert!(cells(0).is_empty() && cells(-1).is_empty());
    }

    #[test]
    fn the_hatches_are_drawn_one_after_the_other() {
        assert_eq!(drawn(&[60, 80], 100), [0, 40]);
        assert_eq!(drawn(&[1_024, 1_024], 100), [924, 1_024]);
        assert_eq!(drawn(&[10], 0), [10]);
        assert!(drawn(&[], 100).is_empty());
    }

    #[test]
    fn nothing_on_the_screens_overlaps() {
        // Quatro linhas de texto.
        let text = [STATUS_AT[0], STATUS_AT[1], STATUS_WIDTH, 4.0 * panel::LINE];
        panel::assert_apart(&[], &[POWER.bounds(), WORK.bounds(), text]);
        panel::assert_apart(&BUS_AT, &[]);
    }
}
