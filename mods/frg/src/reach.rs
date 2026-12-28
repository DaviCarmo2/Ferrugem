//! Prova de que o mod se joga ate o fim: partindo so do que o mundo da, cada item tem um caminho.
//!
//! So existe nos testes. Cada tabela do mod vira uma lista de passos, com o que ela pede, os
//! aparelhos e as ferramentas. Repetindo os passos possiveis ate nada novo aparecer, o que sobra e
//! receita sem origem ou ferramenta que depende dela mesma. A quantidade nao conta.

use std::collections::BTreeMap;
use std::fs;

use crate::sim::casting::{Cast, GEARS, LOADS, MOLDS, Turns, pieces};
use crate::sim::deployer::{ASSEMBLIES, Step};
use crate::sim::item_heat::MICRO_DEGREE;
use crate::sim::metal::Metal;
use crate::sim::{
    artisan, barrel, coke_oven, drying, electric, forging, knapping, pit_kiln, pot, press, quern,
    scraping, steam_machine, tap,
};

/// O que se junta com a mao, sem ferramenta nenhuma.
const BY_HAND: [&str; 23] = [
    "frg:loose_rock",
    "frg:blood_lily",
    "frg:kaolin_clay",
    "frg:sulfur_powder",
    "frg:small_native_copper",
    "frg:small_bismuthinite",
    "frg:small_sphalerite",
    "frg:small_hematite",
    "frg:small_limonite",
    "frg:small_magnetite",
    "frg:small_garnierite",
    "frg:small_native_gold",
    "frg:small_native_silver",
    "frg:small_cassiterite",
    "frg:small_cobaltite",
    "frg:small_mica",
    "minecraft:clay_ball",
    "minecraft:flint",
    "minecraft:kelp",
    "minecraft:leather",
    "minecraft:sand",
    "minecraft:stick",
    "minecraft:water",
];
/// O que so sai com a picareta, por qualquer das do mod.
const MINED: [&str; 18] = [
    "minecraft:andesite",
    "minecraft:calcite",
    "minecraft:coal",
    "minecraft:cobblestone",
    "minecraft:granite",
    "minecraft:redstone",
    "frg:raw_graphite",
    "ore:garnierite",
    "ore:native_gold",
    "ore:native_silver",
    "ore:cassiterite",
    "ore:cobaltite",
    "ore:mica",
    "frg:garnierite_ore",
    "frg:native_gold_ore",
    "frg:native_silver_ore",
    "frg:cobaltite_ore",
    "frg:mica_ore",
];
/// O que o jogo base ainda deixa montar: o que sai, e o que cada um pede.
const VANILLA: [(&str, &[&str]); 9] = [
    ("minecraft:oak_log", &["#frg:axes"]),
    ("minecraft:jungle_log", &["#frg:axes"]),
    ("minecraft:spruce_log", &["#frg:axes"]),
    ("minecraft:stripped_oak_log", &["#frg:axes"]),
    ("minecraft:oak_planks", &["minecraft:oak_log"]),
    ("minecraft:crafting_table", &["minecraft:oak_planks"]),
    ("minecraft:oak_fence", &["minecraft:oak_planks", "minecraft:stick", TABLE]),
    ("minecraft:polished_andesite", &["minecraft:andesite"]),
    ("minecraft:bucket", &["minecraft:iron_ingot", TABLE]),
];
const TABLE: &str = "minecraft:crafting_table";
/// Etiquetas do jogo base, com o que delas ja se junta acima.
const TAGS: [(&str, &[&str]); 7] = [
    ("#minecraft:logs", &["minecraft:oak_log"]),
    ("#minecraft:logs_that_burn", &["minecraft:oak_log"]),
    ("#minecraft:planks", &["minecraft:oak_planks"]),
    ("#minecraft:sand", &["minecraft:sand"]),
    ("#minecraft:wooden_fences", &["minecraft:oak_fence"]),
    ("#minecraft:hoes", &["frg:stone_hoe"]),
    ("#c:rods", &["minecraft:stick"]),
];
const PICKAXE: &str = "any:pickaxe";
/// Ate onde o carvao esquenta sem o fole.
const UNBLOWN: i64 = 1_350 * MICRO_DEGREE;
/// O que so existe no modo criativo. O jogo da um balde a todo liquido, mas o vapor so anda pelas
/// maquinas.
const MISSING: [&str; 1] = ["frg:steam_bucket"];

/// Um passo: tudo o que ele pede ao mesmo tempo, e o que sai.
struct Way {
    needs: Vec<String>,
    gives: String,
}

fn data(path: &str) -> String {
    format!("{}/data/{path}", env!("CARGO_MANIFEST_DIR"))
}

