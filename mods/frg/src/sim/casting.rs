// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! Do minerio a peca fundida: vaso pequeno, moldes e o que derrete em que.
//!
//! Referencia de comportamento: `VesselItem`, `MoldItem` e `MoldLikeAlloyContainer` do
//! TerraFirmaCraft embutido no TerraFirmaGreg Core 0.9.38, com os volumes do TerraFirmaGreg
//! (`defaultconfigs/tfc-server.toml:170,530-595`). Implementacao propria.

use super::item_heat::{Capacity, ItemHeat, MICRO_DEGREE, MicroC};
use super::metal::{Alloy, Metal};
use super::ore;

/// Capacidade termica da ceramica vazia.
const CERAMIC: Capacity = 1_200_000;

/// Um lingote, no TerraFirmaGreg.
pub const INGOT_MB: i32 = 144;
pub const VESSEL_MB: i32 = 3_024;
pub const VESSEL_SLOTS: usize = 4;
pub const VESSEL_STACK: i32 = 16;

/// O que cabe no vaso: minerio, que derrete, ou argila, que assa.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Load {
    /// Item que o representa. Tambem e a chave salva no mundo.
    pub item: &'static str,
    pub capacity: Capacity,
    pub turns: Turns,
}

impl Load {
    /// As pedrinhas da superficie sao blocos; o resto, itens.
    pub fn is_block(&self) -> bool {
        self.item.starts_with("frg:small_") && !self.item.ends_with("_dust")
    }
}

/// No que o conteudo vira ao esquentar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turns {
    /// Derrete neste metal, com tantos mB.
    Melts(Metal, i32),
    /// Vira outro item a partir desta temperatura, em tantas de cada cem vezes. Nas outras, some.
    /// Por ultimo, quantos saem de cada um.
    Bakes(MicroC, &'static str, i32, i32),
    Stays,
}

const fn small(item: &'static str, metal: Metal, capacity: Capacity) -> Load {
    Load { item, capacity, turns: Turns::Melts(metal, 16) }
}

/// Uma alga vira tres barrilhas.
const fn kelp(item: &'static str) -> Load {
    let turns = Turns::Bakes(500 * MICRO_DEGREE, SODA_ASH, 100, 3);
    Load { item, capacity: 1_000_000, turns }
}

const SODA_ASH: &str = "frg:soda_ash";
const LIME: &str = "frg:lime";
pub const KAOLIN_CLAY: &str = "frg:kaolin_clay";
pub const KAOLINITE_POWDER: &str = "frg:kaolinite_powder";
const COKE_CLAY: &str = "frg:compressed_coke_clay";
const COKE_BRICK: &str = "frg:coke_oven_brick";

/// O que nao vem de minerio de veio, mais as pedrinhas da superficie.
const OWN_LOADS: [Load; 26] = [
    small("frg:small_native_copper", Metal::Copper, 1_143_000),
    small("frg:small_bismuthinite", Metal::Bismuth, 2_857_000),
    small("frg:small_sphalerite", Metal::Zinc, 1_905_000),
    small("frg:small_hematite", Metal::CastIron, 1_143_000),
    small("frg:small_limonite", Metal::CastIron, 1_143_000),
    small("frg:small_magnetite", Metal::CastIron, 1_143_000),
    Load {
        item: KAOLIN_CLAY,
        capacity: 2_000_000,
        turns: Turns::Bakes(500 * MICRO_DEGREE, KAOLINITE_POWDER, 20, 1),
    },
    // O po nao guarda calor: na referencia ele nem tem capacidade termica.
    Load { item: KAOLINITE_POWDER, capacity: 0, turns: Turns::Stays },
    // No pack, a argila de coque queima em qualquer fogo que chegue la, e nao so no forno de cova.
    Load {
        item: COKE_CLAY,
        capacity: 124_200,
        turns: Turns::Bakes(1_399 * MICRO_DEGREE, COKE_BRICK, 100, 1),
    },
    Load { item: COKE_BRICK, capacity: 0, turns: Turns::Stays },
    small("frg:small_garnierite", Metal::Nickel, 833_000),
    small("frg:small_native_gold", Metal::Gold, 667_000),
    small("frg:small_native_silver", Metal::Silver, 833_000),
    small("frg:small_cassiterite", Metal::Tin, 2_857_000),
    small("frg:small_cobaltite", Metal::Cobalt, 833_000),
    small("frg:small_mica", Metal::AluminiumSilicate, 833_000),
    // Do vidro: a alga vira barrilha, e o fundente, cal. Na referencia, a alga seca antes.
    kelp("minecraft:kelp"),
    kelp("minecraft:dried_kelp"),
    Load {
        item: "frg:flux",
        capacity: 700_000,
        turns: Turns::Bakes(840 * MICRO_DEGREE, LIME, 100, 1),
    },
    Load { item: SODA_ASH, capacity: 0, turns: Turns::Stays },
    Load { item: LIME, capacity: 0, turns: Turns::Stays },
    // Um po inteiro, como um lingote.
    Load {
        item: "minecraft:redstone",
        capacity: 1_429_000,
        turns: Turns::Melts(Metal::Redstone, INGOT_MB),
    },
    // O que as maquinas separam de outro minerio.
    powder("frg:cobalt_dust", Metal::Cobalt),
    powder("frg:iron_dust", Metal::CastIron),
    powder("frg:nickel_dust", Metal::Nickel),
    powder("frg:tin_dust", Metal::Tin),
];

const fn powder(item: &'static str, metal: Metal) -> Load {
    Load { item, capacity: 1_429_000, turns: Turns::Melts(metal, INGOT_MB) }
}

pub const LOADS: [Load; OWN_LOADS.len() + ore::LOADS.len()] = {
    let mut all = [OWN_LOADS[0]; OWN_LOADS.len() + ore::LOADS.len()];
    let mut at = 0;
    while at < all.len() {
        let own = at < OWN_LOADS.len();
        all[at] = if own { OWN_LOADS[at] } else { ore::LOADS[at - OWN_LOADS.len()] };
        at += 1;
    }
    all
};

pub fn load_by_item(item: &str) -> Option<Load> {
    LOADS.into_iter().find(|load| load.item == item)
}

