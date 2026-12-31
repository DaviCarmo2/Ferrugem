// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! Metais, ligas e o que acontece quando eles se misturam derretidos.
//!
//! Referencia de comportamento: `Metal`, `Alloy` e `AlloyRecipe` do TerraFirmaCraft embutido no
//! TerraFirmaGreg Core 0.9.38, com as temperaturas, os niveis e as proporcoes do TerraFirmaGreg.
//! Numeros e fontes em `docs/reference/BRONZE.md`, `docs/reference/IRON.md` e
//! `docs/reference/STEEL.md`. Implementacao propria, em aritmetica inteira.

use super::item_heat::{Capacity, MICRO_DEGREE, MicroC};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Metal {
    Copper,
    Bismuth,
    Zinc,
    Brass,
    BismuthBronze,
    /// O ferro que sai do minerio. Vira lingote no molde, mas nao vira ferramenta.
    CastIron,
    /// So existe solido: a bigorna o tira da lupa.
    WroughtIron,
    /// O ferro do alto-forno, com carbono demais. Tres batidas o levam ao seguinte.
    PigIron,
    HighCarbonSteel,
    Steel,
    Nickel,
    Gold,
    Silver,
    Tin,
    Bronze,
    BlackBronze,
    /// A mistura que, soldada ao ferro-gusa, da o seguinte.
    WeakSteel,
    HighCarbonBlackSteel,
    BlackSteel,
    RoseGold,
    /// A mistura que, soldada ao aco negro, da o seguinte.
    WeakRedSteel,
    HighCarbonRedSteel,
    RedSteel,
    /// Dos canos, metade ferro.
    TinAlloy,
    SterlingSilver,
    /// Como o vermelho: soldada ao aco negro, da o seguinte.
    WeakBlueSteel,
    HighCarbonBlueSteel,
    BlueSteel,
    /// Um mineral que o cadinho derrete como metal, para a liga dos fios.
    Redstone,
    RedAlloy,
    Cobalt,
    /// Da mica. So serve a liga seguinte.
    AluminiumSilicate,
    /// Dos rotores.
    CobaltBrass,
    /// Da serpentina que esquenta o forno eletrico grande.
    Cupronickel,
    /// Da carcaca do mesmo forno.
    Invar,
    /// Mistura fora de qualquer proporcao conhecida.
    Unknown,
}

struct Properties {
    /// Nome salvo no mundo e usado nos textos.
    name: &'static str,
    /// Graus em que forja, solda e derrete.
    forges: i64,
    welds: i64,
    melts: i64,
    /// Nivel da bigorna que o forja. Soldar pede um a menos.
    tier: i32,
    /// Capacidade termica de 1 mB.
    per_mb: Capacity,
}

impl Metal {
    pub const ALL: [Self; 36] = [
        Self::Copper,
        Self::Bismuth,
        Self::Zinc,
        Self::Brass,
        Self::BismuthBronze,
        Self::CastIron,
        Self::WroughtIron,
        Self::PigIron,
        Self::HighCarbonSteel,
        Self::Steel,
        Self::Nickel,
        Self::Gold,
        Self::Silver,
        Self::Tin,
        Self::Bronze,
        Self::BlackBronze,
        Self::WeakSteel,
        Self::HighCarbonBlackSteel,
        Self::BlackSteel,
        Self::RoseGold,
        Self::WeakRedSteel,
        Self::HighCarbonRedSteel,
        Self::RedSteel,
        Self::TinAlloy,
        Self::SterlingSilver,
        Self::WeakBlueSteel,
        Self::HighCarbonBlueSteel,
        Self::BlueSteel,
        Self::Redstone,
        Self::RedAlloy,
        Self::Cobalt,
        Self::AluminiumSilicate,
        Self::CobaltBrass,
        Self::Cupronickel,
        Self::Invar,
        Self::Unknown,
    ];

