//! Do minerio a peca fundida: vaso pequeno, moldes e o que derrete em que.
//!
//! Referencia de comportamento: `VesselItem`, `MoldItem` e `MoldLikeAlloyContainer` do
//! TerraFirmaCraft embutido no TerraFirmaGreg Core 0.9.38, com os volumes do TerraFirmaGreg
//! (`defaultconfigs/tfc-server.toml:170,530-595`). Implementacao propria.
//!
//! Ainda fora desta etapa: os minerios pobre, normal e rico, cuja capacidade termica no
//! TerraFirmaGreg nao pode ser resolvida so lendo o codigo.

use super::item_heat::{Capacity, ItemHeat, MICRO_DEGREE, MicroC};
use super::metal::{Alloy, Metal};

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

/// No que o conteudo vira ao esquentar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turns {
    /// Derrete neste metal, com tantos mB.
    Melts(Metal, i32),
    /// Vira outro item a partir desta temperatura, em tantas de cada cem vezes. Nas outras, some.
    Bakes(MicroC, &'static str, i32),
    Stays,
}

const fn small(item: &'static str, metal: Metal, capacity: Capacity) -> Load {
    Load { item, capacity, turns: Turns::Melts(metal, 16) }
}

pub const KAOLIN_CLAY: &str = "tfg:kaolin_clay";
pub const KAOLINITE_POWDER: &str = "tfg:kaolinite_powder";
const COKE_CLAY: &str = "tfg:compressed_coke_clay";
const COKE_BRICK: &str = "tfg:coke_oven_brick";

pub const LOADS: [Load; 10] = [
    small("tfg:small_native_copper", Metal::Copper, 1_143_000),
    small("tfg:small_bismuthinite", Metal::Bismuth, 2_857_000),
    small("tfg:small_sphalerite", Metal::Zinc, 1_905_000),
    small("tfg:small_hematite", Metal::CastIron, 1_143_000),
    small("tfg:small_limonite", Metal::CastIron, 1_143_000),
    small("tfg:small_magnetite", Metal::CastIron, 1_143_000),
    Load {
        item: KAOLIN_CLAY,
        capacity: 2_000_000,
        turns: Turns::Bakes(500 * MICRO_DEGREE, KAOLINITE_POWDER, 20),
    },
    // O po nao guarda calor: na referencia ele nem tem capacidade termica.
    Load { item: KAOLINITE_POWDER, capacity: 0, turns: Turns::Stays },
    // No pack, a argila de coque queima em qualquer fogo que chegue la, e nao so no forno de cova.
    Load {
        item: COKE_CLAY,
        capacity: 124_200,
        turns: Turns::Bakes(1_399 * MICRO_DEGREE, COKE_BRICK, 100),
    },
    Load { item: COKE_BRICK, capacity: 0, turns: Turns::Stays },
];

pub fn load_by_item(item: &str) -> Option<Load> {
    LOADS.into_iter().find(|load| load.item == item)
}

const INGOT_MOLD: &str = "tfg:ceramic_ingot_mold";
const PICKAXE_HEAD_MOLD: &str = "tfg:ceramic_pickaxe_head_mold";
const AXE_HEAD_MOLD: &str = "tfg:ceramic_axe_head_mold";
const SHOVEL_HEAD_MOLD: &str = "tfg:ceramic_shovel_head_mold";
const HOE_HEAD_MOLD: &str = "tfg:ceramic_hoe_head_mold";

/// Moldes queimados. Todos levam um lingote de metal.
pub const MOLDS: [&str; 5] =
    [INGOT_MOLD, PICKAXE_HEAD_MOLD, AXE_HEAD_MOLD, SHOVEL_HEAD_MOLD, HOE_HEAD_MOLD];

/// Um metal em um molde e o que sai dele.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cast {
    pub mold: &'static str,
    pub metal: Metal,
    pub result: &'static str,
}

const fn cast(mold: &'static str, metal: Metal, result: &'static str) -> Cast {
    Cast { mold, metal, result }
}