const INGOT_MOLD: &str = "frg:ceramic_ingot_mold";
const HEAD_MOLDS: [&str; 4] = [
    "frg:ceramic_pickaxe_head_mold",
    "frg:ceramic_axe_head_mold",
    "frg:ceramic_shovel_head_mold",
    "frg:ceramic_hoe_head_mold",
];

/// Moldes queimados. Todos levam um lingote de metal.
pub const MOLDS: [&str; 5] =
    [INGOT_MOLD, HEAD_MOLDS[0], HEAD_MOLDS[1], HEAD_MOLDS[2], HEAD_MOLDS[3]];

/// O lingote de um metal e a chapa que a bigorna tira dele.
#[derive(Clone, Copy, Debug)]
pub struct Stock {
    pub metal: Metal,
    pub ingot: &'static str,
    pub double_ingot: &'static str,
    pub plate: &'static str,
    /// Nome da receita da chapa na referencia.
    pub sheet: &'static str,
}

/// As pecas de um metal que serve de ferramenta. Os nomes seguem todos a mesma forma.
#[derive(Clone, Copy, Debug)]
pub struct Gear {
    pub stock: Stock,
    pub double_plate: &'static str,
    /// Por onde o ar do fole entra no alto-forno.
    pub tuyere: &'static str,
    /// Picareta, machado, pa e enxada, na ordem de [`HEAD_MOLDS`].
    pub heads: [&'static str; 4],
    pub tools: [&'static str; 4],
    /// Bloco, sem o espaco de nomes.
    pub anvil: &'static str,
    /// Nomes das receitas de bigorna na referencia: as quatro cabecas e a ventaneira.
    pub recipes: [&'static str; 5],
}

macro_rules! stock {
    ($metal:ident, $name:literal) => {
        stock!($metal, $name, concat!("frg:", $name, "_ingot"))
    };
    ($metal:ident, $name:literal, $ingot:expr) => {
        Stock {
            metal: Metal::$metal,
            ingot: $ingot,
            double_ingot: concat!("frg:", $name, "_double_ingot"),
            plate: concat!("frg:", $name, "_plate"),
            sheet: concat!("tfc:anvil/", $name, "_sheet"),
        }
    };
}

macro_rules! gear {
    ($metal:ident, $name:literal) => {
        gear!($metal, $name, concat!("frg:", $name, "_ingot"))
    };
    ($metal:ident, $name:literal, $ingot:expr) => {
        Gear {
            stock: stock!($metal, $name, $ingot),
            double_plate: concat!("frg:", $name, "_double_plate"),
            tuyere: concat!("frg:", $name, "_tuyere"),
            heads: [
                concat!("frg:", $name, "_pickaxe_head"),
                concat!("frg:", $name, "_axe_head"),
                concat!("frg:", $name, "_shovel_head"),
                concat!("frg:", $name, "_hoe_head"),
            ],
            tools: [
                concat!("frg:", $name, "_pickaxe"),
                concat!("frg:", $name, "_axe"),
                concat!("frg:", $name, "_shovel"),
                concat!("frg:", $name, "_hoe"),
            ],
            anvil: concat!($name, "_anvil"),
            recipes: [
                concat!("tfc:anvil/", $name, "_pickaxe_head"),
                concat!("tfc:anvil/", $name, "_axe_head"),
                concat!("tfc:anvil/", $name, "_shovel_head"),
                concat!("tfc:anvil/", $name, "_hoe_head"),
                concat!("tfc:anvil/", $name, "_tuyere"),
            ],
        }
    };
}

pub const TOOL_METALS: usize = 8;

/// Do metal mais fraco ao mais forte.
pub static GEARS: [Gear; TOOL_METALS] = [
    gear!(Copper, "copper", COPPER_INGOT),
    gear!(BismuthBronze, "bismuth_bronze"),
    gear!(Bronze, "bronze"),
    gear!(BlackBronze, "black_bronze"),
    gear!(WroughtIron, "wrought_iron"),
    gear!(Steel, "steel"),
    gear!(BlackSteel, "black_steel"),
    gear!(RedSteel, "red_steel"),
];

/// Os metais que viram chapa, mas nao ferramenta.
const SHEETS: [Stock; 7] = [
    stock!(Tin, "tin"),
    stock!(TinAlloy, "tin_alloy"),
    stock!(Gold, "gold", "minecraft:gold_ingot"),
    stock!(RedAlloy, "red_alloy"),
    stock!(CobaltBrass, "cobalt_brass"),
    stock!(Cupronickel, "cupronickel"),
    stock!(Invar, "invar"),
];

/// Todos os metais que viram chapa.
pub fn stocks() -> impl Iterator<Item = Stock> {
    GEARS.iter().map(|gear| gear.stock).chain(SHEETS)
}

impl Stock {
    /// Lingote, lingote duplo e chapa.
    fn pieces(self) -> [Piece; 3] {
        let plain = ingot(self.ingot, self.metal);
        let plate = Piece { item: self.plate, capacity: 2_875_000, ..plain };
        [plain, Piece { item: self.double_ingot, metal_mb: 2 * INGOT_MB, ..plate }, plate]
    }
}

impl Gear {
    fn pieces(&self) -> impl Iterator<Item = Piece> {
        let metal = self.stock.metal;
        let double = |item, capacity| Piece { item, metal, capacity, metal_mb: 2 * INGOT_MB };
        let heads = self.heads.map(|head| ingot(head, metal));
        [double(self.double_plate, 5_750_000), double(self.tuyere, 11_429_000)]
            .into_iter()
            .chain(heads)
    }
}

/// Um metal em um molde e o que sai dele.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cast {
    pub mold: &'static str,
    pub metal: Metal,
    pub result: &'static str,
}

/// O molde de lingote leva quase qualquer metal; os de cabeca, so o cobre e os bronzes. O ferro e o
/// aco pedem a bigorna.
fn casts() -> impl Iterator<Item = Cast> {
    let ingots = INGOTS.into_iter().map(|ingot| (ingot.metal, ingot.item));
    let stocks = stocks().filter(|stock| stock.metal.molten() == stock.metal);
    let ingots = ingots.chain(stocks.map(|stock| (stock.metal, stock.ingot)));
    let heads = GEARS.iter().filter(|gear| gear.stock.metal.tier() <= 2).flat_map(|gear| {
        let molds = HEAD_MOLDS.into_iter().zip(gear.heads);
        molds.map(|(mold, head)| Cast { mold, metal: gear.stock.metal, result: head })
    });
    ingots.map(|(metal, result)| Cast { mold: INGOT_MOLD, metal, result }).chain(heads)
}

/// O lingote e o do jogo base: e o mesmo que o GregTech usa para o cobre.
pub const COPPER_INGOT: &str = "minecraft:copper_ingot";
pub const COPPER_ROD: &str = "frg:copper_rod";
pub const COPPER_LONG_ROD: &str = "frg:copper_long_rod";
pub const COPPER_SPRING: &str = "frg:copper_spring";
pub const SMALL_SPRING: &str = "frg:copper_small_spring";
pub const SCREWDRIVER_TIP: &str = "frg:copper_screwdriver_tip";
pub const WIRE_CUTTER_HEAD: &str = "frg:copper_wire_cutter_head";
pub const WRENCH_HEAD: &str = "frg:copper_wrench_head";
pub const SAW_BLADE: &str = "frg:copper_saw_blade";
pub const COPPER_BOLT: &str = "frg:copper_bolt";
pub const TREE_TAP: &str = "frg:tree_tap";
/// De ferro fundido, como no GregTech.
pub const IRON_INGOT: &str = "minecraft:iron_ingot";
pub const RAW_BLOOM: &str = "frg:raw_iron_bloom";
pub const REFINED_BLOOM: &str = "frg:refined_iron_bloom";
pub const WROUGHT_INGOT: &str = "frg:wrought_iron_ingot";
pub const PIG_IRON_INGOT: &str = "frg:pig_iron_ingot";
pub const HIGH_CARBON_INGOT: &str = "frg:high_carbon_steel_ingot";
pub const STEEL_INGOT: &str = "frg:steel_ingot";
pub const WEAK_STEEL_INGOT: &str = "frg:weak_steel_ingot";
pub const HIGH_CARBON_BLACK_INGOT: &str = "frg:high_carbon_black_steel_ingot";
pub const BLACK_STEEL_INGOT: &str = "frg:black_steel_ingot";
pub const WEAK_RED_INGOT: &str = "frg:weak_red_steel_ingot";
pub const HIGH_CARBON_RED_INGOT: &str = "frg:high_carbon_red_steel_ingot";
pub const RED_STEEL_INGOT: &str = "frg:red_steel_ingot";
pub const STEEL_ROD: &str = "frg:steel_rod";
pub const WEAK_BLUE_INGOT: &str = "frg:weak_blue_steel_ingot";
pub const HIGH_CARBON_BLUE_INGOT: &str = "frg:high_carbon_blue_steel_ingot";
pub const BLUE_STEEL_INGOT: &str = "frg:blue_steel_ingot";
pub const BRASS_INGOT: &str = "frg:brass_ingot";
pub const GOLD_ROD: &str = "frg:gold_rod";
pub const IRON_ROD: &str = "frg:iron_rod";
pub const GOLD_SPRING: &str = "frg:gold_small_spring";
pub const BRASS_BOLT: &str = "frg:brass_bolt";
pub const BRASS_GEAR: &str = "frg:brass_small_gear";
pub const WROUGHT_BOLT: &str = "frg:wrought_iron_bolt";
pub const WROUGHT_GEAR: &str = "frg:wrought_iron_small_gear";
pub const STEEL_GEAR: &str = "frg:steel_small_gear";
pub const STEEL_BOLT: &str = "frg:steel_bolt";
pub const STEEL_SCREW: &str = "frg:steel_screw";
pub const BLACK_STEEL_ROD: &str = "frg:black_steel_rod";
pub const BLUE_STEEL_ROD: &str = "frg:blue_steel_rod";
pub const BLUE_STEEL_LONG_ROD: &str = "frg:blue_steel_long_rod";
pub const BLUE_STEEL_SPRING: &str = "frg:blue_steel_spring";
pub const COBALT_BRASS_INGOT: &str = "frg:cobalt_brass_ingot";
pub const COBALT_BRASS_SCREW: &str = "frg:cobalt_brass_screw";
pub const COBALT_BRASS_RING: &str = "frg:cobalt_brass_ring";
pub const STEEL_LONG_ROD: &str = "frg:steel_long_rod";
pub const INVAR_INGOT: &str = "frg:invar_ingot";
pub const INVAR_ROD: &str = "frg:invar_rod";
pub const TIN_SCREW: &str = "frg:tin_screw";
pub const TIN_RING: &str = "frg:tin_ring";
pub const FILE_HEAD: &str = "frg:copper_file_head";
pub const CHISEL_HEAD: &str = "frg:copper_chisel_head";
/// Dos tres bronzes, na ordem de [`GEARS`].
pub const BRONZE_RODS: [&str; 3] =
    ["frg:bismuth_bronze_rod", "frg:bronze_rod", "frg:black_bronze_rod"];
pub const BRONZE_SCREWS: [&str; 3] =
    ["frg:bismuth_bronze_screw", "frg:bronze_screw", "frg:black_bronze_screw"];

/// Uma peca solida de metal, que esquenta na forja.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    pub item: &'static str,
    pub metal: Metal,
    pub capacity: Capacity,
    /// O que ela rende ao derreter.
    pub metal_mb: i32,
}

/// Um lingote, ou uma peca que pesa e esquenta como ele.
const fn ingot(item: &'static str, metal: Metal) -> Piece {
    Piece { item, metal, capacity: 1_429_000, metal_mb: INGOT_MB }
}

/// Uma lupa. Forja, solda e derrete como o ferro que ela da.
const fn bloom(item: &'static str) -> Piece {
    Piece { capacity: 2_857_000, ..ingot(item, Metal::WroughtIron) }
}

const fn rod(item: &'static str, metal: Metal) -> Piece {
    Piece { item, metal, capacity: 567_000, metal_mb: INGOT_MB / 2 }
}

const fn bolt(item: &'static str, metal: Metal) -> Piece {
    Piece { item, metal, capacity: 245_000, metal_mb: INGOT_MB / 8 }
}

/// Pesa como o pino, mas esquenta como a haste.
const fn screw(item: &'static str, metal: Metal) -> Piece {
    Piece { capacity: 567_000, ..bolt(item, metal) }
}

const fn small_spring(item: &'static str, metal: Metal) -> Piece {
    Piece { metal_mb: INGOT_MB / 4, ..rod(item, metal) }
}

/// O dobro do comum: so o TerraFirmaCraft da a capacidade destes.
const fn heavy_ingot(item: &'static str, metal: Metal) -> Piece {
    Piece { capacity: 2_857_000, ..ingot(item, metal) }
}

/// Os metais que so tem lingote, e que o molde dele aceita.
const INGOTS: [Piece; 16] = [
    ingot("frg:bismuth_ingot", Metal::Bismuth),
    ingot("frg:zinc_ingot", Metal::Zinc),
    ingot(BRASS_INGOT, Metal::Brass),
    ingot(IRON_INGOT, Metal::CastIron),
    heavy_ingot(PIG_IRON_INGOT, Metal::PigIron),
    ingot("frg:nickel_ingot", Metal::Nickel),
    ingot("frg:silver_ingot", Metal::Silver),
    ingot("frg:rose_gold_ingot", Metal::RoseGold),
    heavy_ingot(WEAK_STEEL_INGOT, Metal::WeakSteel),
    heavy_ingot(WEAK_RED_INGOT, Metal::WeakRedSteel),
    ingot("frg:sterling_silver_ingot", Metal::SterlingSilver),
    heavy_ingot(WEAK_BLUE_INGOT, Metal::WeakBlueSteel),
    ingot(BLUE_STEEL_INGOT, Metal::BlueSteel),
    ingot("frg:cobalt_ingot", Metal::Cobalt),
    ingot("frg:aluminium_silicate_ingot", Metal::AluminiumSilicate),
    Piece { capacity: 2_000_000, ..ingot("frg:unknown_metal_ingot", Metal::Unknown) },
];

/// O que so existe em um metal, ou nao vai ao molde.
const ODD_PIECES: [Piece; 45] = [
    rod(COPPER_ROD, Metal::Copper),
    rod(STEEL_ROD, Metal::Steel),
    rod(BRONZE_RODS[0], Metal::BismuthBronze),
    rod(BRONZE_RODS[1], Metal::Bronze),
    rod(BRONZE_RODS[2], Metal::BlackBronze),
    rod(BLACK_STEEL_ROD, Metal::BlackSteel),
    rod(BLUE_STEEL_ROD, Metal::BlueSteel),
    rod(GOLD_ROD, Metal::Gold),
    rod(IRON_ROD, Metal::CastIron),
    rod(INVAR_ROD, Metal::Invar),
    small_spring(SMALL_SPRING, Metal::Copper),
    small_spring(GOLD_SPRING, Metal::Gold),
    ingot(COPPER_LONG_ROD, Metal::Copper),
    ingot(COPPER_SPRING, Metal::Copper),
    ingot(STEEL_LONG_ROD, Metal::Steel),
    ingot(BLUE_STEEL_LONG_ROD, Metal::BlueSteel),
    ingot(BLUE_STEEL_SPRING, Metal::BlueSteel),
    ingot(BRASS_GEAR, Metal::Brass),
    ingot(WROUGHT_GEAR, Metal::WroughtIron),
    ingot(STEEL_GEAR, Metal::Steel),
    ingot(FILE_HEAD, Metal::Copper),
    ingot(CHISEL_HEAD, Metal::Copper),
    ingot(SCREWDRIVER_TIP, Metal::Copper),
    Piece { metal_mb: 2 * INGOT_MB, ..ingot(WIRE_CUTTER_HEAD, Metal::Copper) },
    Piece { metal_mb: 2 * INGOT_MB, ..ingot(WRENCH_HEAD, Metal::Copper) },
    ingot(SAW_BLADE, Metal::Copper),
    bolt(COPPER_BOLT, Metal::Copper),
    bolt(BRASS_BOLT, Metal::Brass),
    bolt(WROUGHT_BOLT, Metal::WroughtIron),
    bolt(STEEL_BOLT, Metal::Steel),
    screw(STEEL_SCREW, Metal::Steel),
    screw(BRONZE_SCREWS[0], Metal::BismuthBronze),
    screw(BRONZE_SCREWS[1], Metal::Bronze),
    screw(BRONZE_SCREWS[2], Metal::BlackBronze),
    screw(COBALT_BRASS_SCREW, Metal::CobaltBrass),
    screw(TIN_SCREW, Metal::Tin),
    // O anel pesa e esquenta como a mola pequena.
    small_spring(COBALT_BRASS_RING, Metal::CobaltBrass),
    small_spring(TIN_RING, Metal::Tin),
    Piece { capacity: 234_500, ..ingot(TREE_TAP, Metal::Copper) },
    bloom(RAW_BLOOM),
    bloom(REFINED_BLOOM),
    heavy_ingot(HIGH_CARBON_INGOT, Metal::HighCarbonSteel),
    heavy_ingot(HIGH_CARBON_BLACK_INGOT, Metal::HighCarbonBlackSteel),
    heavy_ingot(HIGH_CARBON_RED_INGOT, Metal::HighCarbonRedSteel),
    heavy_ingot(HIGH_CARBON_BLUE_INGOT, Metal::HighCarbonBlueSteel),
];

/// Todas as pecas de metal, com as capacidades de `kubejs/server_scripts/gregtech/data.js` do
/// TerraFirmaGreg. Para o lingote ha duas definicoes no pack, e a leitura do codigo nao diz qual
/// vence: vale a do proprio pack. O lingote de metal desconhecido, os de [`heavy_ingot`] e as
/// ventaneiras so tem a do TerraFirmaCraft.
pub fn pieces() -> impl Iterator<Item = Piece> {
    let stocks = stocks().flat_map(Stock::pieces);
    stocks.chain(GEARS.iter().flat_map(Gear::pieces)).chain(INGOTS).chain(ODD_PIECES)
}

pub fn piece(item: &str) -> Option<Piece> {
    pieces().find(|piece| piece.item == item)
}

/// Vaso pequeno: guarda minerio e, quando aquecido, o metal que saiu dele.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Vessel {
    pub ores: Vec<(Load, i32)>,
    pub metal: Alloy,
    pub heat: ItemHeat,
}

