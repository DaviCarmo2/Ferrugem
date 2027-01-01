// SPDX-License-Identifier: LGPL-3.0-only
// Origem: GregTech CEu Modern, https://github.com/GregTechCEu/GregTech-Modern
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! Maquinas eletricas, de baixa e de media tensao: como trabalham, e o que fazem a trefila, a
//! dobradeira, a montadora e o extrator. O resto esta em [`super::workshop`] e em
//! [`super::chemistry`].
//!
//! Referencia de comportamento: `RecipeLogic` do GregTech CEu Modern 7.5.3, com as receitas de
//! `WireRecipeHandler`, `MaterialRecipeHandler`, `ComponentRecipes`, `MachineRecipeLoader` e
//! `RecyclingRecipes`, e as mudancas do TerraFirmaGreg. Numeros e fontes em
//! `docs/reference/FACTORY.md`. As que separam minerio estao em [`super::refining`].

use Made::{Both, Chance, Items, Liquids, Several};

use super::barrel::{LIMEWATER, WATER};
use super::chemistry::{
    BAKELITE, DISTILLED, ELECTROLYZED, FORMALDEHYDE, HYDROGEN, METHANE, MOLDED, OXYGEN, PHENOL,
    PHENOLIC_RESIN, REACTED, SOLIDIFIED,
};
use super::coke_oven::CREOSOTE;
use super::electric_blast::BLASTED;
use super::pot::{LYE, VULCANIZED};
use super::power::{Reserve, Tier};
use super::press::GLUE;
use super::refining::{HEATED, SPUN, WASHED};
use super::tap::{LATEX, PITCH};
use super::workshop::{ALLOYED, GROUND, HAMMERED, MAGNETIZED, MIXED, PRESSED, SMELTED, TURNED};

/// Borracha derretida.
pub const RUBBER: &str = "frg:rubber";
/// Liga de estanho derretida, que prende a serpentina.
pub const TIN_ALLOY: &str = "frg:tin_alloy";
/// Vidro derretido, que fecha o diodo.
pub const MOLTEN_GLASS: &str = "frg:molten_glass";

/// O maior numero do circuito programado. Zero e sem circuito.
pub const CIRCUITS: i32 = 32;

/// A chance, em dez mil, do que sai sempre.
pub const ALWAYS: u32 = 10_000;

/// Um liquido, e quantos mB dele.
pub type Flow = (&'static str, i32);

/// O que uma receita entrega: itens, um item so em parte das vezes, em cem, um de cada item da
/// lista com a chance dele, em dez mil, liquidos, um para cada tanque de saida, na ordem deles, ou
/// itens, com a quantidade de cada um, e liquidos.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Made {
    Items(&'static str, u32),
    Chance(&'static str, u32),
    Several(&'static [(&'static str, u32)]),
    Liquids(&'static [Flow]),
    Both(&'static [(&'static str, u32)], &'static [Flow]),
}

impl Made {
    /// Os liquidos, um para cada tanque de saida.
    pub fn liquids(&self) -> &'static [Flow] {
        match self {
            Liquids(all) | Both(_, all) => all,
            _ => &[],
        }
    }

    /// Cada item, quantos dele, e a chance, em dez mil.
    pub fn items(&self) -> Vec<(&'static str, u32, u32)> {
        match *self {
            Items(item, count) => vec![(item, count, ALWAYS)],
            Chance(item, percent) => vec![(item, 1, 100 * percent)],
            Several(all) => all.iter().map(|(item, odds)| (*item, 1, *odds)).collect(),
            Both(all, _) => all.iter().map(|(item, count)| (*item, *count, ALWAYS)).collect(),
            Liquids(_) => Vec::new(),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Recipe {
    /// Nome na referencia. Tambem e a chave salva no mundo.
    pub id: &'static str,
    /// Cada item uma vez so, e quantos dele. O molde, que nao se gasta, tem zero.
    pub inputs: &'static [(&'static str, u32)],
    /// Os liquidos que ela gasta.
    pub liquids: &'static [Flow],
    /// O circuito que ela pede. Sem um, serve com qualquer numero.
    pub circuit: Option<i32>,
    pub made: Made,
    /// O prazo e a energia por tick na menor tensao que serve.
    pub ticks: i32,
    pub power: i32,
}

/// Uma maquina: quantos espacos de entrada e de saida tem, que liquidos cada tanque recebe ou
/// entrega, e o que ela faz. Cada liquido tem um tanque so: dois dele nao tomam o lugar do outro que
/// a receita pede. Sem receita com item, a entrada e zero.
#[derive(Debug)]
pub struct Kind {
    pub name: &'static str,
    pub tier: Tier,
    pub inputs: usize,
    pub outputs: usize,
    pub takes: &'static [Accepts],
    pub gives: &'static [Accepts],
    /// Quanto cabe em cada tanque.
    pub tank_mb: i32,
    /// As de todas as tensoes. O que esta maquina alcanca sai de [`Kind::recipes`].
    all: &'static [Recipe],
}

/// Os liquidos de um tanque.
pub type Accepts = &'static [&'static str];

/// Uma maquina sem tanques.
const fn dry(name: &'static str, inputs: usize, all: &'static [Recipe]) -> Kind {
    wet(name, [inputs, 1], &[], &[], all)
}

/// Uma de baixa tensao, com os tanques de sempre.
const fn wet(
    name: &'static str,
    [inputs, outputs]: [usize; 2],
    takes: &'static [Accepts],
    gives: &'static [Accepts],
    all: &'static [Recipe],
) -> Kind {
    Kind { name, tier: Tier::Low, inputs, outputs, takes, gives, tank_mb: TANK_MB, all }
}

/// Uma que separa: um item entra, e ate tres saem. Na referencia, a centrifuga tem seis saidas.
const fn sorter(name: &'static str, takes: &'static [Accepts], all: &'static [Recipe]) -> Kind {
    wet(name, [1, 3], takes, &[], all)
}

/// Os dois eletrolisadores. Os tanques dele sao maiores do que os das outras maquinas.
const fn electrolyzer(name: &'static str, tier: Tier, tank_mb: i32) -> Kind {
    let gives: &[Accepts] = &[&[OXYGEN], &[HYDROGEN]];
    Kind { tier, tank_mb, ..wet(name, [1, 3], &[&[WATER]], gives, &ELECTROLYZED) }
}

