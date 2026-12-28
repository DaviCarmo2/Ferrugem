// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! Panela sobre a fogueira: ferve ate cinco itens em um balde de liquido.
//!
//! Referencia de comportamento: `PotBlockEntity` e `PotRecipe` do TerraFirmaCraft embutido no
//! TerraFirmaGreg Core 0.9.38, com as receitas do TerraFirmaGreg. Numeros e fontes em
//! `docs/reference/RUBBER.md`. Implementacao propria. Ainda fora desta etapa: sopas e
//! geleias.

use super::heat::{DEGREE, MilliC};
use super::tap::{LATEX, PITCH};

/// Quanto liquido cabe, em mB.
pub const CAPACITY: i32 = 1_000;
/// Itens, um em cada espaco.
pub const SLOTS: usize = 5;
/// Ticks no fogo antes de a receita comecar a contar.
const PRE_BOIL: i32 = 100;

pub const VULCANIZED: &str = "tfg:vulcanized_latex";
pub const STICKY: &str = "tfg:sticky_resin";

#[derive(Debug, PartialEq, Eq)]
pub struct Recipe {
    /// Nome na referencia.
    pub id: &'static str,
    /// Exatamente estes itens, em qualquer espaco, e nenhum a mais.
    pub items: &'static [&'static str],
    pub fluid: &'static str,
    pub amount: i32,
    pub ticks: i32,
    pub least: MilliC,
    pub gives: Gives,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gives {
    /// O liquido que nao entrou na receita fica.
    Item(&'static str),
    /// Troca o liquido da panela.
    Fluid(&'static str, i32),
}

/// A cinza vira resina pegajosa em um dos dois liquidos.
const fn sticky(id: &'static str, fluid: &'static str) -> Recipe {
    Recipe {
        id,
        items: &["tfg:wood_ash"],
        fluid,
        amount: 1_000,
        ticks: 1_200,
        least: 300 * DEGREE,
        gives: Gives::Item(STICKY),
    }
}

pub static RECIPES: [Recipe; 4] = [
    Recipe {
        id: "tfg:pot/vulcanized_latex",
        items: &["tfg:sulfur_powder"],
        fluid: LATEX,
        amount: 1_000,
        ticks: 1_200,
        least: 300 * DEGREE,
        gives: Gives::Fluid(VULCANIZED, 1_000),
    },
    Recipe {
        id: "tfg:pot/conifer_pitch_to_rosin",
        items: &["tfg:charcoal_powder"],
        fluid: PITCH,
        amount: 1_000,
        ticks: 1_200,
        least: 300 * DEGREE,
        gives: Gives::Item("tfg:conifer_rosin"),
    },
    sticky("tfg:pot/sticky_resin_from_latex", LATEX),
    sticky("tfg:pot/sticky_resin_from_conifer_pitch", PITCH),
];

impl Recipe {
    fn suits(&self, items: &[&str], fluid: &str, amount: i32) -> bool {
        let mut asked = self.items.to_vec();
        let mut held = items.to_vec();
        asked.sort_unstable();
        held.sort_unstable();
        asked == held && fluid == self.fluid && amount >= self.amount
    }

    /// A receita para o que esta na panela.
    pub fn of(items: &[&str], fluid: &str, amount: i32) -> Option<&'static Self> {
        RECIPES.iter().find(|recipe| recipe.suits(items, fluid, amount))
    }

    /// O liquido que fica: qual e quanto.
    pub fn left(&self, amount: i32) -> (&'static str, i32) {
        match self.gives {
            Gives::Item(_) => (self.fluid, (amount - self.amount).max(0)),
            Gives::Fluid(fluid, made) => (fluid, made),
        }
    }
}

/// O andamento da fervura.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Boil {
    pub warming: i32,
    pub boiling: i32,
}

impl Boil {
    /// Avanca um tick. Verdadeiro quando a receita terminou.
    pub fn tick(&mut self, recipe: Option<&Recipe>, temperature: MilliC) -> bool {
        let Some(recipe) = recipe.filter(|recipe| temperature >= recipe.least) else {
            // Como na referencia, so o que ja fervia volta ao comeco.
            if self.boiling > 0 {
                *self = Self::default();
            }
            return false;
        };
        if self.warming < PRE_BOIL {
            self.warming += 1;
        } else if self.boiling < recipe.ticks {
            self.boiling += 1;
        } else {
            *self = Self::default();
            return true;
        }
        false
    }

    /// Fervendo, ninguem tira nem poe nada.
    pub fn is_busy(&self) -> bool {
        self.boiling > 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RUBBER: &Recipe = &RECIPES[0];
    const ROSIN: &Recipe = &RECIPES[1];
    const HOT: MilliC = 300 * DEGREE;

    #[test]
    fn a_recipe_wants_its_items_and_nothing_else() {
        let sulfur = ["tfg:sulfur_powder"];
        assert_eq!(Recipe::of(&sulfur, LATEX, 1_000), Some(RUBBER));
        assert_eq!(Recipe::of(&["tfg:charcoal_powder"], PITCH, 1_000), Some(ROSIN));
        assert_eq!(Recipe::of(&sulfur, LATEX, 999), None);
        assert_eq!(Recipe::of(&sulfur, PITCH, 1_000), None);
        assert_eq!(Recipe::of(&[sulfur[0]; 2], LATEX, 1_000), None);
        assert_eq!(Recipe::of(&[], LATEX, 1_000), None);
    }

    #[test]
    fn ash_makes_sticky_resin_from_latex_or_pitch() {
        for fluid in [LATEX, PITCH] {
            let recipe = Recipe::of(&["tfg:wood_ash"], fluid, 1_000).unwrap();
            assert_eq!((recipe.gives, recipe.left(1_000)), (Gives::Item(STICKY), (fluid, 0)));
        }
        assert_eq!(Recipe::of(&["tfg:wood_ash"], VULCANIZED, 1_000), None);
    }

    #[test]
    fn it_takes_1301_ticks_on_a_hot_fire() {
        let mut boil = Boil::default();
        let ticks = (1..).find(|_| boil.tick(Some(RUBBER), HOT)).unwrap();
        assert_eq!(ticks, 1_301);
        assert_eq!(boil, Boil::default());
    }

    #[test]
    fn a_cold_fire_never_starts_and_a_dying_one_loses_the_work() {
        let mut boil = Boil::default();
        assert!((0..5_000).all(|_| !boil.tick(Some(RUBBER), HOT - 1)));
        assert_eq!(boil, Boil::default());
        for _ in 0..600 {
            boil.tick(Some(RUBBER), HOT);
        }
        assert!(boil.is_busy());
        boil.tick(Some(RUBBER), HOT - 1);
        assert_eq!(boil, Boil::default());
        // O que so esquentava espera de onde parou.
        for _ in 0..40 {
            boil.tick(Some(RUBBER), HOT);
        }
        boil.tick(None, HOT);
        assert_eq!((boil.warming, boil.is_busy()), (40, false));
    }

    #[test]
    fn sulfur_changes_the_whole_bucket_and_rosin_drinks_it() {
        assert_eq!(RUBBER.left(1_000), (VULCANIZED, 1_000));
        assert_eq!(ROSIN.left(1_000), (PITCH, 0));
        for recipe in &RECIPES {
            assert!(recipe.amount <= CAPACITY && recipe.items.len() <= SLOTS, "{}", recipe.id);
        }
    }
}