/// Cada arquivo de uma pasta: o nome, sem o final, e o texto.
fn files(folder: &str) -> Vec<(String, String)> {
    let entries = fs::read_dir(data(folder)).unwrap().map(|entry| entry.unwrap().path());
    let mut found: Vec<_> = entries
        .filter(|path| path.extension().is_some_and(|end| end == "json"))
        .map(|path| {
            let name = path.file_stem().unwrap().to_string_lossy().into_owned();
            (name, fs::read_to_string(&path).unwrap())
        })
        .collect();
    found.sort();
    found
}

/// Os nomes entre aspas que tem espaco de nomes.
fn ids(text: &str) -> Vec<String> {
    let quoted = text.split('"').skip(1).step_by(2);
    quoted.filter(|word| word.contains(':')).map(str::to_owned).collect()
}

fn owned(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| (*name).to_owned()).collect()
}

/// As receitas de bancada. As de forma pedem a mesa, e as outras cabem na mao ate quatro itens.
fn bench() -> Vec<Way> {
    let recipes = files("frg/recipe").into_iter().map(|(name, text)| {
        let (asked, made) = text.split_once("\"result\"").expect(&name);
        let mut needs: Vec<_> = ids(asked);
        let kind = needs.remove(0);
        if kind.ends_with("shaped") || needs.len() > 4 {
            needs.push(TABLE.to_owned());
        }
        Way { needs, gives: ids(made).remove(0) }
    });
    recipes.collect()
}

