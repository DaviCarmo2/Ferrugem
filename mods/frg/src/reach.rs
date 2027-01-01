// SPDX-License-Identifier: LGPL-3.0-only

//! Prova de que o mod se joga ate o fim: partindo so do que o mundo da, cada item tem um caminho.
//!
//! So existe nos testes. Cada tabela do mod vira uma lista de passos, com o que ela pede, os
//! aparelhos e as ferramentas. Repetindo os passos possiveis ate nada novo aparecer, o que sobra e
//! receita sem origem ou ferramenta que depende dela mesma.
//!
//! Os mesmos passos dizem quanto do mundo cada coisa custa, sem contar combustivel nem desgaste.

use std::collections::BTreeMap;
use std::fs;

use crate::sim::casting::GEARS;
use crate::sim::power::Tier;
use crate::sim::{electric, tap};
use crate::ways::{self, FLUIDS, KAOLINS, PLACES, Part, Way, some};

/// O que se junta com a mao, sem ferramenta nenhuma.
const BY_HAND: [&str; 27] = [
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
    "frg:small_fullers_earth",
    "frg:small_sapphire",
    "frg:small_realgar",
    "minecraft:clay_ball",
    "minecraft:cornflower",
    "minecraft:flint",
    "minecraft:kelp",
    "minecraft:leather",
    "minecraft:sand",
    "minecraft:stick",
    "minecraft:water",
];
/// O que so sai com a picareta, por qualquer das do mod.
const MINED: [&str; 23] = [
    "minecraft:andesite",
    "minecraft:calcite",
    "minecraft:coal",
    "minecraft:cobblestone",
    "minecraft:diamond",
    "minecraft:granite",
    "minecraft:redstone",
    "frg:raw_graphite",
    "ore:native_copper",
    "ore:bismuthinite",
    "ore:sphalerite",
    "ore:hematite",
    "ore:limonite",
    "ore:magnetite",
    "ore:garnierite",
    "ore:native_gold",
    "ore:native_silver",
    "ore:cassiterite",
    "ore:cobaltite",
    "ore:mica",
    "ore:fullers_earth",
    "ore:sapphire",
    "ore:realgar",
];
/// O que o jogo base ainda deixa montar: o que sai, e o que cada um pede.
const VANILLA: [(&str, &[&str]); 11] = [
    ("minecraft:oak_log", &["#frg:axes"]),
    ("minecraft:jungle_log", &["#frg:axes"]),
    ("minecraft:spruce_log", &["#frg:axes"]),
    ("minecraft:stripped_oak_log", &["#frg:axes"]),
    ("4 minecraft:oak_planks", &["1 minecraft:oak_log"]),
    ("minecraft:crafting_table", &["4 minecraft:oak_planks"]),
    ("minecraft:chest", &["8 minecraft:oak_planks", TABLE]),
    ("3 minecraft:oak_fence", &["4 minecraft:oak_planks", "2 minecraft:stick", TABLE]),
    ("minecraft:polished_andesite", &["1 minecraft:andesite"]),
    ("minecraft:bucket", &["3 minecraft:iron_ingot", TABLE]),
    ("minecraft:blue_dye", &["1 minecraft:cornflower"]),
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
/// O que so existe no modo criativo. O jogo da um balde a todo liquido, mas o vapor so anda pelas
/// maquinas.
const MISSING: [&str; 1] = ["frg:steam_bucket"];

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
    // O que se desgasta fica na bancada, e a forma de madeira tambem.
    let items = files("frg/horizon/item").into_iter();
    let mut tools: Vec<_> = items
        .filter(|(_, text)| text.contains("max_damage"))
        .map(|(name, _)| format!("frg:{name}"))
        .collect();
    tools.extend(owned(&["frg:brick_wooden_form", "#frg:axes", "#frg:sharp_tools"]));
    let recipes = files("frg/recipe").into_iter().map(|(name, text)| {
        let (asked, made) = text.split_once("\"result\"").expect(&name);
        let mut asked_for: Vec<_> = ids(asked);
        let kind = asked_for.remove(0);
        // Na forma, cada letra vale tantos quantas vezes aparece.
        let drawn = asked.split_once("\"pattern\"").map(|(_, rest)| {
            let (rows, _) = rest.split_once(']').expect(&name);
            let (_, keys) = asked.split_once("\"key\":").expect(&name);
            let times = |letter: &str| rows.matches(letter).count();
            let letters = keys.split('"').skip(1).step_by(2).filter(|word| word.len() == 1);
            letters.map(times).collect::<Vec<_>>()
        });
        let counts = drawn.unwrap_or_else(|| vec![1; asked_for.len()]);
        assert_eq!(counts.len(), asked_for.len(), "{name}");
        let mut needs: Vec<_> = asked_for
            .iter()
            .zip(counts)
            .map(|(item, count)| Part {
                item: item.clone(),
                count: count as f64,
                stays: tools.contains(item),
                share: None,
            })
            .collect();
        if kind.ends_with("shaped") || needs.len() > 4 {
            needs.push(Part::of(TABLE));
        }
        let count = made
            .split_once("\"count\":")
            .map_or("1", |(_, rest)| rest.split(['}', ',']).next().unwrap().trim());
        let gives = Part::of(&some(count, &ids(made)[0]));
        Way { place: TABLE.to_owned(), needs, gives, notes: Vec::new() }
    });
    recipes.collect()
}

