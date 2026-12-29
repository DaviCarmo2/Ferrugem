//! Prova de que o mod se joga ate o fim: partindo so do que o mundo da, cada item tem um caminho.
//!
//! So existe nos testes. Cada tabela do mod vira uma lista de passos, com o que ela pede, os
//! aparelhos e as ferramentas. Repetindo os passos possiveis ate nada novo aparecer, o que sobra e
//! receita sem origem ou ferramenta que depende dela mesma.
//!
//! Os mesmos passos dizem quanto do mundo cada coisa custa, sem contar combustivel nem desgaste.

use std::collections::BTreeMap;
use std::fs;

use crate::sim::casting::{Cast, GEARS, INGOT_MB, LOADS, MOLDS, Turns, pieces};
use crate::sim::ore::ORES;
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
const MINED: [&str; 19] = [
    "minecraft:andesite",
    "minecraft:calcite",
    "minecraft:coal",
    "minecraft:cobblestone",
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
];
/// O que o jogo base ainda deixa montar: o que sai, e o que cada um pede.
const VANILLA: [(&str, &[&str]); 10] = [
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

/// Um item e quantos. No que um passo pede, tambem se ele fica: e aparelho ou ferramenta.
struct Part {
    item: String,
    count: f64,
    stays: bool,
}

impl Part {
    /// "3 frg:tin_cable" sao tres, que se gastam. "@26 frg:x" e um aparelho feito de 26 deles, e
    /// sem numero e um so, que fica.
    fn of(text: &str) -> Self {
        let (count, item) = text.rsplit_once(' ').unwrap_or(("@1", text));
        let number = count.trim_start_matches('@').parse().expect(text);
        Self { item: item.to_owned(), count: number, stays: count.starts_with('@') }
    }
}

/// Um passo: tudo o que ele pede ao mesmo tempo, e o que sai.
struct Way {
    needs: Vec<Part>,
    gives: Part,
}

impl Way {
    fn of(needs: &[&str], gives: &str) -> Self {
        Self { needs: needs.iter().map(|need| Part::of(need)).collect(), gives: Part::of(gives) }
    }
}

fn some(count: impl std::fmt::Display, item: &str) -> String {
    format!("{count} {item}")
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
            })
            .collect();
        if kind.ends_with("shaped") || needs.len() > 4 {
            needs.push(Part::of(TABLE));
        }
        let count = made.split_once("\"count\":").map_or("1", |(_, rest)| {
            rest.split(['}', ',']).next().unwrap().trim()
        });
        Way { needs, gives: Part::of(&some(count, &ids(made)[0])) }
    });
    recipes.collect()
}

