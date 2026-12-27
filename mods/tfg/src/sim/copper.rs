//! Cobre, do minerio a peca fundida: vaso pequeno e moldes.
//!
//! Referencia de comportamento: `VesselItem`, `MoldItem` e `MoldLikeAlloyContainer` do
//! TerraFirmaCraft embutido no TerraFirmaGreg Core 0.9.38, com os volumes do TerraFirmaGreg
//! (`defaultconfigs/tfc-server.toml:170,530-595`). Implementacao propria.
//!
//! Ainda fora desta etapa: outros metais e ligas, e os minerios pobre, normal e rico, cuja
//! capacidade termica no TerraFirmaGreg nao pode ser resolvida so lendo o codigo.

use super::item_heat::{Capacity, ItemHeat, MICRO_DEGREE, MicroC};

pub const MELTING_POINT: MicroC = 1_080 * MICRO_DEGREE;
/// A partir daqui a peca aceita golpes na bigorna.
pub const FORGING_POINT: MicroC = 648 * MICRO_DEGREE;
/// A partir daqui duas pecas soldam.
pub const WELDING_POINT: MicroC = 864 * MICRO_DEGREE;
/// Capacidade termica de 1 mB de cobre.
const PER_MB: Capacity = 8_570;
/// Capacidade termica da ceramica vazia.
const CERAMIC: Capacity = 1_200_000;

/// Um lingote, no TerraFirmaGreg.
pub const INGOT_MB: i32 = 144;
pub const VESSEL_MB: i32 = 3_024;
pub const VESSEL_SLOTS: usize = 4;
pub const VESSEL_STACK: i32 = 16;

/// Um minerio que cabe no vaso.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ore {
    /// Item que o representa. Tambem e a chave salva no mundo.
    pub item: &'static str,
    pub capacity: Capacity,
    pub metal_mb: i32,
}

pub const ORES: [Ore; 1] =
    [Ore { item: "tfg:small_native_copper", capacity: 1_143_000, metal_mb: 16 }];

pub fn ore_by_item(item: &str) -> Option<Ore> {
    ORES.into_iter().find(|ore| ore.item == item)
}

/// Um molde queimado e o que sai dele. Todos levam um lingote de metal.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cast {
    pub mold: &'static str,
    pub result: &'static str,
}

/// O lingote e o do jogo base: e o mesmo que o GregTech usa para o cobre.
pub const CASTS: [Cast; 5] = [
    Cast { mold: "tfg:ceramic_ingot_mold", result: INGOT },
    Cast { mold: "tfg:ceramic_pickaxe_head_mold", result: "tfg:copper_pickaxe_head" },
    Cast { mold: "tfg:ceramic_axe_head_mold", result: "tfg:copper_axe_head" },
    Cast { mold: "tfg:ceramic_shovel_head_mold", result: "tfg:copper_shovel_head" },
    Cast { mold: "tfg:ceramic_hoe_head_mold", result: "tfg:copper_hoe_head" },
];

pub const INGOT: &str = "minecraft:copper_ingot";
pub const DOUBLE_INGOT: &str = "tfg:copper_double_ingot";
pub const PLATE: &str = "tfg:copper_plate";
pub const ROD: &str = "tfg:copper_rod";
pub const SMALL_SPRING: &str = "tfg:copper_small_spring";
pub const SCREWDRIVER_TIP: &str = "tfg:copper_screwdriver_tip";
pub const WIRE_CUTTER_HEAD: &str = "tfg:copper_wire_cutter_head";

/// Uma peca solida de cobre, que esquenta na forja.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    pub item: &'static str,
    pub capacity: Capacity,
    /// O que ela rende ao derreter.
    pub metal_mb: i32,
}

/// Capacidades de `kubejs/server_scripts/gregtech/data.js` do TerraFirmaGreg. Para o lingote ha
/// duas definicoes no pack, e a leitura do codigo nao diz qual vence: vale a do proprio pack.
pub const PIECES: [Piece; 11] = [
    Piece { item: INGOT, capacity: 1_429_000, metal_mb: INGOT_MB },
    Piece { item: DOUBLE_INGOT, capacity: 2_875_000, metal_mb: 2 * INGOT_MB },
    Piece { item: PLATE, capacity: 2_875_000, metal_mb: INGOT_MB },
    Piece { item: "tfg:copper_pickaxe_head", capacity: 1_429_000, metal_mb: INGOT_MB },
    Piece { item: "tfg:copper_axe_head", capacity: 1_429_000, metal_mb: INGOT_MB },
    Piece { item: "tfg:copper_shovel_head", capacity: 1_429_000, metal_mb: INGOT_MB },
    Piece { item: "tfg:copper_hoe_head", capacity: 1_429_000, metal_mb: INGOT_MB },
    Piece { item: ROD, capacity: 567_000, metal_mb: INGOT_MB / 2 },
    Piece { item: SMALL_SPRING, capacity: 567_000, metal_mb: INGOT_MB / 4 },
    Piece { item: SCREWDRIVER_TIP, capacity: 1_429_000, metal_mb: INGOT_MB },
    Piece { item: WIRE_CUTTER_HEAD, capacity: 1_429_000, metal_mb: 2 * INGOT_MB },
];

