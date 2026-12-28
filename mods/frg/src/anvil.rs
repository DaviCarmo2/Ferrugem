// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! Bigornas. Cada uma forja o metal de que e feita, solda o seguinte e faz a primeira etapa dele:
//! a de bronze abre as lupas, a de ferro bate o aco e a de aco, o aco negro. A de pedra so solda
//! cobre.
//!
//! A tela e dirigida pelo servidor. Sem plano escolhido, a grade de golpes mostra o que da para
//! fazer com a peca. O trabalho ja feito acompanha o item; o plano de uma peca ainda intocada fica
//! na bigorna, para o lingote continuar empilhando ao sair dela.

use std::collections::BTreeSet;

use mod_api::{
    BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent, BlockKey,
    BlockPart, ClientHost, Component, Compound, DrawContext, Hand, Host,
    HostSide, InteractionResult, ItemKey, ItemPart, ItemStack, LevelRef, MenuButtonEvent,
    MenuContainer, MenuPart, MenuSlotRulesEvent, ModContainer, PlayerRef, Registrar, Screen,
    ScreenClickEvent, ScreenDrawEvent, ScreenEvent, ScreenTooltipEvent, ServerHost, SoundSource,
    Tag, Text, TooltipEvent, UseOnEvent,
};

use crate::blocks::Blocks;
use crate::crafting;
use crate::metal::{self, Metals};
use crate::player::wear;
use crate::pottery::{int, long, number};
use crate::sim::casting::GEARS;
use crate::sim::forging::{
    COLD, Kind, LIMIT, Order, Progress, RECIPES, REMEMBERED, Recipe, Rule, Step, Weld,
};
use crate::sim::item_heat::{ItemHeat, MICRO_DEGREE, MicroC};
use crate::world::{above, block_at, place_with};

const MENU: &str = "frg:anvil";
/// Bloco e nivel. Forjar um metal pede o nivel dele, e soldar, um a menos.
const ROCK_ANVIL: (&str, i32) = ("rock_anvil", 0);
/// Rochas em que o martelo abre uma bigorna, e o valor da propriedade `rock` dela.
const ROCKS: [(&str, &str); 5] = [
    ("minecraft:granite", "granite"),
    ("minecraft:diorite", "diorite"),
    ("minecraft:andesite", "andesite"),
    ("minecraft:basalt", "basalt"),
    ("minecraft:blackstone", "blackstone"),
];
const FLUX_ITEM: &str = "frg:flux";
/// O plano de uma peca intocada, nos dados do bloco. Na peca trabalhada, no componente dela.
const PLAN: &str = "Plan";
/// O ultimo aviso e ate que tick a tela o mostra. O chat nao serve: a propria tela o cobre.
const NOTICE: &str = "Notice";
const NOTICE_UNTIL: &str = "NoticeUntil";
const NOTICE_TICKS: i64 = 60;
/// Motivos de recusa, cada um com seu texto em `frg.anvil.notice`.
const NOTICES: [&str; 9] = [
    "empty",
    "no_plan",
    "too_weak",
    "cold",
    "no_hammer",
    "ruined",
    "no_pair",
    "weld_cold",
    "no_flux",
];

const MAIN: usize = 0;
const SECOND: usize = 1;
const HAMMER: usize = 2;
const FLUX: usize = 3;
const SLOTS: usize = 4;

/// Botoes do menu: de 0 a 7 os golpes, a partir de `CHOOSE` as receitas.
const WELD: i32 = 8;
const CHANGE_PLAN: i32 = 9;
const CHOOSE: i32 = 16;

pub const COMPONENTS: [&str; 1] = [WorkData::ID];

/// O que ja se fez com uma peca, e para que.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Work {
    progress: Progress,
    plan: Option<&'static Recipe>,
}

struct WorkData;

impl WorkData {
    const ID: &str = "frg:forging";
}

fn recipe_by_id(tag: Option<&Tag>) -> Option<&'static Recipe> {
    let Some(Tag::String(id)) = tag else { return None };
    let id = id.to_string_lossy();
    RECIPES.iter().find(|recipe| recipe.id == id)
}

impl Component for WorkData {
    type Value = Work;

    fn id(&self) -> &str {
        Self::ID
    }

    fn decode(&self, value: &Tag) -> Option<Work> {
        let Tag::Compound(data) = value else { return None };
        let mut last = [None; REMEMBERED];
        if let Some(Tag::List(saved)) = data.get(&"Last".into()) {
            for (step, saved) in last.iter_mut().zip(saved.iter()) {
                *step = match saved {
                    Tag::Int(id) => Step::by_id(*id),
                    _ => None,
                };
            }
        }
        let progress = Progress {
            work: int(data, "Work").clamp(0, LIMIT),
            total: int(data, "Total").max(1),
            last,
        };
        Some(Work { progress, plan: recipe_by_id(data.get(&PLAN.into())) })
    }

    fn encode(&self, Work { progress, plan }: Work) -> Tag {
        let last = progress.last.into_iter().flatten().map(|step| Tag::Int(step.id()));
        let mut data = Compound::from([
            ("Work".into(), Tag::Int(progress.work)),
            ("Total".into(), Tag::Int(progress.total)),
            ("Last".into(), Tag::List(last.collect())),
        ]);
        if let Some(plan) = plan {
            data.insert(PLAN.into(), Tag::String(plan.id.into()));
        }
        Tag::Compound(data)
    }
}