impl Kind {
    /// O que ela faz com a tensao que tem.
    pub fn recipes(&self) -> impl Iterator<Item = &'static Recipe> + Clone + use<> {
        let (all, tier) = (self.all, self.tier);
        all.iter().filter(move |recipe| recipe.tier() <= tier)
    }

    /// Se alguma receita dela pede um circuito.
    pub fn has_circuits(&self) -> bool {
        self.recipes().any(|recipe| recipe.circuit.is_some())
    }
}

pub static KINDS: [Kind; 21] = [
    dry("wiremill", 1, &WIRES),
    dry("bender", 1, &PLATES),
    wet(
        "assembler",
        [9, 1],
        &[&[RUBBER, GLUE, TIN_ALLOY, MOLTEN_GLASS, BAKELITE]],
        &[],
        &ASSEMBLED,
    ),
    wet("extractor", [1, 1], &[], &[&[RUBBER, LATEX, TIN_ALLOY, MOLTEN_GLASS]], &EXTRACTED),
    // Na referencia sao dois espacos, e tres tanques de entrada.
    wet(
        "chemical_reactor",
        [1, 1],
        &[&[LATEX, METHANE, PHENOL], &[OXYGEN, FORMALDEHYDE]],
        &[&[VULCANIZED, FORMALDEHYDE, PHENOLIC_RESIN], &[HYDROGEN]],
        &REACTED,
    ),
    wet("fluid_solidifier", [1, 1], &[&[VULCANIZED, LATEX, PITCH, BAKELITE]], &[], &SOLIDIFIED),
    dry("macerator", 1, GROUND),
    dry("lathe", 1, TURNED),
    dry("compressor", 1, &PRESSED),
    dry("electric_furnace", 1, SMELTED),
    dry("alloy_smelter", 2, &ALLOYED),
    dry("forge_hammer", 1, &HAMMERED),
    // Na referencia sao seis espacos, como na prensa de moldar.
    wet("mixer", [9, 1], &[&[LIMEWATER], &[PHENOLIC_RESIN]], &[&[BAKELITE]], &MIXED),
    sorter("ore_washer", &[&[WATER]], WASHED),
    sorter("centrifuge", &[], SPUN),
    sorter("thermal_centrifuge", &[], HEATED),
    wet("distillery", [0, 1], &[&[CREOSOTE, LYE]], &[&[PHENOL, METHANE]], &DISTILLED),
    electrolyzer("electrolyzer", Tier::Low, 32_000),
    dry("forming_press", 9, &MOLDED),
    dry("polarizer", 1, &MAGNETIZED),
    electrolyzer("mv_electrolyzer", Tier::Medium, 48_000),
];

/// Quanto cabe em cada tanque das maquinas de baixa tensao, menos o eletrolisador.
pub const TANK_MB: i32 = 8_000;

/// Um tanque: que liquido ha nele, e quanto.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Vat {
    pub fluid: Option<&'static str>,
    pub mb: i32,
}

impl Vat {
    pub fn new(fluid: Option<&'static str>, mb: i32) -> Self {
        let mb = if fluid.is_some() { mb.max(0) } else { 0 };
        Self { fluid: fluid.filter(|_| mb > 0), mb }
    }

    fn has(&self, (fluid, mb): (&str, i32)) -> bool {
        self.fluid == Some(fluid) && self.mb >= mb
    }

    fn fits(&self, (fluid, mb): (&str, i32), size: i32) -> bool {
        self.fluid.is_none_or(|there| there == fluid) && self.mb + mb <= size
    }

    pub fn left(&self, mb: i32) -> Self {
        Self::new(self.fluid, mb)
    }
}

/// Um lingote vira dois fios. O prazo e a massa do metal: protons e neutrons.
const fn wire(
    id: &'static str,
    ingot: &'static [(&'static str, u32)],
    result: &'static str,
    mass: i32,
) -> Recipe {
    let made = Items(result, 2);
    Recipe { id, inputs: ingot, liquids: &[], circuit: Some(1), made, ticks: mass, power: 7 }
}

/// Um lingote vira uma chapa. Na bigorna sao dois.
const fn plate(
    id: &'static str,
    ingot: &'static [(&'static str, u32)],
    result: &'static str,
    mass: i32,
) -> Recipe {
    let made = Items(result, 1);
    Recipe { id, inputs: ingot, liquids: &[], circuit: Some(1), made, ticks: mass, power: 24 }
}

/// Quatro folhas de um lingote, sem passar pela chapa.
const fn foil(
    id: &'static str,
    ingot: &'static [(&'static str, u32)],
    result: &'static str,
    mass: i32,
) -> Recipe {
    let made = Items(result, 4);
    Recipe { id, inputs: ingot, liquids: &[], circuit: Some(10), made, ticks: mass, power: 24 }
}

/// O mesmo metal em fios juntos: o circuito diz quantos.
const fn thick(
    id: &'static str,
    ingots: &'static [(&'static str, u32)],
    strands: i32,
    result: &'static str,
    mass: i32,
) -> Recipe {
    let ticks = mass * strands / 2;
    let circuit = Some(strands);
    Recipe { id, inputs: ingots, liquids: &[], circuit, made: Items(result, 1), ticks, power: 7 }
}

static WIRES: [Recipe; 10] = [
    wire(
        "gtceu:wiremill/mill_copper_wire",
        &[("minecraft:copper_ingot", 1)],
        "frg:copper_wire",
        63,
    ),
    wire("gtceu:wiremill/mill_tin_wire", &[("frg:tin_ingot", 1)], "frg:tin_wire", 118),
    wire("gtceu:wiremill/mill_gold_wire", &[("minecraft:gold_ingot", 1)], "frg:gold_wire", 196),
    wire("gtceu:wiremill/mill_silver_wire", &[("frg:silver_ingot", 1)], "frg:silver_wire", 107),
    wire(
        "gtceu:wiremill/mill_red_alloy_wire",
        &[("frg:red_alloy_ingot", 1)],
        "frg:red_alloy_wire",
        80,
    ),
    thick(
        "gtceu:wiremill/mill_copper_wire_2",
        &[("minecraft:copper_ingot", 1)],
        2,
        "frg:copper_double_wire",
        63,
    ),
    thick(
        "gtceu:wiremill/mill_copper_wire_4",
        &[("minecraft:copper_ingot", 2)],
        4,
        "frg:copper_quadruple_wire",
        63,
    ),
    thick(
        "gtceu:wiremill/mill_cupronickel_wire_2",
        &[("frg:cupronickel_ingot", 1)],
        2,
        "frg:cupronickel_double_wire",
        60,
    ),
    // Oito fios finos de um lingote, no triplo do prazo.
    Recipe {
        id: "gtceu:wiremill/mill_copper_wire_fine",
        inputs: &[("minecraft:copper_ingot", 1)],
        liquids: &[],
        circuit: Some(3),
        made: Items("frg:copper_fine_wire", 8),
        ticks: 3 * 63,
        power: 7,
    },
    Recipe {
        id: "gtceu:wiremill/mill_steel_wire_fine",
        inputs: &[("frg:steel_ingot", 1)],
        liquids: &[],
        circuit: Some(3),
        made: Items("frg:steel_fine_wire", 8),
        ticks: 3 * 56,
        power: 7,
    },
];