/// Vaso pequeno: guarda minerio e, quando aquecido, o metal que saiu dele.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Vessel {
    pub ores: Vec<(Ore, i32)>,
    pub metal_mb: i32,
    pub heat: ItemHeat,
}

impl Vessel {
    pub fn capacity(&self) -> Capacity {
        let count: i64 = self.ores.iter().map(|(_, count)| i64::from(*count)).sum();
        let total: i64 =
            self.ores.iter().map(|(ore, count)| ore.capacity * i64::from(*count)).sum();
        let ores = if count > 0 { total * 7 / 10 + total * 3 / (10 * count) } else { 0 };
        let metal = if self.metal_mb > 0 {
            PER_MB + PER_MB * 7 * (i64::from(self.metal_mb) - 1) / 10
        } else {
            0
        };
        CERAMIC + ores + metal
    }

    pub fn temperature(&self, now: i64) -> MicroC {
        self.heat.at(now, self.capacity())
    }

    pub fn is_molten(&self, now: i64) -> bool {
        self.metal_mb > 0 && self.temperature(now) >= MELTING_POINT
    }

    /// Quente e sem metal: so abre depois de esfriar por completo.
    pub fn is_too_hot(&self, now: i64) -> bool {
        self.metal_mb == 0 && self.temperature(now) > 0
    }

    /// Guarda ate `count` minerios e devolve quantos couberam. Quente ou com metal, nenhum.
    pub fn insert(&mut self, now: i64, ore: Ore, count: i32) -> i32 {
        if self.metal_mb > 0 || self.is_too_hot(now) {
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

    /// Um tick dentro de um aparelho. O minerio derrete ao chegar ao ponto de fusao; o que passar
    /// da capacidade do vaso se perde.
    pub fn warm(&mut self, now: i64, target: MicroC) {
        let capacity = self.capacity();
        self.heat.warm(now, capacity, target);
        if self.heat.temperature >= MELTING_POINT && !self.ores.is_empty() {
            let melted: i32 = self.ores.iter().map(|(ore, count)| ore.metal_mb * count).sum();
            self.metal_mb = (self.metal_mb + melted).min(VESSEL_MB);
            self.ores.clear();
        }
    }

    /// Recebe metal derretido de fora. O que passar da capacidade se perde, como na referencia.
    pub fn receive(&mut self, now: i64, temperature: MicroC, metal_mb: i32) {
        let added = metal_mb.min(VESSEL_MB - self.metal_mb);
        if added <= 0 {
            return;
        }
        let own = self.temperature(now);
        self.metal_mb += added;
        self.heat.set(now, own);
        self.heat.mix(now, self.capacity(), temperature, PER_MB * i64::from(added));
    }

    /// Verte 1 mB no molde. Devolve `false`, sem mudar nada, se o metal endureceu ou nao cabe.
    pub fn pour(&mut self, now: i64, mold: &mut Mold) -> bool {
        if !self.is_molten(now) || mold.metal_mb >= INGOT_MB {
            return false;
        }
        let temperature = self.temperature(now);
        let received = mold.temperature(now);
        mold.metal_mb += 1;
        mold.heat.set(now, received);
        // A referencia soma o mB ao molde antes da media, entao ele pesa duas vezes na conta.
        let capacity = mold.capacity();
        mold.heat.mix(now, capacity, temperature, PER_MB);
        self.metal_mb -= 1;
        self.heat.set(now, temperature);
        true
    }
}

/// O metal dentro de um molde. Lingote e cabecas de ferramenta levam a mesma quantidade.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mold {
    pub metal_mb: i32,
    pub heat: ItemHeat,
}

impl Mold {
    pub fn capacity(&self) -> Capacity {
        CERAMIC + PER_MB * i64::from(self.metal_mb)
    }

    pub fn temperature(&self, now: i64) -> MicroC {
        self.heat.at(now, self.capacity())
    }