/// O molde de lingote leva quase qualquer metal, menos o aco de alto carbono; os de cabeca, so os
/// que servem de ferramenta.
pub const CASTS: [Cast; 17] = [
    cast(INGOT_MOLD, Metal::Copper, COPPER_INGOT),
    cast(INGOT_MOLD, Metal::Bismuth, "tfg:bismuth_ingot"),
    cast(INGOT_MOLD, Metal::Zinc, "tfg:zinc_ingot"),
    cast(INGOT_MOLD, Metal::Brass, "tfg:brass_ingot"),
    cast(INGOT_MOLD, Metal::BismuthBronze, BRONZE_INGOT),
    cast(INGOT_MOLD, Metal::CastIron, IRON_INGOT),
    cast(INGOT_MOLD, Metal::PigIron, PIG_IRON_INGOT),
    cast(INGOT_MOLD, Metal::Steel, STEEL_INGOT),
    cast(INGOT_MOLD, Metal::Unknown, "tfg:unknown_metal_ingot"),
    cast(PICKAXE_HEAD_MOLD, Metal::Copper, "tfg:copper_pickaxe_head"),
    cast(PICKAXE_HEAD_MOLD, Metal::BismuthBronze, "tfg:bismuth_bronze_pickaxe_head"),
    cast(AXE_HEAD_MOLD, Metal::Copper, "tfg:copper_axe_head"),
    cast(AXE_HEAD_MOLD, Metal::BismuthBronze, "tfg:bismuth_bronze_axe_head"),
    cast(SHOVEL_HEAD_MOLD, Metal::Copper, "tfg:copper_shovel_head"),
    cast(SHOVEL_HEAD_MOLD, Metal::BismuthBronze, "tfg:bismuth_bronze_shovel_head"),
    cast(HOE_HEAD_MOLD, Metal::Copper, "tfg:copper_hoe_head"),
    cast(HOE_HEAD_MOLD, Metal::BismuthBronze, "tfg:bismuth_bronze_hoe_head"),
];

/// O lingote e o do jogo base: e o mesmo que o GregTech usa para o cobre.
pub const COPPER_INGOT: &str = "minecraft:copper_ingot";
pub const COPPER_DOUBLE_INGOT: &str = "tfg:copper_double_ingot";
pub const COPPER_PLATE: &str = "tfg:copper_plate";
pub const COPPER_ROD: &str = "tfg:copper_rod";
pub const SMALL_SPRING: &str = "tfg:copper_small_spring";
pub const SCREWDRIVER_TIP: &str = "tfg:copper_screwdriver_tip";
pub const WIRE_CUTTER_HEAD: &str = "tfg:copper_wire_cutter_head";
pub const WRENCH_HEAD: &str = "tfg:copper_wrench_head";
pub const SAW_BLADE: &str = "tfg:copper_saw_blade";
pub const COPPER_BOLT: &str = "tfg:copper_bolt";
pub const BRONZE_INGOT: &str = "tfg:bismuth_bronze_ingot";
pub const BRONZE_DOUBLE_INGOT: &str = "tfg:bismuth_bronze_double_ingot";
pub const BRONZE_PLATE: &str = "tfg:bismuth_bronze_plate";
pub const BRONZE_DOUBLE_PLATE: &str = "tfg:bismuth_bronze_double_plate";
/// De ferro fundido, como no GregTech.
pub const IRON_INGOT: &str = "minecraft:iron_ingot";
pub const RAW_BLOOM: &str = "tfg:raw_iron_bloom";
pub const REFINED_BLOOM: &str = "tfg:refined_iron_bloom";
pub const WROUGHT_INGOT: &str = "tfg:wrought_iron_ingot";
pub const WROUGHT_DOUBLE_INGOT: &str = "tfg:wrought_iron_double_ingot";
pub const WROUGHT_PLATE: &str = "tfg:wrought_iron_plate";
pub const WROUGHT_DOUBLE_PLATE: &str = "tfg:wrought_iron_double_plate";
pub const COPPER_DOUBLE_PLATE: &str = "tfg:copper_double_plate";
pub const PIG_IRON_INGOT: &str = "tfg:pig_iron_ingot";
pub const HIGH_CARBON_INGOT: &str = "tfg:high_carbon_steel_ingot";
pub const STEEL_INGOT: &str = "tfg:steel_ingot";
pub const STEEL_DOUBLE_INGOT: &str = "tfg:steel_double_ingot";
pub const STEEL_PLATE: &str = "tfg:steel_plate";
pub const STEEL_DOUBLE_PLATE: &str = "tfg:steel_double_plate";