    fn properties(self) -> Properties {
        let of = |name, [forges, welds, melts]: [i64; 3], tier, per_mb| Properties {
            name,
            forges,
            welds,
            melts,
            tier,
            per_mb,
        };
        match self {
            Self::Copper => of("copper", [648, 864, 1_080], 1, 8_570),
            Self::Bismuth => of("bismuth", [162, 216, 270], 1, 21_430),
            Self::Zinc => of("zinc", [252, 336, 420], 1, 14_290),
            Self::Brass => of("brass", [558, 744, 930], 2, 8_570),
            Self::BismuthBronze => of("bismuth_bronze", [591, 788, 985], 2, 8_570),
            Self::CastIron => of("cast_iron", [921, 1_228, 1_535], 3, 8_570),
            Self::WroughtIron => of("wrought_iron", [921, 1_228, 1_535], 3, 8_570),
            Self::PigIron => of("pig_iron", [921, 1_228, 1_535], 3, 8_570),
            Self::HighCarbonSteel => of("high_carbon_steel", [924, 1_232, 1_540], 3, 8_570),
            Self::Steel => of("steel", [924, 1_232, 1_540], 4, 8_570),
            Self::Nickel => of("nickel", [872, 1_162, 1_453], 1, 6_250),
            Self::Gold => of("gold", [636, 848, 1_060], 1, 5_000),
            Self::Silver => of("silver", [577, 769, 961], 1, 6_250),
            Self::Tin => of("tin", [138, 184, 230], 1, 21_430),
            Self::Bronze => of("bronze", [570, 760, 950], 2, 8_570),
            Self::BlackBronze => of("black_bronze", [642, 856, 1_070], 2, 8_570),
            Self::WeakSteel => of("weak_steel", [924, 1_232, 1_540], 4, 8_570),
            Self::HighCarbonBlackSteel => {
                of("high_carbon_black_steel", [924, 1_232, 1_540], 4, 8_570)
            }
            Self::BlackSteel => of("black_steel", [891, 1_188, 1_485], 5, 8_570),
            Self::RoseGold => of("rose_gold", [576, 768, 960], 1, 8_570),
            Self::WeakRedSteel => of("weak_red_steel", [924, 1_232, 1_540], 5, 8_570),
            Self::HighCarbonRedSteel => of("high_carbon_red_steel", [924, 1_232, 1_540], 5, 8_570),
            Self::RedSteel => of("red_steel", [924, 1_232, 1_540], 6, 8_570),
            Self::TinAlloy => of("tin_alloy", [1_000, 1_100, 1_250], 3, 8_290),
            Self::SterlingSilver => of("sterling_silver", [570, 760, 950], 1, 8_570),
            Self::WeakBlueSteel => of("weak_blue_steel", [924, 1_232, 1_540], 5, 8_570),
            Self::HighCarbonBlueSteel => {
                of("high_carbon_blue_steel", [924, 1_232, 1_540], 5, 8_570)
            }
            Self::BlueSteel => of("blue_steel", [924, 1_232, 1_540], 6, 8_570),
            Self::Redstone => of("redstone", [240, 320, 460], 1, 17_290),
            Self::RedAlloy => of("red_alloy", [570, 650, 740], 2, 15_290),
            Self::Cobalt => of("cobalt", [897, 1_196, 1_495], 3, 8_570),
            Self::AluminiumSilicate => of("aluminium_silicate", [1_540, 1_540, 1_540], 1, 8_570),
            Self::CobaltBrass => of("cobalt_brass", [636, 848, 1_060], 3, 8_570),
            Self::Cupronickel => of("cupronickel", [760, 1_013, 1_266], 1, 7_410),
            Self::Invar => of("invar", [896, 1_195, 1_494], 3, 7_410),
            Self::Unknown => of("unknown", [240, 320, 400], 0, 6_000),
        }
    }

