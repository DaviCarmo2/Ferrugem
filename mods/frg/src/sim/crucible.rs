// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! O cadinho: junta metais derretidos sobre a forja e enche moldes.
//!
//! Referencia de comportamento: `CrucibleBlockEntity` do TerraFirmaCraft embutido no
//! TerraFirmaGreg Core 0.9.38, com o volume do TerraFirmaGreg. Numeros e fontes em
//! `docs/reference/STEEL.md`. Implementacao propria, em aritmetica inteira.

use super::casting::Mold;
use super::heat::{DEGREE, MilliC};
use super::item_heat::{Capacity, ItemHeat, from_device};
use super::metal::{Alloy, Metal};

/// Trinta e dois lingotes.
pub const CRUCIBLE_MB: i32 = 4_608;
/// Um molde ou vaso posto na entrada escorre 1 mB a cada tantos ticks.
const DRIP_TICKS: i32 = 4;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Crucible {
    pub temperature: MilliC,
    pub metal: Alloy,
    /// Ticks ate a proxima gota de um molde ou vaso da entrada.
    pub wait: i32,
}

impl Crucible {
    /// Um tick sobre um fogo a `source`, ou zero sem fogo. Toma a temperatura dele se for maior, e
    /// senao perde um grau.
    pub fn settle(&mut self, source: MilliC) {
        self.temperature = source.max(self.temperature - DEGREE).max(0);
        self.wait = (self.wait - 1).max(0);
    }

    /// Nada dentro e frio: o tick nao muda nada.
    #[cfg(test)]
    pub fn is_idle(&self) -> bool {
        self.temperature == 0 && self.wait == 0
    }

    /// Um tick de calor em um item da entrada: `(1,5 + 0,0025 T) / capacidade`.
    pub fn warm(&self, heat: &mut ItemHeat, now: i64, capacity: Capacity) {
        let energy = 1_500_000 + i64::from(self.temperature) * 5 / 2;
        heat.warm_by(now, capacity, from_device(self.temperature), energy);
    }

    /// O metal da mistura, se estiver derretido.
    pub fn molten(&self) -> Option<Metal> {
        self.metal.metal().filter(|metal| from_device(self.temperature) >= metal.melting_point())
    }

    pub fn room(&self) -> i32 {
        (CRUCIBLE_MB - self.metal.amount()).max(0)
    }

    /// Junta o que derreteu. O que passar da capacidade se perde, como na referencia.
    pub fn melt(&mut self, metal: Metal, metal_mb: i32) {
        self.metal.add(metal.molten(), metal_mb.min(self.room()));
    }

    /// Se um molde ou vaso pode escorrer agora.
    pub fn takes_drop(&self) -> bool {
        self.wait == 0 && self.room() > 0
    }

    /// Cai 1 mB de `metal`. Quem chama confere [`Crucible::takes_drop`] e o tira de onde estava.
    pub fn drop_in(&mut self, metal: Metal) {
        self.metal.add(metal, 1);
        self.wait = DRIP_TICKS;
    }