/// O que se faz na bancada e nos aparelhos, de onde vem o que o mundo da, e o que vale por fogo,
/// forja, bigorna e energia.
fn all_ways() -> Vec<Way> {
    let mut ways = bench();
    ways.extend(ways::made());
    let mut add = |needs: &[&str], gives: &str| {
        ways.push(Way::of("", needs, gives));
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
    for ore in MINED.into_iter().filter_map(|item| item.strip_prefix("ore:")) {
        add(&[PICKAXE], &format!("frg:{ore}_ore"));
        for grade in ["poor", "normal", "rich"] {
            add(&[&format!("1 ore:{ore}")], &format!("frg:{grade}_{ore}"));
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
    // A bigorna de pedra se faz com o martelo, na rocha do chao.
    add(&["frg:stone_hammer"], "anvil:0");
    // Fogo: a fogueira e a forja.
    let lit = "frg:firestarter";
    add(&["minecraft:oak_log", lit], "any:fire");
    add(&["@8 minecraft:charcoal", "@5 minecraft:cobblestone", lit], "any:forge");
    add(&["any:forge", "frg:bellows"], "any:blown_forge");
    add(&["frg:ceramic_vessel"], "any:melter");
    add(&["frg:crucible"], "any:melter");
    // Qualquer mistura fora das proporcoes.
    add(&["0.5 metal:copper", "0.5 metal:zinc"], "1 metal:unknown");
    add(&["frg:vacuum_chamber", "frg:steel_cogwheel", "frg:hand_crank", "frg:basin"], "any:press");
    add(&["frg:deployer", "frg:depot", "frg:hand_crank"], "any:arm");
    add(&["frg:steam_boiler", "1 minecraft:charcoal", "minecraft:water"], "any:steam");
    add(&["frg:steam_turbine", "frg:tin_cable", "any:steam"], "any:electricity");
    // Quatro turbinas no transformador, ou a turbina de media tensao.
    add(&["frg:lv_transformer", "frg:copper_cable", "any:electricity"], "any:medium_voltage");
    add(&["frg:mv_steam_turbine", "frg:copper_cable", "any:steam"], "any:medium_voltage");
    for kind in electric::KINDS.iter().filter(|kind| kind.tier == Tier::Low) {
        add(&[&format!("frg:{}", kind.name), "any:electricity"], "goal:first_machine");
    }
    // Blocos que saem do lugar com a ferramenta certa.
    add(&[PICKAXE], "frg:graphite_ore");
    for color in KAOLINS {
        add(&[], &format!("frg:{color}_kaolin_clay"));
    }
    ways
}

/// Cada etiqueta e o que cabe nela.
fn tags() -> BTreeMap<String, Vec<String>> {
    let own = files("frg/tags/item").into_iter().map(|(n, t)| (format!("#frg:{n}"), ids(&t)));
    let base = TAGS.map(|(tag, items)| (tag.to_owned(), owned(items)));
    own.chain(base).collect()
}

/// Os itens que servem onde se pede `name`, que pode ser uma etiqueta.
fn members<'a>(tags: &'a BTreeMap<String, Vec<String>>, name: &'a String) -> Vec<&'a String> {
    let mut left = vec![name];
    let mut items = Vec::new();
    while let Some(name) = left.pop() {
        match tags.get(name) {
            Some(more) => left.extend(more),
            None => items.push(name),
        }
    }
    items
}

/// Tudo o que se alcanca, e em que volta.
fn reached() -> BTreeMap<String, u32> {
    let (ways, tags) = (all_ways(), tags());
    let mut found: BTreeMap<String, u32> = BTreeMap::new();
    for round in 0.. {
        let has = |need: &Part| {
            members(&tags, &need.item).into_iter().any(|item| found.contains_key(item))
        };
        let new: Vec<_> = ways
            .iter()
            .filter(|way| !found.contains_key(&way.gives.item) && way.needs.iter().all(has))
            .map(|way| way.gives.item.clone())
            .collect();
        if new.is_empty() {
            break;
        }
        found.extend(new.into_iter().map(|name| (name, round)));
    }
    found
}

/// Quanto passa pela mao do jogador ate ele ter `goals`: do mundo, o metal de cada tipo em mB e o
/// que se faz no caminho, com um de cada aparelho e ferramenta. Vale o caminho que gasta menos, sem
/// as maquinas eletricas, que so existem no fim dele, e sem aparelho que venha depois de `goals`. O
/// bloco de minerio rende, em media, o que o minerio normal rende, entao o rico e o pobre ficam de
/// fora.
fn bill(goals: &[&str]) -> BTreeMap<String, f64> {
    let (tags, found) = (tags(), reached());
    let last = goals.iter().map(|goal| found[*goal]).max();
    let is_late = |need: &Part| {
        let rounds = members(&tags, &need.item).into_iter().filter_map(|item| found.get(item));
        need.stays && rounds.min().copied() > last
    };
    let electric = electric::KINDS.each_ref().map(|kind| format!("frg:{}", kind.name));
    let is_open = |way: &Way| {
        let odd = ["frg:rich_", "frg:poor_"].iter().any(|grade| way.gives.item.starts_with(grade));
        let is_electric = |need: &Part| need.stays && electric.contains(&need.item);
        !odd && !way.needs.iter().any(|need| is_electric(need) || is_late(need))
    };
    let ways: Vec<_> = all_ways().into_iter().filter(is_open).collect();
    // O peso de cada coisa: quantas do mundo ela gasta. Um liquido se junta sozinho, gota a gota.
    let mut best: BTreeMap<&String, (f64, usize)> = BTreeMap::new();
    let cheapest = |best: &BTreeMap<&String, (f64, usize)>, name: &String| {
        let known = members(&tags, name)
            .into_iter()
            .filter_map(|item| best.get(item).map(|(weight, way)| (*weight, *way)));
        known.min_by(|a, b| a.0.total_cmp(&b.0))
    };
    loop {
        let mut better = false;
        for (at, way) in ways.iter().enumerate() {
            let of = |stays| {
                let asked = way.needs.iter().filter(|need| need.stays == stays);
                asked.map(|need| Some(cheapest(&best, &need.item)?.0 * need.count)).sum()
            };
            let (Some(spent), Some(kept)): (Option<f64>, Option<f64>) = (of(false), of(true))
            else {
                continue;
            };
            let name = &way.gives.item;
            let is_sap = tap::SAPS.iter().any(|sap| sap.fluid == name);
            let is_raw = way.needs.iter().all(|need| need.stays);
            let is_place = ["any:", "anvil:", "goal:"].iter().any(|kind| name.starts_with(kind));
            // O aparelho pesa pouco em cada peca, e o bastante para o caminho nao pedir um melhor
            // do que precisa. Um nome que nao e item vale os aparelhos que o fazem.
            let weight = match is_raw {
                true if is_place => kept,
                true if is_sap || name == "minecraft:water" => 0.001,
                true => 1.0 + kept / 100.0,
                false => (spent + kept / 100.0) / way.gives.count,
            };
            if best.get(&way.gives.item).is_none_or(|(known, _)| weight < known - 1e-9) {
                best.insert(&way.gives.item, (weight, at));
                better = true;
            }
        }
        if !better {
            break;
        }
    }
    let mut bill: BTreeMap<String, f64> = BTreeMap::new();
    let mut left: Vec<_> = goals.iter().map(|goal| Part::of(&some(1, goal))).collect();
    while let Some(need) = left.pop() {
        let (_, at) = cheapest(&best, &need.item).unwrap_or_else(|| panic!("{}", need.item));
        let way = &ways[at];
        let is_known = bill.contains_key(&way.gives.item);
        if need.stays && is_known {
            continue;
        }
        *bill.entry(way.gives.item.clone()).or_default() += need.count;
        for part in &way.needs {
            // O aparelho so se faz uma vez.
            if !part.stays || !is_known {
                let times = if part.stays { 1.0 } else { need.count / way.gives.count };
                let item = part.item.clone();
                left.push(Part { item, count: part.count * times, stays: part.stays, share: None });
            }
        }
    }
    bill
}

/// Tudo o que o mod poe na mao do jogador.
fn items() -> Vec<String> {
    let items = files("frg/horizon/item").into_iter().map(|(name, _)| name);
    let blocks = files("frg/horizon/block").into_iter();
    let blocks = blocks.filter(|(_, text)| text.contains("\"item\": true")).map(|(name, _)| name);
    let fluids = files("frg/horizon/fluid").into_iter().map(|(name, _)| format!("{name}_bucket"));
    items.chain(blocks).chain(fluids).map(|name| format!("frg:{name}")).collect()
}

/// Sem o arquivo, o jogo desenha um quadrado rosa e preto e nao avisa: segue cada item e cada bloco
/// ate o modelo, e cada modelo ate a textura.
#[test]
fn nothing_is_drawn_as_the_missing_texture() {
    let assets = format!("{}/assets/frg", env!("CARGO_MANIFEST_DIR"));
    let mut missing = Vec::new();
    let mut seen = 0;
    for folder in ["items", "blockstates", "models/item", "models/block"] {
        for (name, text) in files(&format!("../assets/frg/{folder}")) {
            // Um par por vez: a chave, e o que ela diz.
            let quoted: Vec<_> = text.split('"').skip(1).step_by(2).collect();
            for pair in quoted.windows(2) {
                let Some(path) = pair[1].strip_prefix("frg:") else { continue };
                let is_texture = folder.starts_with("models") && pair[0] != "parent";
                let file = if is_texture {
                    format!("{assets}/textures/{path}.png")
                } else {
                    format!("{assets}/models/{path}.json")
                };
                seen += 1;
                if !fs::exists(&file).unwrap() {
                    missing.push(format!("{folder}/{name}: {path}"));
                }
            }
        }
    }
    assert!(missing.is_empty(), "{missing:?}");
    assert!(seen > 1000, "{seen}");
}

/// O livro de receitas do jogo comeca com todas as do mod: ninguem adivinha a primeira.
#[test]
fn the_recipe_book_starts_with_every_recipe_and_every_fluid_has_a_bucket() {
    let known = ids(&fs::read_to_string(data("frg/advancement/recipes/all.json")).unwrap());
    let recipes = files("frg/recipe").into_iter().map(|(name, _)| format!("frg:{name}"));
    let missing: Vec<_> = recipes.filter(|name| !known.contains(name)).collect();
    assert!(missing.is_empty(), "{missing:?}");
    let fluids: Vec<_> = files("frg/horizon/fluid").into_iter().map(|(name, _)| name).collect();
    assert_eq!(fluids, FLUIDS);
}

/// O livro diz em que biomas nasce o veio que nao nasce em todos.
#[test]
fn the_book_names_the_biomes_of_the_rare_veins() {
    let veins = files("frg/neoforge/biome_modifier").into_iter();
    let bound: Vec<_> = veins
        .filter(|(name, text)| name.starts_with("high_") && !text.contains("is_overworld"))
        .map(|(name, text)| (ids(&text), name))
        .collect();
    assert_eq!(bound.len(), PLACES.len());
    for (name, _, tag) in PLACES {
        let (asked, _) = bound.iter().find(|(_, known)| known == name).expect(name);
        assert!(asked.contains(&format!("#frg:{tag}")), "{name}: {asked:?}");
    }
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

/// Quanto custa cada trecho, para a tabela de `docs/reference/PACE.md`. O que se gasta as centenas
/// sai de veio, e nao das pedrinhas do chao.
#[test]
fn the_cost_of_the_first_machines_comes_from_veins() {
    let line = ["frg:steam_boiler", "frg:steam_turbine", "frg:tin_cable", "frg:wiremill"];
    let more = [&line[..], &["frg:bender", "frg:assembler"]].concat();
    let iron = ["frg:wrought_iron_anvil", "frg:wrought_iron_pickaxe"];
    for goals in [&iron[..], &["frg:steel_anvil"], &["frg:red_steel_anvil"], &line, &more] {
        println!("== {goals:?}");
        let bill = bill(goals);
        // A caldeira pede aco negro: antes dele, conta nenhuma passa por ela.
        let is_early = goals == iron || goals == ["frg:steel_anvil"];
        assert!(!(is_early && bill.contains_key("any:steam")), "vapor para {goals:?}");
        for (item, count) in bill {
            println!("{count:>10.1} {item}");
            let is_nugget = BY_HAND.contains(&&*item) && item.starts_with("frg:small_");
            assert!(!is_nugget || count < 50.0, "{count} de {item} para {goals:?}");
        }
    }
}
