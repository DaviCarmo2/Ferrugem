// SPDX-License-Identifier: LGPL-3.0-only
// Origem: GregTech CEu Modern, https://github.com/GregTechCEu/GregTech-Modern
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! As maquinas eletricas no mundo, uma para cada item de [`KINDS`]. A tela e as regras sao as
//! mesmas; muda quantos espacos e tanques cada uma tem e o que ela faz. O que ela fez sai pelo lado
//! que a chave de boca escolher.

use std::collections::HashSet;
use std::convert::Infallible;

use mod_api::{
    BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent, BlockPart,
    CanPlaceItemEvent, ClientHost, Compound, Direction, FluidKey, Host, HostTransaction, ITEMS,
    InteractionResult, ItemKey, ItemResource, ItemStack, LevelRef, MenuButtonEvent, MenuContainer,
    MenuPart, MenuSlotRulesEvent, ModContainer, RandomSource, Registrar, Screen, ScreenClickEvent,
    ScreenDrawEvent, ScreenEvent, ScreenTooltipEvent, ServerHost, SoundSource, Tag, Text,
    UseItemOnEvent, fluid_util,
};

use crate::crafting::WRENCH;
use crate::hearth::LIT;
use crate::panel::{self, Gauge, line};
use crate::player::{say, wear};
use crate::pottery::int;
use crate::power::{self, NAMES, front, side_of};
use crate::sim::barrel::{LIMEWATER, WATER};
use crate::sim::chemistry::{
    BAKELITE, FORMALDEHYDE, HYDROGEN, METHANE, OXYGEN, PHENOL, PHENOLIC_RESIN,
};
use crate::sim::coke_oven::CREOSOTE;
use crate::sim::electric::{
    ALWAYS, Accepts, CIRCUITS, Flow, GIVES, Job, KINDS, Kind, MOLTEN_GLASS, Machine, Made, RUBBER,
    Recipe, TANKS, TIN_ALLOY, Vat, recipe_by_id,
};
use crate::sim::grid::{Pos, SIDES, beside, pointed};
use crate::sim::pot::{LYE, VULCANIZED};
use crate::sim::power::{Reserve, Tier};
use crate::sim::press::GLUE;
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
/// Joga fora o que ha em um tanque: este numero e o lugar dele.
const DISCARD: i32 = 2;

pub fn register(registrar: &mut dyn Registrar) {
    for kind in &KINDS {
        let known = Known::of(registrar, kind.recipes());
        let pours = kind.gives.iter().copied().flatten();
        let pours = pours.map(|fluid| (*fluid, registrar.fluid_key(fluid))).collect();
        let works = Works { kind, known, pours, wrench: registrar.item_key(WRENCH) };
        let entity = registrar.block_entity_type(kind.name).blocks(&[kind.name]).build();
        registrar.block_entity_part(&entity, works).expect("tipo de block entity proprio");
        let name = format!("frg:{}", kind.name);
        let block = registrar.block_key(&name);
        registrar.block_container(
            &block,
            ModContainer {
                slots: kind.inputs + kind.outputs,
                faces: std::array::from_fn(|_| (0..kind.inputs + kind.outputs).collect()),
                inputs: (0..kind.inputs).collect(),
                outputs: (kind.inputs..kind.inputs + kind.outputs).collect(),
                menu: Some(menu(kind).into()),
            },
        );
        let tank = |(at, accepts)| {
            let access = if at < GIVES { Access::Fill } else { Access::Drain };
            Tank { capacity: kind.tank_mb, accepts, access }
        };
        let tanks: Vec<_> = tanks_of(kind).map(tank).collect();
        if !tanks.is_empty() {
            registrar.block_fluids(&block, tanks::declare(&tanks));
        }
        panel::describe(registrar, &name, vec![("frg.machine.input", vec![kind.tier.volts()])]);
    }
    for (menu, inputs) in [
        (SEALED_MENU, 0),
        (SMALL_MENU, 1),
        (SORTING_MENU, 1),
        (DOUBLE_MENU, 2),
        (LARGE_MENU, LARGE),
    ] {
        registrar.menu_part(menu, Bench { inputs });
    }
}

/// O menu muda com a quantidade de espacos: nenhum, um, dois, ou uma grade de tres por tres, e uma ou
/// tres saidas.
fn menu(kind: &Kind) -> &'static str {
    match (kind.inputs, kind.outputs) {
        (0, _) => SEALED_MENU,
        (1, 1) => SMALL_MENU,
        (1, _) => SORTING_MENU,
        (2, _) => DOUBLE_MENU,
        _ => LARGE_MENU,
    }
}

const SEALED_MENU: &str = "frg:sealed_machine";
const SMALL_MENU: &str = "frg:small_machine";
const SORTING_MENU: &str = "frg:sorting_machine";
const DOUBLE_MENU: &str = "frg:double_machine";
const LARGE_MENU: &str = "frg:large_machine";
const LARGE: usize = 9;

/// Os tanques que a maquina tem, na ordem em que o mundo os guarda, e o que cabe em cada um.
fn tanks_of(kind: &Kind) -> impl Iterator<Item = (usize, Accepts)> {
    let numbered = |from, tanks: &'static [Accepts]| (from..).zip(tanks.iter().copied());
    numbered(0, kind.takes).chain(numbered(GIVES, kind.gives))
}

