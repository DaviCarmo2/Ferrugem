// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! Veios: em que pedaco do mapa nasce cada um, que forma tem e onde ficam os blocos dele.
//!
//! Referencia de comportamento: `VeinFeature`, `ClusterVeinFeature`, `PipeVeinFeature`,
//! `DiscVeinFeature`, `Metaballs3D` e `Metaballs2D` do TerraFirmaCraft embutido no TerraFirmaGreg Core 0.9.38, com os veios do TerraFirmaGreg. Numeros
//! e fontes em `docs/reference/STEEL.md`, secao 11. Implementacao propria.
//!
//! O lugar e a forma saem so da semente, do nome do veio e do pedaco de mapa, pelo sorteio do jogo
//! base. Assim cada pedaco desenha a sua parte sem falar com os vizinhos, e a mesma semente poe os
//! veios nas mesmas coordenadas em que o TerraFirmaGreg os poria.

use std::ops::RangeInclusive;

use super::java_random::{Xoroshiro, md5};

const CHUNK: i32 = 16;

/// A forma de um veio.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    /// Cinco ou seis bolas que se juntam.
    Cluster,
    /// Um cano que entorta e afina de uma ponta a outra. A inclinacao e o quanto afina vao do
    /// primeiro numero ao segundo.
    Pipe { height: i32, radius: i32, skew: [i32; 2], slant: [i32; 2] },
    /// Um disco de borda ondulada, com metade desta altura para cada lado do centro. Ele e mais
    /// rico no meio e em cima.
    Disc { reach: i32 },
}

/// Um tipo de veio.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Kind {
    /// Entra no sorteio, entao e o nome da referencia.
    pub name: &'static str,
    pub shape: Shape,
    /// As alturas contam a partir da superficie. Sem isso, sao as do mundo.
    pub from_surface: bool,
    /// Raio da caixa em que ele cabe, para os lados.
    pub size: i32,
    /// Nasce em um de cada tantos pedacos de mapa.
    pub rarity: u32,
    /// Que parte da rocha dentro da forma e minerio.
    pub density: f32,
    pub min_y: i32,
    pub max_y: i32,
    pub ore: &'static str,
    /// O minerio pequeno que ele deixa na superficie.
    pub sign: &'static str,
    /// Quantos blocos do veio, em tantos, sao deste minerio. O resto e um que nao existe aqui, e a
    /// rocha fica como estava.
    pub share: [i32; 2],
    /// Um sinal a cada tantas colunas com minerio.
    pub sign_rarity: i32,
    /// O mais longe que o bloco de cima do veio pode estar da superficie para ela mostrar o sinal.
    pub sign_depth: i32,
}

/// O comum dos veios rasos e das montanhas: as bolas, com a altura a partir da superficie.
const SURFACE: Kind = Kind {
    name: "",
    shape: Shape::Cluster,
    from_surface: true,
    size: 0,
    rarity: 1,
    density: 0.0,
    min_y: 0,
    max_y: 0,
    ore: "",
    sign: "",
    share: [1, 1],
    sign_rarity: 1,
    sign_depth: 0,
};
/// O comum dos fundos: a altura e a do mundo.
const DEEP: Kind = Kind { from_surface: false, ..SURFACE };