/// A massa de uma liga e a media das partes dela no GregTech, sem a fracao.
static PLATES: [Recipe; 20] = [
    plate(
        "gtceu:bender/bend_copper_to_plate",
        &[("minecraft:copper_ingot", 1)],
        "frg:copper_plate",
        63,
    ),
    plate("gtceu:bender/bend_tin_to_plate", &[("frg:tin_ingot", 1)], "frg:tin_plate", 118),
    plate("gtceu:bender/bend_gold_to_plate", &[("minecraft:gold_ingot", 1)], "frg:gold_plate", 196),
    plate("gtceu:bender/bend_bronze_to_plate", &[("frg:bronze_ingot", 1)], "frg:bronze_plate", 76),
    plate(
        "gtceu:bender/bend_bismuth_bronze_to_plate",
        &[("frg:bismuth_bronze_ingot", 1)],
        "frg:bismuth_bronze_plate",
        92,
    ),
    plate(
        "gtceu:bender/bend_black_bronze_to_plate",
        &[("frg:black_bronze_ingot", 1)],
        "frg:black_bronze_plate",
        98,
    ),
    plate(
        "gtceu:bender/bend_wrought_iron_to_plate",
        &[("frg:wrought_iron_ingot", 1)],
        "frg:wrought_iron_plate",
        56,
    ),
    plate("gtceu:bender/bend_steel_to_plate", &[("frg:steel_ingot", 1)], "frg:steel_plate", 56),
    plate(
        "gtceu:bender/bend_black_steel_to_plate",
        &[("frg:black_steel_ingot", 1)],
        "frg:black_steel_plate",
        64,
    ),
    plate(
        "gtceu:bender/bend_red_steel_to_plate",
        &[("frg:red_steel_ingot", 1)],
        "frg:red_steel_plate",
        75,
    ),
    plate(
        "gtceu:bender/bend_tin_alloy_to_plate",
        &[("frg:tin_alloy_ingot", 1)],
        "frg:tin_alloy_plate",
        87,
    ),
    plate(
        "gtceu:bender/bend_red_alloy_to_plate",
        &[("frg:red_alloy_ingot", 1)],
        "frg:red_alloy_plate",
        80,
    ),
    plate(
        "gtceu:bender/bend_cobalt_brass_to_plate",
        &[("frg:cobalt_brass_ingot", 1)],
        "frg:cobalt_brass_plate",
        58,
    ),
    plate(
        "gtceu:bender/bend_cupronickel_to_plate",
        &[("frg:cupronickel_ingot", 1)],
        "frg:cupronickel_plate",
        60,
    ),
    plate("gtceu:bender/bend_invar_to_plate", &[("frg:invar_ingot", 1)], "frg:invar_plate", 56),
    plate(
        "gtceu:bender/bend_aluminium_to_plate",
        &[("frg:aluminium_ingot", 1)],
        "frg:aluminium_plate",
        26,
    ),
    plate(
        "gtceu:bender/bend_magnalium_to_plate",
        &[("frg:magnalium_ingot", 1)],
        "frg:magnalium_plate",
        25,
    ),
    foil(
        "gtceu:bender/bend_blue_steel_ingot_to_foil",
        &[("frg:blue_steel_ingot", 1)],
        "frg:blue_steel_foil",
        69,
    ),
    Recipe {
        circuit: Some(1),
        ..foil(
            "gtceu:bender/bend_bakelite_plate_to_foil",
            &[("frg:bakelite_plate", 1)],
            "frg:bakelite_foil",
            7,
        )
    },
    Recipe {
        id: "gtceu:bender/bend_copper_long_rod_to_spring",
        inputs: &[("frg:copper_long_rod", 1)],
        liquids: &[],
        circuit: Some(1),
        made: Items("frg:copper_spring", 1),
        ticks: 200,
        power: 16,
    },
];