/// O que a tela precisa saber, nos numeros que o menu sincroniza.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Shown {
    work: i32,
    target: i32,
    /// Posicao em `RECIPES`.
    plan: Option<usize>,
    last: [Option<Step>; REMEMBERED],
    /// Posicao em `RECIPES` da primeira receita que serve para a peca nesta bigorna. As outras tem
    /// a mesma entrada, e a tela as acha sozinha.
    first: Option<usize>,
    /// Nivel da bigorna.
    tier: i32,
    /// Posicao em `NOTICES`.
    notice: Option<usize>,
    /// Os graus que faltaram, quando o aviso e de frio.
    needs: i32,
}

impl Shown {
    /// Os golpes, as receitas e o aviso vao somados de um: zero e a falta deles.
    fn to_data(self) -> Vec<i32> {
        let mut data = vec![
            self.work,
            self.target,
            self.plan.map_or(0, |plan| plan as i32 + 1),
            self.first.map_or(0, |first| first as i32 + 1),
        ];
        data.extend(self.last.map(|step| step.map_or(0, |step| step.id() + 1)));
        data.extend([self.notice.map_or(0, |notice| notice as i32 + 1), self.needs, self.tier]);
        data
    }

    fn from_data(data: &[i32]) -> Self {
        let at = |index: usize| data.get(index).copied().unwrap_or(0);
        let below = |value: i32, count| usize::try_from(value - 1).ok().filter(|at| *at < count);
        Self {
            work: at(0),
            target: at(1),
            plan: below(at(2), RECIPES.len()),
            first: below(at(3), RECIPES.len()),
            last: [4, 5, 6].map(|index| Step::by_id(at(index) - 1)),
            notice: below(at(7), NOTICES.len()),
            needs: at(8),
            tier: at(9),
        }
    }

    /// Se a tela mostra as receitas no lugar dos golpes.
    fn is_choosing(self) -> bool {
        self.plan.is_none() && self.first.is_some()
    }

    /// As receitas possiveis, na ordem em que a tela as mostra.
    fn choices(self) -> impl Iterator<Item = usize> {
        let input = self.first.map(|first| RECIPES[first].input);
        let fits = move |recipe: &Recipe| Some(recipe.input) == input && recipe.tier <= self.tier;
        (0..RECIPES.len()).filter(move |index| fits(&RECIPES[*index]))
    }
}

pub fn register(registrar: &mut dyn Registrar, blocks: Blocks, metals: &Metals) {
    let hammer = registrar.item_key(crafting::HAMMER);
    let cold = COLD.map(|item| (registrar.item_key(item), item));
    let flux = registrar.item_key(FLUX_ITEM);
    let anvils = GEARS.iter().map(|gear| (gear.anvil, gear.stock.metal.tier()));
    for (name, tier) in anvils.chain([ROCK_ANVIL]) {
        let kind = registrar.block_entity_type(name).blocks(&[name]).build();
        let anvil = Anvil { tier, metals: metals.clone(), hammer, cold };
        registrar.block_entity_part(&kind, anvil).expect("tipo de block entity proprio");
        let block = registrar.block_key(&format!("frg:{name}"));
        // Sem faces, entradas nem saidas: funis nao mexem na bigorna.
        let container =
            ModContainer { slots: SLOTS, menu: Some(MENU.into()), ..ModContainer::default() };
        registrar.block_container(&block, container);
    }
    let cold = cold.map(|(key, _)| key);
    registrar.menu_part(MENU, Table { hammer, flux, metals: metals.clone(), cold });
    let rocks = ROCKS.map(|(block, rock)| (registrar.block_key(block), rock));
    registrar.item_part(hammer, Hammer { blocks, rocks });
    let inputs: BTreeSet<_> = RECIPES.iter().map(|recipe| recipe.input).collect();
    for input in inputs {
        let key = registrar.item_key(input);
        registrar.item_part(key, Worked);
    }
}

#[derive(Clone)]
struct Anvil {
    tier: i32,
    metals: Metals,
    hammer: ItemKey,
    /// O que nao e metal.
    cold: [(ItemKey, &'static str); COLD.len()],
}

/// Os espacos e os dados salvos do bloco.
struct Bench<'a> {
    items: &'a mut Vec<Option<ItemStack>>,
    nbt: &'a mut Compound,
}

impl Bench<'_> {
    fn item(&self, slot: usize) -> Option<&ItemStack> {
        self.items.get(slot)?.as_ref()
    }

    fn put(&mut self, slot: usize, stack: Option<ItemStack>) {
        if let Some(place) = self.items.get_mut(slot) {
            *place = stack;
        }
    }

    fn work(&self) -> Work {
        let worked = self.item(MAIN).and_then(|stack| stack.get(&WorkData));
        worked.unwrap_or_else(|| Work {
            plan: recipe_by_id(self.nbt.get(&PLAN.into())),
            ..Work::default()
        })
    }

    /// Troca o aviso. `None` o apaga.
    fn set_notice(&mut self, notice: Option<&str>, now: i64) {
        self.nbt.remove(&NOTICE.into());
        self.nbt.remove(&NOTICE_UNTIL.into());
        if let Some(notice) = notice {
            self.nbt.insert(NOTICE.into(), Tag::String(notice.into()));
            self.nbt.insert(NOTICE_UNTIL.into(), Tag::Long(now + NOTICE_TICKS));
        }
    }

    /// O aviso ainda no prazo e que ainda vale. Se nao, sai dos dados.
    fn notice(&mut self, now: i64) -> Option<usize> {
        let Some(Tag::String(saved)) = self.nbt.get(&NOTICE.into()) else { return None };
        let notice = NOTICES.iter().position(|notice| saved.to_string_lossy() == *notice);
        let left = long(self.nbt, NOTICE_UNTIL) - now;
        let has_piece = self.item(MAIN).is_some();
        let past = notice.is_none_or(|notice| is_past(NOTICES[notice], has_piece));
        if past || !(1..=NOTICE_TICKS).contains(&left) {
            self.set_notice(None, now);
            return None;
        }
        notice
    }