fn encode(kind: &Kind, machine: &Machine, data: &mut Compound) {
    let kept: Vec<_> = tanks_of(kind)
        .map(|(at, _)| (machine.tanks[at].fluid.unwrap_or_default(), machine.tanks[at].mb))
        .collect();
    if !kept.is_empty() {
        tanks::set(data, &kept);
    }
    encode_work(machine, data);
}

pub fn encode_work(machine: &Machine, data: &mut Compound) {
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
    let mut tanks = [Vat::default(); TANKS];
    for (saved, (at, fluids)) in tanks_of(kind).enumerate() {
        let there = tanks::fluid(data, saved);
        let fluid = fluids.iter().find(|fluid| there.as_deref() == Some(**fluid));
        tanks[at] = Vat::new(fluid.copied(), tanks::amount(data, saved).min(kind.tank_mb));
    }
    Machine { tanks, tank_mb: kind.tank_mb, ..decode_work(data, kind.tier) }
}

/// A energia e o trabalho, sem os tanques: o que o fio precisa saber de qualquer maquina.
pub fn decode_work(data: &Compound, tier: Tier) -> Machine {
    let recipe = match data.get(&JOB.into()) {
        Some(Tag::String(id)) => recipe_by_id(&id.to_string_lossy()),
        _ => None,
    };
    let progress = |recipe: &Recipe| int(data, PROGRESS).clamp(0, recipe.pace(tier)[0] - 1);
    Machine {
        reserve: power::decode(data, tier),
        job: recipe.map(|recipe| Job { recipe, progress: progress(recipe) }),
        failures: int(data, FAILURES).max(0),
        wait: int(data, WAIT).max(0),
        ..Machine::default()
    }
}

fn circuit(data: &Compound) -> i32 {
    int(data, CIRCUIT).clamp(0, CIRCUITS)
}

/// Uma receita com os itens dela, como o jogo os conhece.
pub struct Known {
    pub recipe: &'static Recipe,
    inputs: Vec<ItemKey>,
    /// Cada item que ela faz, quantos, e a chance, em dez mil. Liquido, nenhum.
    results: Vec<(ItemKey, u32, u32)>,
}

impl Known {
    pub fn of(
        registrar: &mut dyn Registrar,
        recipes: impl Iterator<Item = &'static Recipe>,
    ) -> Vec<Self> {
        let known = recipes.map(|recipe| {
            let made = recipe.made.items().into_iter();
            Self {
                recipe,
                inputs: recipe.inputs.iter().map(|(item, _)| registrar.item_key(item)).collect(),
                results: made
                    .map(|(item, count, odds)| (registrar.item_key(item), count, odds))
                    .collect(),
            }
        });
        known.collect()
    }

    /// Quantos itens saem de cada espaco de entrada.
    pub fn takes(&self, items: &[Option<ItemStack>]) -> Option<Vec<u32>> {
        let is_there = |input: &ItemKey| items.iter().flatten().any(|stack| stack.item() == *input);
        if !self.inputs.iter().all(is_there) {
            return None;
        }
        let name = |stack: &ItemStack| {
            let at = self.inputs.iter().position(|input| *input == stack.item())?;
            Some((self.recipe.inputs[at].0, stack.count()))
        };
        let held: Vec<_> = items.iter().map(|item| item.as_ref().and_then(name)).collect();
        self.recipe.takes(&held)
    }

    /// O que fica no espaco de saida com o item principal da receita. `None` se nao couber.
    pub fn added_to(&self, output: Option<&ItemStack>) -> Option<ItemStack> {
        let (result, made, _) = *self.results.first()?;
        added(output, result, made)
    }

    pub fn has_room(&self, output: Option<&ItemStack>) -> bool {
        self.results.is_empty() || self.added_to(output).is_some()
    }

    /// As saidas com tudo o que `lucky` deixar passar. `None` se algo nao couber.
    fn sorted_into(
        &self,
        outputs: &[Option<ItemStack>],
        mut lucky: impl FnMut(u32) -> bool,
    ) -> Option<Vec<Option<ItemStack>>> {
        let mut outputs = outputs.to_vec();
        for (item, count, odds) in &self.results {
            if !lucky(*odds) {
                continue;
            }
            // Primeiro a pilha do mesmo item, depois um espaco vazio.
            let is_same =
                |slot: &Option<ItemStack>| slot.as_ref().is_some_and(|stack| stack.item() == *item);
            let same = outputs
                .iter()
                .position(|slot| is_same(slot) && added(slot.as_ref(), *item, *count).is_some());
            let at = same.or_else(|| outputs.iter().position(Option::is_none))?;
            outputs[at] = added(outputs[at].as_ref(), *item, *count);
        }
        Some(outputs)
    }
}

/// O espaco com mais `count` do item. `None` se ele tiver outra coisa ou ja estiver cheio.
fn added(slot: Option<&ItemStack>, item: ItemKey, count: u32) -> Option<ItemStack> {
    let Some(stack) = slot else { return ItemStack::new(item, count) };
    let count = stack.count() + count;
    let mut more = stack.clone();
    let fits = stack.item() == item && count <= STACK;
    (fits && more.set_count(count).is_ok()).then_some(more)
}