impl Vessel {
    pub fn capacity(&self) -> Capacity {
        let count: i64 = self.ores.iter().map(|(_, count)| i64::from(*count)).sum();
        let total: i64 =
            self.ores.iter().map(|(ore, count)| ore.capacity * i64::from(*count)).sum();
        let ores = if count > 0 { total * 7 / 10 + total * 3 / (10 * count) } else { 0 };
        let metal = self.metal.metal().map_or(0, |metal| {
            let per_mb = metal.per_mb();
            per_mb + per_mb * 7 * (i64::from(self.metal.amount()) - 1) / 10
        });
        CERAMIC + ores + metal
    }

    pub fn temperature(&self, now: i64) -> MicroC {
        self.heat.at(now, self.capacity())
    }

    /// O metal derretido agora. Endurecido ou sem metal, nenhum.
    pub fn molten(&self, now: i64) -> Option<Metal> {
        self.metal.metal().filter(|metal| self.temperature(now) >= metal.melting_point())
    }

    /// Quente e sem metal: so abre depois de esfriar por completo.
    pub fn is_too_hot(&self, now: i64) -> bool {
        self.metal.amount() == 0 && self.temperature(now) > 0
    }

    /// Guarda ate `count` minerios e devolve quantos couberam. Quente ou com metal, nenhum.
    pub fn insert(&mut self, now: i64, ore: Load, count: i32) -> i32 {
        if self.metal.amount() > 0 || self.is_too_hot(now) {
            return 0;
        }
        let mut left = count.max(0);
        for (kept, amount) in &mut self.ores {
            if *kept == ore {
                let moved = left.min(VESSEL_STACK - *amount);
                *amount += moved;
                left -= moved;
            }
        }
        while left > 0 && self.ores.len() < VESSEL_SLOTS {
            let moved = left.min(VESSEL_STACK);
            self.ores.push((ore, moved));
            left -= moved;
        }
        // Com mais capacidade termica, a medida antiga daria um vaso quente de novo.
        self.heat.set(now, 0);
        count.max(0) - left
    }