    /// Guarda o trabalho na peca, ou so o plano na bigorna se ela ainda esta intocada.
    fn set_work(&mut self, work: Work) {
        self.nbt.remove(&PLAN.into());
        if work.progress.total == 0 {
            if let Some(plan) = work.plan {
                self.nbt.insert(PLAN.into(), Tag::String(plan.id.into()));
            }
        } else if let Some(Some(stack)) = self.items.get_mut(MAIN) {
            let _ = stack.set(&WorkData, work);
        }
    }
}

/// Se o aviso falava de uma peca que ja saiu, ou da falta de uma que ja chegou.
fn is_past(notice: &str, has_piece: bool) -> bool {
    match notice {
        "empty" => has_piece,
        "cold" | "weld_cold" | "too_weak" | "no_plan" => !has_piece,
        _ => false,
    }
}

/// Quem esta na bigorna, onde e quando.
#[derive(Clone, Copy)]
struct Smith {
    player: PlayerRef,
    level: LevelRef,
    pos: [i32; 3],
    now: i64,
}

impl Smith {
    fn play(self, host: &mut dyn ServerHost, sound: &str, volume: f32) {
        let at = self.pos.map(|axis| f64::from(axis) + 0.5);
        let _ = self.level.play_sound(host, sound, at, SoundSource::Blocks, volume, 1.0);
    }
}