const STACK: u32 = 64;

/// Tira de cada espaco de entrada o que a receita gasta.
pub fn spend(inputs: &mut [Option<ItemStack>], taken: Vec<u32>) {
    for (slot, count) in inputs.iter_mut().zip(taken).filter(|(_, count)| *count > 0) {
        *slot = slot.take().and_then(|stack| stack.shrink(count));
    }
}

struct Works {
    kind: &'static Kind,
    known: Vec<Known>,
    /// Os liquidos que ela entrega.
    pours: Vec<(&'static str, FluidKey)>,
    wrench: ItemKey,
}

/// De quantos em quantos ticks ela empurra o que fez.
const PUSH_TICKS: i64 = 5;
/// A propriedade do bloco com o lado por onde o item pronto sai.
const EXIT: &str = "exit";
const NO_EXIT: &str = "none";

pub fn is_push_time(host: &dyn ServerHost, level: LevelRef) -> bool {
    level.game_time(host).is_some_and(|now| now % PUSH_TICKS == 0)
}

/// Passa um item ao que houver do lado `side`: outra maquina, um bau, um funil.
pub fn pass_on(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    side: usize,
    output: &mut Option<ItemStack>,
) {
    let Some(stack) = output.as_ref() else { return };
    let back = Direction::ALL[side ^ 1];
    let Some(target) = level.capability(host, &ITEMS, beside(pos, side), Some(back)) else {
        return;
    };
    let (resource, offered) = (ItemResource::of(stack), stack.count());
    let moved = host.transaction(|host, tx| {
        Ok::<_, Infallible>(target.insert_any(host, tx, &resource, offered))
    });
    if let Some(moved) = moved.ok().filter(|moved| *moved > 0) {
        *output = output.take().and_then(|stack| stack.shrink(moved));
    }
}

impl Works {
    /// Passa o que esta pronto ao que houver do lado escolhido.
    fn hand_over(&self, host: &mut dyn ServerHost, pos: Pos, outputs: &mut [Option<ItemStack>]) {
        if outputs.iter().all(Option::is_none) {
            return;
        }
        let Some(level) = host.level(host.dimension()) else { return };
        if is_push_time(host, level)
            && let Some(side) = side_of(&*host, level, pos, EXIT)
        {
            for output in outputs {
                pass_on(host, level, pos, side, output);
            }
        }
    }

    /// A chave de boca escolhe por que lado o item pronto sai. O mesmo lado de novo fecha a saida.
    fn choose_exit(
        &self,
        host: &mut dyn ServerHost,
        event: &UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let player = host.player(click.player)?;
        let level = player.level(host)?;
        let face = SIDES.iter().position(|side| *side == click.hit.face)?;
        let at = std::array::from_fn(|axis| click.hit.point[axis] - f64::from(click.pos[axis]));
        let side = pointed(face, at);
        if front(&*host, level, click.pos) == Some(side) {
            say(host, player, Text::translate("frg.machine.exit.front", vec![]));
            return Some(InteractionResult::SuccessServer);
        }
        let closes = side_of(&*host, level, click.pos, EXIT) == Some(side);
        let chosen = if closes { NO_EXIT } else { NAMES[side] };
        show(host, level, click.pos, EXIT, chosen);
        wear(host, player, click.hand);
        let middle = click.pos.map(|axis| f64::from(axis) + 0.5);
        let sound = "minecraft:block.iron_trapdoor.open";
        let _ = level.play_sound(host, sound, middle, SoundSource::Blocks, 1.0, 1.2);
        let text = format!("frg.machine.exit.{chosen}");
        say(host, player, Text::translate(&text, vec![]));
        Some(InteractionResult::SuccessServer)
    }

    /// Passa o liquido feito aos vizinhos que o aceitarem, menos ao da frente.
    fn push(&self, host: &mut dyn ServerHost, pos: Pos, machine: &mut Machine) {
        let made = &mut machine.tanks[GIVES..];
        if made.iter().all(|vat| vat.fluid.is_none()) {
            return;
        }
        let Some(level) = host.level(host.dimension()) else { return };
        if !is_push_time(host, level) {
            return;
        }
        let ahead = front(&*host, level, pos);
        for vat in made {
            let pour = self.pours.iter().find(|(fluid, _)| vat.fluid == Some(*fluid));
            let Some((_, key)) = pour else { continue };
            let sides = (0..SIDES.len()).filter(|side| Some(*side) != ahead);
            *vat = vat.left(tanks::push(host, level, pos, sides, *key, vat.mb));
        }
    }

    /// Comeca a primeira receita que serve, e gasta as entradas dela.
    fn begin(&self, machine: &mut Machine, items: &mut [Option<ItemStack>], circuit: i32) {
        let Some((inputs, outputs)) = items.split_at_mut_checked(self.kind.inputs) else {
            return;
        };
        // Primeiro o que ela pede: parada, a maquina olha todas as receitas a cada tick.
        let ready = self.known.iter().find_map(|known| {
            if !known.recipe.answers(circuit) || !known.recipe.flows(machine) {
                return None;
            }
            let taken = known.takes(inputs)?;
            known.sorted_into(outputs, |_| true)?;
            Some((known, taken))
        });
        let Some((known, taken)) = ready else { return };
        spend(inputs, taken);
        machine.start(known.recipe);
    }