static ASSEMBLED: [Recipe; 24] = [
    Recipe {
        id: "gtceu:assembler/diode_glass",
        inputs: &[("frg:copper_fine_wire", 4), ("frg:small_gallium_arsenide_dust", 1)],
        liquids: &[(MOLTEN_GLASS, 144)],
        circuit: None,
        made: Items("frg:diode", 1),
        ticks: 400,
        power: 30,
    },
    Recipe {
        id: "gtceu:assembler/electric_motor_lv_iron",
        inputs: &[
            ("frg:tin_cable", 2),
            ("frg:iron_rod", 2),
            ("frg:magnetic_iron_rod", 1),
            ("frg:copper_wire", 4),
        ],
        liquids: &[],
        circuit: None,
        made: Items("frg:lv_electric_motor", 1),
        ticks: 100,
        power: 30,
    },
    Recipe {
        id: "gtceu:assembler/electric_piston_lv",
        inputs: &[
            ("frg:steel_rod", 2),
            ("frg:tin_cable", 2),
            ("frg:steel_plate", 3),
            ("frg:steel_small_gear", 1),
            ("frg:lv_electric_motor", 1),
        ],
        liquids: &[],
        circuit: None,
        made: Items("frg:lv_electric_piston", 1),
        ticks: 100,
        power: 30,
    },
    Recipe {
        id: "gtceu:assembler/robot_arm_lv",
        inputs: &[
            ("frg:tin_cable", 3),
            ("frg:steel_rod", 2),
            ("frg:lv_electric_motor", 2),
            ("frg:lv_electric_piston", 1),
            ("frg:basic_electronic_circuit", 1),
        ],
        liquids: &[],
        circuit: None,
        made: Items("frg:lv_robot_arm", 1),
        ticks: 100,
        power: 30,
    },
    Recipe {
        id: "gtceu:assembler/casing_lv",
        inputs: &[("frg:steel_plate", 8)],
        liquids: &[],
        circuit: Some(8),
        made: Items("frg:lv_machine_casing", 1),
        ticks: 50,
        power: 16,
    },
    Recipe {
        id: "gtceu:assembler/casing_ulv",
        inputs: &[("frg:wrought_iron_plate", 8)],
        liquids: &[],
        circuit: Some(8),
        made: Items("frg:ulv_machine_casing", 1),
        ticks: 25,
        power: 16,
    },
    // O pack troca o pino de aco pela placa de resina.
    Recipe {
        id: "gtceu:assembler/vacuum_tube_plain",
        inputs: &[("frg:glass_tube", 1), ("frg:resin_circuit_board", 1), ("frg:copper_wire", 2)],
        liquids: &[],
        circuit: Some(1),
        made: Items("frg:vacuum_tube", 2),
        ticks: 120,
        power: 7,
    },
    Recipe {
        id: "create:electron_tube",
        inputs: &[("frg:wrought_iron_plate", 1), ("frg:glass_tube", 1), ("frg:red_alloy_wire", 2)],
        liquids: &[],
        circuit: Some(14),
        made: Items("frg:electron_tube", 2),
        ticks: 50,
        power: 7,
    },
    // Um lingote de borracha cobre um fio; com a placa, sao dois.
    Recipe {
        id: "gtceu:assembler/cover_tin_wire_gt_single_rubber",
        inputs: &[("frg:tin_wire", 1)],
        liquids: &[(RUBBER, 144)],
        circuit: None,
        made: Items("frg:tin_cable", 1),
        ticks: 100,
        power: 7,
    },
    Recipe {
        id: "gtceu:assembler/conveyor_module_lv_rubber",
        inputs: &[("frg:tin_cable", 1), ("frg:lv_electric_motor", 2)],
        liquids: &[(RUBBER, 864)],
        circuit: Some(1),
        made: Items("frg:lv_conveyor_module", 1),
        ticks: 100,
        power: 30,
    },
    Recipe {
        id: "gtceu:assembler/electric_pump_lv_rubber",
        inputs: &[
            ("frg:tin_cable", 1),
            ("frg:bronze_normal_pipe", 1),
            ("frg:tin_screw", 1),
            ("frg:tin_rotor", 1),
            ("frg:rubber_ring", 2),
            ("frg:lv_electric_motor", 1),
        ],
        liquids: &[],
        circuit: None,
        made: Items("frg:lv_electric_pump", 1),
        ticks: 100,
        power: 30,
    },
    // Daqui em diante, as partes do forno eletrico grande.
    Recipe {
        id: "gtceu:assembler/assemble_invar_frame",
        inputs: &[("frg:invar_rod", 4)],
        liquids: &[],
        circuit: Some(4),
        made: Items("frg:invar_frame", 1),
        ticks: 64,
        power: 7,
    },
    Recipe {
        id: "gtceu:assembler/heatproof_machine_casing",
        inputs: &[("frg:invar_plate", 6), ("frg:invar_frame", 1)],
        liquids: &[],
        circuit: Some(6),
        made: Items("frg:heatproof_machine_casing", 2),
        ticks: 50,
        power: 16,
    },
    // O pack troca a folha de bronze por aco azul, e soma o tijolo de magnesia.
    Recipe {
        id: "gtceu:assembler/coil_cupronickel",
        inputs: &[
            ("frg:cupronickel_double_wire", 8),
            ("frg:blue_steel_foil", 8),
            ("frg:magnesia_refractory_brick", 4),
        ],
        liquids: &[(TIN_ALLOY, 144)],
        circuit: None,
        made: Items("frg:cupronickel_coil", 1),
        ticks: 200,
        power: 30,
    },
    Recipe {
        id: "gtceu:assembler/voltage_coil_lv",
        inputs: &[("frg:magnetic_iron_rod", 1), ("frg:steel_fine_wire", 16)],
        liquids: &[],
        circuit: Some(1),
        made: Items("frg:lv_voltage_coil", 1),
        ticks: 200,
        power: 30,
    },
    Recipe {
        id: "gtceu:assembler/energy_hatch_lv",
        inputs: &[("frg:lv_machine_hull", 1), ("frg:tin_cable", 2), ("frg:lv_voltage_coil", 1)],
        liquids: &[],
        circuit: None,
        made: Items("frg:lv_energy_hatch", 1),
        ticks: 200,
        power: 30,
    },
    Recipe {
        id: "gtceu:assembler/steel_crate",
        inputs: &[("frg:steel_long_rod", 4), ("frg:steel_plate", 4)],
        liquids: &[],
        circuit: Some(1),
        made: Items("frg:steel_crate", 1),
        ticks: 200,
        power: 16,
    },
    bus("gtceu:assembler/item_import_bus_lv_glue", 1, "frg:lv_input_bus"),
    bus("gtceu:assembler/item_export_bus_lv_glue", 2, "frg:lv_output_bus"),
    // Daqui em diante, a media tensao. O cabo dela so sai daqui: a mao, so o de estanho.
    Recipe {
        id: "gtceu:assembler/cover_copper_wire_gt_single_rubber",
        inputs: &[("frg:copper_wire", 1)],
        liquids: &[(RUBBER, 144)],
        circuit: None,
        made: Items("frg:copper_cable", 1),
        ticks: 100,
        power: 7,
    },
    Recipe {
        id: "gtceu:assembler/electric_motor_mv",
        inputs: &[
            ("frg:copper_cable", 2),
            ("frg:aluminium_rod", 2),
            ("frg:magnetic_steel_rod", 1),
            ("frg:cupronickel_double_wire", 4),
        ],
        liquids: &[],
        circuit: None,
        made: Items("frg:mv_electric_motor", 1),
        ticks: 100,
        power: 30,
    },
    Recipe {
        id: "gtceu:assembler/casing_mv",
        inputs: &[("frg:aluminium_plate", 8)],
        liquids: &[],
        circuit: Some(8),
        made: Items("frg:mv_machine_casing", 1),
        ticks: 50,
        power: 16,
    },
    Recipe {
        id: "tfg:assembler/mv_machine_hull",
        inputs: &[("frg:mv_machine_casing", 1), ("frg:copper_cable", 2)],
        liquids: &[(BAKELITE, 576)],
        circuit: None,
        made: Items("frg:mv_machine_hull", 1),
        ticks: 50,
        power: 16,
    },
    Recipe {
        id: "gtceu:assembler/lv_transformer",
        inputs: &[("frg:lv_machine_hull", 1), ("frg:copper_cable", 1), ("frg:tin_cable", 4)],
        liquids: &[],
        circuit: None,
        made: Items("frg:lv_transformer", 1),
        ticks: 20,
        power: 30,
    },
];

