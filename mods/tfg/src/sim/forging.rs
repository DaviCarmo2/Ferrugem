//! Bigorna: golpes, regras, receitas, solda e bonus de forja.
//!
//! Referencia de comportamento: `ForgeStep`, `ForgeRule`, `AnvilRecipe`, `WeldingRecipe` e
//! `ForgingBonus` do TerraFirmaCraft embutido no TerraFirmaGreg Core 0.9.38, com as receitas e os
//! limites do TerraFirmaGreg. Numeros em `docs/reference/COPPER_CHAIN.md`, secao 10, e em
//! `BRONZE.md`, `IRON.md` e `STEEL.md`, na mesma pasta. Implementacao propria.
//!
//! Ainda fora desta etapa: as regras do tipo "em qualquer posicao", que nenhuma receita daqui usa.

use super::casting::{
    BRONZE_DOUBLE_INGOT, BRONZE_DOUBLE_PLATE, BRONZE_INGOT, BRONZE_PLATE, COPPER_BOLT,
    COPPER_DOUBLE_INGOT, COPPER_DOUBLE_PLATE, COPPER_INGOT, COPPER_PLATE, COPPER_ROD,
    HIGH_CARBON_INGOT, PIG_IRON_INGOT, RAW_BLOOM, REFINED_BLOOM, SAW_BLADE, SCREWDRIVER_TIP,
    SMALL_SPRING, STEEL_DOUBLE_INGOT, STEEL_DOUBLE_PLATE, STEEL_INGOT, STEEL_PLATE, TUYERES,
    WIRE_CUTTER_HEAD, WRENCH_HEAD, WROUGHT_DOUBLE_INGOT, WROUGHT_DOUBLE_PLATE, WROUGHT_INGOT,
    WROUGHT_PLATE,
};
use super::java_random::draw_by_name;

/// Fim da barra de trabalho. Passou dele, ou de zero para baixo, a peca se perde.
pub const LIMIT: i32 = 150;
/// O alvo fica entre 40 e 113.
const LOWEST_TARGET: i32 = 40;
const TARGETS: u32 = 74;

/// Quantos dos ultimos golpes as regras olham.
pub const REMEMBERED: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    HitLight,
    HitMedium,
    HitHard,
    Draw,
    Punch,
    Bend,
    Upset,
    Shrink,
}

/// O que uma regra pede. As tres batidas contam como a mesma coisa.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Hit,
    Draw,
    Punch,
    Bend,
    Upset,
    Shrink,
}

impl Step {
    pub const ALL: [Self; 8] = [
        Self::HitLight,
        Self::HitMedium,
        Self::HitHard,
        Self::Draw,
        Self::Punch,
        Self::Bend,
        Self::Upset,
        Self::Shrink,
    ];

    pub fn work(self) -> i32 {
        match self {
            Self::HitLight => -3,
            Self::HitMedium => -6,
            Self::HitHard => -9,
            Self::Draw => -15,
            Self::Punch => 2,
            Self::Bend => 7,
            Self::Upset => 13,
            Self::Shrink => 16,
        }
    }

    pub fn kind(self) -> Kind {
        match self {
            Self::HitLight | Self::HitMedium | Self::HitHard => Kind::Hit,
            Self::Draw => Kind::Draw,
            Self::Punch => Kind::Punch,
            Self::Bend => Kind::Bend,
            Self::Upset => Kind::Upset,
            Self::Shrink => Kind::Shrink,
        }
    }

    /// Numero salvo no item e mandado pela tela.
    pub fn id(self) -> i32 {
        self as i32
    }

    pub fn by_id(id: i32) -> Option<Self> {
        Self::ALL.get(usize::try_from(id).ok()?).copied()
    }
}

impl Kind {
    /// O golpe mais leve deste tipo, com que a referencia calcula o caminho mais curto.
    fn work(self) -> i32 {
        match self {
            Self::Hit => Step::HitLight.work(),
            Self::Draw => Step::Draw.work(),
            Self::Punch => Step::Punch.work(),
            Self::Bend => Step::Bend.work(),
            Self::Upset => Step::Upset.work(),
            Self::Shrink => Step::Shrink.work(),
        }
    }
}