    /// Por que ela nao trabalha com o que tem dentro, para a tela dizer.
    fn notice(&self, machine: &Machine, items: &[Option<ItemStack>], circuit: i32) -> Notice {
        if machine.is_starved() {
            return Notice::Starved;
        }
        let Some((inputs, outputs)) = items.split_at_checked(self.kind.inputs) else {
            return Notice::None;
        };
        if machine.job.is_some() {
            return Notice::None;
        }
        // Uma receita so de liquidos conta depois que um deles chega.
        let is_meant = |known: &&Known| {
            (!known.recipe.inputs.is_empty() || known.recipe.is_touched(machine))
                && known.takes(inputs).is_some()
        };
        let mut why = Notice::None;
        for known in self.known.iter().filter(is_meant) {
            why = why.max(if !known.recipe.answers(circuit) {
                Notice::Circuit
            } else if !known.recipe.is_fed(machine) {
                Notice::Dry
            } else if !known.recipe.flows(machine) || known.sorted_into(outputs, |_| true).is_none()
            {
                Notice::Full
            } else {
                // Acabou de abrir lugar: ela comeca no proximo tick.
                return Notice::None;
            });
        }
        why
    }

    /// O que sai com este circuito e o que cada receita pede. Quando a peca so muda de forma, basta
    /// o que sai.
    fn offers(&self, host: &dyn ClientHost, circuit: i32) -> Vec<String> {
        let makes = line(host, "frg.machine.makes", &[]);
        let ready: Vec<_> = self.kind.recipes().filter(|recipe| recipe.answers(circuit)).collect();
        let more = |left: usize| {
            let text = || line(host, "frg.machine.more", &[left as i32]);
            (left > 0).then(text)
        };
        if self.kind.inputs == 1 && tanks_of(self.kind).next().is_none() {
            let mut made: Vec<_> =
                ready.iter().map(|recipe| made_name(host, recipe.made)).collect();
            let mut seen = HashSet::new();
            made.retain(|name| seen.insert(name.clone()));
            let left = made.len().saturating_sub(MOST_NAMES);
            made.truncate(MOST_NAMES);
            return wrapped(&makes, made.into_iter()).into_iter().chain(more(left)).collect();
        }
        let told = ready.iter().map(|recipe| {
            let items = recipe.inputs.iter().map(|(item, count)| amount(host, item, *count));
            let liquids = recipe.liquids.iter().map(|flow| volume(host, flow));
            wrapped(&title(host, recipe.made), items.chain(liquids))
        });
        let (mut lines, shown) = whole_recipes(told);
        lines.extend(more(ready.len() - shown));
        lines
    }

    /// Poe o que ela fez nas saidas. O que so sai em parte das vezes passa antes pelo sorteio.
    fn finish(&self, host: &mut dyn ServerHost, recipe: &Recipe, items: &mut [Option<ItemStack>]) {
        let known = self.known.iter().find(|known| known.recipe == recipe);
        let (Some(known), Some(outputs)) = (known, items.get_mut(self.kind.inputs..)) else {
            return;
        };
        let level = host.level(host.dimension());
        let lucky = |odds: u32| {
            let roll = |level: LevelRef| {
                level.with_random(host, |random| random.next_int_bound(ALWAYS as i32))
            };
            odds == ALWAYS || matches!(level.map(roll), Some(Some(Ok(roll))) if roll < odds as i32)
        };
        if let Some(sorted) = known.sorted_into(outputs, lucky) {
            outputs.clone_from_slice(&sorted);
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
    notice: Notice,
    tanks: [Vat; TANKS],
}

/// Por que a maquina esta parada. Do que esta mais longe de comecar ao que esta mais perto, menos a
/// energia, que so falta com o trabalho ja comecado.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
enum Notice {
    #[default]
    None,
    Starved,
    /// O que ha nela serve, mas a receita pede outro circuito.
    Circuit,
    Dry,
    Full,
}

impl Notice {
    const ALL: [Self; 5] = [Self::None, Self::Starved, Self::Circuit, Self::Dry, Self::Full];

    fn text(self) -> Option<&'static str> {
        match self {
            Self::None => None,
            Self::Starved => Some("frg.machine.starved"),
            Self::Circuit => Some("frg.machine.other_circuit"),
            Self::Dry => Some("frg.machine.dry"),
            Self::Full => Some("frg.machine.full"),
        }
    }
}

/// Os liquidos das maquinas, com a cor na tela.
const LIQUIDS: [(&str, u32); 18] = [
    (RUBBER, 0xFF2B_2B22),
    (LATEX, 0xFFF1_EDE0),
    (VULCANIZED, 0xFFC9_B98C),
    (PITCH, 0xFFC4_8A2C),
    (GLUE, 0xFFE8_DDB4),
    (TIN_ALLOY, 0xFFA5_B0AE),
    (LIMEWATER, 0xFFB4_C4C6),
    (WATER, 0xFF3F_76E4),
    (MOLTEN_GLASS, 0xFFF2_B27A),
    (CREOSOTE, 0xFF5A_3A12),
    (LYE, 0xFFC9_D6C0),
    (PHENOL, 0xFF8A_4F2B),
    (METHANE, 0xFFE8_739B),
    (OXYGEN, 0xFF7C_C8F0),
    (HYDROGEN, 0xFF4A_55C8),
    (FORMALDEHYDE, 0xFFD9_E6E8),
    (PHENOLIC_RESIN, 0xFFEB_C389),
    (BAKELITE, 0xFFD9_820F),
];

const BUCKET: i32 = 1_000;

/// O numero de um liquido na tela. Zero e nenhum.
fn number_of(vat: Vat) -> i32 {
    let at = LIQUIDS.iter().position(|(fluid, _)| vat.fluid == Some(*fluid));
    at.map_or(0, |at| at as i32 + 1)
}

fn liquid_at(number: i32) -> Option<&'static (&'static str, u32)> {
    LIQUIDS.get(usize::try_from(number - 1).ok()?)
}

impl Shown {
    fn of(machine: &Machine, circuit: i32, notice: Notice) -> Self {
        let tier = machine.reserve.tier;
        Self {
            progress: machine.job.map_or(0, |job| job.progress),
            ticks: machine.job.map_or(0, |job| job.recipe.pace(tier)[0]),
            stored: machine.reserve.stored,
            circuit,
            notice,
            tanks: machine.tanks,
        }
    }