/// A porta de itens: um caixote dentro da carcaca, com cola.
const fn bus(id: &'static str, circuit: i32, result: &'static str) -> Recipe {
    Recipe {
        id,
        inputs: &[("frg:lv_machine_hull", 1), ("frg:steel_crate", 1)],
        liquids: &[(GLUE, 576)],
        circuit: Some(circuit),
        made: Items(result, 1),
        ticks: 300,
        power: 30,
    }
}

/// Tira o liquido de um item.
const fn extract(
    id: &'static str,
    item: &'static [(&'static str, u32)],
    liquid: &'static [Flow],
    ticks: i32,
    power: i32,
) -> Recipe {
    Recipe { id, inputs: item, liquids: &[], circuit: None, made: Liquids(liquid), ticks, power }
}

/// O prazo da borracha e a massa dela, cinco, vezes os lingotes que a peca tem.
static EXTRACTED: [Recipe; 8] = [
    extract(
        "gtceu:extractor/extract_rubber_ingot",
        &[("frg:rubber_ingot", 1)],
        &[(RUBBER, 144)],
        5,
        30,
    ),
    extract(
        "gtceu:extractor/extract_rubber_plate",
        &[("frg:rubber_plate", 1)],
        &[(RUBBER, 144)],
        5,
        30,
    ),
    extract(
        "gtceu:extractor/extract_glass_dust",
        &[("frg:glass_dust", 1)],
        &[(MOLTEN_GLASS, 144)],
        20,
        30,
    ),
    extract(
        "tfg:glass_batch_extraction",
        &[("frg:silica_glass_batch", 1)],
        &[(MOLTEN_GLASS, 144)],
        50,
        2,
    ),
    extract(
        "gtceu:extractor/latex_from_log",
        &[("minecraft:jungle_log", 1)],
        &[(LATEX, 250)],
        600,
        20,
    ),
    extract(
        "gtceu:extractor/latex_from_sapling",
        &[("minecraft:jungle_sapling", 1)],
        &[(LATEX, 100)],
        750,
        20,
    ),
    extract(
        "gtceu:extractor/latex_from_leaves",
        &[("minecraft:jungle_leaves", 1)],
        &[(LATEX, 50)],
        750,
        20,
    ),
    extract(
        "gtceu:extractor/extract_tin_alloy_ingot",
        &[("frg:tin_alloy_ingot", 1)],
        &[(TIN_ALLOY, 144)],
        87,
        30,
    ),
];

pub fn recipe_by_id(id: &str) -> Option<&'static Recipe> {
    KINDS.iter().flat_map(|kind| kind.all).chain(&BLASTED).find(|recipe| recipe.id == id)
}

impl Recipe {
    /// A menor tensao que serve.
    pub fn tier(&self) -> Tier {
        Tier::of(self.power)
    }

    /// O prazo e a energia por tick em uma maquina desta tensao: uma acima da que a receita pede, o
    /// trabalho leva metade do tempo e gasta o quadruplo, que da o dobro no total.
    pub fn pace(&self, tier: Tier) -> [i32; 2] {
        let is_faster = tier > self.tier() && self.ticks > 1;
        if is_faster { [self.ticks / 2, 4 * self.power] } else { [self.ticks, self.power] }
    }

    /// Se ela sai com este numero na tela.
    pub fn answers(&self, circuit: i32) -> bool {
        self.circuit.is_none_or(|asked| asked == circuit)
    }

    /// Se ha os liquidos que ela gasta e lugar para o que ela faz. So o primeiro liquido espera
    /// lugar: o segundo e sobra, e o que nao cabe dela se perde. Na referencia a maquina para, e quem
    /// joga poe uma tampa de descarte, que o mod nao tem.
    pub fn flows(&self, machine: &Machine) -> bool {
        let main = self.made.liquids().first();
        let fits = main.is_none_or(|main| machine.tanks[GIVES].fits(*main, machine.tank_mb));
        fits && self.is_fed(machine)
    }

    /// Se ha os liquidos que ela gasta.
    pub fn is_fed(&self, machine: &Machine) -> bool {
        self.liquids.iter().all(|asked| machine.tanks[..GIVES].iter().any(|vat| vat.has(*asked)))
    }

    /// Se algo do que ela gasta esta na maquina.
    pub fn is_touched(&self, machine: &Machine) -> bool {
        let is_in = |fluid: &str| machine.tanks[..GIVES].iter().any(|vat| vat.fluid == Some(fluid));
        self.liquids.iter().any(|(fluid, _)| is_in(fluid))
    }

    /// Quantos itens saem de cada espaco, com `held` dizendo o que ha neles. `None` se faltar algo,
    /// e o molde so precisa estar la.
    pub fn takes(&self, held: &[Option<(&str, u32)>]) -> Option<Vec<u32>> {
        let is_there = |item: &str| held.iter().flatten().any(|(known, _)| *known == item);
        if !self.inputs.iter().all(|(item, _)| is_there(item)) {
            return None;
        }
        let mut taken = vec![0; held.len()];
        for (item, count) in self.inputs {
            let mut left = *count;
            for (taken, pile) in taken.iter_mut().zip(held) {
                let there = pile.filter(|(known, _)| known == item).map_or(0, |(_, count)| count);
                let part = left.min(there);
                *taken += part;
                left -= part;
            }
            if left > 0 {
                return None;
            }
        }
        Some(taken)
    }
}

/// Espera depois de cada falta de energia seguida, e o maximo delas que conta.
const WAIT_TICKS: i32 = 60;
const MAX_FAILURES: i32 = 5;

