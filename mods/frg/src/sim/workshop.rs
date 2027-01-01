// SPDX-License-Identifier: LGPL-3.0-only
// Origem: GregTech CEu Modern, https://github.com/GregTechCEu/GregTech-Modern
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! O que se faz na oficina de baixa tensao: triturador, torno, compressor, forno eletrico, fornalha
//! de ligas, martelo de forja, misturador e polarizadora. A fornalha de ligas e o compressor a vapor
//! fazem o mesmo que os eletricos.
//!
//! Referencia de comportamento: `OreRecipeHandler`, `PartsRecipeHandler`, `MachineRecipeLoader` e
//! `VanillaStandardRecipes` do GregTech CEu Modern 7.5.3, com as mudancas do TerraFirmaGreg.
//! Numeros e fontes em `docs/reference/FACTORY.md`, secao 7.

use super::barrel::LIMEWATER;
use super::chemistry::{BAKELITE, PHENOLIC_RESIN};
use super::electric::Made::{self, Chance, Items, Liquids};
use super::electric::Recipe;
use super::pot::STICKY;
use super::press::RAW_RUBBER;

type Inputs = &'static [(&'static str, u32)];

/// Uma receita sem liquido nem circuito.
const fn job(id: &'static str, inputs: Inputs, made: Made, ticks: i32, power: i32) -> Recipe {
    Recipe { id, inputs, liquids: &[], circuit: None, made, ticks, power }
}

/// De cada minerio, a pedrinha, o pobre, o normal e o rico, com a massa dele e o que cada um rende,
/// e o po do triturado, do lavado e do refinado. Depois, o que vier solto.
macro_rules! ground {
    ($($ore:literal, $mass:literal, $poor:ident $part:literal, $normal:literal, $rich:literal;)*
        loose: $($id:literal: $item:literal => $count:literal $made:literal, $ticks:literal;)*) => {
        &[
            $(
                job(
                    concat!("tfg:macerate_", $ore, "_small_ore"),
                    &[(concat!("frg:small_", $ore), 1)],
                    Items(concat!("frg:small_", $ore, "_dust"), 1),
                    $mass,
                    7,
                ),
                job(
                    concat!("gtceu:macerator/macerate_poor_raw_", $ore, "_ore_to_crushed_ore"),
                    &[(concat!("frg:poor_", $ore), 1)],
                    $poor(concat!("frg:crushed_", $ore), $part),
                    40,
                    2,
                ),
                job(
                    concat!("gtceu:macerator/macerate_raw_", $ore, "_ore_to_crushed_ore"),
                    &[(concat!("frg:normal_", $ore), 1)],
                    Items(concat!("frg:crushed_", $ore), $normal),
                    40,
                    2,
                ),
                job(
                    concat!("gtceu:macerator/macerate_rich_raw_", $ore, "_ore_to_crushed_ore"),
                    &[(concat!("frg:rich_", $ore), 1)],
                    Items(concat!("frg:crushed_", $ore), $rich),
                    40,
                    2,
                ),
                job(
                    concat!("gtceu:macerator/macerate_", $ore, "_crushed_ore_to_impure_dust"),
                    &[(concat!("frg:crushed_", $ore), 1)],
                    Items(concat!("frg:impure_", $ore, "_dust"), 1),
                    20,
                    2,
                ),
                job(
                    concat!("gtceu:macerator/macerate_", $ore, "_crushed_ore_to_dust"),
                    &[(concat!("frg:washed_", $ore), 1)],
                    Items(concat!("frg:pure_", $ore, "_dust"), 1),
                    20,
                    15,
                ),
                job(
                    concat!("gtceu:macerator/macerate_", $ore, "_refined_ore_to_dust"),
                    &[(concat!("frg:refined_", $ore), 1)],
                    Items(concat!("frg:", $ore, "_dust"), 1),
                    20,
                    15,
                ),
            )*
            $(job($id, &[($item, 1)], Items($made, $count), $ticks, 2),)*
        ]
    };
}