    pub fn name(self) -> &'static str {
        self.properties().name
    }

    pub fn by_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|metal| metal.name() == name)
    }

    /// A partir daqui a peca aceita golpes na bigorna.
    pub fn forging_point(self) -> MicroC {
        self.properties().forges * MICRO_DEGREE
    }

    /// A partir daqui duas pecas soldam.
    pub fn welding_point(self) -> MicroC {
        self.properties().welds * MICRO_DEGREE
    }

    pub fn melting_point(self) -> MicroC {
        self.properties().melts * MICRO_DEGREE
    }

    /// O metal que ele vira ao derreter.
    pub fn molten(self) -> Self {
        if self == Self::WroughtIron { Self::CastIron } else { self }
    }

    pub fn tier(self) -> i32 {
        self.properties().tier
    }

    /// Do que ele e feito, se for liga.
    pub fn parts(self) -> &'static [(Self, i128, i128)] {
        BLENDS.iter().find(|blend| blend.result == self).map_or(&[], |blend| blend.parts)
    }

    /// Capacidade termica de 1 mB.
    pub fn per_mb(self) -> Capacity {
        self.properties().per_mb
    }
}

/// Uma liga: cada metal e quanto da mistura ele pode ser, em porcentagem, com os limites.
struct Blend {
    result: Metal,
    parts: &'static [(Metal, i128, i128)],
}

/// O pack troca as proporcoes do bronze e do latao do TerraFirmaCraft
/// (`kubejs/server_scripts/tfc/recipes.metals.js:10-18`). Valem as dele.
const BLENDS: [Blend; 14] = [
    Blend {
        result: Metal::BismuthBronze,
        parts: &[(Metal::Copper, 50, 65), (Metal::Bismuth, 10, 20), (Metal::Zinc, 20, 30)],
    },
    Blend { result: Metal::Brass, parts: &[(Metal::Copper, 70, 80), (Metal::Zinc, 20, 30)] },
    Blend { result: Metal::Bronze, parts: &[(Metal::Copper, 70, 80), (Metal::Tin, 20, 30)] },
    Blend {
        result: Metal::BlackBronze,
        parts: &[(Metal::Copper, 50, 70), (Metal::Silver, 10, 25), (Metal::Gold, 10, 25)],
    },
    Blend {
        result: Metal::WeakSteel,
        parts: &[(Metal::Steel, 50, 70), (Metal::Nickel, 15, 25), (Metal::BlackBronze, 15, 25)],
    },
    Blend { result: Metal::RoseGold, parts: &[(Metal::Copper, 15, 30), (Metal::Gold, 70, 85)] },
    Blend {
        result: Metal::WeakRedSteel,
        parts: &[
            (Metal::BlackSteel, 50, 55),
            (Metal::Steel, 20, 25),
            (Metal::Brass, 10, 15),
            (Metal::RoseGold, 10, 15),
        ],
    },
    Blend {
        result: Metal::SterlingSilver,
        parts: &[(Metal::Copper, 20, 40), (Metal::Silver, 60, 80)],
    },
    Blend {
        result: Metal::WeakBlueSteel,
        parts: &[
            (Metal::BlackSteel, 50, 55),
            (Metal::Steel, 20, 25),
            (Metal::BismuthBronze, 10, 15),
            (Metal::SterlingSilver, 10, 15),
        ],
    },
    Blend { result: Metal::RedAlloy, parts: &[(Metal::Redstone, 75, 85), (Metal::Copper, 15, 25)] },
    Blend { result: Metal::TinAlloy, parts: &[(Metal::Tin, 45, 55), (Metal::CastIron, 45, 55)] },
    Blend {
        result: Metal::CobaltBrass,
        parts: &[(Metal::Brass, 74, 81), (Metal::Cobalt, 8, 14), (Metal::AluminiumSilicate, 8, 14)],
    },
    Blend {
        result: Metal::Cupronickel,
        parts: &[(Metal::Copper, 45, 55), (Metal::Nickel, 45, 55)],
    },
    Blend { result: Metal::Invar, parts: &[(Metal::Nickel, 30, 40), (Metal::CastIron, 60, 70)] },
];

/// Um milionesimo de mB, a unidade das partes de uma mistura.
const MICRO_MB: i64 = 1_000_000;

/// Metal derretido junto. Guarda quanto entrou de cada um; o nome da mistura sai da proporcao.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Alloy {
    /// Em ordem de metal, sem repetir. So a proporcao conta: verter nao mexe nela, e por isso
    /// nao acumula arredondamento.
    parts: Vec<(Metal, i64)>,
    amount: i32,
}

