// SPDX-License-Identifier: LGPL-3.0-only
// Origem: GregTech CEu Modern, https://github.com/GregTechCEu/GregTech-Modern
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! A quimica de baixa tensao: destilaria, eletrolisador, reator quimico, solidificador e prensa de
//! moldar. Do creosoto saem o fenol e o metano, da agua, o oxigenio, e dos tres, a baquelite.
//!
//! Referencia de comportamento: `GTRecipeTypes`, `SeparationRecipes` e `PartsRecipeHandler` do
//! GregTech CEu Modern 7.5.3, com as receitas do TerraFirmaGreg em
//! `kubejs/server_scripts/tfg/machines/recipes.bakelite.js` e `tfc/recipes.js`. Numeros e fontes em
//! `docs/reference/MEDIUM_VOLTAGE.md`. Ainda fora desta etapa: o lubrificante e o gas carbonico do
//! creosoto, que nada usa por enquanto.

use super::barrel::WATER;
use super::coke_oven::CREOSOTE;
use super::electric::Made::{Items, Liquids};
use super::electric::{Flow, Recipe};
use super::pot::{LYE, STICKY, VULCANIZED};
use super::press::RAW_RUBBER;
use super::tap::{LATEX, PITCH};

pub const PHENOL: &str = "frg:phenol";
pub const METHANE: &str = "frg:methane";
pub const OXYGEN: &str = "frg:oxygen";
pub const HYDROGEN: &str = "frg:hydrogen";
pub const FORMALDEHYDE: &str = "frg:formaldehyde";
pub const PHENOLIC_RESIN: &str = "frg:phenolic_resin";
/// Baquelite derretida.
pub const BAKELITE: &str = "frg:bakelite";

/// Uma receita so de liquidos.
const fn flow(
    id: &'static str,
    liquids: &'static [Flow],
    circuit: Option<i32>,
    made: &'static [Flow],
    ticks: i32,
    power: i32,
) -> Recipe {
    Recipe { id, inputs: &[], liquids, circuit, made: Liquids(made), ticks, power }
}

/// A destilaria tira um so dos quatro liquidos da torre, que o circuito escolhe, com um quarto da
/// energia e o dobro do prazo. A referencia divide cada receita pelo maior numero que ainda deixa 25
/// mB dos dois lados.
pub static DISTILLED: [Recipe; 3] = [
    flow(
        "gtceu:distillery/distill_creosote_to_phenol",
        &[(CREOSOTE, 500)],
        Some(2),
        &[(PHENOL, 25)],
        160,
        24,
    ),
    flow(
        "gtceu:distillery/distill_creosote_to_methane",
        &[(CREOSOTE, 100)],
        Some(4),
        &[(METHANE, 25)],
        32,
        24,
    ),
    Recipe {
        id: "gtceu:distillery/lye_to_sodium_hydroxide",
        inputs: &[],
        liquids: &[(LYE, 1_000)],
        circuit: None,
        made: Items("frg:sodium_hydroxide_dust", 1),
        ticks: 100,
        power: 2,
    },
];

pub static ELECTROLYZED: [Recipe; 1] = [flow(
    "gtceu:electrolyzer/water_electrolysis",
    &[(WATER, 1_000)],
    None,
    &[(OXYGEN, 1_000), (HYDROGEN, 2_000)],
    1_500,
    30,
)];

pub static REACTED: [Recipe; 3] = [
    Recipe {
        id: "tfg:chemical_reactor/latex_to_vulcanized_latex",
        inputs: &[("frg:sulfur_powder", 1)],
        liquids: &[(LATEX, 1_000)],
        circuit: None,
        made: Liquids(&[(VULCANIZED, 1_000)]),
        ticks: 100,
        power: 20,
    },
    flow(
        "tfg:chemical_reactor/formaldehyde_from_methane",
        &[(METHANE, 1_000), (OXYGEN, 1_000)],
        Some(1),
        &[(FORMALDEHYDE, 1_000), (HYDROGEN, 2_000)],
        200,
        30,
    ),
    // A soda caustica so precisa estar la.
    Recipe {
        id: "tfg:chemical_reactor/phenolic_resin",
        inputs: &[("frg:sodium_hydroxide_dust", 0)],
        liquids: &[(PHENOL, 500), (FORMALDEHYDE, 1_000)],
        circuit: None,
        made: Liquids(&[(PHENOLIC_RESIN, 1_000)]),
        ticks: 100,
        power: 30,
    },
];