/// O triturador. O de baixa tensao so entrega a primeira saida de cada receita: o pobre da um
/// triturado em metade das vezes, e os triturados a mais, por sorte, ficam para a alta tensao.
pub static GROUND: &[Recipe] = ground! {
    "native_copper", 63, Chance 50, 1, 2;
    "bismuthinite", 102, Chance 50, 1, 2;
    "sphalerite", 48, Chance 50, 1, 2;
    "hematite", 32, Chance 50, 1, 2;
    "limonite", 22, Chance 50, 1, 2;
    "magnetite", 33, Chance 50, 1, 2;
    "garnierite", 37, Chance 50, 1, 2;
    "native_gold", 196, Chance 50, 1, 2;
    "native_silver", 107, Chance 50, 1, 2;
    "cassiterite", 50, Chance 50, 1, 2;
    "cobaltite", 55, Chance 50, 1, 2;
    "mica", 20, Items 1, 2, 4;
    "fullers_earth", 15, Items 1, 2, 4;
    loose:
    "gtceu:macerator/macerate_realgar_gem": "frg:realgar" => 1 "frg:realgar_dust", 53;
    "gtceu:macerator/macerate_sapphire_gem": "frg:sapphire" => 1 "frg:sapphire_dust", 20;
    "gtceu:macerator/macerate_treated_wood_planks":
        "frg:treated_wood" => 1 "frg:treated_wood_dust", 98;
    "tfg:graphite_to_powder": "frg:graphite_dust" => 4 "frg:graphite_powder", 60;
    "tfg:charcoal_to_powder": "minecraft:charcoal" => 4 "frg:charcoal_powder", 60;
    "gtceu:macerator/macerate_sand": "minecraft:sand" => 1 "frg:quartz_sand_dust", 30;
    "gtceu:macerator/macerate_red_sand": "minecraft:red_sand" => 1 "frg:quartz_sand_dust", 30;
    "gtceu:macerator/macerate_glass": "minecraft:glass" => 1 "frg:glass_dust", 20;
    "tfg:macerator/macerate_hardwood_strips":
        "frg:soaked_hardwood_strip" => 3 "frg:small_hardwood_dust", 100;
    "tfg:macerate_hardwood/oak": "minecraft:oak_log" => 4 "frg:hardwood_dust", 70;
    "tfg:macerate_hardwood/birch": "minecraft:birch_log" => 4 "frg:hardwood_dust", 70;
    "tfg:macerate_hardwood/jungle": "minecraft:jungle_log" => 4 "frg:hardwood_dust", 70;
    "tfg:macerate_hardwood/acacia": "minecraft:acacia_log" => 4 "frg:hardwood_dust", 70;
    "tfg:macerate_hardwood/dark_oak": "minecraft:dark_oak_log" => 4 "frg:hardwood_dust", 70;
    "tfg:macerate_hardwood/mangrove": "minecraft:mangrove_log" => 4 "frg:hardwood_dust", 70;
    "tfg:macerate_hardwood/cherry": "minecraft:cherry_log" => 4 "frg:hardwood_dust", 70;
    "tfg:macerate_hardwood/pale_oak": "minecraft:pale_oak_log" => 4 "frg:hardwood_dust", 70;
    "tfg:macerate_hardwood/poplar": "minecraft:poplar_log" => 4 "frg:hardwood_dust", 70;
};

/// De cada metal, a massa. De cada madeira, so o nome: ela perde a casca e a tabua vira graveto.
macro_rules! turned {
    ($($metal:literal: $ingot:literal => $rod:literal, $mass:literal;)*
        woods: $($wood:literal)*) => {
        &[
            // O pack deixa `harderRods` desligado: duas hastes, sem punhado de po.
            $(job(
                concat!("gtceu:lathe/lathe_", $metal, "_to_rod"),
                &[($ingot, 1)],
                Items($rod, 2),
                2 * $mass,
                16,
            ),)*
            $(
                job(
                    concat!("tfg:lathe/", $wood, "_stripped_log_from_log"),
                    &[(concat!("minecraft:", $wood, "_log"), 1)],
                    Items(concat!("minecraft:stripped_", $wood, "_log"), 1),
                    50,
                    7,
                ),
                job(
                    concat!("tfg:lathe/planks_to_sticks/", $wood),
                    &[(concat!("minecraft:", $wood, "_planks"), 1)],
                    Items("minecraft:stick", 8),
                    20,
                    7,
                ),
            )*
            job(
                "gtceu:lathe/lathe_steel_bolt_to_screw",
                &[("frg:steel_bolt", 1)],
                Items("frg:steel_screw", 1),
                56 / 8,
                4,
            ),
        ]
    };
}