    /// Tira a ultima pilha de minerio. Quente ou com metal, nada sai.
    pub fn take(&mut self, now: i64) -> Option<(Load, i32)> {
        if self.metal.amount() > 0 || self.is_too_hot(now) {
            return None;
        }
        self.heat.set(now, 0);
        self.ores.pop()
    }

    /// Escorre 1 mB. O resto fica na temperatura em que estava.
    pub fn drip(&mut self, now: i64) {
        let own = self.temperature(now);
        self.metal.remove(1);
        self.heat.set(now, own);
    }

    /// Junta metal ao que ja esta derretido. O que passar da capacidade se perde.
    fn melt(&mut self, metal: Metal, metal_mb: i32) -> i32 {
        let added = metal_mb.min(VESSEL_MB - self.metal.amount()).max(0);
        self.metal.add(metal, added);
        added
    }

    /// Um tick dentro de um aparelho. Cada minerio derrete ao chegar ao ponto de fusao do seu
    /// metal, e tudo o que esta derretido se mistura. O que assa vira po, item por item: `luck`
    /// diz se deu certo uma vez com a chance dada, em cem.
    pub fn warm(&mut self, now: i64, target: MicroC, luck: &mut dyn FnMut(i32) -> bool) {
        let capacity = self.capacity();
        self.heat.warm(now, capacity, target);
        self.turn(luck);
    }