/// Onde o golpe precisa estar entre os tres ultimos.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Order {
    Last,
    SecondLast,
    ThirdLast,
    /// Penultimo ou antepenultimo.
    NotLast,
}

impl Order {
    /// Se vale para o golpe dado ha `age` golpes, com 0 para o ultimo.
    pub fn covers(self, age: usize) -> bool {
        match self {
            Self::Last => age == 0,
            Self::SecondLast => age == 1,
            Self::ThirdLast => age == 2,
            Self::NotLast => age == 1 || age == 2,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rule {
    pub kind: Kind,
    pub order: Order,
}

const fn rule(kind: Kind, order: Order) -> Rule {
    Rule { kind, order }
}

impl Rule {
    pub fn is_met(self, last: &[Option<Step>; REMEMBERED]) -> bool {
        last.iter()
            .enumerate()
            .any(|(age, step)| self.order.covers(age) && step.map(Step::kind) == Some(self.kind))
    }
}

/// O trabalho feito em uma peca. Acompanha o item.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    pub work: i32,
    pub total: i32,
    /// Do mais recente para o mais antigo.
    pub last: [Option<Step>; REMEMBERED],
}

impl Progress {
    /// Dispensa o golpe que perderia uma peca ainda intocada.
    pub fn would_waste(&self, step: Step) -> bool {
        self.total == 0 && self.work + step.work() < 0
    }

    pub fn strike(&mut self, step: Step) {
        self.last.rotate_right(1);
        self.last[0] = Some(step);
        self.work += step.work();
        self.total = self.total.saturating_add(1);
    }

    pub fn is_ruined(&self) -> bool {
        !(0..=LIMIT).contains(&self.work)
    }
}

/// Uma receita de bigorna.
#[derive(Debug, PartialEq, Eq)]
pub struct Recipe {
    /// Nome na referencia. Vai salvo no item, e dele sai o alvo.
    pub id: &'static str,
    pub input: &'static str,
    pub result: &'static str,
    pub count: u32,
    /// Nivel minimo da bigorna.
    pub tier: i32,
    pub rules: &'static [Rule],
    /// Se o resultado ganha bonus de forja.
    pub bonus: bool,
}

// As regras sao as mesmas para todos os metais.
/// Chapas, e as etapas que limpam a lupa e o ferro-gusa.
const SHEET: &[Rule] = &[
    rule(Kind::Hit, Order::Last),
    rule(Kind::Hit, Order::SecondLast),
    rule(Kind::Hit, Order::ThirdLast),
];
const PICKAXE_HEAD: &[Rule] = &[
    rule(Kind::Punch, Order::Last),
    rule(Kind::Bend, Order::NotLast),
    rule(Kind::Draw, Order::NotLast),
];
const AXE_HEAD: &[Rule] = &[
    rule(Kind::Punch, Order::Last),
    rule(Kind::Hit, Order::SecondLast),
    rule(Kind::Upset, Order::ThirdLast),
];
const SHOVEL_HEAD: &[Rule] = &[rule(Kind::Punch, Order::Last), rule(Kind::Hit, Order::NotLast)];
const HOE_HEAD: &[Rule] = &[
    rule(Kind::Punch, Order::Last),
    rule(Kind::Hit, Order::NotLast),
    rule(Kind::Bend, Order::NotLast),
];
/// Ponta de chave de fenda, cabeca de alicate e de chave de boca.
const TOOL_TIP: &[Rule] = &[
    rule(Kind::Draw, Order::Last),
    rule(Kind::Hit, Order::SecondLast),
    rule(Kind::Hit, Order::ThirdLast),
];
const ROD: &[Rule] = &[rule(Kind::Draw, Order::Last)];
const BOLT: &[Rule] = &[
    rule(Kind::Punch, Order::Last),
    rule(Kind::Draw, Order::SecondLast),
    rule(Kind::Draw, Order::ThirdLast),
];
const SAW: &[Rule] = &[rule(Kind::Hit, Order::Last), rule(Kind::Hit, Order::SecondLast)];
const SPRING: &[Rule] = &[
    rule(Kind::Hit, Order::Last),
    rule(Kind::Bend, Order::SecondLast),
    rule(Kind::Bend, Order::ThirdLast),
];

const TUYERE: &[Rule] = &[rule(Kind::Bend, Order::Last), rule(Kind::Bend, Order::SecondLast)];

/// Uma peca comum, sem bonus.
const fn part(
    id: &'static str,
    input: &'static str,
    result: &'static str,
    tier: i32,
    rules: &'static [Rule],
) -> Recipe {
    Recipe { id, input, result, count: 1, tier, rules, bonus: false }
}

/// Uma cabeca de ferramenta ou ventaneira, com bonus.
const fn head(
    id: &'static str,
    input: &'static str,
    result: &'static str,
    tier: i32,
    rules: &'static [Rule],
) -> Recipe {
    Recipe { bonus: true, ..part(id, input, result, tier, rules) }
}

pub static RECIPES: [Recipe; 36] = [
    part("tfc:anvil/copper_sheet", COPPER_DOUBLE_INGOT, COPPER_PLATE, 1, SHEET),
    head("tfc:anvil/copper_pickaxe_head", COPPER_INGOT, "tfg:copper_pickaxe_head", 1, PICKAXE_HEAD),
    head("tfc:anvil/copper_axe_head", COPPER_INGOT, "tfg:copper_axe_head", 1, AXE_HEAD),
    head("tfc:anvil/copper_shovel_head", COPPER_INGOT, "tfg:copper_shovel_head", 1, SHOVEL_HEAD),
    head("tfc:anvil/copper_hoe_head", COPPER_INGOT, "tfg:copper_hoe_head", 1, HOE_HEAD),
    Recipe { count: 2, ..part("tfc:anvil/copper_rod", COPPER_INGOT, COPPER_ROD, 1, ROD) },
    head("tfc:anvil/copper_screwdriver_tip", COPPER_INGOT, SCREWDRIVER_TIP, 1, TOOL_TIP),
    head("tfc:anvil/copper_wire_cutter_head", COPPER_DOUBLE_INGOT, WIRE_CUTTER_HEAD, 1, TOOL_TIP),
    part("tfc:anvil/copper_small_spring", COPPER_ROD, SMALL_SPRING, 1, SPRING),
    head("tfc:anvil/copper_wrench_tip", COPPER_DOUBLE_INGOT, WRENCH_HEAD, 1, TOOL_TIP),
    head("tfc:anvil/copper_saw_blade", COPPER_INGOT, SAW_BLADE, 1, SAW),
    Recipe { count: 4, ..part("tfc:anvil/copper_bolt_from_rod", COPPER_ROD, COPPER_BOLT, 1, BOLT) },
    Recipe {
        count: 8,
        ..part("tfc:anvil/copper_bolt_from_ingot", COPPER_INGOT, COPPER_BOLT, 1, BOLT)
    },
    part("tfc:anvil/bismuth_bronze_sheet", BRONZE_DOUBLE_INGOT, BRONZE_PLATE, 2, SHEET),
    head(
        "tfc:anvil/bismuth_bronze_pickaxe_head",
        BRONZE_INGOT,
        "tfg:bismuth_bronze_pickaxe_head",
        2,
        PICKAXE_HEAD,
    ),
    head(
        "tfc:anvil/bismuth_bronze_axe_head",
        BRONZE_INGOT,
        "tfg:bismuth_bronze_axe_head",
        2,
        AXE_HEAD,
    ),
    head(
        "tfc:anvil/bismuth_bronze_shovel_head",
        BRONZE_INGOT,
        "tfg:bismuth_bronze_shovel_head",
        2,
        SHOVEL_HEAD,
    ),
    head(
        "tfc:anvil/bismuth_bronze_hoe_head",
        BRONZE_INGOT,
        "tfg:bismuth_bronze_hoe_head",
        2,
        HOE_HEAD,
    ),
    // A lupa e a excecao ao nivel do metal: a bigorna de bronze basta para tirar dela o ferro.
    part("tfc:anvil/refined_iron_bloom", RAW_BLOOM, REFINED_BLOOM, 2, SHEET),
    part("tfc:anvil/wrought_iron_from_bloom", REFINED_BLOOM, WROUGHT_INGOT, 2, SHEET),
    part("tfc:anvil/wrought_iron_sheet", WROUGHT_DOUBLE_INGOT, WROUGHT_PLATE, 3, SHEET),
    head(
        "tfc:anvil/wrought_iron_pickaxe_head",
        WROUGHT_INGOT,
        "tfg:wrought_iron_pickaxe_head",
        3,
        PICKAXE_HEAD,
    ),
    head("tfc:anvil/wrought_iron_axe_head", WROUGHT_INGOT, "tfg:wrought_iron_axe_head", 3, AXE_HEAD),
    head(
        "tfc:anvil/wrought_iron_shovel_head",
        WROUGHT_INGOT,
        "tfg:wrought_iron_shovel_head",
        3,
        SHOVEL_HEAD,
    ),
    head("tfc:anvil/wrought_iron_hoe_head", WROUGHT_INGOT, "tfg:wrought_iron_hoe_head", 3, HOE_HEAD),
    head("tfc:anvil/copper_tuyere", COPPER_DOUBLE_PLATE, TUYERES[0], 1, TUYERE),
    head("tfc:anvil/bismuth_bronze_tuyere", BRONZE_DOUBLE_PLATE, TUYERES[1], 2, TUYERE),
    head("tfc:anvil/wrought_iron_tuyere", WROUGHT_DOUBLE_PLATE, TUYERES[2], 3, TUYERE),
    head("tfc:anvil/steel_tuyere", STEEL_DOUBLE_PLATE, TUYERES[3], 4, TUYERE),
    part("tfc:anvil/high_carbon_steel_ingot", PIG_IRON_INGOT, HIGH_CARBON_INGOT, 3, SHEET),
    // Quem faz o primeiro aco e a bigorna de ferro forjado.
    part("tfc:anvil/steel_ingot", HIGH_CARBON_INGOT, STEEL_INGOT, 3, SHEET),
    part("tfc:anvil/steel_sheet", STEEL_DOUBLE_INGOT, STEEL_PLATE, 4, SHEET),
    head("tfc:anvil/steel_pickaxe_head", STEEL_INGOT, "tfg:steel_pickaxe_head", 4, PICKAXE_HEAD),
    head("tfc:anvil/steel_axe_head", STEEL_INGOT, "tfg:steel_axe_head", 4, AXE_HEAD),
    head("tfc:anvil/steel_shovel_head", STEEL_INGOT, "tfg:steel_shovel_head", 4, SHOVEL_HEAD),
    head("tfc:anvil/steel_hoe_head", STEEL_INGOT, "tfg:steel_hoe_head", 4, HOE_HEAD),
];

/// Duas pecas iguais que viram uma.
#[derive(Debug, PartialEq, Eq)]
pub struct Weld {
    pub input: &'static str,
    pub result: &'static str,
    pub tier: i32,
}

pub static WELDS: [Weld; 8] = [
    Weld { input: COPPER_INGOT, result: COPPER_DOUBLE_INGOT, tier: 0 },
    Weld { input: BRONZE_INGOT, result: BRONZE_DOUBLE_INGOT, tier: 1 },
    Weld { input: BRONZE_PLATE, result: BRONZE_DOUBLE_PLATE, tier: 1 },
    Weld { input: WROUGHT_INGOT, result: WROUGHT_DOUBLE_INGOT, tier: 2 },
    Weld { input: COPPER_PLATE, result: COPPER_DOUBLE_PLATE, tier: 0 },
    Weld { input: WROUGHT_PLATE, result: WROUGHT_DOUBLE_PLATE, tier: 2 },
    Weld { input: STEEL_INGOT, result: STEEL_DOUBLE_INGOT, tier: 3 },
    Weld { input: STEEL_PLATE, result: STEEL_DOUBLE_PLATE, tier: 3 },
];

impl Recipe {
    /// O trabalho exato que a peca precisa ter neste mundo.
    pub fn target(&self, seed: i64) -> i32 {
        LOWEST_TARGET + draw_by_name(seed, self.id, TARGETS) as i32
    }

    pub fn is_done(&self, progress: &Progress, target: i32) -> bool {
        progress.work == target && self.rules.iter().all(|rule| rule.is_met(&progress.last))
    }

    /// O bonus de quem terminou com `total` golpes.
    pub fn earned(&self, total: i32, target: i32) -> Option<Bonus> {
        if !self.bonus {
            return None;
        }
        Bonus::of(total, fewest_steps(target, self.rules))
    }
}

/// O menor numero de golpes ate `target`, pela conta da referencia. Ela supoe regras possiveis de
/// cumprir juntas e ignora os limites da barra.
fn fewest_steps(target: i32, rules: &[Rule]) -> i32 {
    // Cada regra ocupa um dos tres ultimos golpes; as mais soltas ficam com o que sobrar.
    let mut last: [Option<Kind>; REMEMBERED] = [None; REMEMBERED];
    for rule in rules {
        match rule.order {
            Order::Last => last[0] = Some(rule.kind),
            Order::SecondLast => last[1] = Some(rule.kind),
            Order::ThirdLast => last[2] = Some(rule.kind),
            Order::NotLast => {}
        }
    }
    for rule in rules.iter().filter(|rule| rule.order == Order::NotLast) {
        if last[1..].contains(&Some(rule.kind)) {
            continue;
        }
        if let Some(free) = last.iter_mut().rev().find(|slot| slot.is_none()) {
            *free = Some(rule.kind);
        }
    }
    let required: Vec<_> = last.into_iter().flatten().collect();
    let hits = required.iter().filter(|kind| **kind == Kind::Hit).count() as i32;
    let left = target - required.iter().map(|kind| kind.work()).sum::<i32>();
    // Cada batida obrigatoria pode ser media ou forte: ate mais duas vezes a leve.
    let paths = shortest_paths();
    let free = (0..=2 * hits)
        .filter_map(|extra| *paths.get(usize::try_from(left - extra * Kind::Hit.work()).ok()?)?)
        .min();
    required.len() as i32 + free.unwrap_or(i32::MAX / 2)
}

/// Golpes de 0 ate cada ponto da barra, sem sair dela.
fn shortest_paths() -> [Option<i32>; LIMIT as usize] {
    let mut paths = [None; LIMIT as usize];
    paths[0] = Some(0);
    let mut edge = vec![0];
    for steps in 1.. {
        let mut next = Vec::new();
        for from in edge {
            for step in Step::ALL {
                let to = from + step.work();
                if let Some(path @ None) = usize::try_from(to).ok().and_then(|at| paths.get_mut(at)) {
                    *path = Some(steps);
                    next.push(to);
                }
            }
        }
        if next.is_empty() {
            break;
        }
        edge = next;
    }
    paths
}

/// Bonus de forja: 1 modesto, 2 bom, 3 excelente, 4 perfeito.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bonus(i32);

impl Bonus {
    pub fn by_level(level: i32) -> Option<Self> {
        (1..=4).contains(&level).then_some(Self(level))
    }

    pub fn level(self) -> i32 {
        self.0
    }

    /// Pela razao entre golpes dados e o minimo: menos de 1,5, 2, 5 ou 10 vezes.
    fn of(total: i32, fewest: i32) -> Option<Self> {
        let below = |halves: i64| i64::from(total) * 2 < i64::from(fewest) * halves;
        [(4, 3), (3, 4), (2, 10), (1, 20)]
            .into_iter()
            .find(|(_, halves)| below(*halves))
            .map(|(level, _)| Self(level))
    }

    /// Quanto multiplica a velocidade de mineracao: de 1,2 a 1,8.
    pub fn speed(self) -> f32 {
        1.0 + 0.2 * self.0 as f32
    }

    /// De cada [`Self::WEAR_ROLLS`] desgastes, quantos a ferramenta poupa.
    pub fn spared(self) -> i32 {
        self.0
    }

    pub const WEAR_ROLLS: i32 = 8;
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    fn recipe(name: &str) -> &'static Recipe {
        RECIPES.iter().find(|recipe| recipe.id.ends_with(name)).unwrap()
    }

    /// Tudo o que da para fazer com uma peca sem perde-la, com o menor numero de golpes.
    fn reachable() -> Vec<Progress> {
        let seen = |progress: &Progress| (progress.work, progress.last.map(|s| s.map(Step::kind)));
        let start = Progress::default();
        let mut known = HashSet::from([seen(&start)]);
        let mut found = vec![start];
        let mut at = 0;
        while let Some(progress) = found.get(at).copied() {
            at += 1;
            for step in Step::ALL {
                let mut next = progress;
                next.strike(step);
                if !next.is_ruined() && known.insert(seen(&next)) {
                    found.push(next);
                }
            }
        }
        found
    }

    /// Calculados a parte, por `tools/ingame/targets.mjs`.
    #[test]
    fn targets_follow_the_world_seed_and_the_recipe() {
        let names = [
            "sheet",
            "pickaxe_head",
            "axe_head",
            "shovel_head",
            "hoe_head",
            "rod",
            "screwdriver_tip",
            "wire_cutter_head",
            "small_spring",
        ];
        for (seed, expected) in [
            (0, [69, 42, 84, 63, 90, 65, 65, 86, 100]),
            (7, [79, 105, 99, 69, 59, 54, 78, 112, 75]),
            (-1, [89, 42, 89, 77, 59, 74, 83, 102, 58]),
            (123_456_789_012_345, [110, 96, 53, 95, 113, 46, 102, 54, 58]),
        ] {
            let targets = names.map(|name| {
                recipe(&format!("copper_{name}")).target(seed)
            });
            assert_eq!(targets, expected, "semente {seed}");
        }
        for (seed, expected) in [
            (0, [99, 89, 68, 93, 104]),
            (7, [111, 76, 90, 61, 113]),
            (-1, [103, 77, 92, 57, 106]),
            (123_456_789_012_345, [59, 53, 110, 102, 53]),
        ] {
            let targets = [0, 1, 2, 3, 4].map(|at| {
                recipe(&format!("bismuth_bronze_{}", names[at])).target(seed)
            });
            assert_eq!(targets, expected, "semente {seed}");
        }
        for (seed, expected) in [
            (0, [107, 66, 48, 51, 101, 80, 109]),
            (7, [73, 73, 59, 97, 69, 86, 86]),
            (-1, [54, 81, 53, 104, 69, 80, 94]),
            (123_456_789_012_345, [53, 81, 84, 88, 49, 41, 56]),
        ] {
            let bloom = ["refined_iron_bloom", "wrought_iron_from_bloom"].map(String::from);
            let made = names[..5].iter().map(|name| format!("wrought_iron_{name}"));
            let targets: Vec<_> =
                bloom.into_iter().chain(made).map(|name| recipe(&name).target(seed)).collect();
            assert_eq!(targets, expected, "semente {seed}");
        }
        for (seed, expected) in [
            (0, [101, 87, 62, 112, 104, 112, 93, 102, 76, 56, 98]),
            (7, [69, 63, 112, 70, 44, 106, 43, 61, 65, 69, 88]),
            (-1, [87, 69, 49, 81, 61, 98, 112, 62, 63, 84, 79]),
            (123_456_789_012_345, [48, 52, 86, 90, 63, 92, 55, 73, 46, 90, 76]),
        ] {
            let made = names[..5].iter().map(|name| format!("anvil/steel_{name}"));
            let tuyeres = ["copper", "bismuth_bronze", "wrought_iron", "steel"]
                .map(|metal| format!("anvil/{metal}_tuyere"));
            let targets: Vec<_> = ["anvil/high_carbon_steel_ingot", "anvil/steel_ingot"]
                .map(String::from)
                .into_iter()
                .chain(made)
                .chain(tuyeres)
                .map(|name| recipe(&name).target(seed))
                .collect();
            assert_eq!(targets, expected, "semente {seed}");
        }
    }

    #[test]
    fn every_recipe_can_be_finished_for_every_target_with_the_best_bonus() {
        let reachable = reachable();
        for recipe in &RECIPES {
            for target in LOWEST_TARGET..LOWEST_TARGET + TARGETS as i32 {
                // Em ordem de golpes: o primeiro que serve e o mais curto.
                let done = reachable.iter().find(|progress| recipe.is_done(progress, target));
                let steps = done.expect("sem solucao").total;
                let fewest = fewest_steps(target, recipe.rules);
                assert!(steps >= fewest, "{} {target}: {steps} < {fewest}", recipe.id);
                assert_eq!(Bonus::of(steps, fewest), Some(Bonus(4)), "{} {target}", recipe.id);
            }
        }
    }

    #[test]
    fn the_target_alone_is_not_enough() {
        let sheet = recipe("copper_sheet");
        let mut progress = Progress::default();
        for step in [Step::Upset, Step::Upset, Step::Upset, Step::Upset, Step::HitLight] {
            progress.strike(step);
        }
        assert_eq!(progress.work, 49);
        assert!(!sheet.is_done(&progress, 49));
        progress.strike(Step::HitHard);
        progress.strike(Step::HitMedium);
        assert!(sheet.is_done(&progress, 34));
        assert!(!sheet.is_done(&progress, 35));
    }

    #[test]
    fn rules_look_only_at_the_last_three_steps() {
        let not_last = rule(Kind::Bend, Order::NotLast);
        let mut progress = Progress::default();
        let mut met = Vec::new();
        for step in [Step::Bend, Step::Punch, Step::Punch, Step::Punch] {
            progress.strike(step);
            met.push(not_last.is_met(&progress.last));
        }
        assert_eq!(met, [false, true, true, false]);
    }

    #[test]
    fn leaving_the_bar_ruins_the_piece_but_the_first_blow_is_forgiven() {
        let mut progress = Progress::default();
        assert!(progress.would_waste(Step::HitLight));
        assert!(!progress.would_waste(Step::Punch));
        progress.strike(Step::Punch);
        assert!(!progress.would_waste(Step::HitLight));
        progress.strike(Step::HitLight);
        assert!(progress.is_ruined());
        let full = Progress { work: LIMIT, ..Progress::default() };
        assert!(!full.is_ruined());
        assert!(Progress { work: LIMIT + 1, ..full }.is_ruined());
    }

    #[test]
    fn the_bonus_falls_as_blows_are_wasted() {
        let levels = [14, 15, 19, 20, 49, 50, 99, 100]
            .map(|total| Bonus::of(total, 10).map_or(0, Bonus::level));
        assert_eq!(levels, [4, 3, 3, 2, 2, 1, 1, 0]);
        assert_eq!(recipe("copper_sheet").earned(1, 60), None);
    }

    /// Forjar pede o nivel do metal, menos na lupa; soldar, um a menos.
    #[test]
    fn every_input_and_result_is_a_piece_of_the_metal_the_anvil_can_work() {
        use super::super::casting::piece;
        let metal = |input: &str, result| {
            let [from, into] = [input, result].map(|item| piece(item).unwrap().metal);
            // So o ferro-gusa e o alto carbono mudam de metal na bigorna.
            let refined = [PIG_IRON_INGOT, HIGH_CARBON_INGOT].contains(&input);
            assert_eq!(from != into, refined, "{input}");
            from
        };
        for recipe in &RECIPES {
            let eased = i32::from([RAW_BLOOM, REFINED_BLOOM].contains(&recipe.input));
            let tier = metal(recipe.input, recipe.result).tier() - eased;
            assert_eq!(recipe.tier, tier, "{}", recipe.id);
        }
        for weld in &WELDS {
            assert_eq!(weld.tier + 1, metal(weld.input, weld.result).tier(), "{}", weld.input);
        }
    }
}