fn ways() -> Vec<Way> {
    let mut ways = bench();
    let mut add = |needs: &[&str], gives: &str| {
        ways.push(Way { needs: owned(needs), gives: gives.to_owned() });
    };
    for item in BY_HAND {
        add(&[], item);
    }
    for item in MINED {
        add(&[PICKAXE], item);
    }
    for (item, needs) in VANILLA {
        add(needs, item);
    }
    for ore in ["garnierite", "native_gold", "native_silver", "cassiterite", "cobaltite", "mica"] {
        for grade in ["poor", "normal", "rich"] {
            add(&[&format!("ore:{ore}")], &format!("frg:{grade}_{ore}"));
        }
    }
    for gear in &GEARS {
        add(&[gear.tools[0]], PICKAXE);
        add(&[gear.tuyere], "any:tuyere");
        let anvil = format!("frg:{}", gear.anvil);
        for tier in 0..=gear.stock.metal.tier() {
            add(&[&anvil], &format!("anvil:{tier}"));
        }
    }
    add(&["#frg:sharp_tools"], "frg:straw");
    // A bigorna de pedra se faz com o martelo, na rocha do chao.
    add(&["frg:stone_hammer"], "anvil:0");

    // Fogo: a fogueira, a carvoaria e a forja.
    let lit = "frg:firestarter";
    add(&["minecraft:oak_log", lit], "any:fire");
    add(&["any:fire"], "frg:wood_ash");
    add(&["minecraft:oak_log", lit], "minecraft:charcoal");
    add(&["minecraft:charcoal", "minecraft:cobblestone", lit], "any:forge");
    add(&["any:forge", "frg:bellows"], "any:blown_forge");

    for material in knapping::MATERIALS {
        for recipe in material.recipes {
            add(&[material.item], recipe.result);
        }
    }
    for ceramic in &pit_kiln::CERAMICS {
        add(&[ceramic.raw, "frg:straw", "minecraft:oak_log", lit], ceramic.fired);
    }

    // Metal: derrete no vaso ou no cadinho, vira liga e sai no molde.
    let molten = |metal: Metal| format!("metal:{}", metal.name());
    let heat = |metal: Metal| {
        if metal.melting_point() > UNBLOWN { "any:blown_forge" } else { "any:forge" }
    };
    add(&["frg:ceramic_vessel"], "any:melter");
    add(&["frg:crucible"], "any:melter");
    for load in LOADS {
        match load.turns {
            Turns::Melts(metal, _) => add(&[load.item, "any:melter", heat(metal)], &molten(metal)),
            Turns::Bakes(_, made, ..) => add(&[load.item, "frg:ceramic_vessel", "any:forge"], made),
            Turns::Stays => {}
        }
    }
    for piece in pieces() {
        let metal = piece.metal.molten();
        add(&[piece.item, "any:melter", heat(piece.metal)], &molten(metal));
    }
    for metal in Metal::ALL {
        let parts: Vec<_> = metal.parts().iter().map(|part| molten(part.0)).collect();
        if !parts.is_empty() {
            let mut needs: Vec<_> = parts.iter().map(String::as_str).collect();
            needs.push("any:melter");
            add(&needs, &molten(metal));
        }
        for mold in MOLDS {
            if let Some(cast) = Cast::of(mold, metal) {
                add(&[mold, &molten(metal)], cast.result);
            }
        }
    }
    // Qualquer mistura fora das proporcoes.
    add(&["metal:copper", "metal:zinc"], "metal:unknown");
    let iron = "metal:cast_iron";
    add(&[iron, "frg:bloomery", "minecraft:charcoal", lit], "frg:raw_iron_bloom");
    let stack = ["frg:blast_furnace", "frg:insulated_fire_bricks", "frg:crucible", "any:tuyere"];
    let mut fed = stack.to_vec();
    fed.extend([iron, "frg:coke", "frg:flux", "frg:bellows", lit]);
    add(&fed, "metal:pig_iron");

    for recipe in forging::RECIPES.iter() {
        let is_cold = forging::COLD.contains(&recipe.input);
        let hot = if is_cold { "frg:stone_hammer" } else { "any:forge" };
        let anvil = format!("anvil:{}", recipe.tier);
        add(&[recipe.input, "frg:stone_hammer", hot, &anvil], recipe.result);
    }
    for weld in forging::WELDS.iter() {
        let anvil = format!("anvil:{}", weld.tier);
        let [first, second] = weld.inputs;
        add(&[first, second, "frg:flux", "frg:stone_hammer", "any:forge", &anvil], weld.result);
    }

    for grist in &quern::GRISTS {
        add(&[grist.input, "frg:quern", "frg:handstone"], grist.result);
    }
    for recipe in &barrel::RECIPES {
        let made = match recipe.gives {
            barrel::Gives::Item(made, _) | barrel::Gives::Fluid(made, _) => made,
        };
        add(&[recipe.input, recipe.fluid, "frg:barrel"], made);
    }
    for sap in tap::SAPS {
        add(&[sap.log, "frg:tree_tap", "frg:barrel"], sap.fluid);
    }
    for recipe in &pot::RECIPES {
        let made = match recipe.gives {
            pot::Gives::Item(made, _) | pot::Gives::Fluid(made, _) => made,
        };
        let mut needs = recipe.items.to_vec();
        needs.extend([recipe.fluid, "frg:ceramic_pot", "any:fire"]);
        add(&needs, made);
    }
    for recipe in &coke_oven::RECIPES {
        let oven = [recipe.input, "frg:coke_oven", "frg:coke_oven_bricks"];
        add(&oven, recipe.result);
        add(&oven, "frg:creosote");
    }

    // Eixo, prensa, braco e bocal.
    add(&["frg:vacuum_chamber", "frg:steel_cogwheel", "frg:hand_crank", "frg:basin"], "any:press");
    add(&["frg:deployer", "frg:depot", "frg:hand_crank"], "any:arm");
    for recipe in &press::RECIPES {
        add(&[recipe.fluid, "any:press", "any:forge"], recipe.result);
    }
    for melt in &press::MELTS {
        add(&[melt.item, "any:press", "any:forge"], press::GLUE);
    }
    for assembly in &ASSEMBLIES {
        let mut needs = vec![assembly.base, "any:arm"];
        for step in assembly.steps {
            match *step {
                Step::Item(item) => needs.push(item),
                Step::Vacuum(_) => needs.push("any:press"),
                Step::Fill(fluid, _) => {
                    needs.extend([fluid, "frg:spout", "frg:steel_mechanical_pump"]);
                }
            }
        }
        add(&needs, assembly.result);
        add(&[assembly.base, "any:arm", needs[2]], assembly.unfinished);
    }
    for (plate, casing) in crate::deployer::CASINGS {
        add(&[plate, "minecraft:stripped_oak_log"], casing);
    }

    // Vapor e eletricidade.
    add(&["frg:steam_boiler", "minecraft:charcoal", "minecraft:water"], "any:steam");
    let steam = [
        ("frg:steam_alloy_smelter", &steam_machine::ALLOYS[..]),
        ("frg:steam_compressor", &steam_machine::PRESSED[..]),
    ];
    for (machine, recipes) in steam {
        for recipe in recipes {
            let mut needs: Vec<_> = recipe.inputs.iter().map(|input| input.item).collect();
            needs.extend([machine, "any:steam"]);
            add(&needs, recipe.result);
        }
    }
    for kind in &electric::KINDS {
        let machine = format!("frg:{}", kind.name);
        for recipe in kind.recipes {
            let mut needs: Vec<_> = recipe.inputs.iter().map(|(item, _)| *item).collect();
            needs.extend([&machine, "frg:steam_turbine", "frg:tin_cable", "any:steam"]);
            add(&needs, recipe.result);
            add(&needs, "goal:first_machine");
        }
    }

    for craft in artisan::CRAFTS {
        let mut needs: Vec<_> = craft.inputs.iter().map(|input| input.0).collect();
        needs.extend(craft.tools);
        needs.push("frg:artisan_table");
        for recipe in craft.recipes {
            add(&needs, recipe.result);
        }
    }
    for (wet, dry) in drying::RECIPES {
        add(&[wet, "frg:drying_mat"], dry);
    }
    for (sheet, made) in scraping::RECIPES {
        add(&[sheet, "frg:stone_knife", "minecraft:oak_log"], made);
    }
    for (fluid, _) in files("frg/horizon/fluid") {
        add(&[&format!("frg:{fluid}"), "minecraft:bucket"], &format!("frg:{fluid}_bucket"));
    }
    // Blocos que saem do lugar com a ferramenta certa.
    for (block, tool) in [("cassiterite_ore", PICKAXE), ("graphite_ore", PICKAXE)] {
        add(&[tool], &format!("frg:{block}"));
    }
    for color in ["white", "pink", "red"] {
        add(&[], &format!("frg:{color}_kaolin_clay"));
    }
    ways
}