/// O torno. Na bigorna, um lingote da uma haste so.
pub static TURNED: &[Recipe] = turned! {
    "iron": "minecraft:iron_ingot" => "frg:iron_rod", 56;
    "steel": "frg:steel_ingot" => "frg:steel_rod", 56;
    "copper": "minecraft:copper_ingot" => "frg:copper_rod", 63;
    "gold": "minecraft:gold_ingot" => "frg:gold_rod", 196;
    "bronze": "frg:bronze_ingot" => "frg:bronze_rod", 76;
    "bismuth_bronze": "frg:bismuth_bronze_ingot" => "frg:bismuth_bronze_rod", 92;
    "black_bronze": "frg:black_bronze_ingot" => "frg:black_bronze_rod", 98;
    "black_steel": "frg:black_steel_ingot" => "frg:black_steel_rod", 64;
    "blue_steel": "frg:blue_steel_ingot" => "frg:blue_steel_rod", 69;
    "invar": "frg:invar_ingot" => "frg:invar_rod", 56;
    "aluminium": "frg:aluminium_ingot" => "frg:aluminium_rod", 26;
    "magnalium": "frg:magnalium_ingot" => "frg:magnalium_rod", 25;
    woods: "oak" "spruce" "birch" "jungle" "acacia"
        "dark_oak" "mangrove" "cherry" "pale_oak" "poplar"
};

/// O compressor, a vapor ou eletrico.
pub static PRESSED: [Recipe; 13] = [
    job(
        "gtceu:compressor/wood_mdf",
        &[("frg:chipboard_composite", 1)],
        Items("frg:wood_plate", 1),
        200,
        7,
    ),
    packed(
        "gtceu:compressor/compress_copper_to_block",
        &[("minecraft:copper_ingot", 9)],
        "minecraft:copper_block",
    ),
    packed(
        "gtceu:compressor/compress_iron_to_block",
        &[("minecraft:iron_ingot", 9)],
        "minecraft:iron_block",
    ),
    packed(
        "gtceu:compressor/compress_gold_to_block",
        &[("minecraft:gold_ingot", 9)],
        "minecraft:gold_block",
    ),
    packed(
        "gtceu:compressor/compress_copper_nugget_to_ingot",
        &[("minecraft:copper_nugget", 9)],
        "minecraft:copper_ingot",
    ),
    packed(
        "gtceu:compressor/compress_iron_nugget_to_ingot",
        &[("minecraft:iron_nugget", 9)],
        "minecraft:iron_ingot",
    ),
    packed(
        "gtceu:compressor/compress_gold_nugget_to_ingot",
        &[("minecraft:gold_nugget", 9)],
        "minecraft:gold_ingot",
    ),
    packed(
        "gtceu:compressor/compress_aluminium_nugget_to_ingot",
        &[("frg:aluminium_nugget", 9)],
        "frg:aluminium_ingot",
    ),
    packed("gtceu:compressor/sandstone", &[("minecraft:sand", 4)], "minecraft:sandstone"),
    packed(
        "gtceu:compressor/red_sandstone",
        &[("minecraft:red_sand", 4)],
        "minecraft:red_sandstone",
    ),
    packed("gtceu:compressor/bricks", &[("minecraft:brick", 4)], "minecraft:bricks"),
    packed("gtceu:compressor/clay", &[("minecraft:clay_ball", 4)], "minecraft:clay"),
    job(
        "tfg:compressor/snow_block",
        &[("minecraft:snowball", 4)],
        Items("minecraft:snow_block", 1),
        40,
        2,
    ),
];

/// Varios viram um so.
const fn packed(id: &'static str, inputs: Inputs, block: &'static str) -> Recipe {
    job(id, inputs, Items(block, 1), 300, 2)
}

/// Quanto o forno do jogo leva em uma peca, e o que o eletrico gasta por tick.
const SMELT: (i32, i32) = (200, 4);

const fn baked(id: &'static str, item: Inputs, made: &'static str, count: u32) -> Recipe {
    job(id, item, Items(made, count), SMELT.0, SMELT.1)
}

