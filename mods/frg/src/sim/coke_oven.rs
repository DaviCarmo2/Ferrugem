// SPDX-License-Identifier: LGPL-3.0-only
// Origem: GregTech CEu Modern, https://github.com/GregTechCEu/GregTech-Modern
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! Forno de coque: um cubo oco de tijolos que assa um item por vez, sem combustivel.
//!
//! Referencia de comportamento: `CokeOvenMachine` do GregTech CEu Modern 7.5.3, com as receitas
//! do pack.

use super::grid::Pos;

/// Quanto creosoto cabe, em mB.
pub const CAPACITY: i32 = 32_000;
pub const CREOSOTE: &str = "frg:creosote";

#[derive(Debug, PartialEq, Eq)]
pub struct Recipe {
    /// Nome na referencia. Tambem e a chave salva no mundo.
    pub id: &'static str,
    /// O item, ou a etiqueta dele com `#`.
    pub input: &'static str,
    /// Quantos entram de uma vez.
    pub count: u32,
    pub result: &'static str,
    /// Creosoto que escorre, em mB.
    pub creosote: i32,
    pub ticks: i32,
}

pub static RECIPES: [Recipe; 3] = [
    Recipe {
        id: "gtceu:coke_oven/coal_to_coke",
        input: "minecraft:coal",
        count: 1,
        result: super::fuel::COKE.item,
        creosote: 500,
        ticks: 900,
    },
    Recipe {
        id: "gtceu:coke_oven/log_to_charcoal",
        input: "#minecraft:logs_that_burn",
        count: 1,
        result: "minecraft:charcoal",
        creosote: 250,
        ticks: 900,
    },
    Recipe {
        id: "tfg:coke_oven/magnesia_from_fullers_earth",
        input: "frg:fullers_earth_dust",
        count: 13,
        result: "frg:magnesia",
        creosote: 0,
        ticks: 800,
    },
];

/// Um item assando. Ele ja saiu da entrada.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Job {
    pub recipe: &'static Recipe,
    pub progress: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CokeOven {
    pub job: Option<Job>,
    pub creosote: i32,
}

impl CokeOven {
    /// Cabe o creosoto desta receita?
    pub fn has_room(&self, recipe: &Recipe) -> bool {
        self.creosote + recipe.creosote <= CAPACITY
    }

    pub fn start(&mut self, recipe: &'static Recipe) {
        self.job = Some(Job { recipe, progress: 0 });
    }

    /// Assa um tick e devolve a receita que terminou nele.
    pub fn tick(&mut self) -> Option<&'static Recipe> {
        let job = self.job.as_mut()?;
        job.progress += 1;
        if job.progress < job.recipe.ticks {
            return None;
        }
        let recipe = self.job.take()?.recipe;
        self.creosote = (self.creosote + recipe.creosote).min(CAPACITY);
        Some(recipe)
    }
}

/// O miolo do forno, atras do controlador virado para `out`.
pub fn core(pos: Pos, out: Pos) -> Pos {
    [0, 1, 2].map(|axis| pos[axis] - out[axis])
}

/// Os 25 tijolos em volta do miolo. O controlador fecha o cubo.
pub fn bricks(pos: Pos, out: Pos) -> impl Iterator<Item = Pos> {
    let core = core(pos, out);
    (0..27)
        .map(|at| [at % 3 - 1, at / 3 % 3 - 1, at / 9 - 1])
        .filter(|step| *step != [0, 0, 0])
        .map(move |step| [0, 1, 2].map(|axis| core[axis] + step[axis]))
        .filter(move |brick| *brick != pos)
}

/// O que ha em um lugar da estrutura.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    Brick,
    Air,
    Other,
}

/// O cubo esta inteiro? `None` quando parte dele nao esta carregada.
pub fn is_built(pos: Pos, out: Pos, look: impl Fn(Pos) -> Option<Cell>) -> Option<bool> {
    let mut whole = look(core(pos, out))? == Cell::Air;
    for brick in bricks(pos, out) {
        whole &= look(brick)? == Cell::Brick;
    }
    Some(whole)
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    const SIDES: [Pos; 4] = [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]];

    #[test]
    fn coal_takes_900_ticks_and_drips_half_a_bucket_of_creosote() {
        let mut oven = CokeOven::default();
        assert_eq!(oven.tick(), None);
        oven.start(&RECIPES[0]);
        assert!((0..899).all(|_| oven.tick().is_none()));
        assert_eq!(oven.creosote, 0);
        assert_eq!(oven.tick(), Some(&RECIPES[0]));
        assert_eq!((oven.job, oven.creosote), (None, 500));
    }

    #[test]
    fn a_tank_without_room_stops_the_next_item() {
        let oven = CokeOven { creosote: CAPACITY - 250, ..CokeOven::default() };
        assert!(!oven.has_room(&RECIPES[0]));
        assert!(oven.has_room(&RECIPES[1]));
    }

    #[test]
    fn the_cube_has_25_bricks_around_an_empty_middle() {
        for out in SIDES {
            let pos = [4, 70, -9];
            let bricks: HashSet<_> = bricks(pos, out).collect();
            assert_eq!(bricks.len(), 25);
            assert!(!bricks.contains(&pos) && !bricks.contains(&core(pos, out)));
            // Nada do forno fica na frente do controlador.
            let front = [0, 1, 2].map(|axis| pos[axis] + out[axis]);
            assert!(!bricks.contains(&front));
        }
    }

    #[test]
    fn one_missing_brick_or_a_filled_middle_opens_the_oven() {
        let (pos, out) = ([0, 0, 0], SIDES[2]);
        let look = |at: Pos| {
            Some(if at == core(pos, out) { Cell::Air } else { Cell::Brick })
        };
        assert_eq!(is_built(pos, out, look), Some(true));
        for hole in bricks(pos, out) {
            let broken = |at| if at == hole { Some(Cell::Air) } else { look(at) };
            assert_eq!(is_built(pos, out, broken), Some(false));
            let unloaded = |at| if at == hole { None } else { look(at) };
            assert_eq!(is_built(pos, out, unloaded), None);
        }
        assert_eq!(is_built(pos, out, |_| Some(Cell::Brick)), Some(false));
    }
}