    /// O jogo manda cada numero em dezesseis bits, e um tanque de media tensao passa disso.
    fn to_data(self) -> Vec<i32> {
        let mut data =
            vec![self.progress, self.ticks, self.stored, self.circuit, self.notice as i32];
        let split = |vat: &Vat| [number_of(*vat), vat.mb / BUCKET, vat.mb % BUCKET];
        data.extend(self.tanks.iter().flat_map(split));
        data
    }

    fn from_data(data: &[i32]) -> Self {
        let at = |index: usize| data.get(index).copied().unwrap_or(0);
        Self {
            progress: at(0),
            ticks: at(1),
            stored: at(2),
            circuit: at(3),
            notice: Notice::ALL.get(at(4) as usize).copied().unwrap_or_default(),
            tanks: std::array::from_fn(|tank| {
                let index = 5 + 3 * tank;
                let mb = BUCKET * at(index + 1) + at(index + 2);
                Vat::new(liquid_at(at(index)).map(|(fluid, _)| *fluid), mb)
            }),
        }
    }
}

#[mod_api::horizon_part]
impl BlockPart for Works {
    /// A chave de boca escolhe a saida, e o balde enche ou esvazia um tanque. Com qualquer outra
    /// coisa na mao, abre a tela.
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        if click.stack.is_some_and(|stack| stack.item() == self.wrench) {
            return self.choose_exit(host, event);
        }
        tanks_of(self.kind).next()?;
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
            self.finish(host, recipe, &mut entity.items);
            // Emenda na proxima peca, sem apagar entre uma e outra.
            self.begin(&mut machine, &mut entity.items, circuit);
        }
        self.push(host, event.pos, &mut machine);
        let outputs = self.kind.inputs..;
        let held = |items: &[Option<ItemStack>]| -> u32 {
            let ready = items.get(outputs.clone()).into_iter().flatten();
            ready.flatten().map(ItemStack::count).sum()
        };
        let ready = held(&entity.items);
        if let Some(outputs) = entity.items.get_mut(outputs.clone()) {
            self.hand_over(host, event.pos, outputs);
        }
        let handed = held(&entity.items) != ready;
        let notice = self.notice(&machine, &entity.items, circuit);
        let shown = Shown::of(&machine, circuit, notice).to_data();
        if handed || machine != before || shown != entity.data {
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

    /// Funil, bau ou outra maquina so poem o que ela usa, e cada item em um espaco so: dois metais
    /// chegam juntos na fornalha de ligas sem um tomar o lugar do outro.
    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        let item = event.stack.item();
        let is_used = self.known.iter().any(|known| known.inputs.contains(&item));
        let inputs = event.entity.items.iter().take(self.kind.inputs).enumerate();
        let mut others = inputs.filter(|(slot, _)| *slot != event.slot as usize);
        let is_elsewhere =
            others.any(|(_, held)| held.as_ref().is_some_and(|held| held.item() == item));
        Some(is_used && !is_elsewhere)
    }

    fn menu_button(&self, _: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        let nbt = &mut event.entity.nbt;
        let step = match event.context.id {
            NEXT_CIRCUIT => 1,
            LAST_CIRCUIT => -1,
            other => {
                let mut machine = decode(self.kind, nbt);
                let tank = usize::try_from(other - DISCARD).ok();
                if let Some(vat) = tank.and_then(|at| machine.tanks.get_mut(at)) {
                    *vat = Vat::default();
                    encode(self.kind, &machine, nbt);
                }
                return;
            }
        };
        let circuit = (circuit(nbt) + step).rem_euclid(CIRCUITS + 1);
        nbt.insert(CIRCUIT.into(), Tag::Int(circuit));
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(panel::labelled(&Layout::of(self.kind).slots))
    }

    fn screen_click(&self, _: &dyn ClientHost, event: &mut ScreenClickEvent<'_>) -> Option<i32> {
        let layout = Layout::of(self.kind);
        if self.kind.has_circuits() && layout.dial.holds(event.at) {
            return Some(if event.right { LAST_CIRCUIT } else { NEXT_CIRCUIT });
        }
        let tank = layout.tank_at(event.at).filter(|_| event.right)?;
        Some(DISCARD + tank as i32)
    }