/// De cada minerio, o normal, o rico, o triturado, o lavado, o refinado e os tres pos, no lingote
/// dele. Depois, o po dos outros metais, as pecas de barro e o que vier solto.
macro_rules! smelted {
    ($($ore:literal => $ingot:literal;)* dusts: $($dust:literal => $metal:literal;)* clay: $($raw:literal => $fired:literal;)*
        logs: $($wood:literal)* food: $($food:literal => $cooked:literal;)*) => {
        &[
            $(
                baked(
                    concat!("gtceu:smelting/smelt_raw_", $ore, "_ore_to_ingot"),
                    &[(concat!("frg:normal_", $ore), 1)],
                    $ingot,
                    1,
                ),
                baked(
                    concat!("gtceu:smelting/smelt_rich_", $ore, "_ore_to_ingot"),
                    &[(concat!("frg:rich_", $ore), 1)],
                    $ingot,
                    2,
                ),
                baked(
                    concat!("gtceu:smelting/smelt_crushed_ore_", $ore, "_to_ingot"),
                    &[(concat!("frg:crushed_", $ore), 1)],
                    $ingot,
                    1,
                ),
                baked(
                    concat!("gtceu:smelting/smelt_purified_ore_", $ore, "_to_ingot"),
                    &[(concat!("frg:washed_", $ore), 1)],
                    $ingot,
                    1,
                ),
                baked(
                    concat!("gtceu:smelting/smelt_refined_ore_", $ore, "_to_ingot"),
                    &[(concat!("frg:refined_", $ore), 1)],
                    $ingot,
                    1,
                ),
                baked(
                    concat!("gtceu:smelting/smelt_impure_dust_", $ore, "_to_ingot"),
                    &[(concat!("frg:impure_", $ore, "_dust"), 1)],
                    $ingot,
                    1,
                ),
                baked(
                    concat!("gtceu:smelting/smelt_pure_dust_", $ore, "_to_ingot"),
                    &[(concat!("frg:pure_", $ore, "_dust"), 1)],
                    $ingot,
                    1,
                ),
                baked(
                    concat!("gtceu:smelting/", $ore, "_ingot"),
                    &[(concat!("frg:", $ore, "_dust"), 1)],
                    $ingot,
                    1,
                ),
            )*
            $(baked(
                concat!("gtceu:smelting/smelt_dust_", $dust, "_to_ingot"),
                &[(concat!("frg:", $dust, "_dust"), 1)],
                $metal,
                1,
            ),)*
            $(baked(concat!("tfg:smelting/", $raw), &[($raw, 1)], $fired, 1),)*
            $(baked(
                concat!("tfg:wood_ash/", $wood),
                &[(concat!("minecraft:", $wood, "_log"), 1)],
                "frg:wood_ash",
                4,
            ),)*
            $(baked(
                concat!("minecraft:", $cooked),
                &[($food, 1)],
                concat!("minecraft:", $cooked),
                1,
            ),)*
            baked("tfg:smelting/lime", &[("frg:flux", 1)], "frg:lime", 1),
            baked(
                "tfg:refractory_clay_dust",
                &[("frg:fire_clay", 1)],
                "frg:refractory_clay_dust",
                1,
            ),
        ]
    };
}

/// O forno eletrico. O triturado que derrete na forja da 80 mB de metal; aqui, um lingote inteiro.
/// O pobre daria quatro pepitas, que quase nenhum metal tem, e a bismutinita e a mica nao dao
/// lingote.
pub static SMELTED: &[Recipe] = smelted! {
    "native_copper" => "minecraft:copper_ingot";
    "sphalerite" => "frg:zinc_ingot";
    "hematite" => "minecraft:iron_ingot";
    "limonite" => "minecraft:iron_ingot";
    "magnetite" => "minecraft:iron_ingot";
    "garnierite" => "frg:nickel_ingot";
    "native_gold" => "minecraft:gold_ingot";
    "native_silver" => "frg:silver_ingot";
    "cassiterite" => "frg:tin_ingot";
    "cobaltite" => "frg:cobalt_ingot";
    dusts:
    "cobalt" => "frg:cobalt_ingot";
    "goethite" => "minecraft:iron_ingot";
    "iron" => "minecraft:iron_ingot";
    "nickel" => "frg:nickel_ingot";
    "tin" => "frg:tin_ingot";
    clay:
    "frg:unfired_ceramic_vessel" => "frg:ceramic_vessel";
    "frg:unfired_ceramic_ingot_mold" => "frg:ceramic_ingot_mold";
    "frg:unfired_ceramic_pickaxe_head_mold" => "frg:ceramic_pickaxe_head_mold";
    "frg:unfired_ceramic_axe_head_mold" => "frg:ceramic_axe_head_mold";
    "frg:unfired_ceramic_shovel_head_mold" => "frg:ceramic_shovel_head_mold";
    "frg:unfired_ceramic_hoe_head_mold" => "frg:ceramic_hoe_head_mold";
    "frg:unfired_ceramic_pot" => "frg:ceramic_pot";
    "frg:unfired_crucible" => "frg:crucible";
    "frg:unfired_fire_brick" => "frg:fire_brick";
    "frg:unfired_brick" => "minecraft:brick";
    "frg:compressed_coke_clay" => "frg:coke_oven_brick";
    logs: "oak" "spruce" "birch" "jungle" "acacia"
        "dark_oak" "mangrove" "cherry" "pale_oak" "poplar"
    food:
    "minecraft:beef" => "cooked_beef";
    "minecraft:porkchop" => "cooked_porkchop";
    "minecraft:chicken" => "cooked_chicken";
    "minecraft:mutton" => "cooked_mutton";
    "minecraft:rabbit" => "cooked_rabbit";
    "minecraft:cod" => "cooked_cod";
    "minecraft:salmon" => "cooked_salmon";
    "minecraft:potato" => "baked_potato";
    "minecraft:kelp" => "dried_kelp";
};