pub const KINDS: [Kind; 15] = [
    Kind {
        name: "surface_native_copper",
        size: 15,
        rarity: 70,
        density: 0.2,
        min_y: -20,
        max_y: -5,
        ore: "frg:native_copper_ore",
        sign: "frg:small_native_copper",
        share: [1, 1],
        sign_rarity: 15,
        sign_depth: 35,
        ..SURFACE
    },
    Kind {
        name: "surface_bismuth",
        size: 15,
        rarity: 70,
        density: 0.25,
        min_y: -30,
        max_y: -10,
        ore: "frg:bismuthinite_ore",
        sign: "frg:small_bismuthinite",
        share: [1, 1],
        sign_rarity: 16,
        sign_depth: 35,
        ..SURFACE
    },
    Kind {
        name: "surface_sphalerite",
        size: 15,
        rarity: 80,
        density: 0.25,
        min_y: -20,
        max_y: -5,
        ore: "frg:sphalerite_ore",
        sign: "frg:small_sphalerite",
        share: [1, 1],
        sign_rarity: 15,
        sign_depth: 35,
        ..SURFACE
    },
    Kind {
        name: "surface_hematite",
        size: 15,
        rarity: 75,
        density: 0.3,
        min_y: -20,
        max_y: -5,
        ore: "frg:hematite_ore",
        sign: "frg:small_hematite",
        share: [1, 1],
        sign_rarity: 15,
        sign_depth: 35,
        ..SURFACE
    },
    Kind {
        name: "surface_limonite",
        size: 15,
        rarity: 120,
        density: 0.25,
        min_y: -20,
        max_y: -5,
        ore: "frg:limonite_ore",
        sign: "frg:small_limonite",
        share: [1, 1],
        sign_rarity: 15,
        sign_depth: 35,
        ..SURFACE
    },
    Kind {
        name: "surface_magnetite",
        size: 15,
        rarity: 120,
        density: 0.25,
        min_y: -20,
        max_y: -5,
        ore: "frg:magnetite_ore",
        sign: "frg:small_magnetite",
        share: [1, 1],
        sign_rarity: 15,
        sign_depth: 35,
        ..SURFACE
    },
    Kind {
        name: "surface_nickel",
        size: 15,
        rarity: 90,
        density: 0.15,
        min_y: -20,
        max_y: -5,
        ore: "frg:garnierite_ore",
        sign: "frg:small_garnierite",
        share: [1, 1],
        sign_rarity: 15,
        sign_depth: 35,
        ..SURFACE
    },
    Kind {
        name: "surface_gold",
        size: 15,
        rarity: 85,
        density: 0.25,
        min_y: -20,
        max_y: -5,
        ore: "frg:native_gold_ore",
        sign: "frg:small_native_gold",
        share: [1, 1],
        sign_rarity: 15,
        sign_depth: 35,
        ..SURFACE
    },
    Kind {
        name: "surface_cobaltite",
        size: 15,
        rarity: 120,
        density: 0.1,
        min_y: -20,
        max_y: -5,
        ore: "frg:cobaltite_ore",
        sign: "frg:small_cobaltite",
        share: [1, 1],
        sign_rarity: 15,
        sign_depth: 35,
        ..SURFACE
    },
    Kind {
        name: "surface_mica",
        size: 10,
        rarity: 120,
        density: 0.1,
        min_y: -20,
        max_y: -5,
        ore: "frg:mica_ore",
        sign: "frg:small_mica",
        share: [1, 1],
        sign_rarity: 12,
        sign_depth: 35,
        ..SURFACE
    },
    // Na referencia sao dois minerios, e os dois dao estanho.
    Kind {
        name: "high_tin",
        size: 35,
        rarity: 50,
        density: 0.3,
        min_y: -50,
        max_y: 0,
        ore: "frg:cassiterite_ore",
        sign: "frg:small_cassiterite",
        share: [1, 1],
        sign_rarity: 12,
        sign_depth: 60,
        ..SURFACE
    },
    // De cada dez blocos, seis sao de chumbo.
    Kind {
        name: "high_lead",
        size: 25,
        rarity: 60,
        density: 0.2,
        min_y: -30,
        max_y: 0,
        ore: "frg:native_silver_ore",
        sign: "frg:small_native_silver",
        share: [4, 10],
        sign_rarity: 12,
        sign_depth: 60,
        ..SURFACE
    },
    // Nas colinas. De cada 71 blocos dele, so dez sao de realgar: o resto e calcopirita e zeolita.
    Kind {
        name: "high_realgar",
        shape: Shape::Disc { reach: 12 },
        size: 20,
        rarity: 70,
        density: 0.25,
        min_y: -30,
        max_y: 1,
        ore: "frg:realgar_ore",
        sign: "frg:small_realgar",
        share: [10, 71],
        sign_rarity: 12,
        sign_depth: 60,
        ..SURFACE
    },
    // Os fundos nao seguem o relevo. Deste, 24 blocos em 55 sao de terra de pisao.
    Kind {
        name: "deep_magnetite_olivine",
        size: 37,
        rarity: 160,
        density: 0.27,
        min_y: -50,
        max_y: 20,
        ore: "frg:fullers_earth_ore",
        sign: "frg:small_fullers_earth",
        share: [24, 55],
        sign_rarity: 22,
        sign_depth: 15,
        ..DEEP
    },
    // Um cano inclinado. De cada cinquenta blocos, 29 sao de safira, azul ou verde, e as duas dao
    // aluminio; o resto e granada.
    Kind {
        name: "deep_sapphire",
        shape: Shape::Pipe { height: 60, radius: 10, skew: [7, 20], slant: [2, 5] },
        size: 30,
        rarity: 180,
        density: 0.22,
        min_y: -50,
        max_y: 20,
        ore: "frg:sapphire_ore",
        sign: "frg:small_sapphire",
        share: [29, 50],
        sign_rarity: 22,
        sign_depth: 15,
        ..DEEP
    },
];

