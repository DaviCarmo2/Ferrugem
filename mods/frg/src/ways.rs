// SPDX-License-Identifier: LGPL-3.0-only

//! Tudo o que o mod sabe fazer, em uma lista so, montada com as tabelas que o jogo usa. A tela de
//! receitas mostra esta lista, e o teste em `reach.rs` prova com ela que todo item tem caminho.
//! As receitas de bancada ficam de fora, porque sao arquivos do jogo.

use crate::sim::casting::{Cast, GEARS, INGOT_MB, LOADS, MOLDS, Turns, pieces};
use crate::sim::deployer::{ASSEMBLIES, Step};
use crate::sim::item_heat::MICRO_DEGREE;
use crate::sim::metal::Metal;
use crate::sim::ore::{GEMS, ORES};
use crate::sim::power::Tier;
use crate::sim::vein;
use crate::sim::{
    artisan, barrel, coke_oven, drying, electric, electric_blast, forging, knapping, pit_kiln, pot,
    press, quern, scraping, tap, workshop,
};

/// Ate onde o carvao esquenta sem o fole.
const UNBLOWN: i64 = 1_350 * MICRO_DEGREE;
/// Quanto o jogo anda em um segundo.
const TICKS: i64 = 20;
/// Cada liquido do mod.
pub const FLUIDS: [&str; 18] = [
    "bakelite",
    "conifer_pitch",
    "creosote",
    "formaldehyde",
    "glue",
    "hydrogen",
    "latex",
    "limewater",
    "lye",
    "methane",
    "molten_glass",
    "oxygen",
    "phenol",
    "phenolic_resin",
    "rubber",
    "steam",
    "tin_alloy",
    "vulcanized_latex",
];
/// Cada cor de caulim.
pub const KAOLINS: [&str; 3] = ["white", "pink", "red"];

/// Um item, um liquido ou um metal derretido, e quanto dele. No que um passo pede, tambem se ele
/// fica: e aparelho ou ferramenta.
#[derive(Clone, Debug, PartialEq)]
pub struct Part {
    pub item: String,
    pub count: f64,
    pub stays: bool,
    /// Em uma liga, de quantos a quantos por cento da mistura.
    pub share: Option<[i32; 2]>,
}

impl Part {
    /// "3 frg:tin_cable" sao tres, que se gastam. "@26 frg:x" e um aparelho feito de 26 deles, e
    /// sem numero e um so, que fica.
    pub fn of(text: &str) -> Self {
        let (count, item) = text.rsplit_once(' ').unwrap_or(("@1", text));
        let number = count.trim_start_matches('@').parse().expect(text);
        let stays = count.starts_with('@');
        Self { item: item.to_owned(), count: number, stays, share: None }
    }
}