impl Anvil {
    /// O nome da peca nas receitas.
    fn name(&self, stack: &ItemStack) -> Option<&'static str> {
        let metal = self.metals.piece(stack.item()).map(|piece| piece.item);
        metal.or_else(|| Some(self.cold.iter().find(|(key, _)| *key == stack.item())?.1))
    }

    fn key(&self, item: &str) -> Option<ItemKey> {
        let cold = self.cold.iter().find(|(_, known)| *known == item).map(|(key, _)| *key);
        self.metals.key(item).or(cold)
    }

    fn temperature(&self, stack: &ItemStack, now: i64) -> MicroC {
        let piece = self.metals.piece(stack.item());
        piece.map_or(0, |piece| metal::heat(stack).at(now, piece.capacity))
    }

    /// As receitas para a peca posta, de qualquer nivel.
    fn recipes_for(&self, bench: &Bench<'_>) -> impl Iterator<Item = (usize, &'static Recipe)> {
        let input = bench.item(MAIN).and_then(|stack| self.name(stack));
        RECIPES.iter().enumerate().filter(move |(_, recipe)| Some(recipe.input) == input)
    }

    /// Esquece o plano que nao serve mais, escolhe o unico possivel e monta o que a tela mostra.
    fn settle(&self, bench: &mut Bench<'_>, seed: i64, now: i64) -> Shown {
        let mut work = bench.work();
        let usable = |recipe: &Recipe| recipe.tier <= self.tier;
        let possible: Vec<_> =
            self.recipes_for(bench).filter(|(_, recipe)| usable(recipe)).collect();
        let plan = match (work.plan, &possible[..]) {
            (Some(plan), _) if possible.iter().any(|(_, recipe)| *recipe == plan) => Some(plan),
            (_, [(_, only)]) => Some(*only),
            _ => None,
        };
        // Uma peca trabalhada guarda o plano dela mesmo em uma bigorna fraca demais para ele.
        if plan != work.plan && (work.progress.total == 0 || plan.is_some()) {
            work.plan = plan;
            bench.set_work(work);
        }
        let notice = bench.notice(now);
        let metal = bench
            .item(MAIN)
            .and_then(|stack| self.metals.piece(stack.item()))
            .map(|piece| piece.metal);
        let needs = match (notice.map(|notice| NOTICES[notice]), metal) {
            (Some("cold"), Some(metal)) => metal.forging_point(),
            (Some("weld_cold"), Some(metal)) => metal.welding_point(),
            _ => 0,
        };
        Shown {
            work: work.progress.work,
            target: plan.map_or(0, |plan| plan.target(seed)),
            plan: possible.iter().find(|(_, recipe)| Some(*recipe) == plan).map(|(at, _)| *at),
            last: work.progress.last,
            first: possible.first().map(|(at, _)| *at),
            tier: self.tier,
            notice,
            needs: (needs / MICRO_DEGREE) as i32,
        }
    }

    /// Usa o martelo da bigorna ou o da mao. `false` quando nao ha nenhum.
    fn swing(&self, host: &mut dyn ServerHost, smith: Smith, bench: &mut Bench<'_>) -> bool {
        let Smith { player, level, .. } = smith;
        if let Some(hammer) = bench.item(HAMMER).cloned() {
            if player.has_infinite_materials(host) != Some(true) {
                let Ok(left) = hammer.hurt_and_break(host, level, 1, Some(player)) else {
                    return false;
                };
                bench.put(HAMMER, left);
            }
            return true;
        }
        let Some(hand) = self.hammer_hand(host, player) else { return false };
        wear(host, player, hand);
        true
    }

    fn hammer_hand(&self, host: &dyn Host, player: PlayerRef) -> Option<Hand> {
        let living = host.living(player.entity())?;
        [Hand::Main, Hand::Off].into_iter().find(|hand| {
            living.hand_item(host, *hand).is_some_and(|held| held.item() == self.hammer)
        })
    }

    /// Da um golpe. O erro e um dos `NOTICES`.
    fn strike(
        &self,
        host: &mut dyn ServerHost,
        smith: Smith,
        bench: &mut Bench<'_>,
        step: Step,
    ) -> Result<(), &'static str> {
        let stack = bench.item(MAIN).cloned().ok_or("empty")?;
        let mut work = bench.work();
        let fits = |recipe: &Recipe| recipe.tier <= self.tier;
        let Some(recipe) = work.plan.filter(|plan| fits(plan)) else {
            let too_weak = self.recipes_for(bench).any(|(_, recipe)| !fits(recipe));
            return Err(if too_weak { "too_weak" } else { "no_plan" });
        };
        let metal = self.metals.piece(stack.item()).map(|piece| piece.metal);
        let temperature = self.temperature(&stack, smith.now);
        if metal.is_some_and(|metal| temperature < metal.forging_point()) {
            return Err("cold");
        }
        if work.progress.would_waste(step) {
            return Ok(());
        }
        if !self.swing(host, smith, bench) {
            return Err("no_hammer");
        }
        work.progress.strike(step);
        smith.play(host, "minecraft:block.anvil.land", 0.4);
        if work.progress.is_ruined() {
            bench.put(MAIN, None);
            smith.play(host, "minecraft:entity.item.break", 1.0);
            return Err("ruined");
        }
        let target = recipe.target(smith.level.seed(host).unwrap_or(0));
        if !recipe.is_done(&work.progress, target) {
            bench.set_work(work);
            return Ok(());
        }
        let made = self.key(recipe.result).and_then(|result| {
            let mut made = ItemStack::new(result, recipe.count)?;
            if metal.is_some() {
                metal::set_heat(&mut made, ItemHeat { temperature, measured_at: smith.now });
            }
            if let Some(bonus) = recipe.earned(work.progress.total, target) {
                metal::set_bonus(&mut made, bonus);
            }
            Some(made)
        });
        bench.put(MAIN, made);
        bench.set_work(Work::default());
        smith.play(host, "minecraft:block.anvil.use", 0.6);
        Ok(())
    }

    /// Junta as duas pecas. Pede o martelo, mas nao o gasta.
    fn weld(
        &self,
        host: &mut dyn ServerHost,
        smith: Smith,
        bench: &mut Bench<'_>,
    ) -> Result<(), &'static str> {
        const NO_PAIR: &str = "no_pair";
        let (Some(first), Some(second)) = (bench.item(MAIN), bench.item(SECOND)) else {
            return Err(NO_PAIR);
        };
        let pieces = [first, second].map(|stack| self.metals.piece(stack.item()));
        let [Some(one), Some(other)] = pieces else { return Err(NO_PAIR) };
        let weld = Weld::of(one.item, other.item).ok_or(NO_PAIR)?;
        if weld.tier > self.tier {
            return Err("too_weak");
        }
        let result = self.metals.key(weld.result).ok_or(NO_PAIR)?;
        let heats = [first, second].map(|stack| self.temperature(stack, smith.now));
        if [one, other].iter().zip(heats).any(|(piece, heat)| heat < piece.metal.welding_point()) {
            return Err("weld_cold");
        }
        let flux = bench.item(FLUX).cloned().ok_or("no_flux")?;
        if bench.item(HAMMER).is_none() && self.hammer_hand(host, smith.player).is_none() {
            return Err("no_hammer");
        }
        let mut made = ItemStack::of(result);
        let temperature = heats[0].max(heats[1]);
        metal::set_heat(&mut made, ItemHeat { temperature, measured_at: smith.now });
        bench.put(MAIN, Some(made));
        bench.put(SECOND, None);
        bench.put(FLUX, flux.shrink(1));
        bench.set_work(Work::default());
        smith.play(host, "minecraft:block.anvil.use", 0.6);
        Ok(())
    }

    /// Troca o plano; sem escolha, volta a perguntar. O trabalho ja feito continua valendo, como
    /// na referencia.
    fn choose(&self, bench: &mut Bench<'_>, choice: Option<usize>) {
        let plan = choice.and_then(|choice| {
            self.recipes_for(bench)
                .find(|(at, recipe)| *at == choice && recipe.tier <= self.tier)
                .map(|(_, recipe)| recipe)
        });
        if choice.is_none() || plan.is_some() {
            let work = bench.work();
            bench.set_work(Work { plan, ..work });
        }
    }
}

#[mod_api::horizon_part]
impl BlockPart for Anvil {}