/// Dois metais juntos. O prazo do GregTech e 50 ticks por lingote que sai.
const fn alloy(
    id: &'static str,
    inputs: Inputs,
    made: &'static str,
    count: u32,
    ticks: i32,
) -> Recipe {
    job(id, inputs, Items(made, count), ticks, 16)
}

/// Dois lingotes de aco soldados no de cima, que ainda leva o martelo.
const fn high_carbon(id: &'static str, inputs: Inputs, made: &'static str, ticks: i32) -> Recipe {
    job(id, inputs, Items(made, 2), ticks, 4)
}

/// A fornalha de ligas, a vapor ou eletrica. O molde, com quantidade zero, fica na maquina.
pub static ALLOYED: [Recipe; 21] = [
    job(
        "tfg:rubber_ingot",
        &[("frg:sulfur_powder", 4), (RAW_RUBBER, 3)],
        Items("frg:rubber_ingot", 1),
        100,
        7,
    ),
    job(
        "gtceu:alloy_smelter/rubber_sheet",
        &[("frg:rubber_ingot", 2), ("frg:plate_mold", 0)],
        Items("frg:rubber_plate", 1),
        10,
        7,
    ),
    alloy(
        "gtceu:alloy_smelter/glass_tube",
        &[("frg:glass_dust", 1), ("frg:ball_mold", 0)],
        "frg:glass_tube",
        1,
        160,
    ),
    alloy(
        "tfg:clear_glass_block_from_batch",
        &[("frg:silica_glass_batch", 1), ("frg:block_mold", 0)],
        "minecraft:glass",
        1,
        240,
    ),
    alloy(
        "gtceu:alloy_smelter/copper_ingot_and_tin_ingot_into_bronze",
        &[("minecraft:copper_ingot", 3), ("frg:tin_ingot", 1)],
        "frg:bronze_ingot",
        4,
        200,
    ),
    alloy(
        "gtceu:alloy_smelter/copper_ingot_and_zinc_ingot_into_brass",
        &[("minecraft:copper_ingot", 3), ("frg:zinc_ingot", 1)],
        "frg:brass_ingot",
        4,
        200,
    ),
    alloy(
        "tfg:bisbronze_ingot_ingot",
        &[("frg:brass_ingot", 4), ("frg:bismuth_ingot", 1)],
        "frg:bismuth_bronze_ingot",
        5,
        200,
    ),
    alloy(
        "tfg:rose_gold_from_copper_and_gold",
        &[("minecraft:copper_ingot", 1), ("minecraft:gold_ingot", 4)],
        "frg:rose_gold_ingot",
        5,
        200,
    ),
    alloy(
        "tfg:sterling_silver_from_copper_and_silver",
        &[("minecraft:copper_ingot", 1), ("frg:silver_ingot", 4)],
        "frg:sterling_silver_ingot",
        5,
        200,
    ),
    // O pack troca a do GregTech, que dava um lingote so.
    alloy(
        "tfg:copper_ingot_and_redstone_dust_into_red_alloy",
        &[("minecraft:copper_ingot", 1), ("minecraft:redstone", 4)],
        "frg:red_alloy_ingot",
        5,
        50,
    ),
    alloy(
        "gtceu:alloy_smelter/iron_ingot_and_tin_ingot_into_tin_alloy",
        &[("minecraft:iron_ingot", 1), ("frg:tin_ingot", 1)],
        "frg:tin_alloy_ingot",
        2,
        100,
    ),
    alloy(
        "gtceu:alloy_smelter/wrought_iron_ingot_and_tin_ingot_into_tin_alloy",
        &[("frg:wrought_iron_ingot", 1), ("frg:tin_ingot", 1)],
        "frg:tin_alloy_ingot",
        2,
        100,
    ),
    alloy(
        "gtceu:alloy_smelter/copper_ingot_and_nickel_ingot_into_cupronickel",
        &[("minecraft:copper_ingot", 1), ("frg:nickel_ingot", 1)],
        "frg:cupronickel_ingot",
        2,
        100,
    ),
    alloy(
        "gtceu:alloy_smelter/iron_ingot_and_nickel_ingot_into_invar",
        &[("minecraft:iron_ingot", 2), ("frg:nickel_ingot", 1)],
        "frg:invar_ingot",
        3,
        150,
    ),
    alloy(
        "gtceu:alloy_smelter/wrought_iron_ingot_and_nickel_ingot_into_invar",
        &[("frg:wrought_iron_ingot", 2), ("frg:nickel_ingot", 1)],
        "frg:invar_ingot",
        3,
        150,
    ),
    alloy(
        "gtceu:alloy_smelter/magnesium_dust_and_aluminium_ingot_into_magnalium",
        &[("frg:magnesium_dust", 1), ("frg:aluminium_ingot", 2)],
        "frg:magnalium_ingot",
        3,
        150,
    ),
    // O po de aluminio vira liga sem passar pelo alto-forno.
    alloy(
        "gtceu:alloy_smelter/magnesium_dust_and_aluminium_dust_into_magnalium",
        &[("frg:magnesium_dust", 1), ("frg:aluminium_dust", 2)],
        "frg:magnalium_ingot",
        3,
        150,
    ),
    job(
        "tfg:magnesia_refractory_brick",
        &[("frg:magnesia_refractory_brick_dust", 1), ("frg:ingot_mold", 0)],
        Items("frg:magnesia_refractory_brick", 1),
        160,
        30,
    ),
    high_carbon(
        "tfg:alloy_smelter/high_carbon_black_steel",
        &[("frg:weak_steel_ingot", 1), ("frg:pig_iron_ingot", 1)],
        "frg:high_carbon_black_steel_ingot",
        600,
    ),
    high_carbon(
        "tfg:alloy_smelter/high_carbon_blue_steel",
        &[("frg:weak_blue_steel_ingot", 1), ("frg:black_steel_ingot", 1)],
        "frg:high_carbon_blue_steel_ingot",
        700,
    ),
    high_carbon(
        "tfg:alloy_smelter/high_carbon_red_steel",
        &[("frg:weak_red_steel_ingot", 1), ("frg:black_steel_ingot", 1)],
        "frg:high_carbon_red_steel_ingot",
        700,
    ),
];