    /// O que a temperatura de agora ja derrete ou assa. Vale logo depois de medir o calor.
    pub fn turn(&mut self, luck: &mut dyn FnMut(i32) -> bool) {
        let temperature = self.heat.temperature;
        let mut kept = Vec::new();
        for (load, count) in std::mem::take(&mut self.ores) {
            match load.turns {
                Turns::Melts(metal, metal_mb) if metal.melting_point() <= temperature => {
                    self.melt(metal, metal_mb * count);
                }
                Turns::Bakes(at, into, chance, each) if at <= temperature => {
                    let baked = each * (0..count).filter(|_| luck(chance)).count() as i32;
                    kept.extend(load_by_item(into).filter(|_| baked > 0).map(|into| (into, baked)));
                }
                _ => kept.push((load, count)),
            }
        }
        self.ores = kept;
    }

    /// Recebe uma peca de `metal` que derreteu fora dele. O que passar da capacidade se perde, como
    /// na referencia.
    pub fn receive(&mut self, now: i64, temperature: MicroC, metal: Metal, metal_mb: i32) {
        let metal = metal.molten();
        let own = self.temperature(now);
        let added = self.melt(metal, metal_mb);
        if added > 0 {
            self.heat.set(now, own);
            self.heat.mix(now, self.capacity(), temperature, metal.per_mb() * i64::from(added));
        }
    }

    /// Verte 1 mB no molde. Devolve `false`, sem mudar nada, se o metal endureceu, se o molde esta
    /// cheio ou se ele ja tem outro metal. Se o molde aceita o metal, quem sabe e [`Cast::of`].
    pub fn pour(&mut self, now: i64, mold: &mut Mold) -> bool {
        let Some(metal) = self.molten(now) else { return false };
        if !mold.has_room_for(metal) {
            return false;
        }
        let temperature = self.temperature(now);
        mold.receive(now, metal, temperature);
        self.drip(now);
        true
    }
}

impl Cast {
    /// O que sai de `mold` com este metal. `None` quando o molde nao o aceita.
    pub fn of(mold: &str, metal: Metal) -> Option<Self> {
        casts().find(|cast| cast.mold == mold && cast.metal == metal)
    }
}

/// O metal dentro de um molde. Lingote e cabecas de ferramenta levam a mesma quantidade.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mold {
    /// Qual metal e quanto dele, de 1 a [`INGOT_MB`].
    pub content: Option<(Metal, i32)>,
    pub heat: ItemHeat,
}

impl Mold {
    pub fn amount(&self) -> i32 {
        self.content.map_or(0, |(_, amount)| amount)
    }

    pub fn has_room_for(&self, metal: Metal) -> bool {
        self.content.is_none_or(|(held, amount)| held == metal && amount < INGOT_MB)
    }

    pub fn capacity(&self) -> Capacity {
        CERAMIC + self.content.map_or(0, |(metal, amount)| metal.per_mb() * i64::from(amount))
    }

    pub fn temperature(&self, now: i64) -> MicroC {
        self.heat.at(now, self.capacity())
    }

