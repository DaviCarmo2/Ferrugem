// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! Barril: um liquido, um item e o que os dois viram juntos.
//!
//! Referencia de comportamento: `BarrelBlockEntity` e `BarrelRecipe` do TerraFirmaCraft 3.2.28.
//! Ainda fora desta etapa: conservas, bebidas, tinturas, e o barril deitado no suporte.

use super::ore;

/// Quanto liquido cabe, em mB.
pub const CAPACITY: i32 = 10_000;
/// Aberto na chuva, junta 1 mB a cada tantos ticks.
pub const RAIN_TICKS: i64 = 4;
/// Aberto, engole a cada tantos ticks o que cai dentro.
pub const GATHER_TICKS: i64 = 20;

pub const WATER: &str = "minecraft:water";
pub const LIMEWATER: &str = "frg:limewater";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Recipe {
    /// Nome na referencia. Tambem e a chave salva no mundo.
    pub id: &'static str,
    /// O item, ou a etiqueta dele com `#`.
    pub input: &'static str,
    pub fluid: &'static str,
    pub amount: i32,
    pub gives: Gives,
    /// `None` acontece na hora, com o barril aberto ou fechado.
    pub sealed_ticks: Option<i64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gives {
    /// Item e quantos por vez. O liquido que sobra fica.
    Item(&'static str, u32),
    /// Outro liquido e quanto por vez. O que sobra do primeiro se perde.
    Fluid(&'static str, i32),
}

const OWN_RECIPES: [Recipe; 3] = [
    Recipe {
        id: "tfc:barrel/limewater",
        input: "frg:flux",
        fluid: WATER,
        amount: 500,
        gives: Gives::Fluid(LIMEWATER, 500),
        sealed_ticks: None,
    },
    Recipe {
        id: "tfc:barrel/mortar",
        input: "#minecraft:sand",
        fluid: LIMEWATER,
        amount: 100,
        gives: Gives::Item("frg:mortar", 16),
        sealed_ticks: Some(8_000),
    },
    Recipe {
        id: "tfg:barrel/soak_hardwood_strip",
        input: "frg:hardwood_strip",
        fluid: WATER,
        amount: 100,
        gives: Gives::Item("frg:soaked_hardwood_strip", 1),
        sealed_ticks: Some(12_000),
    },
];

/// Com o minerio triturado, que a agua lava.
pub static RECIPES: [Recipe; OWN_RECIPES.len() + ore::BATHS.len()] = {
    let mut all = [OWN_RECIPES[0]; OWN_RECIPES.len() + ore::BATHS.len()];
    let mut at = 0;
    while at < all.len() {
        let own = at < OWN_RECIPES.len();
        all[at] = if own { OWN_RECIPES[at] } else { ore::BATHS[at - OWN_RECIPES.len()] };
        at += 1;
    }
    all
};

/// O que fica no barril depois de uma receita.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Outcome {
    /// Itens de entrada que nao se gastaram.
    pub left: u32,
    /// Itens novos.
    pub made: u32,
    pub fluid: &'static str,
    pub amount: i32,
}

impl Recipe {
    pub fn matches(&self, items: u32, fluid: &str, amount: i32) -> bool {
        items > 0 && fluid == self.fluid && amount >= self.amount
    }

    /// Faz a receita tantas vezes quantas o liquido e os itens permitirem, todas de uma vez.
    pub fn assemble(&self, items: u32, amount: i32) -> Outcome {
        let times = items.min((amount / self.amount).max(0).unsigned_abs());
        match self.gives {
            Gives::Item(_, count) => Outcome {
                left: items - times,
                made: times * count,
                fluid: self.fluid,
                amount: amount - times.cast_signed() * self.amount,
            },
            Gives::Fluid(fluid, out) => {
                let times = times.min((CAPACITY / out).unsigned_abs());
                Outcome { left: items - times, made: 0, fluid, amount: times.cast_signed() * out }
            }
        }
    }
}

/// Uma receita em andamento no barril fechado: qual, e o tick em que comecou.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Work {
    pub recipe: &'static Recipe,
    pub since: i64,
}

impl Work {
    /// Terminou? A referencia espera um tick alem do prazo.
    pub fn is_done(self, now: i64) -> bool {
        self.recipe.sealed_ticks.is_some_and(|ticks| now - self.since > ticks)
    }

    /// Quanto falta, em ticks.
    pub fn left(self, now: i64) -> i64 {
        (self.recipe.sealed_ticks.unwrap_or(0) + 1 - (now - self.since)).max(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIME: &Recipe = &RECIPES[0];
    const MORTAR: &Recipe = &RECIPES[1];

    #[test]
    fn one_flux_turns_half_a_bucket_of_water_and_the_rest_of_the_water_is_lost() {
        assert!(LIME.matches(1, WATER, 500));
        assert!(!LIME.matches(1, WATER, 499) && !LIME.matches(0, WATER, 500));
        assert!(!LIME.matches(1, LIMEWATER, 500));
        let whole = LIME.assemble(2, 1_000);
        assert_eq!(whole, Outcome { left: 0, made: 0, fluid: LIMEWATER, amount: 1_000 });
        // Um fundente so, em um balde de agua: metade se perde.
        assert_eq!(LIME.assemble(1, 1_000).amount, 500);
        // Fundente demais fica no barril.
        let spare = LIME.assemble(5, 1_000);
        assert_eq!((spare.left, spare.amount), (3, 1_000));
    }

    #[test]
    fn sand_and_limewater_make_sixteen_mortar_and_keep_what_is_left() {
        assert!(!MORTAR.matches(1, WATER, 500));
        let one = MORTAR.assemble(1, 500);
        assert_eq!(one, Outcome { left: 0, made: 16, fluid: LIMEWATER, amount: 400 });
        let short = MORTAR.assemble(64, 950);
        assert_eq!((short.left, short.made, short.amount), (55, 144, 50));
    }

    #[test]
    fn a_full_barrel_never_overflows() {
        for recipe in &RECIPES {
            for items in [1, 20, 64] {
                let after = recipe.assemble(items, CAPACITY);
                assert!((0..=CAPACITY).contains(&after.amount), "{}: {after:?}", recipe.id);
                assert!(after.left <= items);
            }
        }
    }

    #[test]
    fn mortar_takes_8000_ticks_in_the_sealed_barrel() {
        let work = Work { recipe: MORTAR, since: 100 };
        assert_eq!((work.is_done(8_100), work.left(8_100)), (false, 1));
        assert_eq!((work.is_done(8_101), work.left(8_101)), (true, 0));
        assert_eq!(LIME.sealed_ticks, None);
        // O relogio andou enquanto o lugar estava descarregado: conta igual.
        assert!(work.is_done(1_000_000));
    }
}