    /// So desenforma cheio e solido. Nao precisa estar frio.
    pub fn is_ready(&self, now: i64) -> bool {
        self.metal_mb >= INGOT_MB && self.temperature(now) < MELTING_POINT
    }
}

#[cfg(test)]
mod tests {
    use super::super::hearth::CharcoalForge;
    use super::super::item_heat::from_device;
    use super::*;

    fn loaded(count: i32) -> Vessel {
        let mut vessel = Vessel::default();
        assert_eq!(vessel.insert(0, ORES[0], count), count);
        vessel
    }

    #[test]
    fn capacity_matches_the_reference() {
        assert_eq!(Vessel::default().capacity(), 1_200_000);
        assert_eq!(loaded(9).capacity(), 8_743_800);
        let full = Mold { metal_mb: INGOT_MB, ..Mold::default() };
        assert_eq!(full.capacity(), 2_434_080);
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
        while vessel.metal_mb == 0 {
            ticks += 1;
            assert!(ticks < 10_000, "nunca derreteu");
            forge.tick(false);
            vessel.warm(ticks, from_device(forge.temperature));
        }
        assert!((ticks - 4_722).abs() <= 1, "derreteu no tick {ticks}");
        assert_eq!(vessel.metal_mb, INGOT_MB);
        assert_eq!(5 - forge.fuel.len(), 3);
    }

    #[test]
    fn keeps_four_stacks_of_sixteen_and_returns_the_rest() {
        let mut vessel = Vessel::default();
        assert_eq!(vessel.insert(0, ORES[0], 70), 64);
        assert_eq!(vessel.insert(0, ORES[0], 1), 0);
        vessel.ores.clear();
        vessel.metal_mb = 10;
        assert_eq!(vessel.insert(0, ORES[0], 1), 0);
    }

    #[test]
    fn a_hot_vessel_takes_ore_only_after_cooling_down() {
        let mut vessel = Vessel::default();
        vessel.heat.set(0, 600 * MICRO_DEGREE);
        assert!(vessel.is_too_hot(1_439));
        assert_eq!(vessel.insert(1_439, ORES[0], 16), 0);
        assert!(!vessel.is_too_hot(1_440));
        assert_eq!(vessel.insert(1_440, ORES[0], 16), 16);
        assert_eq!(vessel.temperature(1_440), 0);
    }

    #[test]
    fn pours_one_ingot_without_creating_or_losing_metal() {
        let mut vessel = Vessel { metal_mb: 200, ..Vessel::default() };
        vessel.heat.set(0, 1_300 * MICRO_DEGREE);
        let mut mold = Mold::default();
        let mut now = 0;
        while vessel.pour(now, &mut mold) {
            now += 1;
            assert_eq!(vessel.metal_mb + mold.metal_mb, 200);
        }
        assert_eq!((now, mold.metal_mb, vessel.metal_mb), (144, 144, 56));
        assert!(mold.temperature(now) < vessel.temperature(now));
    }

    #[test]
    fn a_vessel_takes_melted_metal_up_to_its_capacity() {
        let mut vessel = Vessel { metal_mb: VESSEL_MB - 100, ..Vessel::default() };
        vessel.heat.set(0, 1_200 * MICRO_DEGREE);
        vessel.receive(0, MELTING_POINT, INGOT_MB);
        assert_eq!(vessel.metal_mb, VESSEL_MB);
        let mixed = vessel.temperature(0);
        assert!((MELTING_POINT..1_200 * MICRO_DEGREE).contains(&mixed));
        vessel.receive(0, 0, INGOT_MB);
        assert_eq!((vessel.metal_mb, vessel.temperature(0)), (VESSEL_MB, mixed));
    }

    #[test]
    fn hardened_metal_does_not_pour_and_melts_again() {
        let mut vessel = Vessel { metal_mb: 144, ..Vessel::default() };
        vessel.heat.set(0, MELTING_POINT - 1);
        let mut mold = Mold::default();
        assert!(!vessel.pour(0, &mut mold));
        assert_eq!((vessel.metal_mb, mold), (144, Mold::default()));
        vessel.heat.set(0, MELTING_POINT);
        assert!(vessel.pour(0, &mut mold));
    }

    #[test]
    fn unmolds_only_full_and_solid() {
        let mut mold = Mold { metal_mb: INGOT_MB, ..Mold::default() };
        mold.heat.set(0, 1_100 * MICRO_DEGREE);
        assert!(!mold.is_ready(0));
        assert!(mold.is_ready(200));
        mold.metal_mb -= 1;
        assert!(!mold.is_ready(200));
    }
}