impl Alloy {
    pub fn of(metal: Metal, amount: i32) -> Self {
        let mut alloy = Self::default();
        alloy.add(metal, amount);
        alloy
    }

    /// Refaz uma mistura salva. Dados estragados nunca criam metal.
    pub fn restore(parts: impl IntoIterator<Item = (Metal, i64)>, amount: i32) -> Self {
        let mut alloy = Self { parts: Vec::new(), amount };
        for (metal, weight) in parts {
            if (1..=i64::from(i32::MAX) * MICRO_MB).contains(&weight) {
                alloy.put(metal, weight);
            }
        }
        if alloy.parts.is_empty() || amount <= 0 { Self::default() } else { alloy }
    }

    pub fn amount(&self) -> i32 {
        self.amount
    }

    pub fn parts(&self) -> &[(Metal, i64)] {
        &self.parts
    }

    fn put(&mut self, metal: Metal, weight: i64) {
        match self.parts.binary_search_by_key(&metal, |(kept, _)| *kept) {
            Ok(at) => self.parts[at].1 += weight,
            Err(at) => self.parts.insert(at, (metal, weight)),
        }
    }

    fn weight(&self) -> i128 {
        self.parts.iter().map(|(_, weight)| i128::from(*weight)).sum()
    }

    pub fn add(&mut self, metal: Metal, amount: i32) {
        if amount <= 0 {
            return;
        }
        // Volta as partes a micro mB do que ainda ha, para o novo metal pesar o que deve.
        let (held, weight) = (i128::from(self.amount) * i128::from(MICRO_MB), self.weight());
        for (_, part) in &mut self.parts {
            *part = i64::try_from(i128::from(*part) * held / weight).unwrap_or(i64::MAX);
        }
        self.put(metal, i64::from(amount) * MICRO_MB);
        self.amount += amount;
    }

    /// Tira parte da mistura, na mesma proporcao dela.
    pub fn remove(&mut self, amount: i32) {
        self.amount -= amount.max(0);
        if self.amount <= 0 {
            *self = Self::default();
        }
    }

    /// O metal que a mistura e agora. `None` quando nao ha nada.
    pub fn metal(&self) -> Option<Metal> {
        match self.parts[..] {
            [] => None,
            [(metal, _)] => Some(metal),
            _ => {
                let blend = BLENDS.iter().find(|blend| self.is(blend));
                Some(blend.map_or(Metal::Unknown, |blend| blend.result))
            }
        }
    }

    /// Se as proporcoes cabem na liga. O que ja e a propria liga nao entra na conta: juntar
    /// bronze pronto a mais ingredientes de bronze continua dando bronze.
    fn is(&self, blend: &Blend) -> bool {
        let others = || self.parts.iter().filter(|(metal, _)| *metal != blend.result);
        let whole: i128 = others().map(|(_, weight)| i128::from(*weight)).sum();
        others().count() == blend.parts.len()
            && blend.parts.iter().all(|(metal, least, most)| {
                // Folga de 1 micro mB, a do arredondamento de `add`.
                others().find(|(held, _)| held == metal).is_some_and(|(_, weight)| {
                    let share = i128::from(*weight) * 100;
                    share + 100 >= least * whole && share - 100 <= most * whole
                })
            })
    }
}

#[cfg(test)]
mod tests {
    use super::Metal::*;
    use super::*;

    fn mix(parts: &[(Metal, i32)]) -> Alloy {
        let mut alloy = Alloy::default();
        for (metal, amount) in parts {
            alloy.add(*metal, *amount);
        }
        alloy
    }

    fn made(parts: &[(Metal, i32)]) -> Metal {
        mix(parts).metal().unwrap()
    }

    #[test]
    fn a_single_metal_keeps_its_name_and_nothing_is_no_metal() {
        assert_eq!(Alloy::default().metal(), None);
        for metal in Metal::ALL {
            assert_eq!(Alloy::of(metal, 16).metal(), Some(metal));
            assert_eq!(Metal::by_name(metal.name()), Some(metal));
        }
        assert_eq!(Metal::by_name("nada"), None);
    }