#[mod_api::horizon_part]
impl BlockEntityPart for Anvil {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    /// Acompanha as pecas postas e tiradas: o menu nao avisa quando elas mudam.
    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let Some(level) = host.level(host.dimension()) else { return };
        let (seed, now) = (level.seed(host).unwrap_or(0), level.game_time(host).unwrap_or(0));
        let entity = &mut *event.entity;
        let (mut items, mut nbt) = (entity.items.clone(), entity.nbt.clone());
        let mut bench = Bench { items: &mut items, nbt: &mut nbt };
        let shown = self.settle(&mut bench, seed, now).to_data();
        if shown != entity.data || nbt != entity.nbt || items != entity.items {
            (entity.items, entity.nbt, entity.data) = (items, nbt, shown);
            *event.reply = BlockEntityTickReply::Changed;
        }
    }

    fn menu_button(&self, host: &mut dyn ServerHost, event: &mut MenuButtonEvent<'_>) {
        let context = event.context;
        let Some(player) = host.player(context.player) else { return };
        let Some(level) = player.level(host) else { return };
        let Some(now) = level.game_time(host) else { return };
        let smith = Smith { player, level, pos: context.pos, now };
        let entity = &mut *event.entity;
        let mut bench = Bench { items: &mut entity.items, nbt: &mut entity.nbt };
        let done = match (context.id, Step::by_id(context.id)) {
            (_, Some(step)) => self.strike(host, smith, &mut bench, step),
            (WELD, _) => self.weld(host, smith, &mut bench),
            (CHANGE_PLAN, _) => {
                self.choose(&mut bench, None);
                Ok(())
            }
            (id, _) => {
                if let Some(Ok(choice)) = id.checked_sub(CHOOSE).map(usize::try_from) {
                    self.choose(&mut bench, Some(choice));
                }
                Ok(())
            }
        };
        bench.set_notice(done.err(), now);
        entity.data = self.settle(&mut bench, level.seed(host).unwrap_or(0), now).to_data();
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(Screen {
            width: SCREEN[0],
            height: SCREEN[1],
            slots: SLOTS_AT.map(Some).to_vec(),
            inventory_x: INVENTORY_AT[0],
            inventory_y: INVENTORY_AT[1],
            own_labels: true,
            ..Screen::default()
        })
    }

    fn screen_click(
        &self,
        _: &dyn ClientHost,
        event: &mut ScreenClickEvent<'_>,
    ) -> Option<i32> {
        let target = target_at(Shown::from_data(event.data), event.at)?;
        (!event.right).then(|| target.button()).flatten()
    }

    fn screen_tooltip(&self, host: &dyn ClientHost, event: &mut ScreenTooltipEvent<'_>) {
        let Some(target) = target_at(Shown::from_data(event.data), event.at) else { return };
        let say = |key: &str| host.translate(key).unwrap_or_else(|| key.into());
        let item = |recipe: &Recipe| say(&format!("item.{}", recipe.result.replace(':', ".")));
        event.lines.extend(match target {
            Target::Step(step) => {
                vec![format!("{} ({:+})", say(step_name(step)), step.work())]
            }
            Target::Choice(choice) => vec![item(&RECIPES[choice])],
            Target::Plan(Some(plan)) => vec![item(&RECIPES[plan]), say("frg.anvil.change_plan")],
            Target::Plan(None) => vec![say("frg.anvil.notice.no_plan")],
            Target::Weld => vec![say("frg.anvil.weld")],
            Target::Rule(rule) => {
                vec![format!("{}: {}", say(kind_name(rule.kind)), say(order_name(rule.order)))]
            }
            Target::Bar(shown) => vec![
                say("frg.anvil.work").replace("%s", &shown.work.to_string()),
                say("frg.anvil.target").replace("%s", &shown.target.to_string()),
            ],
        });
    }

    fn screen_draw(&self, host: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        let shown = Shown::from_data(event.data);
        let origin = event.origin;
        let draw = &mut *event.draw;
        let at = |[x, y]: [f32; 2]| [origin[0] + x, origin[1] + y];
        let icon = |recipe: usize| self.metals.key(RECIPES[recipe].result);

        for (index, rule) in rules(shown).iter().enumerate() {
            let place = at(rule_at(index));
            let color = if rule.is_met(&shown.last) { MET } else { UNMET };
            draw.fill([place[0], place[1], BUTTON, RULE_HEIGHT], color);
            draw_kind(draw, rule.kind, [place[0] + 3.0, place[1] + 1.0]);
            // Um ponto por golpe, do mais antigo ao ultimo, cheio onde a regra vale.
            for age in 0..REMEMBERED {
                let x = place[0] + 11.0 - 4.0 * age as f32;
                let dot = if rule.order.covers(age) { WHITE } else { SHADE };
                draw.fill([x, place[1] + 12.0, 2.0, 2.0], dot);
            }
        }
        // As receitas que nao cabem na grade sobem por cima dos ultimos golpes.
        let last = if shown.is_choosing() { &[][..] } else { &shown.last };
        for (age, step) in last.iter().enumerate() {
            let place = at(last_at(age));
            draw.fill([place[0], place[1], LAST, LAST], BASE);
            if let Some(step) = step {
                draw_kind(draw, step.kind(), [place[0] + 1.0, place[1] + 1.0]);
            }
        }
        if shown.is_choosing() {
            for (index, choice) in shown.choices().enumerate().take(CHOICES) {
                let place = at(choice_at(index));
                draw_button(draw, place, LIGHT);
                if let Some(item) = icon(choice) {
                    draw.item(item, place, BUTTON);
                }
            }
        } else {
            for (index, step) in GRID.into_iter().enumerate() {
                let place = at(cell_at(index));
                let (work, ink) =
                    if step.work() < 0 { (step.work(), LOSS) } else { (step.work(), GAIN) };
                draw_button(draw, place, LIGHT);
                draw_kind(draw, step.kind(), [place[0] + 3.0, place[1] + 1.0]);
                let label = format!("{work:+}");
                draw.text_scaled(&label, [place[0] + 5.0, place[1] + 11.0], ink, false, 0.5);
            }
        }
        let place = at(PLAN_AT);
        draw_button(draw, place, DARK);
        if let Some(item) = shown.plan.and_then(icon) {
            draw.item(item, place, BUTTON);
        }
        let place = at(WELD_AT);
        draw_button(draw, place, LIGHT);
        draw_sprite(draw, "frg:anvil/weld", [place[0] + 3.0, place[1] + 3.0]);

        let [x, y] = at(BAR_AT);
        draw.fill([x - 1.0, y - 1.0, LIMIT as f32 + 3.0, BAR_HEIGHT + 2.0], DARK);
        draw.fill([x, y, LIMIT as f32 + 1.0, BAR_HEIGHT], BASE);
        if shown.plan.is_some() {
            draw.fill([x + shown.target as f32, y - 3.0, 1.0, BAR_HEIGHT + 6.0], UNMET);
        }
        draw.fill([x + shown.work as f32, y - 1.0, 1.0, BAR_HEIGHT + 2.0], MET);
        if let Some(notice) = shown.notice {
            let name = format!("frg.anvil.notice.{}", NOTICES[notice]);
            let line = Text::translate(&name, vec![number(shown.needs)]);
            let line = host.text_string(&line).unwrap_or_default();
            let left = ((SCREEN[0] - draw.text_width(&line)) / 2.0).floor();
            draw.text(&line, at([left, NOTICE_Y]), LOSS, false);
        }
    }
}