    fn screen_tooltip(&self, host: &dyn ClientHost, event: &mut ScreenTooltipEvent<'_>) {
        let shown = Shown::from_data(event.data);
        let layout = Layout::of(self.kind);
        if RESERVE.holds(event.at) {
            let values = [shown.stored, Reserve::empty(self.kind.tier).capacity()];
            event.lines.push(line(host, "frg.gauge.energy", &values));
        } else if let Some(at) = layout.tank_at(event.at) {
            let Vat { fluid, mb } = shown.tanks[at];
            let values = [mb, self.kind.tank_mb];
            event.lines.push(match fluid {
                Some(fluid) => {
                    format!("{}: {}", named(host, fluid), line(host, "frg.gauge.tank", &values))
                }
                None => line(host, "frg.gauge.tank", &values),
            });
            event.lines.extend(fluid.map(|_| line(host, "frg.machine.discard", &[])));
        } else if layout.work.holds(event.at) && shown.ticks > 0 {
            let percent = 100 * shown.progress / shown.ticks;
            event.lines.push(line(host, "frg.machine.progress", &[percent]));
        } else if layout.dial.holds(event.at) {
            let turns = self.kind.has_circuits();
            event.lines.extend(turns.then(|| line(host, "frg.machine.circuit", &[shown.circuit])));
            event.lines.extend(self.offers(host, shown.circuit));
            event.lines.extend(turns.then(|| line(host, "frg.machine.turn", &[])));
        }
    }

    fn screen_draw(&self, host: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        let shown = Shown::from_data(event.data);
        let layout = Layout::of(self.kind);
        let origin = event.origin;
        let draw = &mut *event.draw;
        panel::labels(host, draw, origin, self.kind.name);
        layout.work.draw(draw, origin, shown.progress, shown.ticks);
        RESERVE.draw(draw, origin, shown.stored, Reserve::empty(self.kind.tier).capacity());
        for (tank, vat) in layout.tanks.iter().zip(shown.tanks) {
            let color = liquid_at(number_of(vat)).map_or(0, |(_, color)| *color);
            if let Some(tank) = tank {
                Gauge { color, ..*tank }.draw(draw, origin, vat.mb, self.kind.tank_mb);
            }
        }
        let dial = layout.dial;
        dial.draw(draw, origin, 1, 1);
        // Sem receita com circuito, o botao so conta o que ela faz.
        let turns = self.kind.has_circuits();
        let number = if turns { shown.circuit.to_string() } else { "?".to_owned() };
        let left = ((dial.size[0] - draw.text_width(&number)) / 2.0).ceil();
        let at = [origin[0] + dial.at[0] + left, origin[1] + dial.at[1] + 4.0];
        draw.text(&number, at, 0xFFFF_FFFF, true);
        if let Some(text) = shown.notice.text() {
            let text = line(host, text, &[]);
            let left = (layout.middle - draw.text_width(&text) / 2.0).floor();
            let at = [origin[0] + left, origin[1] + STARVED_Y];
            draw.text(&text, at, panel::WARNING, false);
        }
    }
}

