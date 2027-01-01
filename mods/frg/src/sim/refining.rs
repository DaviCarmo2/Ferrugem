// SPDX-License-Identifier: LGPL-3.0-only
// Origem: GregTech CEu Modern, https://github.com/GregTechCEu/GregTech-Modern
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! O minerio com eletricidade: lavadora, centrifuga e centrifuga termica. Cada uma separa do
//! triturado, do lavado ou do po um pouco de outro metal, que na mo e no barril se perde.
//!
//! Referencia de comportamento: `OreRecipeHandler`, `MaterialFlagAddition` e
//! `DecompositionRecipeHandler` do GregTech CEu Modern 7.5.3, com as mudancas do TerraFirmaGreg.
//! Numeros e fontes em `docs/reference/ORE.md`. Ainda fora desta etapa: a agua destilada, o banho
//! quimico, a peneira e o separador magnetico.

use super::barrel::WATER;
use super::electric::Made::{Items, Several};
use super::electric::{ALWAYS, Recipe};

type Inputs = &'static [(&'static str, u32)];

/// O circuito da lavagem que separa, e o da que so limpa.
const FULL: Option<i32> = Some(1);
const QUICK: Option<i32> = Some(2);
/// Um terco, e um nono, das vezes. O pack escreve o terco da lavadora com quatro casas.
const THIRD: u32 = 3_333;
const NINTH: u32 = 1_111;

/// Limpa sem separar nada.
const fn rinse(id: &'static str, inputs: Inputs, clean: &'static str) -> Recipe {
    Recipe {
        id,
        inputs,
        liquid: Some((WATER, 100)),
        circuit: QUICK,
        made: Items(clean, 1),
        ticks: 8,
        power: 4,
    }
}

const fn sort(
    id: &'static str,
    inputs: Inputs,
    made: &'static [(&'static str, u32)],
    ticks: i32,
    power: i32,
) -> Recipe {
    Recipe { id, inputs, liquid: None, circuit: None, made: Several(made), ticks, power }
}

/// De cada minerio, a massa e o que ele solta. O primeiro sai do triturado na lavadora e do po
/// impuro na centrifuga; o segundo, na centrifuga termica e do po puro. O terceiro, na referencia,
/// so sai do triturador de alta tensao.
macro_rules! refined {
    ($($ore:literal, $mass:literal, $first:literal, $second:literal;)*) => {
        pub static WASHED: &[Recipe] = &[$(
            Recipe {
                id: concat!("gtceu:ore_washer/wash_", $ore, "_crushed_ore_to_purified_ore"),
                inputs: &[(concat!("frg:crushed_", $ore), 1)],
                liquid: Some((WATER, 100)),
                circuit: FULL,
                made: Several(&[
                    (concat!("frg:washed_", $ore), ALWAYS),
                    (STONE_DUST, ALWAYS),
                    ($first, THIRD),
                ]),
                ticks: 40,
                power: 15,
            },
            rinse(
                concat!("gtceu:ore_washer/wash_", $ore, "_crushed_ore_to_purified_ore_fast"),
                &[(concat!("frg:crushed_", $ore), 1)],
                concat!("frg:washed_", $ore),
            ),
            rinse(
                concat!("gtceu:ore_washer/wash_", $ore, "_dirty_dust_to_dust"),
                &[(concat!("frg:impure_", $ore, "_dust"), 1)],
                concat!("frg:", $ore, "_dust"),
            ),
            rinse(
                concat!("gtceu:ore_washer/wash_", $ore, "_pure_dust_to_dust"),
                &[(concat!("frg:pure_", $ore, "_dust"), 1)],
                concat!("frg:", $ore, "_dust"),
            ),
        )*];

        pub static SPUN: &[Recipe] = &[
            $(
                sort(
                    concat!("gtceu:centrifuge/centrifuge_", $ore, "_dirty_dust_to_dust"),
                    &[(concat!("frg:impure_", $ore, "_dust"), 1)],
                    &[(concat!("frg:", $ore, "_dust"), ALWAYS), ($first, NINTH)],
                    4 * $mass,
                    24,
                ),
                sort(
                    concat!("gtceu:centrifuge/centrifuge_", $ore, "_pure_dust_to_dust"),
                    &[(concat!("frg:pure_", $ore, "_dust"), 1)],
                    &[(concat!("frg:", $ore, "_dust"), ALWAYS), ($second, NINTH)],
                    100,
                    5,
                ),
            )*
            // Quatro de arsenio e quatro de enxofre, de massa media 53: vez e meia, por dois pos.
            sort(
                "gtceu:centrifuge/decomposition_centrifuging__realgar",
                &[("frg:realgar_dust", 2)],
                &[("frg:arsenic_dust", ALWAYS), ("frg:sulfur_powder", ALWAYS)],
                159,
                30,
            ),
        ];

        pub static HEATED: &[Recipe] = &[$(
            sort(
                concat!("gtceu:thermal_centrifuge/centrifuge_", $ore, "_crushed_ore_to_refined_ore"),
                &[(concat!("frg:crushed_", $ore), 1)],
                &[
                    (concat!("frg:refined_", $ore), ALWAYS),
                    (STONE_DUST, ALWAYS),
                    ($second, THIRD),
                ],
                400,
                30,
            ),
            sort(
                concat!("gtceu:thermal_centrifuge/centrifuge_", $ore, "_purified_ore_to_refined_ore"),
                &[(concat!("frg:washed_", $ore), 1)],
                &[(concat!("frg:refined_", $ore), ALWAYS), ($second, THIRD)],
                400,
                30,
            ),
        )*];
    };
}