    #[test]
    fn bismuth_bronze_takes_the_proportions_of_the_reference() {
        assert_eq!(made(&[(Copper, 60), (Zinc, 25), (Bismuth, 15)]), BismuthBronze);
        // Os limites valem: 50 a 65 de cobre, 20 a 30 de zinco e 10 a 20 de bismuto.
        for (copper, zinc, bismuth) in [(50, 30, 20), (65, 25, 10), (60, 30, 10), (60, 20, 20)] {
            let parts = [(Copper, copper), (Zinc, zinc), (Bismuth, bismuth)];
            assert_eq!(made(&parts), BismuthBronze, "{parts:?}");
        }
        for (copper, zinc, bismuth) in
            [(49, 31, 20), (66, 24, 10), (62, 19, 19), (55, 31, 14), (64, 27, 9), (54, 25, 21)]
        {
            let parts = [(Copper, copper), (Zinc, zinc), (Bismuth, bismuth)];
            assert_eq!(made(&parts), Unknown, "{parts:?}");
        }
    }

    /// Os limites valem, e um ponto fora deles nao.
    #[test]
    fn the_other_alloys_take_the_proportions_of_the_reference() {
        let parts = |metals: &[Metal], shares: &[i32]| -> Vec<_> {
            metals.iter().copied().zip(shares.iter().copied()).collect()
        };
        for (metals, result, inside, outside) in [
            (
                &[Copper, Tin][..],
                Bronze,
                &[&[70, 30][..], &[75, 25], &[80, 20]][..],
                &[&[69, 31][..], &[81, 19], &[90, 10]][..],
            ),
            (
                &[Copper, Silver, Gold],
                BlackBronze,
                &[&[50, 25, 25], &[70, 10, 20], &[70, 20, 10], &[60, 20, 20]],
                &[&[71, 10, 19], &[49, 25, 26], &[65, 9, 26], &[70, 21, 9]],
            ),
            (
                &[Steel, Nickel, BlackBronze],
                WeakSteel,
                &[&[50, 25, 25], &[70, 15, 15], &[60, 20, 20]],
                &[&[71, 15, 14], &[49, 25, 26], &[60, 14, 26], &[60, 26, 14]],
            ),
            (&[Copper, Gold], RoseGold, &[&[15, 85], &[30, 70]], &[&[14, 86], &[31, 69]]),
            (
                &[BlackSteel, Steel, Brass, RoseGold],
                WeakRedSteel,
                &[&[50, 25, 12, 13], &[55, 20, 15, 10], &[50, 20, 15, 15], &[55, 25, 10, 10]],
                &[&[49, 25, 13, 13], &[56, 20, 12, 12], &[55, 19, 13, 13], &[55, 26, 10, 9]],
            ),
            (
                &[Copper, Silver],
                SterlingSilver,
                &[&[20, 80], &[30, 70], &[40, 60]],
                &[&[19, 81], &[41, 59]],
            ),
            (
                &[BlackSteel, Steel, BismuthBronze, SterlingSilver],
                WeakBlueSteel,
                &[&[50, 25, 12, 13], &[55, 20, 15, 10], &[55, 25, 10, 10]],
                &[&[49, 25, 13, 13], &[56, 20, 12, 12], &[55, 26, 10, 9]],
            ),
            (&[Redstone, Copper], RedAlloy, &[&[75, 25], &[85, 15]], &[&[74, 26], &[86, 14]]),
            (
                &[Tin, CastIron],
                TinAlloy,
                &[&[45, 55], &[50, 50], &[55, 45]],
                &[&[44, 56], &[56, 44]],
            ),
        ] {
            for shares in inside {
                assert_eq!(made(&parts(metals, shares)), result, "{shares:?}");
            }
            for shares in outside {
                assert_eq!(made(&parts(metals, shares)), Unknown, "{result:?} {shares:?}");
            }
        }
    }