/// Uma linha a mais sobre a receita: a chave do texto e os numeros dele.
pub type Note = (&'static str, Vec<i32>);

/// Um passo: onde se faz, tudo o que ele pede ao mesmo tempo, e o que sai.
#[derive(Clone, Debug)]
pub struct Way {
    /// O aparelho, ou um nome que so este arquivo usa, como `any:forge`.
    pub place: String,
    pub needs: Vec<Part>,
    pub gives: Part,
    pub notes: Vec<Note>,
}

impl Way {
    pub fn of(place: &str, needs: &[&str], gives: &str) -> Self {
        let needs = needs.iter().map(|need| Part::of(need)).collect();
        Self { place: place.to_owned(), needs, gives: Part::of(gives), notes: Vec::new() }
    }

    fn note(mut self, key: &'static str, value: i32) -> Self {
        self.notes.push((key, vec![value]));
        self
    }

    /// Quanto demora. Menos de um segundo nao interessa.
    fn takes(self, ticks: impl Into<i64>) -> Self {
        let seconds = (ticks.into() / TICKS) as i32;
        match seconds {
            0 => self,
            1..120 => self.note("frg.book.seconds", seconds),
            _ => self.note("frg.book.minutes", seconds / 60),
        }
    }

    fn heats(self, metal: Metal) -> Self {
        self.note("frg.book.heat", (metal.melting_point() / MICRO_DEGREE) as i32)
    }
}

pub fn some(count: impl std::fmt::Display, item: &str) -> String {
    format!("{count} {item}")
}

pub fn molten(metal: Metal) -> String {
    format!("metal:{}", metal.name())
}

/// O que os aparelhos fazem.
pub fn made() -> Vec<Way> {
    let mut ways = Vec::new();
    by_hand(&mut ways);
    metal(&mut ways);
    anvil(&mut ways);
    ground(&mut ways);
    boiled(&mut ways);
    mechanical(&mut ways);
    powered(&mut ways);
    ways
}

fn by_hand(ways: &mut Vec<Way>) {
    let mut add = |place: &str, needs: &[&str], gives: &str| {
        ways.push(Way::of(place, needs, gives));
    };
    let lit = "frg:firestarter";
    add("minecraft:short_grass", &["#frg:sharp_tools"], "frg:straw");
    add("any:fire", &["1 minecraft:oak_log", "any:fire"], "frg:wood_ash");
    for material in knapping::MATERIALS {
        for recipe in material.recipes {
            let asked = some(material.cost, material.item);
            add("any:knapping", &[&asked], &some(recipe.count, recipe.result));
        }
    }
    for (sheet, made) in scraping::RECIPES {
        add("frg:stone_knife", &[&some(1, sheet), "frg:stone_knife", "minecraft:oak_log"], made);
    }
    for (plate, casing) in crate::deployer::CASINGS {
        add("any:by_hand", &[&some(1, plate), "1 minecraft:stripped_oak_log"], casing);
    }
    for craft in artisan::CRAFTS {
        let asked: Vec<_> = craft.inputs.iter().map(|(item, count)| some(count, item)).collect();
        let mut needs: Vec<_> = asked.iter().map(String::as_str).collect();
        needs.extend(craft.tools);
        needs.push("frg:artisan_table");
        for recipe in craft.recipes {
            add("frg:artisan_table", &needs, recipe.result);
        }
    }
    for fluid in FLUIDS {
        let full = [&some(1_000, &format!("frg:{fluid}"))[..], "1 minecraft:bucket"];
        add("minecraft:bucket", &full, &format!("frg:{fluid}_bucket"));
    }
    // Dezesseis toras dao de quatro a sete, conforme o sorteio.
    let pile = ["16 minecraft:oak_log", lit];
    ways.push(Way::of("any:log_pile", &pile, "5.5 minecraft:charcoal").takes(18_000));
    for ceramic in &pit_kiln::CERAMICS {
        let raw = some(4, ceramic.raw);
        let needs = [&raw[..], "8 frg:straw", "8 minecraft:oak_log", lit];
        ways.push(Way::of("any:pit_kiln", &needs, &some(4, ceramic.fired)).takes(8_000));
    }
    for (wet, dry) in drying::RECIPES {
        let needs = [&some(1, wet)[..], "frg:drying_mat"];
        ways.push(Way::of("frg:drying_mat", &needs, dry).takes(12_000));
    }
}

/// Metal: derrete no vaso ou no cadinho, vira liga e sai no molde.
fn metal(ways: &mut Vec<Way>) {
    let heat = |metal: Metal| {
        if metal.melting_point() > UNBLOWN { "any:blown_forge" } else { "any:forge" }
    };
    for load in LOADS {
        let one = some(1, load.item);
        match load.turns {
            Turns::Melts(metal, mb) => {
                let needs = [&one[..], "any:melter", heat(metal)];
                ways.push(Way::of("any:melter", &needs, &some(mb, &molten(metal))).heats(metal));
            }
            Turns::Bakes(_, made, chance, each) => {
                let made = some(f64::from(chance * each) / 100.0, made);
                let needs = [&one[..], "frg:ceramic_vessel", "any:forge"];
                ways.push(Way::of("frg:ceramic_vessel", &needs, &made));
            }
            Turns::Stays => {}
        }
    }
    for piece in pieces() {
        let made = some(piece.metal_mb, &molten(piece.metal.molten()));
        let needs = [&some(1, piece.item)[..], "any:melter", heat(piece.metal)];
        ways.push(Way::of("any:melter", &needs, &made).heats(piece.metal));
    }
    for metal in Metal::ALL {
        // No meio de cada faixa.
        let middle = |(_, least, most): &(Metal, i128, i128)| (least + most) as f64 / 2.0;
        let whole: f64 = metal.parts().iter().map(middle).sum();
        if whole > 0.0 {
            let mut way = Way::of("any:alloy", &["any:melter"], &molten(metal));
            way.gives.count = 1.0;
            let parts = metal.parts().iter().map(|part| Part {
                item: molten(part.0),
                count: middle(part) / whole,
                stays: false,
                share: Some([part.1 as i32, part.2 as i32]),
            });
            way.needs.splice(0..0, parts);
            ways.push(way);
        }
        for mold in MOLDS {
            if let Some(cast) = Cast::of(mold, metal) {
                let needs = [mold, &some(INGOT_MB, &molten(metal))];
                ways.push(Way::of("any:mold", &needs, cast.result));
            }
        }
    }
    let lit = "frg:firestarter";
    let iron = some(INGOT_MB, "metal:cast_iron");
    let bloomery =
        ["frg:bloomery", "@20 minecraft:cobblestone", "1 minecraft:charcoal", lit, &iron];
    ways.push(Way::of("frg:bloomery", &bloomery, "1 frg:raw_iron_bloom").takes(15_000));
    // Um andar de chamine, com um minerio rico e um fundente de cada vez.
    let stack = ["frg:blast_furnace", "@4 frg:insulated_fire_bricks", "frg:crucible", "any:tuyere"];
    let fed = [&stack[..], &[&iron, "3 frg:coke", "3 frg:flux", "frg:bellows", lit]].concat();
    ways.push(Way::of("frg:blast_furnace", &fed, &some(INGOT_MB, "metal:pig_iron")));
}

fn anvil(ways: &mut Vec<Way>) {
    for recipe in forging::RECIPES.iter() {
        let is_cold = forging::COLD.contains(&recipe.input);
        let hot = if is_cold { "frg:stone_hammer" } else { "any:forge" };
        let anvil = format!("anvil:{}", recipe.tier);
        let made = some(recipe.count, recipe.result);
        let needs = [&some(1, recipe.input)[..], "frg:stone_hammer", hot, &anvil];
        ways.push(Way::of(&anvil, &needs, &made));
    }
    for weld in forging::WELDS.iter() {
        let anvil = format!("anvil:{}", weld.tier);
        let [first, second] = weld.inputs.map(|input| some(1, input));
        let kept = ["frg:stone_hammer", "any:forge", &anvil];
        let needs = [&[&first[..], &second, "1 frg:flux"], &kept[..]].concat();
        let mut way = Way::of(&anvil, &needs, weld.result);
        way.notes.push(("frg.book.weld", Vec::new()));
        ways.push(way);
    }
}

fn ground(ways: &mut Vec<Way>) {
    for grist in &quern::GRISTS {
        let needs = [&some(1, grist.input)[..], "frg:quern", "frg:handstone"];
        ways.push(Way::of("frg:quern", &needs, &some(grist.count, grist.result)));
    }
    // Largado na agua, sem barril.
    for [dirty, clean] in ORES.iter().flat_map(|ore| ore.soaks()) {
        ways.push(Way::of("any:water", &[&some(1, dirty)], clean));
    }
}

fn boiled(ways: &mut Vec<Way>) {
    for recipe in &barrel::RECIPES {
        let made = match recipe.gives {
            barrel::Gives::Item(made, count) => some(count, made),
            barrel::Gives::Fluid(made, mb) => some(mb, made),
        };
        let asked = [some(1, recipe.input), some(recipe.amount, recipe.fluid)];
        let way = Way::of("frg:barrel", &[&asked[0], &asked[1], "frg:barrel"], &made);
        ways.push(match recipe.sealed_ticks {
            Some(ticks) => {
                let mut way = way.takes(ticks);
                way.notes.push(("frg.book.sealed", Vec::new()));
                way
            }
            None => way,
        });
    }
    for sap in tap::SAPS {
        ways.push(Way::of("frg:tree_tap", &[sap.log, "frg:tree_tap", "frg:barrel"], sap.fluid));
    }
    for recipe in &pot::RECIPES {
        let made = match recipe.gives {
            pot::Gives::Item(made, count) => some(count, made),
            pot::Gives::Fluid(made, mb) => some(mb, made),
        };
        let mut items: Vec<(&str, u32)> = Vec::new();
        for item in recipe.items {
            match items.iter_mut().find(|(known, _)| known == item) {
                Some((_, count)) => *count += 1,
                None => items.push((item, 1)),
            }
        }
        let mut asked: Vec<_> = items.iter().map(|(item, count)| some(count, item)).collect();
        asked.push(some(recipe.amount, recipe.fluid));
        let mut needs: Vec<_> = asked.iter().map(String::as_str).collect();
        needs.extend(["frg:ceramic_pot", "any:fire"]);
        ways.push(Way::of("frg:ceramic_pot", &needs, &made).takes(recipe.ticks));
    }
    for recipe in &coke_oven::RECIPES {
        let asked = some(recipe.count, recipe.input);
        let oven = [&asked, "frg:coke_oven", "@25 frg:coke_oven_bricks"];
        ways.push(Way::of("frg:coke_oven", &oven, recipe.result).takes(recipe.ticks));
        if recipe.creosote > 0 {
            let made = some(recipe.creosote, coke_oven::CREOSOTE);
            ways.push(Way::of("frg:coke_oven", &oven, &made).takes(recipe.ticks));
        }
    }
}

/// Eixo, prensa, braco e bocal.
fn mechanical(ways: &mut Vec<Way>) {
    for recipe in &press::RECIPES {
        let needs = [&some(recipe.mb, recipe.fluid)[..], "any:press", "any:forge"];
        ways.push(Way::of("any:press", &needs, recipe.result));
    }
    for melt in &press::MELTS {
        let needs = [&some(1, melt.item)[..], "any:press", "any:forge"];
        ways.push(Way::of("any:press", &needs, &some(melt.mb, press::GLUE)));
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
        ways.push(Way::of("any:arm", &[&base, "any:arm", &spent[0]], assembly.unfinished));
        needs.extend(spent.iter().map(String::as_str));
        let mut way = Way::of("any:arm", &needs, assembly.result);
        if assembly.loops > 1 {
            way = way.note("frg.book.loops", assembly.loops);
        }
        ways.push(way);
    }
}

/// Vapor e eletricidade.
fn powered(ways: &mut Vec<Way>) {
    // Um passo para cada coisa que sai: a principal primeiro.
    let add = |machine: &str, recipe: &electric::Recipe, ticks: i32, moved_by: &str| -> Vec<Way> {
        // O molde fica, e por isso vai sem quantidade.
        let items = recipe.inputs.iter().map(|(item, count)| match count {
            0 => (*item).to_owned(),
            count => some(count, item),
        });
        let flow = |(fluid, mb): &electric::Flow| some(*mb, fluid);
        let asked: Vec<_> = items.chain(recipe.liquids.iter().map(flow)).collect();
        let mut needs: Vec<_> = asked.iter().map(String::as_str).collect();
        needs.extend([machine, moved_by]);
        let share = |count: u32, odds: u32| f64::from(count * odds) / f64::from(electric::ALWAYS);
        let items = recipe.made.items().into_iter();
        let items = items.map(|(item, count, odds)| some(share(count, odds), item));
        let made = items.chain(recipe.made.liquids().iter().map(flow));
        made.map(|made| Way::of(machine, &needs, &made).takes(ticks)).collect()
    };
    let steam = [
        ("frg:steam_alloy_smelter", &workshop::ALLOYED[..]),
        ("frg:steam_compressor", &workshop::PRESSED[..]),
    ];
    for (machine, recipes) in steam {
        let add = |recipe: &electric::Recipe| add(machine, recipe, recipe.ticks, "any:steam");
        ways.extend(recipes.iter().flat_map(add));
    }
    let mut electric = |machine: &str, recipe: &electric::Recipe, tier: Tier, parts: &[&str]| {
        let moved_by = match tier {
            Tier::Low => "any:electricity",
            Tier::Medium => "any:medium_voltage",
        };
        let [ticks, power] = recipe.pace(tier);
        for mut way in add(machine, recipe, ticks, moved_by) {
            way.needs.extend(parts.iter().map(|part| Part::of(part)));
            way.notes.push(("frg.book.power", vec![power]));
            if let Some(circuit) = recipe.circuit {
                way = way.note("frg.book.circuit", circuit);
            }
            ways.push(way);
        }
    };
    for kind in &electric::KINDS {
        let machine = format!("frg:{}", kind.name);
        kind.recipes().for_each(|recipe| electric(&machine, recipe, kind.tier, &[]));
    }
    // A estrutura inteira, com as portas no lugar de cinco das dezesseis carcacas.
    let structure = [
        "@16 frg:cupronickel_coil",
        "@11 frg:heatproof_machine_casing",
        "@2 frg:lv_energy_hatch",
        "frg:lv_input_bus",
        "frg:lv_output_bus",
        "frg:maintenance_hatch",
        "frg:lv_muffler_hatch",
    ];
    for recipe in &electric_blast::BLASTED {
        electric("frg:electric_blast_furnace", recipe, Tier::Low, &structure);
    }
}

/// Os veios que so nascem em parte do mundo: o nome, a nota do livro e a etiqueta de biomas.
pub const PLACES: [(&str, &str, &str); 3] = [
    ("high_tin", "frg.book.mountains", "has_mountain_veins"),
    ("high_lead", "frg.book.mountains", "has_mountain_veins"),
    ("high_realgar", "frg.book.hills", "has_hill_veins"),
];

/// De onde vem o que o mundo da. So a tela usa: o teste conta o mundo de outro jeito.
pub fn found() -> Vec<Way> {
    let picks = ["any:pickaxe"];
    let vein = |kind: &vein::Kind| {
        let height = if kind.from_surface { "frg.book.height" } else { "frg.book.depth" };
        let place = PLACES.iter().find(|(name, ..)| *name == kind.name);
        let mut way = Way::of("any:vein", &picks, kind.ore);
        way.notes.extend(place.map(|(_, note, _)| (*note, Vec::new())));
        way.notes.push((height, vec![kind.min_y, kind.max_y]));
        way
    };
    let mut ways: Vec<_> = vein::KINDS.iter().map(vein).collect();
    let mut add = |place: &str, needs: &[&str], gives: &str, note: Option<Note>| {
        let mut way = Way::of(place, needs, gives);
        way.notes.extend(note);
        ways.push(way);
    };
    for kind in &vein::KINDS {
        let sign = if kind.from_surface { "frg.book.sign" } else { "frg.book.cave_sign" };
        add("any:ground", &[], kind.sign, Some((sign, Vec::new())));
    }
    let with_metal = ORES.iter().map(|ore| ore.crushed.trim_start_matches("frg:crushed_"));
    for name in with_metal.chain(GEMS) {
        let block = some(1, &format!("frg:{name}_ore"));
        for grade in ["poor", "normal", "rich"] {
            add("any:vein", &[&block, "any:pickaxe"], &format!("frg:{grade}_{name}"), None);
        }
    }
    add("any:vein", &picks, "frg:raw_graphite", Some(("frg.book.graphite", Vec::new())));
    add("any:ground", &[], "frg:loose_rock", None);
    add("any:ground", &[], "minecraft:stick", None);
    add("any:ground", &[], "frg:sulfur_powder", Some(("frg.book.caves", Vec::new())));
    for color in KAOLINS {
        let clay = format!("frg:{color}_kaolin_clay");
        add("any:ground", &[], &clay, Some(("frg.book.hills", Vec::new())));
        add("any:by_hand", &[&some(1, &clay)], "frg:kaolin_clay", None);
    }
    add("any:ground", &[], "frg:blood_lily", Some(("frg.book.hills", Vec::new())));
    for gear in &GEARS {
        let anvil = format!("frg:{}", gear.anvil);
        let tier = gear.stock.metal.tier();
        add("any:tier", &[&anvil], &format!("anvil:{tier}"), None);
    }
    add("any:ground", &["frg:stone_hammer"], "anvil:0", None);
    ways
}
