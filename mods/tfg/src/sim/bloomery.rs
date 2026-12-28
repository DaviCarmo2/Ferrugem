// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! Forja de lupas: transforma minerio de ferro e carvao em lupas, que a bigorna vira ferro forjado.
//!
//! Referencia de comportamento: `BloomeryBlock`, `BloomeryBlockEntity`, `MoltenBlock` e
//! `BloomBlockEntity` do TerraFirmaCraft embutido no TerraFirmaGreg Core 0.9.38, com a receita do
//! TerraFirmaGreg. Numeros e fontes em `docs/reference/IRON.md`. Implementacao propria.

use super::casting::{INGOT_MB, LOADS, Turns, pieces};
use super::metal::Metal;

pub const CHARCOAL: &str = "minecraft:charcoal";
/// Quantos itens cabem por andar da chamine.
pub const PER_LEVEL: i32 = 16;
pub const MAX_LEVELS: i32 = 3;
/// Doze minutos e meio.
pub const DURATION: i64 = 15_000;
/// De quantos em quantos ticks a forja confere a estrutura e a carga.
pub const CHECK_TICKS: i64 = 20;
/// Camadas de um bloco inteiro da coluna derretida.
pub const COLUMN_LAYERS: i32 = 4;
/// Camadas de um bloco inteiro de lupas.
pub const BLOOM_LAYERS: i32 = 8;

type Pos = [i32; 3];

/// O que a estrutura precisa saber de um bloco.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    /// Pedra, tijolo e o que mais segura o fogo.
    Wall,
    /// Ar ou coluna derretida.
    Hollow,
    Bloom,
    Other,
}

/// O portao e o lado para onde ele da.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gate {
    pub pos: Pos,
    /// Passo horizontal para fora da forja.
    pub out: Pos,
}

const UP: Pos = [0, 1, 0];
const DOWN: Pos = [0, -1, 0];

fn plus(a: Pos, b: Pos) -> Pos {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

/// As duas direcoes horizontais ao lado de `out`.
fn across([x, _, z]: Pos) -> [Pos; 2] {
    [[z, 0, x], [-z, 0, -x]]
}

impl Gate {
    /// O miolo, onde a lupa se forma.
    pub fn core(self) -> Pos {
        plus(self.pos, self.out.map(|step| -step))
    }

    /// Se o portao para em pe: paredes dos dois lados, em cima e embaixo. `None` quando falta ver
    /// um dos blocos.
    pub fn stands(self, look: impl Fn(Pos) -> Option<Cell>) -> Option<bool> {
        let [left, right] = across(self.out);
        all([left, right, UP, DOWN].map(|step| Some(look(plus(self.pos, step))? == Cell::Wall)))
    }

    /// Andares da chamine que valem, ou zero se a forja nao esta montada. `None` quando falta ver
    /// um dos blocos: em regiao que nao carregou, nada se decide.
    pub fn levels(self, look: impl Fn(Pos) -> Option<Cell>) -> Option<i32> {
        let core = self.core();
        let is_wall = |pos| Some(look(pos)? == Cell::Wall);
        let [left, right] = across(self.out);
        let back = self.out.map(|step| -step);
        let base = [
            Some(matches!(look(core)?, Cell::Hollow | Cell::Bloom)),
            is_wall(plus(core, DOWN)),
            is_wall(plus(core, back)),
            is_wall(plus(core, left)),
            is_wall(plus(core, right)),
            is_wall(plus(self.pos, left)),
            is_wall(plus(self.pos, right)),
            is_wall(plus(self.pos, DOWN)),
        ];
        let ring = |center: Pos| {
            all([self.out, back, left, right].map(|step| is_wall(plus(center, step))))
        };
        if !all(base)? || !ring(plus(core, UP))? {
            return Some(0);
        }
        for level in 1..=MAX_LEVELS {
            let center = plus(core, [0, level, 0]);
            if look(center)? != Cell::Hollow || !ring(center)? {
                return Some(level - 1);
            }
        }
        Some(MAX_LEVELS)
    }
}

/// `true` so se todas valem. Uma falsa basta para decidir, mesmo com outra desconhecida.
fn all<const N: usize>(answers: [Option<bool>; N]) -> Option<bool> {
    if answers.contains(&Some(false)) {
        return Some(false);
    }
    answers.iter().all(Option::is_some).then_some(true)
}

/// Um item que entra na forja.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Input {
    pub item: &'static str,
    /// Quanto ferro ele rende. Zero e o carvao.
    pub iron_mb: i32,
}