const fn beaten(id: &'static str, ingot: Inputs, made: &'static str, ticks: i32) -> Recipe {
    job(id, ingot, Items(made, 1), ticks, 4)
}

/// O martelo de forja faz sozinho, e frio, o que o ferro e o aco pedem na bigorna, e junta duas
/// hastes de cobre, que na bigorna e uma solda. Do minerio de
/// safira e do de realgar ele tira a pedra, e do pobre, so em metade das vezes.
pub static HAMMERED: [Recipe; 15] = [
    job(
        "gtceu:forge_hammer/hammer_copper_rod_to_long_rod",
        &[("frg:copper_rod", 2)],
        Items("frg:copper_long_rod", 1),
        63,
        16,
    ),
    beaten(
        "tfg:forge_hammer/refined_bloom",
        &[("frg:raw_iron_bloom", 1)],
        "frg:refined_iron_bloom",
        200,
    ),
    beaten(
        "tfg:forge_hammer/wrought_iron_ingot",
        &[("frg:refined_iron_bloom", 1)],
        "frg:wrought_iron_ingot",
        200,
    ),
    beaten(
        "tfg:forge_hammer/high_carbon_steel",
        &[("frg:pig_iron_ingot", 1)],
        "frg:high_carbon_steel_ingot",
        300,
    ),
    beaten("tfg:forge_hammer/steel", &[("frg:high_carbon_steel_ingot", 1)], "frg:steel_ingot", 300),
    beaten(
        "tfg:forge_hammer/black_steel",
        &[("frg:high_carbon_black_steel_ingot", 1)],
        "frg:black_steel_ingot",
        300,
    ),
    beaten(
        "tfg:forge_hammer/blue_steel",
        &[("frg:high_carbon_blue_steel_ingot", 1)],
        "frg:blue_steel_ingot",
        400,
    ),
    beaten(
        "tfg:forge_hammer/red_steel",
        &[("frg:high_carbon_red_steel_ingot", 1)],
        "frg:red_steel_ingot",
        400,
    ),
    job(
        "tfg:forge_hammer/hammer_poor_raw_sapphire_to_crushed_ore",
        &[("frg:poor_sapphire", 1)],
        Chance(SAPPHIRE, 50),
        100,
        16,
    ),
    job(
        "tfg:forge_hammer/hammer_raw_sapphire_to_crushed_ore",
        &[("frg:normal_sapphire", 1)],
        Items(SAPPHIRE, 1),
        100,
        16,
    ),
    job(
        "tfg:forge_hammer/hammer_rich_raw_sapphire_to_crushed_ore",
        &[("frg:rich_sapphire", 1)],
        Items(SAPPHIRE, 2),
        100,
        16,
    ),
    job(
        "tfg:forge_hammer/hammer_poor_raw_realgar_to_crushed_ore",
        &[("frg:poor_realgar", 1)],
        Chance(REALGAR, 50),
        100,
        16,
    ),
    job(
        "tfg:forge_hammer/hammer_raw_realgar_to_crushed_ore",
        &[("frg:normal_realgar", 1)],
        Items(REALGAR, 1),
        100,
        16,
    ),
    job(
        "tfg:forge_hammer/hammer_rich_raw_realgar_to_crushed_ore",
        &[("frg:rich_realgar", 1)],
        Items(REALGAR, 2),
        100,
        16,
    ),
    job(
        "gtceu:forge_hammer/hammer_fullers_earth_crushed_ore_to_dust",
        &[("frg:washed_fullers_earth", 1)],
        Items("frg:pure_fullers_earth_dust", 1),
        10,
        16,
    ),
];