/// Um trabalho em andamento. As entradas ja foram gastas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Job {
    pub recipe: &'static Recipe,
    pub progress: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Machine {
    pub reserve: Reserve,
    pub job: Option<Job>,
    /// Faltas de energia seguidas, e quanto falta para tentar de novo.
    pub failures: i32,
    pub wait: i32,
    /// O que ela gasta e, a partir de [`GIVES`], o que ela entrega.
    pub tanks: [Vat; TANKS],
    pub tank_mb: i32,
}

impl Default for Machine {
    fn default() -> Self {
        let (reserve, tanks) = Default::default();
        Self { reserve, job: None, failures: 0, wait: 0, tanks, tank_mb: TANK_MB }
    }
}

/// Ate dois tanques de cada lado, e onde comecam os de saida.
pub const TANKS: usize = 4;
pub const GIVES: usize = 2;

impl Machine {
    /// Uma destas, vazia.
    #[cfg(test)]
    pub fn of(kind: &Kind) -> Self {
        let reserve = Reserve::empty(kind.tier);
        Self { reserve, tank_mb: kind.tank_mb, ..Self::default() }
    }

    /// Quantos pacotes aceita por tick: mais um enquanto trabalha com menos da metade.
    pub fn amperage(&self) -> i32 {
        1 + i32::from(self.job.is_some() && self.reserve.stored < self.reserve.capacity() / 2)
    }

    pub fn is_starved(&self) -> bool {
        self.wait > 0
    }

    /// Comeca uma receita, e gasta os liquidos dela.
    pub fn start(&mut self, recipe: &'static Recipe) {
        for asked in recipe.liquids {
            if let Some(vat) = self.tanks[..GIVES].iter_mut().find(|vat| vat.has(*asked)) {
                *vat = vat.left(vat.mb - asked.1);
            }
        }
        self.job = Some(Job { recipe, progress: 0 });
    }

    /// Trabalha um tick e devolve a receita que terminou nele. O liquido que ela faz ja vai para o
    /// tanque. Sem energia, o trabalho volta quase ao comeco.
    pub fn tick(&mut self) -> Option<&'static Recipe> {
        let job = self.job.as_mut()?;
        if self.wait > 0 {
            self.wait -= 1;
            return None;
        }
        let [ticks, power] = job.recipe.pace(self.reserve.tier);
        if !self.reserve.spend(power) {
            job.progress = job.progress.min(1);
            self.failures = (self.failures + 1).min(MAX_FAILURES);
            self.wait = self.failures * WAIT_TICKS;
            return None;
        }
        job.progress += 1;
        if job.progress < ticks {
            return None;
        }
        self.failures = 0;
        let recipe = job.recipe;
        self.job = None;
        for (vat, (fluid, mb)) in self.tanks[GIVES..].iter_mut().zip(recipe.made.liquids()) {
            *vat = Vat::new(Some(fluid), (vat.mb + mb).min(self.tank_mb));
        }
        Some(recipe)
    }
}

#[cfg(test)]
mod tests {
    use super::super::grid::COPPER_WIRE;
    use super::super::power::LV;
    use super::super::press::RAW_RUBBER;
    use super::super::turbine::Turbine;
    use super::*;

    const WIRE: &Recipe = &WIRES[0];

    fn with(stored: i32) -> Machine {
        let mut mill =
            Machine { reserve: Reserve { stored, ..Reserve::default() }, ..Machine::default() };
        mill.start(WIRE);
        mill
    }

    #[test]
    fn a_copper_ingot_takes_63_ticks_and_441_eu() {
        let mut mill = with(441);
        assert!((0..62).all(|_| mill.tick().is_none()));
        assert_eq!(mill.tick(), Some(WIRE));
        assert_eq!((mill.job, mill.reserve.stored), (None, 0));
        assert_eq!(mill.tick(), None);
    }

    #[test]
    fn running_out_of_energy_throws_the_work_back() {
        let mut mill = with(7 * 40 + 6);
        (0..40).for_each(|_| _ = mill.tick());
        assert_eq!(mill.job.unwrap().progress, 40);
        assert!(!mill.is_starved());
        mill.tick();
        assert_eq!(mill.job.unwrap().progress, 1);
        assert!(mill.is_starved());
        // A espera cresce a cada falta seguida, ate 300 ticks.
        for wait in [60, 120, 180, 240, 300, 300] {
            assert_eq!(mill.wait, wait);
            (0..=wait).for_each(|_| _ = mill.tick());
        }
    }

    #[test]
    fn a_finished_job_forgets_the_failures() {
        let mut mill = Machine { failures: 4, ..with(Reserve::default().capacity()) };
        (0..63).for_each(|_| _ = mill.tick());
        assert_eq!(mill.failures, 0);
    }

    #[test]
    fn it_asks_for_a_second_ampere_while_working_with_a_low_reserve() {
        let half = Reserve::default().capacity() / 2;
        assert_eq!([with(half - 1).amperage(), with(half).amperage()], [2, 1]);
        assert_eq!(Machine::default().amperage(), 1);
    }

    /// Quantos lingotes a linha termina em uma hora com `steam` mB por tick e `wires` fios.
    fn ingots_in_an_hour(steam: i32, wires: i32) -> i32 {
        let (mut turbine, mut mill) = (Turbine::default(), Machine::default());
        let mut done = 0;
        for now in 0..72_000 {
            turbine.steam += steam;
            turbine.tick();
            if turbine.ready() > 0 {
                let volts = LV - wires * COPPER_WIRE.loss;
                let taken = mill.reserve.receive(now, volts, turbine.ready(), mill.amperage());
                turbine.sent(taken);
            }
            if mill.job.is_none() {
                mill.start(WIRE);
            }
            done += i32::from(mill.tick().is_some());
        }
        done
    }

    /// Uma caldeira no topo, a 15 mB por tick, sustenta a trefila so sem fio no meio.
    #[test]
    fn one_boiler_feeds_one_wiremill_only_without_wire_between() {
        let nonstop = 72_000 / 63;
        assert!(ingots_in_an_hour(15, 0) >= nonstop - 5);
        assert!(ingots_in_an_hour(15, 1) < nonstop * 9 / 10);
        assert!(ingots_in_an_hour(30, 1) >= nonstop - 5);
    }

    /// O que `recipe` pede, um item por espaco.
    fn full(recipe: &Recipe) -> Vec<Option<(&'static str, u32)>> {
        recipe.inputs.iter().copied().map(Some).collect()
    }