#[cfg(test)]
pub fn kind(name: &str) -> Option<&'static Kind> {
    static KNOWN: [Kind; KINDS.len()] = KINDS;
    KNOWN.iter().find(|kind| kind.name == name)
}

/// Uma bola do veio. A soma do peso delas sobre a distancia diz o que esta dentro.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Ball {
    at: [f64; 3],
    weight: f64,
}

#[derive(Clone, Debug, PartialEq)]
enum Form {
    Balls(Vec<Ball>),
    Pipe {
        height: i32,
        radius: i32,
        /// Quanto o cano anda para cada lado ao longo da altura.
        lean: [f32; 2],
        /// Quanto a ponta de cima e mais fina que a de baixo.
        slant: i32,
    },
    /// Circulos que se juntam, vistos de cima: o meio de cada um e o peso.
    Disc {
        reach: i32,
        spots: Vec<([f64; 2], f64)>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct Vein {
    /// Coordenadas do mundo. A altura e a de [`Kind::min_y`].
    pub center: [i32; 3],
    form: Form,
}

/// Uma coluna com minerio: as alturas dele, contadas como as do veio, de baixo para cima.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Column {
    pub x: i32,
    pub z: i32,
    pub heights: Vec<i32>,
}

impl Kind {
    /// O veio que nasce neste pedaco de mapa.
    pub fn born_in(&self, seed: i64, [chunk_x, chunk_z]: [i32; 2]) -> Option<Vein> {
        let [lo, hi] = md5(self.name.as_bytes());
        let along = |chunk: i32, by: i64| i64::from(chunk).wrapping_mul(by);
        let mut random = Xoroshiro::from_state(
            (seed ^ along(chunk_x, 61_728_364_132)).cast_unsigned(),
            lo ^ hi ^ along(chunk_z, 16_298_364_123).cast_unsigned(),
        );
        if random.below(self.rarity) != 0 {
            return None;
        }
        // O cano sorteia para onde pende antes do lugar.
        let angle = match self.shape {
            Shape::Cluster | Shape::Disc { .. } => 0.0,
            Shape::Pipe { .. } => random.short_fraction() * std::f32::consts::TAU,
        };
        let mut within = |chunk: i32| chunk * CHUNK + random.below(CHUNK as u32) as i32;
        // O dobro do tamanho passa da faixa de altura, entao o centro fica sempre no meio dela.
        let center = [within(chunk_x), (self.min_y + self.max_y) / 2, within(chunk_z)];
        if let Shape::Pipe { height, radius, skew, slant } = self.shape {
            // O sorteio de qual ponta e a fina: nos veios daqui, sempre a de cima.
            let _ = random.short_fraction();
            let mut between =
                |[least, most]: [i32; 2]| least + random.below((1 + most - least) as u32) as i32;
            let (skew, slant) = (between(skew) as f32, between(slant));
            let lean = [angle.cos(), angle.sin()].map(|along| skew * along);
            let form = Form::Pipe { height, radius, lean, slant };
            return Some(Vein { center, form });
        }
        // A conta da referencia e em precisao simples ate aqui.
        let [least, widest, radius] =
            [0.1, 0.3, 0.5].map(|part: f32| f64::from(part * self.size as f32));
        if let Shape::Disc { reach } = self.shape {
            let spots = 3 + random.below(5);
            let spots = (0..spots).map(|_| {
                let at = std::array::from_fn(|_| (random.fraction() - random.fraction()) * radius);
                (at, random.fraction() * (widest - least) + least)
            });
            return Some(Vein { center, form: Form::Disc { reach, spots: spots.collect() } });
        }
        let balls = 5 + random.below(2);
        let balls = (0..balls).map(|_| Ball {
            at: std::array::from_fn(|_| (random.fraction() - random.fraction()) * radius),
            weight: random.fraction() * widest,
        });
        Some(Vein { center, form: Form::Balls(balls.collect()) })
    }