/// A pedra que da aluminio no forno eletrico grande.
pub const SAPPHIRE: &str = "frg:sapphire";
/// A pedra que tem arsenio.
const REALGAR: &str = "frg:realgar";

/// A polarizadora: metade da massa do metal em ticks, porque a haste e meio lingote. A de ferro tambem
/// sai na mao, com redstone. A de aco, so aqui.
pub static MAGNETIZED: [Recipe; 2] = [
    job(
        "gtceu:polarizer/polarize_iron_rod",
        &[("frg:iron_rod", 1)],
        Items("frg:magnetic_iron_rod", 1),
        56 / 2,
        16,
    ),
    job(
        "gtceu:polarizer/polarize_steel_rod",
        &[("frg:steel_rod", 1)],
        Items("frg:magnetic_steel_rod", 1),
        56 / 2,
        16,
    ),
];

/// O misturador: a massa do tijolo de magnesia e o arseneto de galio, que nao tem outro caminho, e
/// a argamassa sem barril. O grafite vai em po ou nos quatro montinhos que a mo tira dele.
pub static MIXED: [Recipe; 7] = [
    job(
        "tfg:magnesia_refractory_brick_dust_sticky",
        &[
            ("frg:magnesia", 1),
            ("frg:refractory_clay_dust", 1),
            ("frg:graphite_dust", 1),
            (STICKY, 10),
        ],
        Items("frg:magnesia_refractory_brick_dust", 3),
        100,
        15,
    ),
    job(
        "tfg:magnesia_refractory_brick_dust_sticky_powder",
        &[
            ("frg:magnesia", 1),
            ("frg:refractory_clay_dust", 1),
            ("frg:graphite_powder", 4),
            (STICKY, 10),
        ],
        Items("frg:magnesia_refractory_brick_dust", 3),
        100,
        15,
    ),
    Recipe {
        circuit: Some(1),
        ..job(
            "gtceu:mixer/gallium_arsenide",
            &[("frg:gallium_dust", 1), ("frg:arsenic_dust", 1)],
            Items("frg:gallium_arsenide_dust", 2),
            200,
            7,
        )
    },
    job(
        "gtceu:mixer/treated_chipboard_composite_resin",
        &[("frg:treated_wood_dust", 4), (STICKY, 1)],
        Items("frg:treated_chipboard_composite", 4),
        100,
        15,
    ),
    Recipe {
        liquids: &[(PHENOLIC_RESIN, 144)],
        ..job(
            "tfg:mixer/bakelite_wood",
            &[("frg:treated_chipboard_composite", 1)],
            Liquids(&[(BAKELITE, 144)]),
            100,
            30,
        )
    },
    mortar("tfg:mortar_from_sand", &[("minecraft:sand", 1)]),
    mortar("tfg:mortar_from_red_sand", &[("minecraft:red_sand", 1)]),
];