    /// Cai 1 mB de `metal` nele, a `temperature`. Quem chama confere [`Mold::has_room_for`].
    pub fn receive(&mut self, now: i64, metal: Metal, temperature: MicroC) {
        let own = self.temperature(now);
        self.content = Some((metal, self.amount() + 1));
        self.heat.set(now, own);
        // A referencia soma o mB ao molde antes da media, entao ele pesa duas vezes na conta.
        let capacity = self.capacity();
        self.heat.mix(now, capacity, temperature, metal.per_mb());
    }

    /// O metal derretido dentro dele.
    pub fn molten(&self, now: i64) -> Option<Metal> {
        let (metal, _) = self.content?;
        (self.temperature(now) >= metal.melting_point()).then_some(metal)
    }

    /// Escorre 1 mB. O resto fica na temperatura em que estava.
    pub fn drip(&mut self, now: i64) {
        let own = self.temperature(now);
        self.content = self.content.map(|(metal, amount)| (metal, amount - 1));
        self.content = self.content.filter(|(_, amount)| *amount > 0);
        self.heat.set(now, own);
    }

    /// O metal pronto para sair: so cheio e solido. Nao precisa estar frio.
    pub fn ready(&self, now: i64) -> Option<Metal> {
        let (metal, amount) = self.content?;
        (amount >= INGOT_MB && self.temperature(now) < metal.melting_point()).then_some(metal)
    }
}

#[cfg(test)]
mod tests {
    use super::super::hearth::CharcoalForge;
    use super::super::item_heat::from_device;
    use super::*;

    const COPPER: Metal = Metal::Copper;
    const MELTS: MicroC = 1_080 * MICRO_DEGREE;
    /// Seis minerios de cobre, dois de bismuto e dois de zinco, de `tools/ingame/melting.mjs`.
    const MELTING_TICKS: [i64; 3] = [1_777, 2_493, 4_676];

    fn never(_: i32) -> bool {
        unreachable!("nada aqui assa")
    }

    fn loaded(count: i32) -> Vessel {
        mixed([count, 0, 0])
    }

    /// Vaso com tantos minerios de cobre, bismuto e zinco.
    fn mixed(counts: [i32; 3]) -> Vessel {
        let mut vessel = Vessel::default();
        for (ore, count) in LOADS.into_iter().zip(counts) {
            assert_eq!(vessel.insert(0, ore, count), count);
        }
        vessel
    }

    fn with(metal: Metal, amount: i32) -> Vessel {
        Vessel { metal: Alloy::of(metal, amount), ..Vessel::default() }
    }

    fn full(metal: Metal) -> Mold {
        Mold { content: Some((metal, INGOT_MB)), ..Mold::default() }
    }

    /// Esquenta em uma forja nova com cinco carvoes, como em `tools/ingame/melting.mjs`. Devolve
    /// o tick em que cada metal entrou na mistura e o nome dela em cada um.
    fn melt_down(vessel: &mut Vessel) -> Vec<(i64, Metal)> {
        let mut forge = CharcoalForge::from_pile();
        while forge.add_fuel(CharcoalForge::fuels()[0]) {}
        let mut steps = Vec::new();
        for tick in 1.. {
            assert!(tick < 20_000, "nunca derreteu");
            forge.tick(false);
            let held = vessel.metal.amount();
            vessel.warm(tick, from_device(forge.temperature), &mut never);
            if vessel.metal.amount() > held {
                steps.push((tick, vessel.metal.metal().unwrap()));
            }
            if vessel.ores.is_empty() {
                break;
            }
        }
        steps
    }

    #[test]
    fn capacity_matches_the_reference() {
        assert_eq!(Vessel::default().capacity(), 1_200_000);
        assert_eq!(loaded(9).capacity(), 8_743_800);
        assert_eq!(full(COPPER).capacity(), 2_434_080);
    }

    /// Vetor `vessel_in_new_charcoal_forge_until_1080`, caso `tfg_9_small_native_copper`.
    #[test]
    fn nine_small_ores_melt_in_the_forge_when_the_reference_says() {
        let mut forge = CharcoalForge::from_pile();
        for _ in 0..5 {
            assert!(forge.add_fuel(CharcoalForge::fuels()[0]));
        }
        let mut vessel = loaded(9);
        let mut ticks = 0;
        while vessel.metal.amount() == 0 {
            ticks += 1;
            assert!(ticks < 10_000, "nunca derreteu");
            forge.tick(false);
            vessel.warm(ticks, from_device(forge.temperature), &mut never);
        }
        assert!((ticks - 4_722).abs() <= 1, "derreteu no tick {ticks}");
        assert_eq!(vessel.metal, Alloy::of(COPPER, INGOT_MB));
        assert_eq!(5 - forge.fuel.len(), 3);
    }

    #[test]
    fn keeps_four_stacks_of_sixteen_and_returns_the_rest() {
        let mut vessel = Vessel::default();
        assert_eq!(vessel.insert(0, LOADS[0], 70), 64);
        assert_eq!(vessel.insert(0, LOADS[0], 1), 0);
        vessel.ores.clear();
        vessel.metal = Alloy::of(COPPER, 10);
        assert_eq!(vessel.insert(0, LOADS[0], 1), 0);
    }

    #[test]
    fn a_hot_vessel_takes_ore_only_after_cooling_down() {
        let mut vessel = Vessel::default();
        vessel.heat.set(0, 600 * MICRO_DEGREE);
        assert!(vessel.is_too_hot(1_439));
        assert_eq!(vessel.insert(1_439, LOADS[0], 16), 0);
        assert!(!vessel.is_too_hot(1_440));
        assert_eq!(vessel.insert(1_440, LOADS[0], 16), 16);
        assert_eq!(vessel.temperature(1_440), 0);
    }

    #[test]
    fn pours_one_ingot_without_creating_or_losing_metal() {
        let mut vessel = with(COPPER, 200);
        vessel.heat.set(0, 1_300 * MICRO_DEGREE);
        let mut mold = Mold::default();
        let mut now = 0;
        while vessel.pour(now, &mut mold) {
            now += 1;
            assert_eq!(vessel.metal.amount() + mold.amount(), 200);
        }
        assert_eq!((now, mold.amount(), vessel.metal.amount()), (144, 144, 56));
        assert!(mold.temperature(now) < vessel.temperature(now));
    }