/// Carvao vegetal, e tudo o que derrete em ferro.
pub fn inputs() -> impl Iterator<Item = Input> {
    let ores = LOADS.into_iter().filter_map(|load| match load.turns {
        Turns::Melts(metal, metal_mb) => Some((load.item, metal, metal_mb)),
        _ => None,
    });
    let pieces = pieces().map(|piece| (piece.item, piece.metal, piece.metal_mb));
    let iron = ores.chain(pieces).filter(|(_, metal, _)| metal.molten() == Metal::CastIron);
    let iron = iron.map(|(item, _, iron_mb)| Input { item, iron_mb });
    [Input { item: CHARCOAL, iron_mb: 0 }].into_iter().chain(iron)
}

pub fn input(item: &str) -> Option<Input> {
    inputs().find(|input| input.item == item)
}

/// A carga da forja e o fogo dela.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Bloomery {
    /// Na ordem em que entrou. O que sobra sai do fim.
    pub load: Vec<(Input, i32)>,
    /// O tick em que acendeu.
    pub lit_at: Option<i64>,
}

impl Bloomery {
    pub fn count(&self) -> i32 {
        self.load.iter().map(|(_, count)| count).sum()
    }

    pub fn iron(&self) -> i32 {
        self.load.iter().map(|(input, count)| input.iron_mb * count).sum()
    }

    pub fn charcoal(&self) -> i32 {
        self.load.iter().filter(|(input, _)| input.iron_mb == 0).map(|(_, count)| count).sum()
    }

    /// Quantas lupas esta carga rende. O que sobra se perde.
    pub fn yields(&self) -> i32 {
        (self.iron() / INGOT_MB).min(self.charcoal())
    }

    pub fn add(&mut self, input: Input, count: i32) {
        if count <= 0 {
            return;
        }
        match self.load.last_mut() {
            Some((last, held)) if *last == input => *held += count,
            _ => self.load.push((input, count)),
        }
    }

    /// Quanto entra de cada monte solto na chamine, na ordem deles, ate encher `capacity`. Vazia,
    /// a forja so comeca quando ve ferro e carvao.
    pub fn wanted(&self, heaps: &[(Input, i32)], capacity: i32) -> Vec<i32> {
        let has = |iron: bool| heaps.iter().any(|(input, _)| (input.iron_mb > 0) == iron);
        let ready = !self.load.is_empty() || has(true) && has(false);
        let mut room = if ready { (capacity - self.count()).max(0) } else { 0 };
        let take = |(_, count): &(Input, i32)| {
            let taken = room.min(*count).max(0);
            room -= taken;
            taken
        };
        heaps.iter().map(take).collect()
    }

    /// Solta o que passa de `capacity`, do ultimo para o primeiro. Se algo cai, o fogo apaga.
    pub fn spill(&mut self, capacity: i32) -> Vec<(Input, i32)> {
        let mut fallen = Vec::new();
        let mut extra = self.count() - capacity.max(0);
        while extra > 0
            && let Some((input, held)) = self.load.last_mut()
        {
            let taken = extra.min(*held);
            fallen.push((*input, taken));
            *held -= taken;
            extra -= taken;
            if *held == 0 {
                self.load.pop();
            }
        }
        if !fallen.is_empty() {
            self.lit_at = None;
        }
        fallen
    }

    /// Acende. `false` sem ferro dentro. A proporcao nao e conferida, como na referencia.
    pub fn light(&mut self, now: i64) -> bool {
        if self.iron() == 0 {
            return false;
        }
        self.lit_at.get_or_insert(now);
        true
    }

    /// Ticks que faltam, com a forja acesa.
    pub fn remaining(&self, now: i64) -> Option<i64> {
        self.lit_at.map(|at| (DURATION - now.saturating_sub(at)).clamp(0, DURATION))
    }

    /// Gasta a carga, apaga e devolve quantas lupas saem.
    pub fn finish(&mut self) -> i32 {
        std::mem::take(self).yields()
    }

    /// Camadas da coluna em cada bloco, do miolo para cima.
    pub fn column(&self) -> [i32; MAX_LEVELS as usize] {
        let count = self.count();
        let layers = if count > 0 { (COLUMN_LAYERS * count / PER_LEVEL).max(1) } else { 0 };
        [0, 1, 2].map(|block| (layers - COLUMN_LAYERS * block).clamp(0, COLUMN_LAYERS))
    }
}