/// Na panela, um balde da uma resina so.
const fn sticky(id: &'static str, sap: &'static [Flow]) -> Recipe {
    Recipe {
        id,
        inputs: &[("frg:wood_ash", 1)],
        liquids: sap,
        circuit: None,
        made: Items(STICKY, 2),
        ticks: 240,
        power: 16,
    }
}

pub static SOLIDIFIED: [Recipe; 4] = [
    Recipe {
        id: "tfg:fluid_solidifier/vulcanized_latex_to_raw_rubber_pulp",
        inputs: &[],
        liquids: &[(VULCANIZED, 1_000)],
        circuit: None,
        made: Items(RAW_RUBBER, 4),
        ticks: 100,
        power: 20,
    },
    sticky("tfg:fluid_solidifier/latex_to_sticky_resin", &[(LATEX, 1_000)]),
    sticky("tfg:fluid_solidifier/pitch_to_sticky_resin", &[(PITCH, 1_000)]),
    Recipe {
        id: "gtceu:fluid_solidifier/solidify_bakelite_to_plate",
        inputs: &[("frg:plate_mold", 0)],
        liquids: &[(BAKELITE, 144)],
        circuit: None,
        made: Items("frg:bakelite_plate", 1),
        ticks: 40,
        power: 7,
    },
];

/// A prensa de moldar.
pub static MOLDED: [Recipe; 1] = [Recipe {
    id: "tfg:forming_press/phenolic_board_lv",
    inputs: &[("frg:bakelite_foil", 2), ("minecraft:paper", 2), ("frg:resin_circuit_board", 1)],
    liquids: &[],
    circuit: None,
    made: Items("frg:phenolic_circuit_board", 1),
    ticks: 150,
    power: 30,
}];

#[cfg(test)]
mod tests {
    use super::super::electric::{Machine, Vat, recipe_by_id};
    use super::super::power::Reserve;
    use super::*;

    /// Quantos mB do liquido `of` a receita gasta para fazer 1000 do primeiro que ela faz.
    fn per_bucket(id: &str, of: &str) -> i32 {
        let recipe = recipe_by_id(id).expect(id);
        let Liquids(made) = recipe.made else { panic!("{id} faz item") };
        let (_, asked) = recipe.liquids.iter().find(|(fluid, _)| *fluid == of).expect(of);
        asked * 1_000 / made[0].1
    }

    /// Os numeros por balde da torre: 50 de fenol, ou 250 de metano, em 320 ticks.
    #[test]
    fn the_distillery_keeps_the_shares_of_the_tower() {
        for (at, share) in [(0, 50), (1, 250)] {
            let recipe = &DISTILLED[at];
            let Liquids([(_, made)]) = recipe.made else { panic!("{}", recipe.id) };
            let times = 1_000 / recipe.liquids[0].1;
            assert_eq!((made * times, recipe.ticks * times), (share, 320), "{}", recipe.id);
        }
    }

    /// Um balde de resina pede dez de creosoto para o fenol e quatro para o metano, e da 27 folhas,
    /// que sao treze placas.
    #[test]
    fn fourteen_buckets_of_creosote_make_thirteen_boards() {
        let phenol = per_bucket("gtceu:distillery/distill_creosote_to_phenol", CREOSOTE)
            * per_bucket("tfg:chemical_reactor/phenolic_resin", PHENOL);
        let methane = per_bucket("gtceu:distillery/distill_creosote_to_methane", CREOSOTE)
            * per_bucket("tfg:chemical_reactor/formaldehyde_from_methane", METHANE);
        assert_eq!([phenol / 1_000, methane / 1_000], [10_000, 4_000]);
        let foils = 4 * 1_000 / 144;
        assert_eq!((foils, foils / MOLDED[0].inputs[0].1 as i32), (27, 13));
    }

    /// Dois liquidos entram, cada um do tanque dele, e dois saem.
    #[test]
    fn the_reactor_spends_two_liquids_and_pours_two() {
        let recipe = &REACTED[1];
        let mut machine = Machine::default();
        machine.tanks[0] = Vat::new(Some(METHANE), 1_500);
        assert!(!recipe.is_fed(&machine), "falta o oxigenio");
        machine.tanks[1] = Vat::new(Some(OXYGEN), 1_000);
        assert!(recipe.flows(&machine));
        machine.start(recipe);
        assert_eq!(machine.tanks[..2], [Vat::new(Some(METHANE), 500), Vat::default()]);
        for _ in 0..200 {
            machine.reserve.stored = Reserve::CAPACITY;
            machine.tick();
        }
        let made = [Vat::new(Some(FORMALDEHYDE), 1_000), Vat::new(Some(HYDROGEN), 2_000)];
        assert_eq!((&machine.tanks[2..], machine.job), (&made[..], None));
    }
}