    #[test]
    fn a_vessel_takes_melted_metal_up_to_its_capacity() {
        let mut vessel = with(COPPER, VESSEL_MB - 100);
        vessel.heat.set(0, 1_200 * MICRO_DEGREE);
        vessel.receive(0, MELTS, COPPER, INGOT_MB);
        assert_eq!(vessel.metal.amount(), VESSEL_MB);
        let mixed = vessel.temperature(0);
        assert!((MELTS..1_200 * MICRO_DEGREE).contains(&mixed));
        vessel.receive(0, 0, COPPER, INGOT_MB);
        assert_eq!((vessel.metal.amount(), vessel.temperature(0)), (VESSEL_MB, mixed));
    }

    #[test]
    fn hardened_metal_does_not_pour_and_melts_again() {
        let mut vessel = with(COPPER, 144);
        vessel.heat.set(0, MELTS - 1);
        let mut mold = Mold::default();
        assert!(!vessel.pour(0, &mut mold));
        assert_eq!((vessel.metal.amount(), mold), (144, Mold::default()));
        vessel.heat.set(0, MELTS);
        assert!(vessel.pour(0, &mut mold));
    }

    #[test]
    fn unmolds_only_full_and_solid() {
        let mut mold = full(COPPER);
        mold.heat.set(0, 1_100 * MICRO_DEGREE);
        assert_eq!(mold.ready(0), None);
        assert_eq!(mold.ready(200), Some(COPPER));
        mold.content = Some((COPPER, INGOT_MB - 1));
        assert_eq!(mold.ready(200), None);
    }

    /// Bismuto a 270 graus, zinco a 420 e cobre a 1080. Ticks de `tools/ingame/melting.mjs`, uma
    /// conta a parte, em ponto flutuante.
    #[test]
    fn each_ore_melts_at_its_own_point_and_the_mix_changes_name() {
        let mut vessel = mixed([6, 2, 2]);
        let steps = melt_down(&mut vessel);
        let names: Vec<_> = steps.iter().map(|(_, metal)| *metal).collect();
        assert_eq!(names, [Metal::Bismuth, Metal::Unknown, Metal::BismuthBronze]);
        for ((tick, metal), expected) in steps.into_iter().zip(MELTING_TICKS) {
            assert!((tick - expected).abs() <= 1, "{metal:?} no tick {tick}, e nao {expected}");
        }
        assert_eq!(vessel.metal.amount(), 160);
        // Com o cobre ainda solido, o que ja derreteu poderia ser vertido.
        let mut early = mixed([6, 2, 2]);
        early.warm(0, 300 * MICRO_DEGREE, &mut never);
        early.heat.set(0, 299 * MICRO_DEGREE);
        early.warm(0, 300 * MICRO_DEGREE, &mut never);
        assert_eq!((early.molten(0), early.ores.len()), (Some(Metal::Bismuth), 2));
        assert!(early.pour(0, &mut Mold::default()));
    }

    #[test]
    fn the_wrong_proportion_gives_an_unknown_metal() {
        for (counts, metal) in [([5, 2, 2], Metal::Unknown), ([6, 0, 2], Metal::Brass)] {
            let mut vessel = mixed(counts);
            melt_down(&mut vessel);
            assert_eq!(vessel.metal.metal(), Some(metal), "{counts:?}");
        }
    }

    #[test]
    fn ingots_melted_into_the_vessel_join_the_mix() {
        let mut vessel = with(COPPER, 3 * INGOT_MB);
        vessel.heat.set(0, 1_300 * MICRO_DEGREE);
        vessel.receive(0, 420 * MICRO_DEGREE, Metal::Zinc, INGOT_MB);
        assert_eq!(vessel.metal.metal(), Some(Metal::Brass));
        vessel.receive(0, 270 * MICRO_DEGREE, Metal::Bismuth, INGOT_MB / 2);
        assert_eq!(vessel.metal.metal(), Some(Metal::Unknown));
        vessel.receive(0, 420 * MICRO_DEGREE, Metal::Zinc, INGOT_MB / 2);
        assert_eq!(vessel.metal.metal(), Some(Metal::BismuthBronze));
        assert_eq!(vessel.metal.amount(), 5 * INGOT_MB);
    }

    /// O ferro forjado nao tem estado liquido proprio nesta era.
    #[test]
    fn wrought_iron_melts_into_cast_iron() {
        let mut vessel = Vessel::default();
        for item in [RAW_BLOOM, WROUGHT_INGOT, "frg:wrought_iron_axe_head", IRON_INGOT] {
            let melted = piece(item).unwrap();
            vessel.receive(0, melted.metal.melting_point(), melted.metal, melted.metal_mb);
        }
        assert_eq!(vessel.metal, Alloy::of(Metal::CastIron, 4 * INGOT_MB));
        let mut mold = Mold::default();
        vessel.heat.set(0, 1_600 * MICRO_DEGREE);
        assert!(vessel.pour(0, &mut mold));
        assert_eq!(mold.content, Some((Metal::CastIron, 1)));
    }

    /// Cada argila tem a propria sorte, e o vaso inteiro assa de uma vez.
    #[test]
    fn kaolin_bakes_into_powder_one_by_one() {
        let clay = load_by_item(KAOLIN_CLAY).unwrap();
        let powder = load_by_item(KAOLINITE_POWDER).unwrap();
        let mut vessel = Vessel::default();
        assert_eq!(vessel.insert(0, clay, 40), 40);
        vessel.heat.set(0, 499 * MICRO_DEGREE);
        vessel.warm(0, 499 * MICRO_DEGREE, &mut never);
        assert_eq!(vessel.ores, [(clay, 16), (clay, 16), (clay, 8)]);
        let mut tries = 0;
        let mut luck = |chance| {
            assert_eq!(chance, 20);
            tries += 1;
            tries <= 20 && tries % 5 == 0
        };
        vessel.heat.set(0, 500 * MICRO_DEGREE);
        vessel.warm(0, 500 * MICRO_DEGREE, &mut luck);
        // A terceira pilha nao deu nada e some.
        assert_eq!((tries, &vessel.ores[..]), (40, &[(powder, 3), (powder, 1)][..]));
        assert_eq!((vessel.metal.amount(), vessel.is_too_hot(0)), (0, true));
        assert_eq!(vessel.take(100_000), Some((powder, 1)));
    }