/// Camadas do bloco de lupas com `count` das `whole` que nasceram. Zero quando acabou.
pub fn bloom_layers(count: i32, whole: i32) -> i32 {
    if count <= 0 {
        return 0;
    }
    if whole <= BLOOM_LAYERS {
        return count.min(BLOOM_LAYERS);
    }
    (BLOOM_LAYERS * count / whole).clamp(1, BLOOM_LAYERS)
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    const GATE: Gate = Gate { pos: [10, 64, 10], out: [0, 0, -1] };

    /// Uma forja com `levels` andares de parede e o portao virado para `out`.
    fn build(gate: Gate, levels: i32) -> HashMap<Pos, Cell> {
        let core = gate.core();
        let mut world = HashMap::from([(gate.pos, Cell::Other), (core, Cell::Hollow)]);
        let sides = [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]];
        let walls = [plus(core, DOWN), plus(gate.pos, DOWN)].into_iter();
        let walls = walls.chain(across(gate.out).map(|side| plus(gate.pos, side)));
        let rings = (0..=levels).flat_map(|level| {
            sides.map(|side| plus(plus(core, [0, level, 0]), side))
        });
        for wall in walls.chain(rings) {
            world.entry(wall).or_insert(Cell::Wall);
        }
        world
    }

    fn look(world: &HashMap<Pos, Cell>) -> impl Fn(Pos) -> Option<Cell> + '_ {
        |pos| Some(world.get(&pos).copied().unwrap_or(Cell::Hollow))
    }

    fn small_ore() -> Input {
        input("tfg:small_hematite").unwrap()
    }

    fn charcoal() -> Input {
        input(CHARCOAL).unwrap()
    }

    fn loaded(parts: &[(Input, i32)]) -> Bloomery {
        let mut bloomery = Bloomery::default();
        for (input, count) in parts {
            bloomery.add(*input, *count);
        }
        bloomery
    }

    #[test]
    fn the_structure_works_in_every_direction_and_up_to_three_levels() {
        for out in [[0, 0, -1], [0, 0, 1], [1, 0, 0], [-1, 0, 0]] {
            let gate = Gate { out, ..GATE };
            for levels in 1..=5 {
                let world = build(gate, levels);
                assert_eq!(gate.stands(look(&world)), Some(true));
                assert_eq!(gate.levels(look(&world)), Some(levels.min(MAX_LEVELS)), "{out:?}");
            }
        }
    }

    /// 11 paredes para um andar e 19 para tres, e nenhuma delas sobra.
    #[test]
    fn every_wall_counts() {
        for (levels, walls) in [(1, 11), (2, 15), (3, 19)] {
            let world = build(GATE, levels);
            let wall = |(pos, cell): (&Pos, &Cell)| (*cell == Cell::Wall).then_some(*pos);
            let all: Vec<_> = world.iter().filter_map(wall).collect();
            assert_eq!(all.len(), walls);
            for pos in all {
                let mut broken = world.clone();
                broken.insert(pos, Cell::Other);
                let left = GATE.levels(look(&broken)).unwrap();
                let above = pos[1] - GATE.pos[1];
                assert_eq!(left, if above > 1 { above - 1 } else { 0 }, "{pos:?}");
            }
        }
    }

    #[test]
    fn a_blocked_chimney_is_shorter_and_a_bloom_only_fits_in_the_core() {
        let core = GATE.core();
        let mut world = build(GATE, 3);
        world.insert(core, Cell::Bloom);
        assert_eq!(GATE.levels(look(&world)), Some(3));
        world.insert(plus(core, [0, 2, 0]), Cell::Bloom);
        assert_eq!(GATE.levels(look(&world)), Some(1));
        world.insert(core, Cell::Other);
        assert_eq!(GATE.levels(look(&world)), Some(0));
    }

    #[test]
    fn the_gate_falls_without_a_wall_on_any_side() {
        for step in [[1, 0, 0], [-1, 0, 0], UP, DOWN] {
            let mut world = build(GATE, 1);
            world.insert(plus(GATE.pos, step), Cell::Hollow);
            assert_eq!(GATE.stands(look(&world)), Some(false), "{step:?}");
        }
        // Atras e na frente nao ha parede para faltar.
        let mut world = build(GATE, 1);
        world.insert(plus(GATE.core(), [0, 0, 1]), Cell::Hollow);
        assert_eq!(GATE.stands(look(&world)), Some(true));
    }

    #[test]
    fn a_region_that_is_not_loaded_decides_nothing() {
        let world = build(GATE, 3);
        let hidden = plus(GATE.core(), [1, 2, 0]);
        let seen = look(&world);
        assert_eq!(GATE.levels(|pos| if pos == hidden { None } else { seen(pos) }), None);
        assert_eq!(GATE.levels(|_| None), None);
        assert_eq!(GATE.stands(|_| None), None);
    }

    #[test]
    fn only_charcoal_and_what_melts_into_iron_go_in() {
        for (item, iron_mb) in [
            (CHARCOAL, 0),
            ("tfg:small_hematite", 16),
            ("tfg:small_limonite", 16),
            ("tfg:small_magnetite", 16),
            ("minecraft:iron_ingot", 144),
            ("tfg:raw_iron_bloom", 144),
            ("tfg:wrought_iron_double_ingot", 288),
        ] {
            assert_eq!(input(item).map(|input| input.iron_mb), Some(iron_mb), "{item}");
        }
        for item in ["minecraft:coal", "tfg:small_native_copper", "minecraft:copper_ingot"] {
            assert_eq!(input(item), None, "{item}");
        }
    }

    /// Quantas lupas de minerio pequeno cada tamanho rende, no melhor caso.
    #[test]
    fn small_ore_yields_one_three_and_four_blooms() {
        for (levels, blooms) in [(1, 1), (2, 3), (3, 4)] {
            let capacity = levels * PER_LEVEL;
            let best = (0..=capacity)
                .map(|ore| loaded(&[(small_ore(), ore), (charcoal(), capacity - ore)]).yields())
                .max();
            assert_eq!(best, Some(blooms));
        }
        let ingot = input("minecraft:iron_ingot").unwrap();
        assert_eq!(loaded(&[(ingot, 24), (charcoal(), 24)]).yields(), 24);
    }

    #[test]
    fn an_empty_bloomery_waits_for_both_and_then_takes_either() {
        let mut bloomery = Bloomery::default();
        assert_eq!(bloomery.wanted(&[(small_ore(), 9)], 16), [0]);
        assert_eq!(bloomery.wanted(&[(charcoal(), 9)], 16), [0]);
        let heaps = [(small_ore(), 9), (charcoal(), 1)];
        assert_eq!(bloomery.wanted(&heaps, 16), [9, 1]);
        for ((input, _), taken) in heaps.into_iter().zip([9, 1]) {
            bloomery.add(input, taken);
        }
        assert_eq!(bloomery.wanted(&[(small_ore(), 9)], 16), [6]);
        assert_eq!(bloomery.wanted(&[(charcoal(), 2), (small_ore(), 9)], 16), [2, 4]);
        // Uma chamine que encurtou nao puxa mais nada.
        assert_eq!(bloomery.wanted(&[(small_ore(), 9)], 0), [0]);
    }

    #[test]
    fn what_does_not_fit_falls_from_the_last_to_the_first_and_puts_the_fire_out() {
        let mut bloomery = loaded(&[(small_ore(), 18), (charcoal(), 2), (small_ore(), 9)]);
        assert!(bloomery.light(5));
        assert_eq!(bloomery.spill(32), []);
        assert_eq!(bloomery.lit_at, Some(5));
        assert_eq!(bloomery.spill(16), [(small_ore(), 9), (charcoal(), 2), (small_ore(), 2)]);
        assert_eq!((bloomery.count(), bloomery.lit_at), (16, None));
        assert_eq!(bloomery.spill(0), [(small_ore(), 16)]);
        assert_eq!(bloomery, Bloomery::default());
    }

    #[test]
    fn it_burns_for_the_whole_time_and_spends_everything() {
        let mut bloomery = loaded(&[(small_ore(), 14), (charcoal(), 2)]);
        assert!(bloomery.light(100));
        // Acender de novo nao recomeca.
        assert!(bloomery.light(9_000));
        assert_eq!(bloomery.remaining(100), Some(DURATION));
        assert_eq!(bloomery.remaining(100 + DURATION - 1), Some(1));
        assert_eq!(bloomery.remaining(1_000_000), Some(0));
        assert_eq!(bloomery.finish(), 1);
        assert_eq!(bloomery, Bloomery::default());
        assert_eq!(bloomery.remaining(0), None);
    }

    #[test]
    fn only_iron_lights_it_even_when_nothing_will_come_out() {
        assert!(!Bloomery::default().light(0));
        assert!(!loaded(&[(charcoal(), 5)]).light(0));
        let mut poor = loaded(&[(small_ore(), 8), (charcoal(), 1)]);
        assert!(poor.light(0));
        assert_eq!(poor.finish(), 0);
    }

    #[test]
    fn the_column_grows_four_layers_a_level() {
        for (count, column) in [
            (0, [0, 0, 0]),
            (1, [1, 0, 0]),
            (10, [2, 0, 0]),
            (16, [4, 0, 0]),
            (20, [4, 1, 0]),
            (40, [4, 4, 2]),
            (48, [4, 4, 4]),
        ] {
            assert_eq!(loaded(&[(small_ore(), count)]).column(), column, "{count}");
        }
    }

    #[test]
    fn the_bloom_block_shrinks_one_layer_a_bloom_until_eight() {
        assert_eq!([0, 1, 4, 8].map(|count| bloom_layers(count, 8)), [0, 1, 4, 8]);
        assert_eq!([4, 1].map(|count| bloom_layers(count, 4)), [4, 1]);
        assert_eq!([24, 23, 12, 2, 1, 0].map(|count| bloom_layers(count, 24)), [8, 7, 4, 1, 1, 0]);
    }
}