const COPPER_TUYERE: &str = "tfg:copper_tuyere";
const BRONZE_TUYERE: &str = "tfg:bismuth_bronze_tuyere";
const WROUGHT_TUYERE: &str = "tfg:wrought_iron_tuyere";
const STEEL_TUYERE: &str = "tfg:steel_tuyere";
/// Por onde o ar do fole entra no alto-forno.
pub const TUYERES: [&str; 4] = [COPPER_TUYERE, BRONZE_TUYERE, WROUGHT_TUYERE, STEEL_TUYERE];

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

const fn double(item: &'static str, metal: Metal) -> Piece {
    Piece { item, metal, capacity: 2_875_000, metal_mb: 2 * INGOT_MB }
}

const fn plate(item: &'static str, metal: Metal) -> Piece {
    Piece { item, metal, capacity: 2_875_000, metal_mb: INGOT_MB }
}

const fn double_plate(item: &'static str, metal: Metal) -> Piece {
    Piece { item, metal, capacity: 5_750_000, metal_mb: 2 * INGOT_MB }
}

const fn tuyere(item: &'static str, metal: Metal) -> Piece {
    Piece { item, metal, capacity: 11_429_000, metal_mb: 2 * INGOT_MB }
}

/// Uma lupa. Forja, solda e derrete como o ferro que ela da.
const fn bloom(item: &'static str) -> Piece {
    Piece { capacity: 2_857_000, ..ingot(item, Metal::WroughtIron) }
}