    #[test]
    fn a_molten_mold_drips_until_it_is_empty() {
        let mut mold = Mold { content: Some((COPPER, 2)), ..Mold::default() };
        mold.heat.set(0, MELTS - 1);
        assert_eq!(mold.molten(0), None);
        mold.heat.set(0, MELTS);
        assert_eq!(mold.molten(0), Some(COPPER));
        mold.drip(0);
        assert_eq!((mold.amount(), mold.temperature(0)), (1, MELTS));
        mold.drip(0);
        assert_eq!((mold.content, mold.molten(0)), (None, None));
    }

    #[test]
    fn every_piece_and_load_has_its_own_name() {
        let names: Vec<_> =
            pieces().map(|piece| piece.item).chain(LOADS.iter().map(|load| load.item)).collect();
        let unique: std::collections::BTreeSet<_> = names.iter().collect();
        assert_eq!(unique.len(), names.len());
        // Cada metal tem ao menos um lingote. O redstone derretido so vira liga.
        for metal in Metal::ALL.into_iter().filter(|metal| *metal != Metal::Redstone) {
            let has_ingot = pieces().any(|piece| {
                piece.metal == metal && piece.metal_mb == INGOT_MB && piece.item.ends_with("_ingot")
            });
            assert!(has_ingot, "{metal:?}");
        }
    }

    /// O bloco da um lingote de niquel com quatro minerios normais, ou tres ricos.
    #[test]
    fn raw_ore_gives_more_metal_than_the_small_one() {
        for ore in ["garnierite", "native_gold", "native_silver", "cassiterite"] {
            let melts = ["small", "poor", "normal", "rich"].map(|grade| {
                match load_by_item(&format!("frg:{grade}_{ore}")).unwrap().turns {
                    Turns::Melts(metal, metal_mb) => (metal, metal_mb),
                    other => panic!("{other:?}"),
                }
            });
            assert_eq!(melts.map(|(_, metal_mb)| metal_mb), [16, 24, 36, 48], "{ore}");
            assert!(melts.iter().all(|(metal, _)| *metal == melts[0].0), "{ore}");
        }
    }

    /// `calcAmountOfMetalProcessed`, do pack: o impar mais perto, um a menos que o arredondado.
    #[test]
    fn poor_minerals_give_only_their_share_of_metal() {
        for (ore, percent) in [("cobaltite", 85.0), ("mica", 40.0)] {
            for (grade, base) in [("poor", 24.0), ("normal", 36.0), ("rich", 48.0)] {
                let share = base * percent / 100.0_f64;
                let expected = if share % 2.0 == 0.0 { share } else { share.round() - 1.0 };
                let load = load_by_item(&format!("frg:{grade}_{ore}")).unwrap();
                let Turns::Melts(_, metal_mb) = load.turns else { panic!("{grade} {ore}") };
                assert_eq!(f64::from(metal_mb), expected, "{grade} {ore}");
            }
        }
    }

    /// O carvao chega a 1350 graus, e o niquel derrete a 1453: so com o fole.
    #[test]
    fn nickel_melts_only_in_a_blown_forge() {
        let ore = load_by_item("frg:rich_garnierite").unwrap();
        for blown in [false, true] {
            let mut forge = CharcoalForge::from_pile();
            while forge.add_fuel(CharcoalForge::fuels()[0]) {}
            let mut vessel = Vessel::default();
            vessel.insert(0, ore, 3);
            for tick in 1..8_000 {
                if blown && tick % 60 == 0 {
                    forge.blow(200);
                }
                forge.tick(false);
                vessel.warm(tick, from_device(forge.temperature), &mut never);
            }
            let molten = if blown { INGOT_MB } else { 0 };
            assert_eq!(vessel.metal.amount(), molten);
            assert!(!blown || vessel.metal.metal() == Some(Metal::Nickel));
        }
    }

    #[test]
    fn a_mold_never_mixes_metals() {
        let mut mold = Mold::default();
        let mut vessel = with(COPPER, 10);
        vessel.heat.set(0, 1_300 * MICRO_DEGREE);
        assert!(vessel.pour(0, &mut mold));
        let mut other = with(Metal::BismuthBronze, 10);
        other.heat.set(0, 1_300 * MICRO_DEGREE);
        assert!(!other.pour(0, &mut mold));
        assert_eq!((mold.content, other.metal.amount()), (Some((COPPER, 1)), 10));
    }

    #[test]
    fn a_cold_vessel_gives_the_last_ore_back() {
        let mut vessel = mixed([6, 2, 0]);
        assert_eq!(vessel.take(0), Some((LOADS[1], 2)));
        vessel.heat.set(0, 100 * MICRO_DEGREE);
        assert_eq!((vessel.take(0), vessel.ores.len()), (None, 1));
        assert_eq!(vessel.take(100_000), Some((LOADS[0], 6)));
        assert_eq!(vessel.take(100_000), None);
        assert_eq!(with(COPPER, 5).take(0), None);
    }

    /// Cada metal tem lingote; so os de ferramenta tem cabecas. E tudo o que sai de um molde pesa
    /// o que entrou nele.
    #[test]
    fn every_cast_is_a_piece_of_the_same_metal() {
        for metal in Metal::ALL {
            // Os de alto carbono derretem, mas o pack nao os deixa ir ao molde. O redstone nao tem
            // lingote.
            let raw = matches!(
                metal,
                Metal::HighCarbonSteel
                    | Metal::HighCarbonBlackSteel
                    | Metal::HighCarbonRedSteel
                    | Metal::HighCarbonBlueSteel
                    | Metal::Redstone
            );
            let is_cast = metal.molten() == metal && !raw;
            assert_eq!(Cast::of(INGOT_MOLD, metal).is_some(), is_cast, "{metal:?}");
        }
        let soft = [COPPER, Metal::BismuthBronze, Metal::Bronze, Metal::BlackBronze];
        for mold in HEAD_MOLDS {
            for metal in Metal::ALL {
                let is_cast = Cast::of(mold, metal).is_some();
                assert_eq!(is_cast, soft.contains(&metal), "{mold} {metal:?}");
            }
        }
        for cast in casts() {
            let made = piece(cast.result).unwrap();
            assert_eq!((made.metal, made.metal_mb), (cast.metal, INGOT_MB), "{}", cast.result);
        }
    }
}