    /// Verte 1 mB em `mold`. `false`, sem mudar nada, se nao ha metal derretido ou espaco. Se o
    /// molde leva o metal, quem sabe e [`super::casting::Cast::of`].
    pub fn pour(&mut self, now: i64, mold: &mut Mold) -> bool {
        let Some(metal) = self.molten().filter(|metal| mold.has_room_for(*metal)) else {
            return false;
        };
        mold.receive(now, metal, from_device(self.temperature));
        self.metal.remove(1);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::super::casting::{INGOT_MB, piece};
    use super::super::hearth::CharcoalForge;
    use super::super::item_heat::MICRO_DEGREE;
    use super::*;

    fn hot(degrees: i32, metal: Alloy) -> Crucible {
        Crucible { temperature: degrees * DEGREE, metal, wait: 0 }
    }

    #[test]
    fn follows_a_warmer_fire_at_once_and_cools_one_degree_a_tick() {
        let mut crucible = Crucible::default();
        crucible.settle(900 * DEGREE);
        assert_eq!(crucible.temperature, 900 * DEGREE);
        crucible.settle(0);
        assert_eq!(crucible.temperature, 899 * DEGREE);
        crucible.settle(898_500);
        assert_eq!(crucible.temperature, 898_500);
        for _ in 0..1_000 {
            crucible.settle(0);
        }
        assert!(crucible.is_idle());
    }

    /// Um lingote de cobre a 1350 graus: ganho por tick de 4,875 menos o que esfria, sobre 1,429.
    #[test]
    fn an_ingot_melts_in_the_time_the_formula_gives() {
        let crucible = hot(1_350, Alloy::default());
        let ingot = piece("minecraft:copper_ingot").unwrap();
        let mut heat = ItemHeat::default();
        let mut now = 0;
        while heat.at(now, ingot.capacity) < ingot.metal.melting_point() {
            now += 1;
            crucible.warm(&mut heat, now, ingot.capacity);
            assert!(now < 1_000);
        }
        // Cada tick soma 4,875 / 1,429 = 3,4115 graus e perde 0,5 / 1,429 = 0,3499.
        let expected = (1_080.0_f64 / (3.411_5 - 0.349_9)).ceil() as i64;
        assert!((now - expected).abs() <= 1, "{now} e nao {expected}");
        // Nunca passa da temperatura do cadinho.
        for _ in 0..1_000 {
            now += 1;
            crucible.warm(&mut heat, now, ingot.capacity);
        }
        assert_eq!(heat.at(now, ingot.capacity), 1_350 * MICRO_DEGREE);
    }

    /// Nove partes de cobre, bismuto e zinco dao bronze, e a mistura muda de nome como no vaso.
    #[test]
    fn mixes_an_alloy_and_never_overflows() {
        let mut crucible = hot(1_200, Alloy::default());
        crucible.melt(Metal::Copper, 6 * INGOT_MB);
        crucible.melt(Metal::Bismuth, 2 * INGOT_MB);
        assert_eq!(crucible.molten(), Some(Metal::Unknown));
        crucible.melt(Metal::Zinc, 2 * INGOT_MB);
        assert_eq!(crucible.molten(), Some(Metal::BismuthBronze));
        crucible.melt(Metal::BismuthBronze, 30 * INGOT_MB);
        assert_eq!((crucible.metal.amount(), crucible.room()), (CRUCIBLE_MB, 0));
        assert!(!crucible.takes_drop());
        crucible.melt(Metal::Copper, 1);
        assert_eq!(crucible.metal.amount(), CRUCIBLE_MB);
    }

    #[test]
    fn wrought_iron_melts_into_cast_iron_here_too() {
        let mut crucible = hot(1_600, Alloy::default());
        crucible.melt(Metal::WroughtIron, 10);
        assert_eq!(crucible.metal, Alloy::of(Metal::CastIron, 10));
    }

    #[test]
    fn a_drop_falls_every_four_ticks() {
        let mut crucible = hot(1_200, Alloy::default());
        let mut fallen = 0;
        for _ in 0..40 {
            crucible.settle(1_200 * DEGREE);
            if crucible.takes_drop() {
                crucible.drop_in(Metal::Copper);
                fallen += 1;
            }
        }
        assert_eq!((fallen, crucible.metal.amount()), (10, 10));
    }

    #[test]
    fn pours_a_mold_only_while_molten_and_keeps_every_mb() {
        let mut crucible = hot(1_079, Alloy::of(Metal::Copper, 200));
        let mut mold = Mold::default();
        assert!(!crucible.pour(0, &mut mold));
        crucible.temperature = 1_080 * DEGREE;
        let mut now = 0;
        while crucible.pour(now, &mut mold) {
            now += 1;
            assert_eq!(crucible.metal.amount() + mold.amount(), 200);
        }
        assert_eq!((now, mold.amount(), crucible.metal.amount()), (144, 144, 56));
        let mut other = Mold { content: Some((Metal::Zinc, 3)), ..Mold::default() };
        assert!(!crucible.pour(0, &mut other));
    }

    /// Cinco carvoes na forja derretem nove lingotes de cobre com folga.
    #[test]
    fn a_charcoal_forge_melts_a_full_load_of_copper() {
        let mut forge = CharcoalForge::from_pile();
        while forge.add_fuel(CharcoalForge::fuels()[0]) {}
        let ingot = piece("minecraft:copper_ingot").unwrap();
        let mut crucible = Crucible::default();
        let mut heats = vec![ItemHeat::default(); 9];
        let mut now = 0;
        while !heats.is_empty() {
            now += 1;
            assert!(now < 3_000, "nunca derreteu");
            forge.tick(false);
            crucible.settle(forge.temperature);
            heats.retain_mut(|heat| {
                crucible.warm(heat, now, ingot.capacity);
                let melts = heat.temperature >= ingot.metal.melting_point();
                if melts {
                    crucible.melt(ingot.metal, ingot.metal_mb);
                }
                !melts
            });
        }
        assert_eq!(crucible.metal, Alloy::of(Metal::Copper, 9 * INGOT_MB));
        assert!(!forge.fuel.is_empty());
    }
}