    #[test]
    fn every_recipe_fits_its_machine_and_one_packet() {
        let mut ids = Vec::new();
        for kind in &KINDS {
            for recipe in kind.recipes() {
                assert!((0..=kind.inputs).contains(&recipe.inputs.len()), "{}", recipe.id);
                assert!(!recipe.inputs.is_empty() || !recipe.liquids.is_empty(), "{}", recipe.id);
                assert!(recipe.circuit.is_none_or(|asked| (1..=CIRCUITS).contains(&asked)));
                // Um cabo no meio, e a maquina ainda da conta.
                let [ticks, power] = recipe.pace(kind.tier);
                assert!(ticks > 0 && power < kind.tier.volts(), "{}", recipe.id);
                assert!(recipe.made.items().len() <= kind.outputs, "{}", recipe.id);
                assert!(!recipe.made.items().is_empty() || !recipe.made.liquids().is_empty());
                let mut items: Vec<_> = recipe.inputs.iter().map(|(item, _)| item).collect();
                items.sort_unstable();
                items.dedup();
                assert_eq!(items.len(), recipe.inputs.len(), "{}", recipe.id);
                assert_eq!(recipe_by_id(recipe.id), Some(recipe));
                // A de baixa tensao se repete na maquina de media.
                if recipe.tier() == kind.tier {
                    ids.push(recipe.id);
                }
            }
        }
        let all = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), all);
    }

    #[test]
    fn the_inputs_may_be_spread_over_the_slots() {
        let casing = recipe_by_id("gtceu:assembler/casing_lv").unwrap();
        let plates = |count| Some(("frg:steel_plate", count));
        assert_eq!(casing.takes(&[plates(5), None, plates(4)]), Some(vec![5, 0, 3]));
        assert_eq!(casing.takes(&[plates(5), None, plates(2)]), None);
        let motor = recipe_by_id("gtceu:assembler/electric_motor_lv_iron").unwrap();
        let mut held = full(motor);
        held.rotate_right(1);
        assert_eq!(motor.takes(&held), Some(vec![4, 2, 2, 1]));
        held[3] = None;
        assert_eq!(motor.takes(&held), None);
    }

    /// O molde precisa estar na maquina, em qualquer espaco, e nao se gasta.
    #[test]
    fn a_mold_is_asked_for_and_kept() {
        let tube = recipe_by_id("gtceu:alloy_smelter/glass_tube").unwrap();
        let [dust, mold] = [Some(("frg:glass_dust", 3)), Some(("frg:ball_mold", 1))];
        assert_eq!(tube.takes(&[dust, mold]), Some(vec![1, 0]));
        assert_eq!(tube.takes(&[mold, dust]), Some(vec![0, 1]));
        assert_eq!(tube.takes(&[dust, None]), None);
        assert_eq!(tube.takes(&[None, mold]), None);
    }

    /// Um lingote da dois fios, um duplo ou meio quadruplo.
    #[test]
    fn a_thicker_wire_spends_the_same_copper() {
        let mill = &KINDS[0];
        let half_ingots = |result: &str, strands: u32| {
            let made = Items(result.to_owned().leak(), if strands == 1 { 2 } else { 1 });
            let recipe = mill.recipes().find(|recipe| recipe.made == made).unwrap();
            assert_eq!(recipe.circuit, Some(strands as i32));
            assert_eq!(recipe.ticks, 63 * recipe.inputs[0].1 as i32);
            2 * recipe.inputs[0].1
        };
        assert_eq!(half_ingots("frg:copper_wire", 1), 2);
        assert_eq!(half_ingots("frg:copper_double_wire", 2), 2);
        assert_eq!(half_ingots("frg:copper_quadruple_wire", 4), 4);
    }

    #[test]
    fn a_recipe_without_a_circuit_answers_to_any_number() {
        let motor = recipe_by_id("gtceu:assembler/electric_motor_lv_iron").unwrap();
        assert!((0..=CIRCUITS).all(|circuit| motor.answers(circuit)));
        let casing = recipe_by_id("gtceu:assembler/casing_lv").unwrap();
        assert!((0..=CIRCUITS).all(|circuit| casing.answers(circuit) == (circuit == 8)));
    }

    /// Com os mesmos itens e o mesmo circuito, so uma receita serve.
    #[test]
    fn no_two_recipes_ask_for_the_same_thing() {
        for kind in &KINDS {
            for one in kind.recipes() {
                let circuit = one.circuit.unwrap_or(0);
                for two in kind.recipes().filter(|two| *two != one) {
                    let is_in =
                        |(fluid, _): &Flow| one.liquids.iter().any(|(held, _)| held == fluid);
                    let fed = two.liquids.iter().all(is_in);
                    let both = fed && two.answers(circuit) && two.takes(&full(one)).is_some();
                    assert!(!both, "{} e {}", one.id, two.id);
                }
            }
        }
    }

    /// Uma turbina, 32 EU por tick com um cabo de perda 1, move a montadora sem parar.
    #[test]
    fn one_turbine_feeds_one_assembler_through_a_cable() {
        let (mut turbine, mut machine) = (Turbine::default(), Machine::default());
        machine.start(recipe_by_id("gtceu:assembler/electric_motor_lv_iron").unwrap());
        let mut starved = 0;
        for now in 0..4_000 {
            turbine.steam += 64;
            turbine.tick();
            if turbine.ready() > 0 {
                let taken =
                    machine.reserve.receive(now, LV - 1, turbine.ready(), machine.amperage());
                turbine.sent(taken);
            }
            if let Some(recipe) = machine.tick() {
                machine.start(recipe);
            }
            starved += i32::from(now > 1_000 && machine.is_starved());
        }
        assert_eq!(starved, 0);
    }

    /// Cada maquina declara os liquidos das receitas dela, e nenhum a mais. Dois que uma receita pede
    /// juntos ficam em tanques diferentes, e o que ela faz vai ao tanque do lugar dele na lista.
    #[test]
    fn the_tanks_accept_what_the_recipes_use() {
        for kind in &KINDS {
            assert!(kind.takes.len() <= GIVES && kind.gives.len() <= TANKS - GIVES);
            let same = |mut used: Vec<&str>, listed: &[Accepts]| {
                let mut listed = listed.concat();
                let all = listed.len();
                used.sort_unstable();
                used.dedup();
                listed.sort_unstable();
                listed.dedup();
                assert_eq!((used, all), (listed.clone(), listed.len()), "{}", kind.name);
            };
            let asked = kind.recipes().flat_map(|recipe| recipe.liquids);
            same(asked.map(|(fluid, _)| *fluid).collect(), kind.takes);
            let mut poured = Vec::new();
            for recipe in kind.recipes() {
                let from =
                    |(fluid, _): &Flow| kind.takes.iter().position(|tank| tank.contains(fluid));
                let tanks: Vec<_> = recipe.liquids.iter().filter_map(from).collect();
                assert!(tanks.is_sorted_by(|one, two| one < two), "{}", recipe.id);
                for (at, (fluid, mb)) in recipe.made.liquids().iter().enumerate() {
                    assert!(kind.gives[at].contains(fluid) && *mb <= kind.tank_mb, "{}", recipe.id);
                    poured.push(*fluid);
                }
            }
            same(poured, kind.gives);
        }
    }

    #[test]
    fn a_job_spends_one_liquid_and_pours_another() {
        let recipe = &REACTED[0];
        let mut machine = Machine::default();
        machine.tanks[0] = Vat::new(Some(LATEX), 1_500);
        assert!(recipe.flows(&machine));
        machine.start(recipe);
        assert_eq!(machine.tanks[0], Vat::new(Some(LATEX), 500));
        assert!(!recipe.flows(&machine));
        for _ in 0..100 {
            machine.reserve.stored = machine.reserve.capacity();
            machine.tick();
        }
        assert_eq!(machine.tanks[GIVES], Vat::new(Some(VULCANIZED), 1_000));
        assert_eq!(machine.job, None);
    }

    #[test]
    fn a_full_tank_or_another_liquid_holds_the_work() {
        let [melt, .., tap, _] = &EXTRACTED;
        let with = |fluid, mb| {
            let mut machine = Machine::default();
            machine.tanks[GIVES] = Vat::new(Some(fluid), mb);
            machine
        };
        assert!(melt.flows(&Machine::default()));
        assert!(melt.flows(&with(RUBBER, TANK_MB - 144)));
        assert!(!melt.flows(&with(RUBBER, TANK_MB - 143)));
        assert!(!melt.flows(&with(LATEX, 1)));
        assert!(tap.flows(&with(LATEX, 1)));
        // Vazio, o tanque esquece o que teve.
        assert_eq!(Vat::new(Some(LATEX), 0), Vat::default());
        assert_eq!(Vat::new(None, 40), Vat::default());
    }

    /// O hidrogenio que sobra nao para o eletrolisador: so o oxigenio espera lugar.
    #[test]
    fn what_is_left_over_spills_and_what_is_wanted_waits() {
        let recipe = recipe_by_id("gtceu:electrolyzer/water_electrolysis").unwrap();
        let mut machine = Machine::default();
        machine.tanks[0] = Vat::new(Some(WATER), 2_000);
        machine.tanks[GIVES + 1] = Vat::new(Some(HYDROGEN), TANK_MB - 500);
        assert!(recipe.flows(&machine));
        machine.start(recipe);
        while machine.job.is_some() {
            machine.reserve.stored = machine.reserve.capacity();
            machine.tick();
        }
        let left = [Vat::new(Some(OXYGEN), 1_000), Vat::new(Some(HYDROGEN), TANK_MB)];
        assert_eq!(machine.tanks[GIVES..], left);
        machine.tanks[GIVES] = Vat::new(Some(OXYGEN), TANK_MB - 999);
        assert!(recipe.is_fed(&machine) && !recipe.flows(&machine));
    }

    fn kind(name: &str) -> &'static Kind {
        KINDS.iter().find(|kind| kind.name == name).unwrap()
    }

    /// Na media tensao, a agua leva metade do tempo e gasta o dobro da energia no total.
    #[test]
    fn a_higher_tier_halves_the_time_and_spends_four_times_as_much() {
        let water = recipe_by_id("gtceu:electrolyzer/water_electrolysis").unwrap();
        let run = |name| {
            let mut machine = Machine::of(kind(name));
            machine.tanks[0] = Vat::new(Some(WATER), 1_000);
            machine.start(water);
            let (mut ticks, mut spent) = (0, 0);
            while machine.job.is_some() {
                let full = machine.reserve.capacity();
                machine.reserve.stored = full;
                machine.tick();
                spent += full - machine.reserve.stored;
                ticks += 1;
            }
            (ticks, spent, machine.tanks[GIVES].mb)
        };
        assert_eq!(run("electrolyzer"), (1_500, 45_000, 1_000));
        assert_eq!(run("mv_electrolyzer"), (750, 90_000, 1_000));
    }

    /// A mica e a terra de pisao pedem media tensao: a maquina de baixa nem as conhece.
    #[test]
    fn a_low_machine_does_not_know_the_medium_recipes() {
        let [low, medium] = ["electrolyzer", "mv_electrolyzer"].map(|name| kind(name).recipes());
        let mica = recipe_by_id("gtceu:electrolyzer/decomposition_electrolyzing_mica").unwrap();
        assert!(!low.clone().any(|recipe| recipe == mica));
        assert!(medium.clone().any(|recipe| recipe == mica));
        assert!(low.clone().all(|recipe| medium.clone().any(|known| known == recipe)));
        // Ela ja pede a tensao da maquina, e por isso nao acelera.
        assert_eq!(mica.pace(Tier::Medium), [mica.ticks, mica.power]);
        // Dez baldes de oxigenio de uma vez so cabem nos tanques dele.
        let mut machine = Machine::of(kind("mv_electrolyzer"));
        machine.tanks[GIVES] = Vat::new(Some(OXYGEN), 38_000);
        assert!(mica.flows(&machine));
        machine.tanks[GIVES].mb += 1;
        assert!(!mica.flows(&machine));
    }

    /// Quatro toras dao um balde de latex, e o balde da quatro borrachas cruas.
    #[test]
    fn a_log_becomes_a_raw_rubber() {
        let &[(LATEX, latex)] =
            recipe_by_id("gtceu:extractor/latex_from_log").unwrap().made.liquids()
        else {
            panic!("a tora nao da latex")
        };
        assert_eq!(REACTED[0].liquids, [(LATEX, 4 * latex)]);
        let made = REACTED[0].made.liquids();
        assert_eq!(made, [(VULCANIZED, 4 * latex)]);
        assert_eq!(SOLIDIFIED[0].liquids, made);
        assert_eq!(SOLIDIFIED[0].made, Items(RAW_RUBBER, 4));
    }
}