const SCREEN: [f32; 2] = [176.0, 207.0];
const INVENTORY_AT: [f32; 2] = [8.0, 125.0];
/// Peca, segunda peca, martelo e fundente.
const SLOTS_AT: [[f32; 2]; SLOTS] = [[31.0, 68.0], [13.0, 68.0], [129.0, 68.0], [147.0, 68.0]];
const BUTTON: f32 = 16.0;
const GRID_AT: [f32; 2] = [53.0, 50.0];
const COLUMNS: usize = 4;
/// Quantas receitas de uma peca a tela mostra.
const CHOICES: usize = 16;
/// Batidas e estirar a esquerda, que tiram trabalho; o que poe trabalho a direita.
const GRID: [Step; 8] = [
    Step::HitLight,
    Step::HitMedium,
    Step::Punch,
    Step::Bend,
    Step::HitHard,
    Step::Draw,
    Step::Upset,
    Step::Shrink,
];
const PLAN_AT: [f32; 2] = [22.0, 46.0];
const WELD_AT: [f32; 2] = [138.0, 46.0];
const RULES_AT: [f32; 2] = [60.0, 7.0];
const RULE_HEIGHT: f32 = 16.0;
const LAST_AT: [f32; 2] = [64.0, 30.0];
const LAST: f32 = 12.0;
const BAR_AT: [f32; 2] = [12.0, 98.0];
const BAR_HEIGHT: f32 = 6.0;
const NOTICE_Y: f32 = 111.0;

const WHITE: u32 = 0xFFFF_FFFF;
const LIGHT: u32 = 0xFFA8_A8A8;
const BASE: u32 = 0xFF8B_8B8B;
const SHADE: u32 = 0xFF55_5555;
const DARK: u32 = 0xFF37_3737;
const MET: u32 = 0xFF2E_9E3A;
const UNMET: u32 = 0xFFB4_3428;
const LOSS: u32 = 0xFF7A_0C0C;
const GAIN: u32 = 0xFF0C_4A14;
const ICON: f32 = 10.0;

/// O que esta sob o ponteiro.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target {
    Step(Step),
    Choice(usize),
    Plan(Option<usize>),
    Weld,
    Rule(Rule),
    Bar(Shown),
}

impl Target {
    fn button(self) -> Option<i32> {
        match self {
            Self::Step(step) => Some(step.id()),
            Self::Choice(choice) => Some(CHOOSE + choice as i32),
            Self::Plan(Some(_)) => Some(CHANGE_PLAN),
            Self::Weld => Some(WELD),
            Self::Plan(None) | Self::Rule(_) | Self::Bar(_) => None,
        }
    }
}

fn rules(shown: Shown) -> &'static [Rule] {
    shown.plan.map_or(&[], |plan| RECIPES[plan].rules)
}

fn cell_at(index: usize) -> [f32; 2] {
    let (column, row) = (index % COLUMNS, index / COLUMNS);
    [GRID_AT[0] + 18.0 * column as f32, GRID_AT[1] + 18.0 * row as f32]
}

/// As oito primeiras receitas ficam na grade dos golpes; as outras, nas linhas acima dela.
fn choice_at(index: usize) -> [f32; 2] {
    let [x, y] = cell_at(index);
    if index < GRID.len() { [x, y] } else { [x, 2.0 * GRID_AT[1] + 18.0 - y] }
}

fn rule_at(index: usize) -> [f32; 2] {
    [RULES_AT[0] + 20.0 * index as f32, RULES_AT[1]]
}

/// O ultimo golpe fica a direita.
fn last_at(age: usize) -> [f32; 2] {
    [LAST_AT[0] + 18.0 * (REMEMBERED - 1 - age) as f32, LAST_AT[1]]
}

fn target_at(shown: Shown, [x, y]: [f32; 2]) -> Option<Target> {
    let inside = |[left, top]: [f32; 2], [width, height]: [f32; 2]| {
        (left..left + width).contains(&x) && (top..top + height).contains(&y)
    };
    let button = |at| inside(at, [BUTTON, BUTTON]);
    if button(PLAN_AT) {
        return Some(Target::Plan(shown.plan));
    }
    if button(WELD_AT) {
        return Some(Target::Weld);
    }
    if inside([BAR_AT[0], BAR_AT[1] - 3.0], [LIMIT as f32 + 1.0, BAR_HEIGHT + 6.0]) {
        return Some(Target::Bar(shown));
    }
    if let Some(rule) = rules(shown).iter().enumerate().find(|(index, _)| button(rule_at(*index))) {
        return Some(Target::Rule(*rule.1));
    }
    if shown.is_choosing() {
        let cell = (0..CHOICES).find(|index| button(choice_at(*index)))?;
        return shown.choices().nth(cell).map(Target::Choice);
    }
    let cell = (0..GRID.len()).find(|index| button(cell_at(*index)))?;
    Some(Target::Step(GRID[cell]))
}

fn draw_button(draw: &mut dyn DrawContext, [x, y]: [f32; 2], face: u32) {
    draw.fill([x, y, BUTTON, BUTTON], DARK);
    draw.fill([x, y, BUTTON - 1.0, BUTTON - 1.0], WHITE);
    draw.fill([x + 1.0, y + 1.0, BUTTON - 2.0, BUTTON - 2.0], face);
}