    /// Ate onde ele vai para cima e para baixo do centro.
    fn reach_up(&self) -> i32 {
        match self.shape {
            Shape::Cluster => self.size,
            Shape::Pipe { height, .. } => height,
            Shape::Disc { reach } => reach,
        }
    }

    /// Os veios que podem alcancar este pedaco de mapa.
    pub fn near(&self, seed: i64, [chunk_x, chunk_z]: [i32; 2]) -> impl Iterator<Item = Vein> {
        let reach = 1 + self.size / CHUNK;
        let around = move |chunk: i32| chunk - reach..=chunk + reach;
        around(chunk_x)
            .flat_map(move |x| around(chunk_z).map(move |z| [x, z]))
            .filter_map(move |chunk| self.born_in(seed, chunk))
    }

    /// Onde ha minerio neste pedaco de mapa. `lucky` sorteia cada bloco com a chance dada.
    pub fn columns(
        &self,
        seed: i64,
        chunk: [i32; 2],
        lucky: &mut dyn FnMut(f32) -> bool,
    ) -> Vec<Column> {
        let mut columns = Vec::new();
        for vein in self.near(seed, chunk) {
            let [center_x, center_y, center_z] = vein.center;
            let within = |chunk: i32, center: i32| -> RangeInclusive<i32> {
                let start = chunk * CHUNK;
                start.max(center - self.size)..=(start + CHUNK - 1).min(center + self.size)
            };
            for x in within(chunk[0], center_x) {
                for z in within(chunk[1], center_z) {
                    let heights: Vec<_> = (self.min_y..=self.max_y)
                        .filter(|y| (y - center_y).abs() <= self.reach_up())
                        .filter(|y| {
                            let rich = vein.richness([x, *y, z]);
                            rich > 0.0 && lucky(self.density * rich)
                        })
                        .collect();
                    if !heights.is_empty() {
                        columns.push(Column { x, z, heights });
                    }
                }
            }
        }
        columns
    }
}

impl Vein {
    /// Que parte da densidade do veio vale no ponto. Zero e fora da forma.
    pub fn richness(&self, at: [i32; 3]) -> f32 {
        if !self.holds(at) {
            return 0.0;
        }
        let Form::Disc { reach, spots } = &self.form else { return 1.0 };
        let [x, y, z] = std::array::from_fn(|axis| at[axis] - self.center[axis]);
        let reach = *reach as f32;
        // A referencia mede a partir do alto do disco, e nao do meio: so a parte de cima e rica.
        let below_top = (y as f32 - reach).abs();
        slide(below_top, [0.7 * reach, reach], [1.0, 0.4])
            * slide(pull(spots, [x, z]), [2.0, 1.0], [1.0, 0.6])
    }