/// Tudo o que se alcanca, e em que volta.
fn reached() -> BTreeMap<String, u32> {
    let ways = ways();
    let mut tags: BTreeMap<String, Vec<String>> =
        files("frg/tags/item").into_iter().map(|(n, t)| (format!("#frg:{n}"), ids(&t))).collect();
    tags.extend(TAGS.map(|(tag, items)| (tag.to_owned(), owned(items))));
    let mut found: BTreeMap<String, u32> = BTreeMap::new();
    for round in 0.. {
        let has = |need: &String| {
            let mut left = vec![need];
            while let Some(name) = left.pop() {
                match tags.get(name) {
                    Some(items) => left.extend(items),
                    None if found.contains_key(name) => return true,
                    None => {}
                }
            }
            false
        };
        let new: Vec<_> = ways
            .iter()
            .filter(|way| !found.contains_key(&way.gives) && way.needs.iter().all(has))
            .map(|way| way.gives.clone())
            .collect();
        if new.is_empty() {
            break;
        }
        found.extend(new.into_iter().map(|name| (name, round)));
    }
    found
}

/// Tudo o que o mod poe na mao do jogador.
fn items() -> Vec<String> {
    let items = files("frg/horizon/item").into_iter().map(|(name, _)| name);
    let blocks = files("frg/horizon/block").into_iter();
    let blocks = blocks.filter(|(_, text)| text.contains("\"item\": true")).map(|(name, _)| name);
    let fluids = files("frg/horizon/fluid").into_iter().map(|(name, _)| format!("{name}_bucket"));
    items.chain(blocks).chain(fluids).map(|name| format!("frg:{name}")).collect()
}

#[test]
fn every_item_can_be_made_from_what_the_world_gives() {
    let found = reached();
    let missing: Vec<_> = items().into_iter().filter(|item| !found.contains_key(item)).collect();
    assert_eq!(missing, MISSING, "sem caminho ate eles");
}

#[test]
fn the_first_machine_can_be_reached() {
    let found = reached();
    let steps = ["any:pickaxe", "any:press", "frg:lv_machine_hull", "goal:first_machine"];
    let rounds = steps.map(|step| found.get(step).copied());
    assert!(rounds.iter().all(Option::is_some) && rounds.is_sorted(), "{rounds:?}");
}

/// O guia do jogo, na tela de conquistas: cada passo vem depois do anterior e se alcanca.
#[test]
fn the_guide_follows_the_order_of_the_game() {
    let found = reached();
    let guide: BTreeMap<String, String> = files("frg/advancement").into_iter().collect();
    // O primeiro item que cumpre o passo, e em que volta ele aparece.
    let round = |name: &str| {
        let (_, asked) = guide[name].split_once("\"criteria\"").expect(name);
        let items = ids(asked).into_iter().filter(|id| *id != "minecraft:inventory_changed");
        items.filter_map(|item| found.get(&item).copied()).min()
    };
    let mut wrong = Vec::new();
    for (name, text) in &guide {
        let Some((_, rest)) = text.split_once("\"parent\": \"frg:") else { continue };
        let parent = rest.split('"').next().unwrap();
        let (own, before) = (round(name), if parent == "root" { Some(0) } else { round(parent) });
        if own.is_none() || before.is_none() || own < before {
            wrong.push((name, own, parent, before));
        }
    }
    assert!(guide.len() > 30 && wrong.is_empty(), "{wrong:?}");
}