fn draw_sprite(draw: &mut dyn DrawContext, name: &str, [x, y]: [f32; 2]) {
    draw.sprite(name, [0.0, 0.0, ICON, ICON], [x, y, ICON, ICON], None);
}

fn draw_kind(draw: &mut dyn DrawContext, kind: Kind, at: [f32; 2]) {
    let name = match kind {
        Kind::Hit => "frg:anvil/hit",
        Kind::Draw => "frg:anvil/draw",
        Kind::Punch => "frg:anvil/punch",
        Kind::Bend => "frg:anvil/bend",
        Kind::Upset => "frg:anvil/upset",
        Kind::Shrink => "frg:anvil/shrink",
    };
    draw_sprite(draw, name, at);
}

fn step_name(step: Step) -> &'static str {
    match step {
        Step::HitLight => "frg.anvil.step.hit_light",
        Step::HitMedium => "frg.anvil.step.hit_medium",
        Step::HitHard => "frg.anvil.step.hit_hard",
        other => kind_name(other.kind()),
    }
}

fn kind_name(kind: Kind) -> &'static str {
    match kind {
        Kind::Hit => "frg.anvil.step.hit",
        Kind::Draw => "frg.anvil.step.draw",
        Kind::Punch => "frg.anvil.step.punch",
        Kind::Bend => "frg.anvil.step.bend",
        Kind::Upset => "frg.anvil.step.upset",
        Kind::Shrink => "frg.anvil.step.shrink",
    }
}

fn order_name(order: Order) -> &'static str {
    match order {
        Order::Last => "frg.anvil.order.last",
        Order::SecondLast => "frg.anvil.order.second_last",
        Order::ThirdLast => "frg.anvil.order.third_last",
        Order::NotLast => "frg.anvil.order.not_last",
    }
}

/// O que cada espaco aceita.
struct Table {
    hammer: ItemKey,
    flux: ItemKey,
    metals: Metals,
    /// O que se bate frio e nao e metal.
    cold: [ItemKey; COLD.len()],
}

#[mod_api::horizon_part]
impl MenuPart for Table {
    fn menu_slot_rules(&self, _: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        if event.container != MenuContainer::Main {
            return;
        }
        let item = event.stack.item();
        match event.slot {
            MAIN | SECOND => {
                event.may_place &= self.metals.piece(item).is_some() || self.cold.contains(&item);
                event.max_stack = 1;
            }
            HAMMER => event.may_place &= item == self.hammer,
            FLUX => event.may_place &= item == self.flux,
            _ => {}
        }
    }
}