/// Capacidades de `kubejs/server_scripts/gregtech/data.js` do TerraFirmaGreg. Para o lingote ha
/// duas definicoes no pack, e a leitura do codigo nao diz qual vence: vale a do proprio pack. O
/// lingote de metal desconhecido, o de ferro-gusa, o de alto carbono e as ventaneiras so tem a do
/// TerraFirmaCraft.
pub const PIECES: [Piece; 52] = [
    ingot(COPPER_INGOT, Metal::Copper),
    double(COPPER_DOUBLE_INGOT, Metal::Copper),
    plate(COPPER_PLATE, Metal::Copper),
    ingot("tfg:copper_pickaxe_head", Metal::Copper),
    ingot("tfg:copper_axe_head", Metal::Copper),
    ingot("tfg:copper_shovel_head", Metal::Copper),
    ingot("tfg:copper_hoe_head", Metal::Copper),
    Piece { item: COPPER_ROD, metal: Metal::Copper, capacity: 567_000, metal_mb: INGOT_MB / 2 },
    Piece { item: SMALL_SPRING, metal: Metal::Copper, capacity: 567_000, metal_mb: INGOT_MB / 4 },
    ingot(SCREWDRIVER_TIP, Metal::Copper),
    Piece { metal_mb: 2 * INGOT_MB, ..ingot(WIRE_CUTTER_HEAD, Metal::Copper) },
    Piece { metal_mb: 2 * INGOT_MB, ..ingot(WRENCH_HEAD, Metal::Copper) },
    ingot(SAW_BLADE, Metal::Copper),
    Piece { item: COPPER_BOLT, metal: Metal::Copper, capacity: 245_000, metal_mb: INGOT_MB / 8 },
    ingot("tfg:bismuth_ingot", Metal::Bismuth),
    ingot("tfg:zinc_ingot", Metal::Zinc),
    ingot("tfg:brass_ingot", Metal::Brass),
    Piece { capacity: 2_000_000, ..ingot("tfg:unknown_metal_ingot", Metal::Unknown) },
    ingot(BRONZE_INGOT, Metal::BismuthBronze),
    double(BRONZE_DOUBLE_INGOT, Metal::BismuthBronze),
    plate(BRONZE_PLATE, Metal::BismuthBronze),
    double_plate(BRONZE_DOUBLE_PLATE, Metal::BismuthBronze),
    ingot("tfg:bismuth_bronze_pickaxe_head", Metal::BismuthBronze),
    ingot("tfg:bismuth_bronze_axe_head", Metal::BismuthBronze),
    ingot("tfg:bismuth_bronze_shovel_head", Metal::BismuthBronze),
    ingot("tfg:bismuth_bronze_hoe_head", Metal::BismuthBronze),
    ingot(IRON_INGOT, Metal::CastIron),
    bloom(RAW_BLOOM),
    bloom(REFINED_BLOOM),
    ingot(WROUGHT_INGOT, Metal::WroughtIron),
    double(WROUGHT_DOUBLE_INGOT, Metal::WroughtIron),
    plate(WROUGHT_PLATE, Metal::WroughtIron),
    ingot("tfg:wrought_iron_pickaxe_head", Metal::WroughtIron),
    ingot("tfg:wrought_iron_axe_head", Metal::WroughtIron),
    ingot("tfg:wrought_iron_shovel_head", Metal::WroughtIron),
    ingot("tfg:wrought_iron_hoe_head", Metal::WroughtIron),
    double_plate(COPPER_DOUBLE_PLATE, Metal::Copper),
    double_plate(WROUGHT_DOUBLE_PLATE, Metal::WroughtIron),
    tuyere(COPPER_TUYERE, Metal::Copper),
    tuyere(BRONZE_TUYERE, Metal::BismuthBronze),
    tuyere(WROUGHT_TUYERE, Metal::WroughtIron),
    tuyere(STEEL_TUYERE, Metal::Steel),
    Piece { capacity: 2_857_000, ..ingot(PIG_IRON_INGOT, Metal::PigIron) },
    Piece { capacity: 2_857_000, ..ingot(HIGH_CARBON_INGOT, Metal::HighCarbonSteel) },
    ingot(STEEL_INGOT, Metal::Steel),
    double(STEEL_DOUBLE_INGOT, Metal::Steel),
    plate(STEEL_PLATE, Metal::Steel),
    double_plate(STEEL_DOUBLE_PLATE, Metal::Steel),
    ingot("tfg:steel_pickaxe_head", Metal::Steel),
    ingot("tfg:steel_axe_head", Metal::Steel),
    ingot("tfg:steel_shovel_head", Metal::Steel),
    ingot("tfg:steel_hoe_head", Metal::Steel),
];

pub fn piece(item: &str) -> Option<Piece> {
    PIECES.into_iter().find(|piece| piece.item == item)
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
                Turns::Bakes(at, into, chance) if at <= temperature => {
                    let baked = (0..count).filter(|_| luck(chance)).count() as i32;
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
        CASTS.into_iter().find(|cast| cast.mold == mold && cast.metal == metal)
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
        for item in [RAW_BLOOM, WROUGHT_INGOT, "tfg:wrought_iron_axe_head", IRON_INGOT] {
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
            // O aco de alto carbono derrete, mas o pack nao o deixa ir ao molde.
            let casts = metal.molten() == metal && metal != Metal::HighCarbonSteel;
            assert_eq!(Cast::of(INGOT_MOLD, metal).is_some(), casts, "{metal:?}");
        }
        for mold in MOLDS {
            for metal in [COPPER, Metal::BismuthBronze] {
                assert!(Cast::of(mold, metal).is_some(), "{mold} {metal:?}");
            }
        }
        for metal in [Metal::Zinc, Metal::CastIron] {
            assert_eq!(Cast::of(AXE_HEAD_MOLD, metal), None);
        }
        for cast in CASTS {
            let made = piece(cast.result).unwrap();
            assert_eq!((made.metal, made.metal_mb), (cast.metal, INGOT_MB), "{}", cast.result);
        }
    }
}