const STONE_DUST: &str = "frg:stone_dust";

refined! {
    "native_copper", 63, "frg:cobalt_dust", "frg:native_gold_dust";
    // O pack nao diz o que ela solta, e o que vem e ela mesma.
    "bismuthinite", 102, "frg:bismuthinite_dust", "frg:bismuthinite_dust";
    "sphalerite", 48, "frg:yellow_garnet_dust", "frg:gallium_dust";
    "hematite", 32, "frg:magnetite_dust", "frg:calcium_dust";
    "limonite", 22, "frg:nickel_dust", "frg:goethite_dust";
    "magnetite", 33, "frg:iron_dust", "frg:native_gold_dust";
    "garnierite", 37, "frg:iron_dust", "frg:nickel_dust";
    "native_gold", 196, "frg:native_copper_dust", "frg:nickel_dust";
    "native_silver", 107, "frg:lead_dust", "frg:sulfur_powder";
    "cassiterite", 50, "frg:tin_dust", "frg:bismuthinite_dust";
    "cobaltite", 55, "frg:sulfur_powder", "frg:cobalt_dust";
    "mica", 20, "frg:potassium_dust", "frg:aluminium_dust";
    "fullers_earth", 15, "frg:aluminium_dust", "frg:silicon_dust";
}

#[cfg(test)]
mod tests {
    use super::super::electric::Made;
    use super::super::ore::ORES;
    use super::super::workshop::GROUND;
    use super::*;

    fn of<'a>(recipes: &'a [Recipe], input: &str, circuit: i32) -> &'a Recipe {
        let asks = |recipe: &&Recipe| recipe.inputs[0].0 == input && recipe.answers(circuit);
        recipes.iter().find(asks).unwrap_or_else(|| panic!("{input}"))
    }

    fn first(recipe: &Recipe) -> &'static str {
        match recipe.made {
            Items(item, 1) => item,
            Several(all) => all[0].0,
            made => panic!("{made:?}"),
        }
    }

    /// Do triturado ao po limpo por qualquer caminho, sem perder nenhum no meio.
    #[test]
    fn every_path_through_the_machines_ends_in_the_same_dust() {
        for ore in &ORES {
            let washed = first(of(WASHED, ore.crushed, 1));
            assert_eq!([washed, first(of(WASHED, ore.crushed, 2))], [ore.washed; 2]);
            let refined = [ore.crushed, ore.washed].map(|form| first(of(HEATED, form, 0)));
            assert_eq!(refined, [ore.refined; 2]);
            let dusts =
                [ore.crushed, ore.washed, ore.refined].map(|form| first(of(GROUND, form, 0)));
            assert_eq!(dusts, [ore.impure, ore.pure, ore.dust]);
            for dirty in [ore.impure, ore.pure] {
                assert_eq!(first(of(SPUN, dirty, 0)), ore.dust);
                assert_eq!(first(of(WASHED, dirty, 2)), ore.dust);
            }
        }
    }

    /// O primeiro de cada receita sai sempre, e a chance dos outros cabe em dez mil.
    #[test]
    fn the_main_piece_never_depends_on_luck() {
        for recipe in WASHED.iter().chain(SPUN).chain(HEATED) {
            let Made::Several(all) = recipe.made else { continue };
            assert_eq!(all[0].1, ALWAYS, "{}", recipe.id);
            assert!(all.iter().all(|(_, odds)| (1..=ALWAYS).contains(odds)), "{}", recipe.id);
        }
    }

    /// O galio do diodo so sai da esfalerita, e tres vezes mais na centrifuga termica.
    #[test]
    fn gallium_comes_from_sphalerite() {
        let all = WASHED.iter().chain(SPUN).chain(HEATED);
        let odds: Vec<_> = all
            .filter_map(|recipe| {
                let Several(made) = recipe.made else { return None };
                let (_, odds) = made.iter().find(|(item, _)| *item == "frg:gallium_dust")?;
                Some((recipe.inputs[0].0, *odds))
            })
            .collect();
        let expected = [
            ("frg:pure_sphalerite_dust", NINTH),
            ("frg:crushed_sphalerite", THIRD),
            ("frg:washed_sphalerite", THIRD),
        ];
        assert_eq!(odds, expected);
    }
}