/// Uma receita em poucas linhas: o que sai, dois pontos e o que ela pede. A montadora tem sete em
/// um circuito so, e a dica com uma linha para cada duas pecas passava do fim da tela. O que sai da
/// mica tambem nao cabe em uma.
fn wrapped(title: &str, asked: impl Iterator<Item = String>) -> Vec<String> {
    let mut lines = vec![String::new()];
    for part in title.split_inclusive(" + ") {
        let line = lines.last_mut().expect("comeca com uma linha");
        if !line.is_empty() && line.chars().count() + part.chars().count() > TIP_WIDTH {
            lines.push(format!("  {part}"));
        } else {
            line.push_str(part);
        }
    }
    lines.last_mut().expect("comeca com uma linha").push(':');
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

/// As primeiras receitas que cabem em [`MOST_LINES`], sem cortar nenhuma no meio, e quantas sao.
fn whole_recipes(told: impl Iterator<Item = Vec<String>>) -> (Vec<String>, usize) {
    let (mut lines, mut shown) = (Vec::new(), 0);
    for next in told {
        if shown > 0 && lines.len() + next.len() > MOST_LINES {
            break;
        }
        lines.extend(next);
        shown += 1;
    }
    (lines, shown)
}

/// O nome de um item, que pode ser o de um bloco.
fn named(host: &dyn ClientHost, item: &str) -> String {
    let name = item.replace(':', ".");
    let known = ["item", "block"].map(|kind| host.translate(&format!("{kind}.{name}")));
    known.into_iter().flatten().next().unwrap_or(name)
}

/// O principal do que ela faz, so pelo nome.
fn made_name(host: &dyn ClientHost, made: Made) -> String {
    let item = made.items().first().map(|(item, ..)| *item);
    let name = item.or_else(|| made.liquids().first().map(|(fluid, _)| *fluid));
    named(host, name.unwrap_or_default())
}

/// Tudo o que ela faz, com a quantidade ou a chance.
fn title(host: &dyn ClientHost, made: Made) -> String {
    let items = made.items().into_iter().map(|(item, count, odds)| match odds {
        ALWAYS => amount(host, item, count),
        odds => format!("{}% {}", odds / 100, named(host, item)),
    });
    let liquids = made.liquids().iter().map(|flow| volume(host, flow));
    items.chain(liquids).collect::<Vec<_>>().join(" + ")
}

/// Quantos de um item. O molde, com zero, vai so pelo nome.
fn amount(host: &dyn ClientHost, item: &str, count: u32) -> String {
    let name = named(host, item);
    if count == 0 { name } else { format!("{count}x {name}") }
}

fn volume(host: &dyn ClientHost, (fluid, mb): &Flow) -> String {
    format!("{mb} mB {}", named(host, fluid))
}

/// Onde fica cada coisa na tela.
struct Layout {
    /// As entradas e, por ultimo, as saidas. A que nunca recebe nada fica escondida.
    slots: Vec<Option<[f32; 2]>>,
    work: Gauge,
    /// O botao do circuito.
    dial: Gauge,
    /// Os tanques do que ela gasta e, a partir de [`GIVES`], os do que ela entrega.
    tanks: [Option<Gauge>; TANKS],
    /// O meio do espaco livre, onde vai o aviso.
    middle: f32,
}

impl Layout {
    fn of(kind: &Kind) -> Self {
        let work = Gauge { at: [67.0, 39.0], size: [42.0, 8.0], color: panel::WORK };
        let dial = Gauge { at: [80.0, 53.0], size: [16.0, 16.0], color: 0xFF2E_5E3A };
        // Cada lado comeca em um ponto e vai ate o pe da grade. Dois tanques dividem a altura.
        let tanks = |takes: [f32; 2], gives: [f32; 2]| {
            let mut all = [None; TANKS];
            for (at, _) in tanks_of(kind) {
                let ([x, top], side) =
                    if at < GIVES { (takes, kind.takes) } else { (gives, kind.gives) };
                let step = (71.0 - top) / side.len() as f32;
                let y = top + step * (at % GIVES) as f32;
                all[at] = Some(Gauge { at: [x, y], size: [12.0, step - 2.0], color: 0 });
            }
            all
        };
        let makes_items = kind.recipes().any(|recipe| !recipe.made.items().is_empty());
        if kind.inputs < LARGE {
            let tanks = tanks([24.0, 17.0], [136.0, 17.0]);
            let inputs = (0..kind.inputs).rev().map(|at| Some([44.0 - 18.0 * at as f32, 35.0]));
            // Tres saidas ficam uma em cima da outra, com a do meio no lugar de sempre.
            let first = 35.0 - 9.0 * (kind.outputs as f32 - 1.0);
            let output = |at| makes_items.then_some([116.0, first + 18.0 * at as f32]);
            let outputs = (0..kind.outputs).map(output);
            let slots = inputs.chain(outputs).collect();
            // O aviso encosta na saida de cima, quando ha tres.
            let middle = if kind.outputs == 1 { 88.0 } else { 78.0 };
            return Self { slots, work, dial, tanks, middle };
        }
        let cell = |at: usize| [20.0 + 18.0 * (at % 3) as f32, 17.0 + 18.0 * (at / 3) as f32];
        Self {
            slots: (0..kind.inputs).map(cell).chain([[118.0, 35.0]]).map(Some).collect(),
            work: Gauge { at: [79.0, 39.0], size: [34.0, 8.0], ..work },
            dial: Gauge { at: [88.0, 53.0], ..dial },
            // O que sai fica mais baixo, para o aviso caber em cima.
            tanks: tanks([5.0, 17.0], [138.0, 31.0]),
            middle: 112.0,
        }
    }

    fn tank_at(&self, at: [f32; 2]) -> Option<usize> {
        self.tanks.iter().position(|tank| tank.is_some_and(|tank| tank.holds(at)))
    }
}

const RESERVE: Gauge = Gauge { at: [152.0, 17.0], size: [12.0, 52.0], color: panel::ENERGY };
const STARVED_Y: f32 = 20.0;
/// Letras em uma linha da dica. Na menor tela que o jogo escolhe sozinho cabem perto de 80.
const TIP_WIDTH: usize = 72;
/// Quanto a dica conta antes de mandar ao livro de receitas: nomes, ou linhas de receitas. Cada linha
/// tem dez pixels, e na menor tela cabem 24.
const MOST_NAMES: usize = 12;
const MOST_LINES: usize = 14;

/// Nada entra pelas saidas, que vem depois das entradas.
struct Bench {
    inputs: usize,
}

#[mod_api::horizon_part]
impl MenuPart for Bench {
    fn menu_slot_rules(&self, _: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        event.may_place &= event.container != MenuContainer::Main || event.slot < self.inputs;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panel::width;

    #[test]
    fn a_machine_survives_a_round_trip_and_damaged_data() {
        let machine = Machine {
            reserve: Reserve { stored: 640, tick: 5, amps: 1, tier: Tier::Low },
            job: Some(Job { recipe: KINDS[0].recipes().next().unwrap(), progress: 30 }),
            failures: 2,
            wait: 61,
            ..Machine::default()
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
        let made = ["3x Aluminium Dust"; 5].join(" + ");
        let wide = wrapped(&made, parts(1));
        assert!(wide.iter().all(|line| line.len() <= TIP_WIDTH + 2), "{wide:?}");
        assert!(wide[0].ends_with(" + ") && wide[1].ends_with(": 2x Tin Cable"), "{wide:?}");
    }

    #[test]
    fn the_tip_stops_before_a_recipe_that_does_not_fit() {
        let told = |sizes: &[usize]| {
            let (lines, shown) = whole_recipes(sizes.iter().map(|size| vec![String::new(); *size]));
            (lines.len(), shown)
        };
        assert_eq!(told(&[5, 5, 4, 1]), (14, 3));
        assert_eq!(told(&[5, 5, 5, 1]), (10, 2));
        assert_eq!(told(&[30, 1]), (30, 1), "a primeira vai sempre");
        assert_eq!(told(&[]), (0, 0));
    }

    #[test]
    fn each_machine_keeps_its_tanks_apart() {
        for kind in &KINDS {
            let mut machine = Machine::of(kind);
            for (at, fluids) in tanks_of(kind) {
                machine.tanks[at] = Vat::new(Some(fluids[0]), 90 + 200 * at as i32);
            }
            let mut data = Compound::new();
            encode(kind, &machine, &mut data);
            assert_eq!(decode(kind, &data), machine, "{}", kind.name);
            for fluid in kind.takes.iter().chain(kind.gives).copied().flatten() {
                assert!(LIQUIDS.iter().any(|(known, _)| known == fluid), "{fluid}");
            }
        }
        // Um liquido que a maquina nao usa some, em vez de travar o tanque.
        let mut data = Compound::new();
        tanks::set(&mut data, &[(CREOSOTE, 500)]);
        assert_eq!(decode(&KINDS[2], &data), Machine::default());
    }

    #[test]
    fn what_the_screen_shows_survives_the_menu() {
        let tanks = [(LATEX, 1_250), (OXYGEN, 1), (RUBBER, 144), (HYDROGEN, 48_000)];
        let tanks = tanks.map(|(fluid, mb)| Vat::new(Some(fluid), mb));
        let shown = Shown {
            progress: 3,
            ticks: 63,
            stored: 2_048,
            circuit: 32,
            notice: Notice::Full,
            tanks,
        };
        assert_eq!(Shown::from_data(&shown.to_data()), shown);
        assert!(shown.to_data().iter().all(|number| i16::try_from(*number).is_ok()));
        // O menu corta o que passa da conta escrita no arquivo dele.
        for menu in [SEALED_MENU, SMALL_MENU, SORTING_MENU, DOUBLE_MENU, LARGE_MENU] {
            let name = menu.trim_start_matches("frg:");
            let root = env!("CARGO_MANIFEST_DIR");
            let file = std::fs::read_to_string(format!("{root}/data/frg/horizon/menu/{name}.json"));
            let asked = format!("\"data_slots\": {}", shown.to_data().len());
            assert!(file.unwrap().contains(&asked), "{name}: {asked}");
        }
        assert_eq!(Shown::from_data(&[]), Shown::default());
        for notice in Notice::ALL {
            let shown = Shown { notice, ..shown };
            assert_eq!(Shown::from_data(&shown.to_data()).notice, notice);
        }
    }

    /// Em portugues os nomes sao mais compridos, e so a imagem mostrava o que passava da borda.
    #[test]
    fn every_title_and_notice_fits_the_screen_in_both_languages() {
        for language in ["pt_br", "en_us"] {
            let path = format!("{}/assets/frg/lang/{language}.json", env!("CARGO_MANIFEST_DIR"));
            let texts = std::fs::read_to_string(path).unwrap();
            let text = |key: &str| {
                let (_, rest) = texts.split_once(&format!("\"{key}\": \"")).unwrap();
                rest.split_once('"').unwrap().0
            };
            let others = ["steam_turbine", "mv_steam_turbine", "lv_input_bus", "lv_output_bus"];
            for name in KINDS.iter().map(|kind| kind.name).chain(others) {
                let title = text(&format!("block.frg.{name}"));
                let tier = if name.starts_with("mv_") { panel::TIERS[1] } else { panel::TIERS[0] };
                let short = title.replace(text(tier), "");
                assert!(short != title && width(&short) <= 160, "{title}");
            }
            for key in Notice::ALL.into_iter().filter_map(Notice::text) {
                assert!(width(text(key)) <= 71, "{language}: {key}");
            }
        }
    }

    #[test]
    fn nothing_on_the_screen_overlaps() {
        for kind in &KINDS {
            let shape = (kind.inputs, kind.outputs);
            let known = [(0, 1), (1, 1), (1, 3), (2, 1), (LARGE, 1)];
            assert!(known.contains(&shape), "{}", kind.name);
            let layout = Layout::of(kind);
            let gauges = [layout.work, RESERVE, layout.dial];
            let gauges = gauges.iter().chain(layout.tanks.iter().flatten());
            let boxes: Vec<_> = gauges.map(Gauge::bounds).collect();
            // O aviso corre acima da barra.
            let warning = [layout.middle - 35.0, STARVED_Y, 70.0, 9.0];
            let slots: Vec<_> = layout.slots.iter().flatten().copied().collect();
            panel::assert_apart(&slots, &[&boxes[..], &[warning]].concat());
        }
    }
}