    /// O bronze negro se faz ali mesmo, mas o que ele e feito fica: a mistura nao vira aco fraco
    /// com o cobre, a prata e o ouro soltos.
    #[test]
    fn weak_steel_wants_the_black_bronze_already_made() {
        let loose = [(Copper, 12), (Silver, 4), (Gold, 4)];
        assert_eq!(made(&loose), BlackBronze);
        assert_eq!(made(&[&loose[..], &[(Steel, 60), (Nickel, 20)]].concat()), Unknown);
        assert_eq!(made(&[(BlackBronze, 20), (Steel, 60), (Nickel, 20)]), WeakSteel);
    }

    #[test]
    fn every_ingredient_is_needed_and_no_other_is_allowed() {
        assert_eq!(made(&[(Copper, 75), (Zinc, 25)]), Brass);
        assert_eq!(made(&[(Copper, 60), (Zinc, 40)]), Unknown);
        assert_eq!(made(&[(Copper, 80), (Bismuth, 20)]), Unknown);
        assert_eq!(made(&[(Copper, 6_000), (Zinc, 2_500), (Bismuth, 1_500), (Brass, 1)]), Unknown);
    }

    #[test]
    fn a_finished_alloy_takes_more_of_its_own_ingredients() {
        assert_eq!(
            made(&[(BismuthBronze, 144), (Copper, 60), (Zinc, 25), (Bismuth, 15)]),
            BismuthBronze
        );
        assert_eq!(made(&[(BismuthBronze, 144), (Copper, 1)]), Unknown);
    }

    /// Dez pepitas e a menor quantidade de minerio pequeno que da bronze de bismuto.
    #[test]
    fn ten_small_ores_are_the_least_that_make_bismuth_bronze() {
        let ways = |total: i32| {
            (1..total)
                .flat_map(move |zinc| (1..total - zinc).map(move |bismuth| (zinc, bismuth)))
                .filter(|(zinc, bismuth)| {
                    let copper = total - zinc - bismuth;
                    made(&[(Copper, copper * 16), (Zinc, zinc * 16), (Bismuth, bismuth * 16)])
                        == BismuthBronze
                })
                .collect::<Vec<_>>()
        };
        // Um lingote pede 144 mB, ou nove minerios. Nove nao acertam a proporcao.
        assert_eq!(ways(9), []);
        assert_eq!(ways(10), [(2, 2), (3, 1), (3, 2)]);
    }

    #[test]
    fn pouring_keeps_the_proportion_and_adding_weighs_what_is_left() {
        let mut alloy = mix(&[(Copper, 96), (Zinc, 32), (Bismuth, 32)]);
        for left in (1..160).rev() {
            alloy.remove(1);
            assert_eq!((alloy.amount(), alloy.metal()), (left, Some(BismuthBronze)));
        }
        // Resta 1 mB: 60% de cobre. Mais 1 mB de cobre leva a 80%, fora da liga.
        alloy.add(Copper, 1);
        assert_eq!((alloy.amount(), alloy.metal()), (2, Some(Unknown)));
        alloy.remove(5);
        assert_eq!(alloy, Alloy::default());
    }

    /// Depois de verter e completar muitas vezes, o arredondamento nao tira a liga do limite.
    #[test]
    fn rounding_never_pushes_a_mix_off_the_edge() {
        let mut alloy = mix(&[(Copper, 60), (Zinc, 20), (Bismuth, 20)]);
        for round in 0..1_000 {
            alloy.remove(7 + round % 5);
            for (metal, amount) in [(Copper, 60), (Zinc, 20), (Bismuth, 20)] {
                alloy.add(metal, amount);
            }
            alloy.remove(100 - (7 + round % 5));
            assert_eq!(alloy.metal(), Some(BismuthBronze), "volta {round}");
        }
        assert_eq!(alloy.amount(), 100);
    }

    #[test]
    fn a_damaged_save_never_makes_metal() {
        assert_eq!(Alloy::restore([], 100), Alloy::default());
        assert_eq!(Alloy::restore([(Copper, 0), (Zinc, -5)], 100), Alloy::default());
        assert_eq!(Alloy::restore([(Copper, 5)], 0), Alloy::default());
        let alloy = mix(&[(Copper, 96), (Zinc, 32), (Bismuth, 32)]);
        assert_eq!(Alloy::restore(alloy.parts().to_vec(), alloy.amount()), alloy);
    }
}