fn ways() -> Vec<Way> {
    let mut ways = bench();
    let mut add = |needs: &[&str], gives: &str| {
        ways.push(Way::of(needs, gives));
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
    add(&["#frg:sharp_tools"], "frg:straw");
    // A bigorna de pedra se faz com o martelo, na rocha do chao.
    add(&["frg:stone_hammer"], "anvil:0");

    // Fogo: a fogueira, a carvoaria e a forja.
    let lit = "frg:firestarter";
    add(&["minecraft:oak_log", lit], "any:fire");
    add(&["1 minecraft:oak_log", "any:fire"], "frg:wood_ash");
    // Dezesseis toras dao de quatro a sete, conforme o sorteio.
    add(&["16 minecraft:oak_log", lit], "5.5 minecraft:charcoal");
    add(&["@8 minecraft:charcoal", "@5 minecraft:cobblestone", lit], "any:forge");
    add(&["any:forge", "frg:bellows"], "any:blown_forge");

    for material in knapping::MATERIALS {
        for recipe in material.recipes {
            add(&[&some(material.cost, material.item)], &some(recipe.count, recipe.result));
        }
    }
    for ceramic in &pit_kiln::CERAMICS {
        let raw = some(4, ceramic.raw);
        add(&[&raw, "8 frg:straw", "8 minecraft:oak_log", lit], &some(4, ceramic.fired));
    }

    // Metal: derrete no vaso ou no cadinho, vira liga e sai no molde.
    let molten = |metal: Metal| format!("metal:{}", metal.name());
    let heat = |metal: Metal| {
        if metal.melting_point() > UNBLOWN { "any:blown_forge" } else { "any:forge" }
    };
    add(&["frg:ceramic_vessel"], "any:melter");
    add(&["frg:crucible"], "any:melter");
    for load in LOADS {
        let one = some(1, load.item);
        match load.turns {
            Turns::Melts(metal, mb) => {
                add(&[&one, "any:melter", heat(metal)], &some(mb, &molten(metal)));
            }
            Turns::Bakes(_, made, chance, each) => {
                let made = some(f64::from(chance * each) / 100.0, made);
                add(&[&one, "frg:ceramic_vessel", "any:forge"], &made);
            }
            Turns::Stays => {}
        }
    }
    for piece in pieces() {
        let made = some(piece.metal_mb, &molten(piece.metal.molten()));
        add(&[&some(1, piece.item), "any:melter", heat(piece.metal)], &made);
    }
    for metal in Metal::ALL {
        // No meio de cada faixa.
        let middle = |(_, least, most): &(Metal, i128, i128)| (least + most) as f64 / 2.0;
        let whole: f64 = metal.parts().iter().map(middle).sum();
        let parts = metal.parts().iter();
        let parts: Vec<_> =
            parts.map(|part| some(middle(part) / whole, &molten(part.0))).collect();
        if !parts.is_empty() {
            let mut needs: Vec<_> = parts.iter().map(String::as_str).collect();
            needs.push("any:melter");
            add(&needs, &molten(metal));
        }
        for mold in MOLDS {
            if let Some(cast) = Cast::of(mold, metal) {
                add(&[mold, &some(INGOT_MB, &molten(metal))], cast.result);
            }
        }
    }
    // Qualquer mistura fora das proporcoes.
    add(&["0.5 metal:copper", "0.5 metal:zinc"], "1 metal:unknown");
    let iron = some(INGOT_MB, "metal:cast_iron");
    let bloomery = ["frg:bloomery", "@20 minecraft:cobblestone", "1 minecraft:charcoal", lit];
    let mut fed = bloomery.to_vec();
    fed.push(&iron);
    add(&fed, "frg:raw_iron_bloom");
    // Um andar de chamine, com um minerio rico e um fundente de cada vez.
    let stack = ["frg:blast_furnace", "@4 frg:insulated_fire_bricks", "frg:crucible", "any:tuyere"];
    let mut fed = stack.to_vec();
    fed.extend([&iron, "3 frg:coke", "3 frg:flux", "frg:bellows", lit]);
    add(&fed, &some(INGOT_MB, "metal:pig_iron"));

    for recipe in forging::RECIPES.iter() {
        let is_cold = forging::COLD.contains(&recipe.input);
        let hot = if is_cold { "frg:stone_hammer" } else { "any:forge" };
        let anvil = format!("anvil:{}", recipe.tier);
        let made = some(recipe.count, recipe.result);
        add(&[&some(1, recipe.input), "frg:stone_hammer", hot, &anvil], &made);
    }
    for weld in forging::WELDS.iter() {
        let anvil = format!("anvil:{}", weld.tier);
        let [first, second] = weld.inputs.map(|input| some(1, input));
        let kept = ["frg:stone_hammer", "any:forge", &anvil];
        add(&[&[&first[..], &second, "1 frg:flux"], &kept[..]].concat(), weld.result);
    }

    for grist in &quern::GRISTS {
        let made = some(grist.count, grist.result);
        add(&[&some(1, grist.input), "frg:quern", "frg:handstone"], &made);
    }
    // Largado na agua, sem barril.
    for ore in &ORES {
        add(&[&some(1, ore.crushed)], ore.washed);
    }
    for recipe in &barrel::RECIPES {
        let made = match recipe.gives {
            barrel::Gives::Item(made, count) => some(count, made),
            barrel::Gives::Fluid(made, mb) => some(mb, made),
        };
        let asked = [some(1, recipe.input), some(recipe.amount, recipe.fluid)];
        add(&[&asked[0], &asked[1], "frg:barrel"], &made);
    }
    for sap in tap::SAPS {
        add(&[sap.log, "frg:tree_tap", "frg:barrel"], sap.fluid);
    }
    for recipe in &pot::RECIPES {
        let made = match recipe.gives {
            pot::Gives::Item(made, count) => some(count, made),
            pot::Gives::Fluid(made, mb) => some(mb, made),
        };
        let mut asked: Vec<_> = recipe.items.iter().map(|item| some(1, item)).collect();
        asked.push(some(recipe.amount, recipe.fluid));
        let mut needs: Vec<_> = asked.iter().map(String::as_str).collect();
        needs.extend(["frg:ceramic_pot", "any:fire"]);
        add(&needs, &made);
    }
    for recipe in &coke_oven::RECIPES {
        let oven = [&some(1, recipe.input), "frg:coke_oven", "@25 frg:coke_oven_bricks"];
        add(&oven, recipe.result);
        add(&oven, &some(recipe.creosote, "frg:creosote"));
    }

    // Eixo, prensa, braco e bocal.
    add(&["frg:vacuum_chamber", "frg:steel_cogwheel", "frg:hand_crank", "frg:basin"], "any:press");
    add(&["frg:deployer", "frg:depot", "frg:hand_crank"], "any:arm");
    for recipe in &press::RECIPES {
        add(&[&some(recipe.mb, recipe.fluid), "any:press", "any:forge"], recipe.result);
    }
    for melt in &press::MELTS {
        add(&[&some(1, melt.item), "any:press", "any:forge"], &some(melt.mb, press::GLUE));
    }
    for assembly in &ASSEMBLIES {
        let base = some(1, assembly.base);
        let mut spent = Vec::new();
        let mut needs = vec![&base[..], "any:arm"];
        for step in assembly.steps {
            match *step {
                Step::Item(item) => spent.push(some(assembly.loops, item)),
                Step::Vacuum(_) => needs.push("any:press"),
                Step::Fill(fluid, mb) => {
                    spent.push(some(assembly.loops * mb, fluid));
                    needs.extend(["frg:spout", "frg:steel_mechanical_pump"]);
                }
            }
        }
        add(&[&base, "any:arm", &spent[0]], assembly.unfinished);
        needs.extend(spent.iter().map(String::as_str));
        add(&needs, assembly.result);
    }
    for (plate, casing) in crate::deployer::CASINGS {
        add(&[&some(1, plate), "1 minecraft:stripped_oak_log"], casing);
    }

    // Vapor e eletricidade.
    add(&["frg:steam_boiler", "1 minecraft:charcoal", "minecraft:water"], "any:steam");
    let steam = [
        ("frg:steam_alloy_smelter", &steam_machine::ALLOYS[..]),
        ("frg:steam_compressor", &steam_machine::PRESSED[..]),
    ];
    for (machine, recipes) in steam {
        for recipe in recipes {
            let asked = recipe.inputs.iter().map(|input| {
                if input.is_kept { input.item.to_owned() } else { some(input.count, input.item) }
            });
            let asked: Vec<_> = asked.collect();
            let mut needs: Vec<_> = asked.iter().map(String::as_str).collect();
            needs.extend([machine, "any:steam"]);
            add(&needs, recipe.result);
        }
    }
    for kind in &electric::KINDS {
        let machine = format!("frg:{}", kind.name);
        for recipe in kind.recipes {
            let items = recipe.inputs.iter().map(|(item, count)| some(count, item));
            let liquid = recipe.liquid.map(|(fluid, mb)| some(mb, fluid));
            let asked: Vec<_> = items.chain(liquid).collect();
            let mut needs: Vec<_> = asked.iter().map(String::as_str).collect();
            needs.extend([&machine[..], "frg:steam_turbine", "frg:tin_cable", "any:steam"]);
            let made = match recipe.made {
                electric::Made::Items(item, count) => some(count, item),
                electric::Made::Liquid(fluid, mb) => some(mb, fluid),
            };
            add(&needs, &made);
            add(&needs, "goal:first_machine");
        }
    }

    for craft in artisan::CRAFTS {
        let asked: Vec<_> = craft.inputs.iter().map(|(item, count)| some(count, item)).collect();
        let mut needs: Vec<_> = asked.iter().map(String::as_str).collect();
        needs.extend(craft.tools);
        needs.push("frg:artisan_table");
        for recipe in craft.recipes {
            add(&needs, recipe.result);
        }
    }
    for (wet, dry) in drying::RECIPES {
        add(&[&some(1, wet), "frg:drying_mat"], dry);
    }
    for (sheet, made) in scraping::RECIPES {
        add(&[&some(1, sheet), "frg:stone_knife", "minecraft:oak_log"], made);
    }
    for (fluid, _) in files("frg/horizon/fluid") {
        let full = [&some(1_000, &format!("frg:{fluid}"))[..], "1 minecraft:bucket"];
        add(&full, &format!("frg:{fluid}_bucket"));
    }
    // Blocos que saem do lugar com a ferramenta certa.
    add(&[PICKAXE], "frg:graphite_ore");
    for color in ["white", "pink", "red"] {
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
    let (ways, tags) = (ways(), tags());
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
/// as maquinas eletricas, que so existem no fim dele. O bloco de minerio rende, em media, o que o
/// minerio normal rende, entao o rico e o pobre ficam de fora.
fn bill(goals: &[&str]) -> BTreeMap<String, f64> {
    let electric = electric::KINDS.each_ref().map(|kind| format!("frg:{}", kind.name));
    let is_open = |way: &Way| {
        let odd = ["frg:rich_", "frg:poor_"].iter().any(|grade| way.gives.item.starts_with(grade));
        !odd && !way.needs.iter().any(|need| need.stays && electric.contains(&need.item))
    };
    let tags = tags();
    let ways: Vec<_> = ways().into_iter().filter(is_open).collect();
    // O peso de cada coisa: quantas do mundo ela gasta. Um liquido se junta sozinho, gota a gota.
    let mut best: BTreeMap<&String, (f64, usize)> = BTreeMap::new();
    let cheapest = |best: &BTreeMap<&String, (f64, usize)>, name: &String| {
        let known = members(&tags, name).into_iter().filter_map(|item| {
            best.get(item).map(|(weight, way)| (*weight, *way))
        });
        known.min_by(|a, b| a.0.total_cmp(&b.0))
    };
    loop {
        let mut better = false;
        for (at, way) in ways.iter().enumerate() {
            let of = |stays| {
                let asked = way.needs.iter().filter(|need| need.stays == stays);
                asked.map(|need| Some(cheapest(&best, &need.item)?.0 * need.count)).sum()
            };
            let (Some(spent), Some(kept)): (Option<f64>, Option<f64>) = (of(false), of(true)) else {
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
                left.push(Part { item, count: part.count * times, stays: part.stays });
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
        for (item, count) in bill(goals) {
            println!("{count:>10.1} {item}");
            let is_nugget = BY_HAND.contains(&&*item) && item.starts_with("frg:small_");
            assert!(!is_nugget || count < 50.0, "{count} de {item} para {goals:?}");
        }
    }
}