    /// Se o ponto esta dentro da forma.
    pub fn holds(&self, at: [i32; 3]) -> bool {
        let at: [f64; 3] = std::array::from_fn(|axis| f64::from(at[axis] - self.center[axis]));
        match &self.form {
            Form::Balls(balls) => {
                let pull = |ball: &Ball| {
                    let far = (0..3).map(|axis| (at[axis] - ball.at[axis]).powi(2)).sum::<f64>();
                    ball.weight * ball.weight / far
                };
                balls.iter().map(pull).sum::<f64>() > 1.0
            }
            Form::Pipe { height, radius, lean, slant } => {
                let up = at[1] / f64::from(*height);
                // A referencia perde a fracao, na direcao do zero.
                let [x, z] = [(at[0], lean[0]), (at[2], lean[1])]
                    .map(|(at, lean)| (at + f64::from(lean) * up).trunc());
                let wide = f64::from(*radius) - f64::from(*slant) * (up + 0.5);
                up.abs() < 1.0 && x * x + z * z < wide * wide
            }
            Form::Disc { reach, spots } => {
                at[1].abs() <= f64::from(*reach) && pull(spots, [at[0] as i32, at[2] as i32]) > 1.0
            }
        }
    }
}

/// Quanto os circulos puxam o ponto. Acima de um, ele esta dentro.
fn pull(spots: &[([f64; 2], f64)], at: [i32; 2]) -> f32 {
    let each = spots.iter().map(|(middle, weight)| {
        let far = (0..2).map(|axis| (f64::from(at[axis]) - middle[axis]).powi(2)).sum::<f64>();
        weight * weight / far
    });
    each.sum::<f64>() as f32
}

/// Leva `value` de uma faixa a outra, sem passar das pontas.
fn slide(value: f32, [from, to]: [f32; 2], [first, last]: [f32; 2]) -> f32 {
    let part = ((value - from) / (to - from)).clamp(0.0, 1.0);
    first + part * (last - first)
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    /// O veio de `kind` cujo centro cai no pedaco de mapa de `x` e `z`.
    fn vein_at(kind: &Kind, seed: i64, x: i32, z: i32) -> Option<Vein> {
        kind.born_in(seed, [x.div_euclid(CHUNK), z.div_euclid(CHUNK)])
    }

    /// Todos os pontos dentro da forma e da faixa de altura.
    fn shape(kind: &Kind, vein: &Vein) -> BTreeSet<[i32; 3]> {
        let [x, y, z] = vein.center;
        let around = |center: i32| center - kind.size..=center + kind.size;
        let mut points = BTreeSet::new();
        for x in around(x) {
            for z in around(z) {
                let reach = kind.reach_up();
                let heights = (kind.min_y..=kind.max_y).filter(|at| (at - y).abs() <= reach);
                points.extend(heights.map(|y| [x, y, z]).filter(|at| vein.holds(*at)));
            }
        }
        points
    }

    /// Centro e volume, calculados a parte por `tools/ingame/vein-map.mjs`.
    #[test]
    fn veins_are_where_the_reference_puts_them() {
        for (seed, name, center, volume) in [
            (0, "surface_native_copper", [-607, -12, 418], 2_008),
            (0, "surface_bismuth", [-548, -20, 414], 1_417),
            (0, "surface_sphalerite", [-691, -12, 483], 1_082),
            (0, "surface_hematite", [-671, -12, 320], 969),
            (0, "surface_limonite", [-520, -12, 376], 1_779),
            (0, "surface_magnetite", [-685, -12, 424], 314),
            (7, "surface_native_copper", [-544, -12, 368], 417),
            (7, "surface_bismuth", [-547, -20, 331], 1_229),
            (7, "surface_sphalerite", [-522, -12, 255], 1_729),
            (7, "surface_hematite", [-671, -12, 327], 668),
            (7, "surface_limonite", [-520, -12, 377], 409),
            (7, "surface_magnetite", [-685, -12, 429], 604),
            (-123_456_789_012_345, "surface_native_copper", [-759, -12, 416], 176),
            (-123_456_789_012_345, "surface_bismuth", [-521, -20, 425], 1_384),
            (-123_456_789_012_345, "surface_sphalerite", [-558, -12, 374], 449),
            (-123_456_789_012_345, "surface_hematite", [-812, -12, 371], 565),
            (-123_456_789_012_345, "surface_limonite", [-651, -12, 388], 226),
            (-123_456_789_012_345, "surface_magnetite", [-575, -12, 433], 1_241),
            (0, "surface_nickel", [-575, -12, 366], 414),
            (0, "surface_gold", [-663, -12, 343], 255),
            (0, "surface_cobaltite", [-485, -12, 385], 523),
            (0, "surface_mica", [-523, -12, 389], 359),
            (0, "high_tin", [-688, -25, 392], 22_301),
            (0, "high_lead", [-636, -15, 349], 522),
            (7, "surface_nickel", [-575, -12, 363], 1_848),
            (7, "surface_gold", [-663, -12, 336], 460),
            (7, "surface_cobaltite", [-485, -12, 386], 1_670),
            (7, "surface_mica", [-523, -12, 398], 390),
            (7, "high_tin", [-688, -25, 399], 18_709),
            (7, "high_lead", [-636, -15, 344], 10_168),
            (-123_456_789_012_345, "surface_nickel", [-733, -12, 361], 894),
            (-123_456_789_012_345, "surface_gold", [-651, -12, 380], 1_465),
            (-123_456_789_012_345, "surface_cobaltite", [-577, -12, 231], 806),
            (-123_456_789_012_345, "surface_mica", [-645, -12, 369], 215),
            (-123_456_789_012_345, "high_tin", [-566, -25, 376], 10_750),
            (-123_456_789_012_345, "high_lead", [-734, -15, 450], 5_071),
            (0, "deep_magnetite_olivine", [-567, -15, 378], 25_162),
            (0, "deep_sapphire", [-538, -15, 112], 20_733),
            (7, "deep_magnetite_olivine", [-567, -15, 371], 21_764),
            (7, "deep_sapphire", [-541, -15, 112], 18_777),
            (-123_456_789_012_345, "deep_magnetite_olivine", [-724, -15, 294], 8_158),
            (-123_456_789_012_345, "deep_sapphire", [-642, -15, 88], 18_777),
            (0, "high_realgar", [-478, -14, 240], 5_450),
            (7, "high_realgar", [-478, -14, 253], 4_575),
            (-123_456_789_012_345, "high_realgar", [-583, -14, 424], 12_400),
        ] {
            let kind = kind(name).unwrap();
            let vein = vein_at(kind, seed, center[0], center[2]).expect("nenhum veio");
            assert_eq!(vein.center, center, "{name} {seed}");
            assert_eq!(shape(kind, &vein).len(), volume, "{name} {seed}");
        }
        assert_eq!(kind("nada"), None);
    }

    #[test]
    fn each_kind_is_as_rare_as_it_says() {
        for kind in KINDS {
            let born = (-60..60)
                .flat_map(|x| (-60..60).map(move |z| [x, z]))
                .filter(|chunk| kind.born_in(99, *chunk).is_some())
                .count();
            let expected = 120 * 120 / kind.rarity as usize;
            assert!((expected / 2..expected * 2).contains(&born), "{}: {born}", kind.name);
        }
    }

    /// Cada pedaco desenha so a sua parte, e as partes somadas dao o veio inteiro.
    #[test]
    fn chunks_drawn_apart_make_the_whole_vein() {
        for kind in KINDS {
            let (seed, home) = (7, [-36, 22]);
            let Some(vein) = (0..2_000)
                .map(|step| [home[0] + step % 20, home[1] + step / 20])
                .find_map(|chunk| kind.born_in(seed, chunk))
            else {
                panic!("nenhum {}", kind.name);
            };
            let [x, _, z] = vein.center.map(|at| at.div_euclid(CHUNK));
            let mut drawn = BTreeSet::new();
            for chunk in (x - 4..=x + 4).flat_map(|x| (z - 4..=z + 4).map(move |z| [x, z])) {
                for column in kind.columns(seed, chunk, &mut |_| true) {
                    let own = [column.x, column.z].map(|at| at.div_euclid(CHUNK));
                    assert_eq!(own, chunk, "{}", kind.name);
                    assert!(column.heights.is_sorted());
                    drawn.extend(column.heights.iter().map(|y| [column.x, *y, column.z]));
                }
            }
            let whole = shape(&kind, &vein);
            assert!(whole.is_subset(&drawn), "{}", kind.name);
        }
    }

    /// O disco e mais rico em cima, e mais pobre embaixo e na borda.
    #[test]
    fn a_disc_is_richer_above_its_middle() {
        let kind = kind("high_realgar").unwrap();
        let chunks = (-20..20).flat_map(|x| (-20..20).map(move |z| [x, z]));
        let vein = chunks.into_iter().find_map(|chunk| kind.born_in(7, chunk)).unwrap();
        let [_, y, _] = vein.center;
        let inside = shape(kind, &vein);
        let [mut above, mut below] = [Vec::new(), Vec::new()];
        for at in inside {
            let rich = vein.richness(at);
            assert!((0.24..=1.0).contains(&rich), "{rich}");
            if at[1] > y + 3 {
                above.push(rich)
            } else if at[1] < y {
                below.push(rich)
            }
        }
        let most = |rich: &[f32]| rich.iter().copied().fold(0.0, f32::max);
        assert_eq!(most(&above), 1.0);
        assert!((most(&below) - 0.4).abs() < 1e-6);
        assert_eq!(vein.richness([vein.center[0], y + 13, vein.center[2]]), 0.0);
    }

    #[test]
    fn only_the_lucky_part_of_the_shape_is_ore() {
        let kind = kind("surface_nickel").unwrap();
        let chunk = [-575, 363].map(|at: i32| at.div_euclid(CHUNK));
        let mut asked = 0;
        let mut lucky = |chance| {
            assert_eq!(chance, 0.15);
            asked += 1;
            asked % 5 == 0
        };
        let found = kind.columns(7, chunk, &mut lucky);
        let ores: usize = found.iter().map(|column| column.heights.len()).sum();
        assert!(asked > 100);
        assert_eq!(ores, asked / 5);
        assert_eq!(kind.columns(7, chunk, &mut |_| false), []);
    }
}