/// O martelo abre uma bigorna na rocha.
struct Hammer {
    blocks: Blocks,
    rocks: [(BlockKey, &'static str); ROCKS.len()],
}

#[mod_api::horizon_part]
impl ItemPart for Hammer {
    fn use_on(
        &self,
        host: HostSide<'_>,
        event: &mut UseOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let look = |host: &dyn Host| {
            let level = host.player(event.player)?.level(host)?;
            let block = block_at(host, level, event.pos)?;
            let rock = self.rocks.iter().find(|(key, _)| *key == block)?.1;
            let open = block_at(host, level, above(event.pos)) == Some(self.blocks.air);
            (event.face == [0, 1, 0] && open).then_some((level, rock))
        };
        match host {
            HostSide::Client(host) => look(host).map(|_| InteractionResult::Consume),
            HostSide::Server(host) => {
                let (level, rock) = look(host)?;
                place_with(host, level, event.pos, self.blocks.rock_anvil, &[("rock", rock)]);
                Some(InteractionResult::SuccessServer)
            }
        }
    }
}

/// Avisa que a peca ja levou golpes.
struct Worked;

#[mod_api::horizon_part]
impl ItemPart for Worked {
    fn tooltip(&self, _: &dyn ClientHost, event: &mut TooltipEvent<'_>) {
        if event.stack.get(&WorkData).is_some() {
            event.lines.push((Text::translate("frg.anvil.worked", vec![]), 0xFFAA_AAAA));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn recipe_at(name: &str) -> usize {
        RECIPES.iter().position(|recipe| recipe.id.ends_with(name)).unwrap()
    }

    fn shown() -> Shown {
        let pickaxe = Some(recipe_at("/copper_pickaxe_head"));
        Shown {
            work: 49,
            target: 105,
            plan: pickaxe,
            last: [Some(Step::Punch), Some(Step::HitLight), None],
            first: pickaxe,
            tier: 1,
            notice: Some(3),
            needs: 648,
        }
    }

    #[test]
    fn work_survives_a_round_trip_and_damaged_data_stays_in_the_bar() {
        let progress = Progress { work: 49, total: 7, last: shown().last };
        let work = Work { progress, plan: Some(&RECIPES[1]) };
        assert_eq!(WorkData.decode(&WorkData.encode(work)), Some(work));

        let broken = Compound::from([
            ("Work".into(), Tag::Int(i32::MAX)),
            ("Last".into(), Tag::List(vec![Tag::Int(99), Tag::Int(-1)])),
            (PLAN.into(), Tag::String("tfc:anvil/nada".into())),
        ]);
        let work = WorkData.decode(&Tag::Compound(broken)).unwrap();
        let expected = Progress { work: LIMIT, total: 1, last: [None; REMEMBERED] };
        assert_eq!(work, Work { progress: expected, plan: None });
    }

    #[test]
    fn the_screen_reads_what_the_server_sends() {
        assert_eq!(Shown::from_data(&shown().to_data()), shown());
        // Antes do primeiro envio, os dados chegam vazios.
        assert_eq!(Shown::from_data(&[]), Shown::default());
    }

    /// A grade tem lugar para tudo o que uma peca pode virar.
    #[test]
    fn every_choice_of_a_piece_fits_the_grid() {
        for first in 0..RECIPES.len() {
            let shown = Shown { plan: None, first: Some(first), tier: i32::MAX, ..shown() };
            assert!((1..=CHOICES).contains(&shown.choices().count()), "{}", RECIPES[first].id);
            assert!(shown.choices().any(|choice| choice == first));
        }
    }

    /// O que passar do numero declarado o jogo corta, sem avisar.
    #[test]
    fn the_menu_declares_every_number_the_screen_needs() {
        let menu = include_str!("../data/frg/horizon/menu/anvil.json");
        let declared = format!("\"data_slots\": {},", shown().to_data().len());
        assert!(menu.contains(&declared), "{menu}");
    }

    #[test]
    fn a_notice_expires() {
        let (mut items, mut nbt) = (Vec::new(), Compound::new());
        let mut bench = Bench { items: &mut items, nbt: &mut nbt };
        bench.set_notice(Some("ruined"), 100);
        assert_eq!(bench.notice(100).map(|notice| NOTICES[notice]), Some("ruined"));
        assert_eq!(bench.notice(159).map(|notice| NOTICES[notice]), Some("ruined"));
        assert_eq!(bench.notice(160), None);
        assert!(nbt.is_empty());
    }

    #[test]
    fn a_notice_about_a_piece_leaves_with_it() {
        let (mut items, mut nbt) = (Vec::new(), Compound::new());
        let mut bench = Bench { items: &mut items, nbt: &mut nbt };
        bench.set_notice(Some("cold"), 100);
        assert_eq!(bench.notice(100), None);
        assert!(nbt.is_empty());
        assert!(!is_past("cold", true) && is_past("empty", true) && !is_past("empty", false));
        assert!(["ruined", "no_hammer"].iter().all(|notice| !is_past(notice, false)));
    }

    #[test]
    fn clicks_reach_steps_choices_and_plan() {
        let click = |shown, [x, y]: [f32; 2]| {
            target_at(shown, [x + 1.0, y + 1.0]).and_then(Target::button)
        };
        assert_eq!(click(shown(), cell_at(0)), Some(Step::HitLight.id()));
        assert_eq!(click(shown(), cell_at(7)), Some(Step::Shrink.id()));
        assert_eq!(click(shown(), PLAN_AT), Some(CHANGE_PLAN));
        assert_eq!(click(shown(), WELD_AT), Some(WELD));
        assert_eq!(click(shown(), rule_at(0)), None);
        let choosing = Shown { plan: None, ..shown() };
        // As do lingote de cobre enchem a grade, sem as do lingote duplo entre elas, e sobra uma.
        for (cell, name) in [
            (0, "/copper_pickaxe_head"),
            (3, "/copper_hoe_head"),
            (5, "/copper_screwdriver_tip"),
            (6, "/copper_saw_blade"),
            (7, "/copper_bolt_from_ingot"),
            (8, "/tree_tap"),
        ] {
            let chosen = Some(CHOOSE + recipe_at(name) as i32);
            assert_eq!(click(choosing, choice_at(cell)), chosen, "{name}");
        }
        // Uma bigorna fraca nao oferece o que nao faz.
        assert_eq!(click(Shown { tier: 0, ..choosing }, cell_at(0)), None);
        assert_eq!(target_at(shown(), [0.0, 0.0]), None);
    }

    /// Nada na tela se sobrepoe, e tudo cabe nela.
    #[test]
    fn nothing_on_the_screen_overlaps() {
        let mut boxes: Vec<[f32; 4]> = Vec::new();
        let mut add = |[x, y]: [f32; 2], width, height| boxes.push([x, y, x + width, y + height]);
        SLOTS_AT.iter().for_each(|[x, y]| add([x - 1.0, y - 1.0], 18.0, 18.0));
        (0..GRID.len()).for_each(|index| add(cell_at(index), BUTTON, BUTTON));
        (0..REMEMBERED).for_each(|index| add(rule_at(index), BUTTON, RULE_HEIGHT));
        (0..REMEMBERED).for_each(|age| add(last_at(age), LAST, LAST));
        add(PLAN_AT, BUTTON, BUTTON);
        add(WELD_AT, BUTTON, BUTTON);
        add([BAR_AT[0] - 1.0, BAR_AT[1] - 3.0], LIMIT as f32 + 3.0, BAR_HEIGHT + 6.0);
        add([4.0, NOTICE_Y], SCREEN[0] - 8.0, 8.0);
        add(INVENTORY_AT, 162.0, 76.0);
        apart(&boxes);
        // Ao escolher a receita, regras e ultimos golpes dao lugar as linhas de cima.
        let steps = SLOTS_AT.len()..SLOTS_AT.len() + GRID.len() + 2 * REMEMBERED;
        let choices = (0..CHOICES).map(choice_at).map(|[x, y]| [x, y, x + BUTTON, y + BUTTON]);
        boxes.splice(steps, choices);
        apart(&boxes);
    }

    fn apart(boxes: &[[f32; 4]]) {
        for (index, a) in boxes.iter().enumerate() {
            assert!(a[0] >= 0.0 && a[1] >= 0.0 && a[2] <= SCREEN[0] && a[3] <= SCREEN[1], "{a:?}");
            for b in &boxes[index + 1..] {
                let apart = a[2] <= b[0] || b[2] <= a[0] || a[3] <= b[1] || b[3] <= a[1];
                assert!(apart, "{a:?} sobre {b:?}");
            }
        }
    }
}