/// No barril fechado, a mesma argamassa leva 8000 ticks.
const fn mortar(id: &'static str, sand: Inputs) -> Recipe {
    Recipe { liquids: &[(LIMEWATER, 100)], ..job(id, sand, Items("frg:mortar", 16), 600, 7) }
}

#[cfg(test)]
mod tests {
    use super::super::{ore, pit_kiln, quern};
    use super::*;

    fn made_of(recipes: &[Recipe], item: &str) -> Option<Made> {
        recipes.iter().find(|recipe| recipe.inputs[0] == (item, 1)).map(|recipe| recipe.made)
    }

    /// O triturador faz tudo o que a mo faz. Do pobre, que a mo da em po, ele tira um triturado em
    /// metade das vezes, e do resto o mesmo ou mais.
    #[test]
    fn the_macerator_takes_whatever_the_quern_takes() {
        for grist in quern::GRISTS {
            // O grafite bruto sai da mo triturado, e o do pack vai a outra maquina.
            if grist.input == "frg:raw_graphite" {
                continue;
            }
            let is_poor = grist.input.starts_with("frg:poor_")
                && !["frg:poor_mica", "frg:poor_fullers_earth"].contains(&grist.input);
            match made_of(GROUND, grist.input).expect(grist.input) {
                Items(item, count) => {
                    assert!(!is_poor && item == grist.result && count >= grist.count);
                }
                made => {
                    let crushed = grist.input.replace("poor", "crushed");
                    assert!(is_poor && matches!(made, Chance(item, 50) if item == crushed));
                }
            }
        }
    }

    #[test]
    fn every_ore_with_an_ingot_smelts_in_any_form() {
        for ore in &ore::ORES {
            let forms = [
                ore.raw[1],
                ore.raw[2],
                ore.crushed,
                ore.washed,
                ore.refined,
                ore.impure,
                ore.pure,
                ore.dust,
            ];
            let made = forms.map(|form| made_of(SMELTED, form));
            let without = ["bismuthinite", "mica", "fullers_earth"];
            if without.iter().any(|name| ore.crushed.ends_with(name)) {
                assert_eq!(made, [None; 8]);
                continue;
            }
            let Some(Items(ingot, 1)) = made[0] else { panic!("{}", ore.raw[1]) };
            assert!(ingot.ends_with("_ingot"), "{ingot}");
            assert_eq!(made, [1, 2, 1, 1, 1, 1, 1, 1].map(|count| Some(Items(ingot, count))));
        }
    }

    #[test]
    fn every_clay_piece_bakes_in_the_electric_furnace() {
        for clay in &pit_kiln::CERAMICS {
            assert_eq!(made_of(SMELTED, clay.raw), Some(Items(clay.fired, 1)));
        }
    }

    /// Do ferro-gusa ao aco vermelho sem tocar na bigorna: cada peca que o martelo pede sai da
    /// fornalha de ligas ou do proprio martelo, menos as que se derretem.
    #[test]
    fn the_steels_climb_without_an_anvil() {
        let melted = ["frg:raw_iron_bloom", "frg:pig_iron_ingot"];
        let made: Vec<_> = ALLOYED.iter().chain(&HAMMERED).map(|recipe| recipe.made).collect();
        let of_steel = |recipe: &&Recipe| {
            recipe.id.starts_with("tfg:forge_hammer/") && !recipe.id.contains("_ore")
        };
        for recipe in HAMMERED.iter().filter(of_steel) {
            let (item, _) = recipe.inputs[0];
            let known = made.iter().any(|made| matches!(made, Items(made, _) if *made == item));
            assert!(known || melted.contains(&item), "{item}");
        }
    }

    /// So o molde fica na maquina, e nenhum metal some nem aparece na liga.
    #[test]
    fn alloys_keep_the_molds_and_the_metal() {
        for recipe in &ALLOYED {
            for (item, count) in recipe.inputs {
                assert_eq!(*count == 0, item.ends_with("_mold"), "{item}");
            }
            let is_ingot = |item: &str| item.ends_with("_ingot") || item == "minecraft:redstone";
            let Items(made, count) = recipe.made else { panic!("{}", recipe.id) };
            if recipe.inputs.iter().all(|(item, _)| is_ingot(item)) {
                let spent: u32 = recipe.inputs.iter().map(|(_, count)| count).sum();
                assert_eq!(spent, count, "{made}");
            }
        }
    }
}
