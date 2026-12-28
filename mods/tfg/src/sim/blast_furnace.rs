// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! Alto-forno: derrete ferro com fundente sobre coque soprado e pinga ferro-gusa.
//!
//! Referencia de comportamento: `BlastFurnaceBlock` e `BlastFurnaceBlockEntity` do TerraFirmaCraft
//! embutido no TerraFirmaGreg Core 0.9.38, com os limites, o combustivel e a receita do
//! TerraFirmaGreg. Numeros e fontes em `docs/reference/STEEL.md`. Implementacao propria. Ainda fora
//! desta etapa: a parede de tijolo comum com chapas por fora.

use super::bloomery::{COLUMN_LAYERS, Cell};
use super::casting::{LOADS, Turns, pieces};
use super::fuel::{COKE, Fuel};
use super::heat::{self, DEGREE, MilliC};
use super::item_heat::{Capacity, ItemHeat, from_device};
use super::metal::Metal;

pub const MAX_LEVELS: i32 = 5;
/// Metais, e tambem coques, por andar.
pub const PER_LEVEL: i32 = 4;
pub const TANK: i32 = 10_000;
/// De quantos em quantos ticks ele confere a estrutura e puxa a carga.
pub const CHECK_TICKS: i64 = 20;
/// O combustivel queima tantas vezes mais rapido que em uma forja, e o dobro disso com fole.
const BURN_RATE: i32 = 4;
const MAX_AIR: i32 = 600;
/// Acima disto, cada segundo de ar gasta a ventaneira.
const WEARS_ABOVE: MilliC = 400 * DEGREE;

type Pos = [i32; 3];

/// Andares da chamine que valem acima do forno em `pos`. `None` quando falta ver um dos blocos.
pub fn levels([x, y, z]: Pos, look: impl Fn(Pos) -> Option<Cell>) -> Option<i32> {
    for level in 1..=MAX_LEVELS {
        let y = y + level;
        let sides = [[x + 1, y, z], [x - 1, y, z], [x, y, z + 1], [x, y, z - 1]];
        let mut stands = look([x, y, z])? == Cell::Hollow;
        for side in sides {
            stands &= look(side)? == Cell::Wall;
        }
        if !stands {
            return Some(level - 1);
        }
    }
    Some(MAX_LEVELS)
}

/// Algo que derrete em ferro fundido.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Feed {
    pub item: &'static str,
    pub iron_mb: i32,
    pub capacity: Capacity,
}

pub fn feeds() -> impl Iterator<Item = Feed> {
    let ores = LOADS.into_iter().filter_map(|load| match load.turns {
        Turns::Melts(metal, metal_mb) => Some((load.item, metal, metal_mb, load.capacity)),
        _ => None,
    });
    let pieces =
        pieces().map(|piece| (piece.item, piece.metal, piece.metal_mb, piece.capacity));
    ores.chain(pieces)
        .filter(|(_, metal, ..)| metal.molten() == Metal::CastIron)
        .map(|(item, _, iron_mb, capacity)| Feed { item, iron_mb, capacity })
}

/// O que se joga na chamine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Feed(Feed),
    Flux,
    Coke,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct BlastFurnace {
    pub temperature: MilliC,
    pub burn_temperature: MilliC,
    pub burn_ticks: i32,
    pub air_ticks: i32,
    pub lit: bool,
    /// Cada metal tem junto o fundente dele, e por isso so se conta um dos dois.
    pub charge: Vec<(Feed, ItemHeat)>,
    pub coke: i32,
    /// Ferro-gusa esperando para pingar.
    pub pig_mb: i32,
}

/// O que um tick fez, alem de mudar a temperatura.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tick {
    /// A ventaneira se gasta um uso.
    pub wears: bool,
    /// O fogo apagou agora.
    pub went_out: bool,
}

impl BlastFurnace {
    fn metals(&self) -> i32 {
        self.charge.len() as i32
    }

    /// Frio, vazio de gusa e sem fogo: um tick nao muda nada.
    pub fn is_idle(&self) -> bool {
        !self.lit
            && self.temperature == 0
            && self.burn_temperature == 0
            && self.air_ticks == 0
            && self.pig_mb == 0
    }

    /// Quanto entra de cada monte. Metal e fundente entram aos pares; o coque, a parte. Sem metal
    /// nenhum, nada entra.
    pub fn wanted(&self, heaps: &[(Part, i32)], levels: i32) -> Vec<i32> {
        let capacity = levels * PER_LEVEL;
        let total = |kind: fn(&Part) -> bool| -> i32 {
            heaps.iter().filter(|(part, _)| kind(part)).map(|(_, count)| *count).sum()
        };
        let is_feed = |part: &Part| matches!(part, Part::Feed(_));
        let metals = total(|part| matches!(part, Part::Feed(_)));
        if metals == 0 && self.charge.is_empty() {
            return vec![0; heaps.len()];
        }
        let pairs = metals.min(total(|part| *part == Part::Flux)).min(capacity - self.metals());
        let (mut feed, mut flux) = (pairs.max(0), pairs.max(0));
        let mut coke = (capacity - self.coke).max(0);
        heaps
            .iter()
            .map(|(part, count)| {
                let left = match part {
                    part if is_feed(part) => &mut feed,
                    Part::Flux => &mut flux,
                    _ => &mut coke,
                };
                let taken = (*count).min(*left);
                *left -= taken;
                taken
            })
            .collect()
    }

    /// Guarda o que saiu do chao. O fundente ja vai contado com o metal dele.
    pub fn add(&mut self, now: i64, part: Part, count: i32) {
        let cold = ItemHeat { temperature: 0, measured_at: now };
        match part {
            Part::Feed(feed) => self.charge.extend((0..count).map(|_| (feed, cold))),
            Part::Flux => {}
            Part::Coke => self.coke += count,
        }
    }

    /// O que passa da capacidade cai, do ultimo para o primeiro, e o fogo apaga.
    pub fn spill(&mut self, levels: i32) -> Vec<(Part, i32)> {
        let capacity = levels * PER_LEVEL;
        let mut spilled = Vec::new();
        while self.metals() > capacity {
            let Some((feed, _)) = self.charge.pop() else { break };
            spilled.extend([(Part::Feed(feed), 1), (Part::Flux, 1)]);
        }
        if self.coke > capacity {
            spilled.push((Part::Coke, self.coke - capacity));
            self.coke = capacity;
        }
        if !spilled.is_empty() {
            self.lit = false;
        }
        spilled
    }

    fn consume_coke(&mut self) -> bool {
        const FUEL: Fuel = COKE;
        if self.coke > 0 {
            self.coke -= 1;
            self.burn_ticks += FUEL.duration;
            self.burn_temperature = FUEL.temperature;
        }
        self.burn_ticks > 0
    }

    /// Acende, se houver coque.
    pub fn light(&mut self) -> bool {
        self.lit = self.burn_ticks > 0 || self.consume_coke();
        self.lit
    }

    fn extinguish(&mut self) {
        self.lit = false;
        self.burn_ticks = 0;
        self.burn_temperature = 0;
    }

    /// Ar de um fole. Quem chama confere se ha ventaneira.
    pub fn blow(&mut self, ticks: i32) {
        self.air_ticks = self.air_ticks.saturating_add(ticks).clamp(0, MAX_AIR);
    }

    pub fn tick(&mut self, now: i64) -> Tick {
        let was_lit = self.lit;
        if self.lit {
            self.burn_ticks -= BURN_RATE * if self.air_ticks > 0 { 2 } else { 1 };
            if self.burn_ticks <= 0 && !self.consume_coke() {
                self.extinguish();
            }
        } else if self.burn_temperature > 0 {
            self.extinguish();
        }
        let wears =
            self.air_ticks > 0 && self.air_ticks % 20 == 0 && self.temperature > WEARS_ABOVE;
        self.air_ticks = (self.air_ticks - 1).max(0);
        self.temperature =
            heat::device_step(self.temperature, self.burn_temperature, self.air_ticks, false);
        if self.temperature > 0 {
            let target = from_device(self.temperature);
            let mut melted = 0;
            self.charge.retain_mut(|(feed, heat)| {
                heat.warm(now, feed.capacity, target);
                let melts = heat.temperature >= Metal::CastIron.melting_point();
                melted += if melts { feed.iron_mb } else { 0 };
                !melts
            });
            // O que nao cabe no tanque se perde, como na referencia.
            self.pig_mb = (self.pig_mb + melted).min(TANK);
        }
        Tick { wears, went_out: was_lit && !self.lit }
    }

    /// Camadas de coluna derretida em cada andar, de baixo para cima.
    pub fn column(&self) -> [i32; MAX_LEVELS as usize] {
        let items = self.metals() + self.coke;
        let least = i32::from(items > 0);
        let mut left = (COLUMN_LAYERS * items / (2 * PER_LEVEL)).max(least);
        std::array::from_fn(|_| {
            let here = left.min(COLUMN_LAYERS);
            left -= here;
            here
        })
    }
}

#[cfg(test)]
mod tests {
    use super::super::casting::{INGOT_MB, IRON_INGOT};
    use super::*;

    fn ingot() -> Feed {
        feeds().find(|feed| feed.item == IRON_INGOT).unwrap()
    }

    fn loaded(metals: i32, coke: i32) -> BlastFurnace {
        let mut furnace = BlastFurnace::default();
        furnace.add(0, Part::Feed(ingot()), metals);
        furnace.add(0, Part::Coke, coke);
        furnace
    }

    /// Chamine de `height` andares sobre o forno na origem.
    fn chimney(height: i32) -> impl Fn(Pos) -> Option<Cell> {
        move |[x, y, z]| {
            Some(match (x.abs() + z.abs(), (1..=height).contains(&y)) {
                (0, _) => Cell::Hollow,
                (1, true) => Cell::Wall,
                _ => Cell::Other,
            })
        }
    }

    #[test]
    fn counts_up_to_five_levels_of_chimney() {
        for height in 0..=7 {
            assert_eq!(levels([0; 3], chimney(height)), Some(height.min(MAX_LEVELS)));
        }
        let holed = |pos: Pos| {
            if pos == [1, 3, 0] { Some(Cell::Other) } else { chimney(5)(pos) }
        };
        assert_eq!(levels([0; 3], holed), Some(2));
        let unseen = |pos: Pos| if pos == [0, 2, 0] { None } else { chimney(5)(pos) };
        assert_eq!(levels([0; 3], unseen), None);
    }

    #[test]
    fn everything_that_melts_into_cast_iron_goes_in() {
        let items: Vec<_> = feeds().map(|feed| feed.item).collect();
        for item in ["tfg:small_hematite", IRON_INGOT, "tfg:wrought_iron_plate"] {
            assert!(items.contains(&item), "{item}");
        }
        assert!(!items.iter().any(|item| item.contains("copper") || item.contains("steel")));
    }

    #[test]
    fn metal_and_flux_enter_in_pairs_and_coke_on_its_own() {
        let feed = Part::Feed(ingot());
        let empty = BlastFurnace::default();
        assert_eq!(empty.wanted(&[(Part::Coke, 9), (Part::Flux, 9)], 1), [0, 0]);
        let heaps = [(Part::Coke, 9), (feed, 3), (Part::Flux, 2), (feed, 5)];
        assert_eq!(empty.wanted(&heaps, 1), [4, 2, 2, 0]);
        assert_eq!(empty.wanted(&heaps, 0), [0; 4]);
        let half = loaded(3, 4);
        assert_eq!(half.wanted(&[(feed, 9), (Part::Flux, 9), (Part::Coke, 9)], 1), [1, 1, 0]);
        // Com metal dentro, so o coque ja entra.
        assert_eq!(half.wanted(&[(Part::Coke, 9)], 2), [4]);
    }

    #[test]
    fn a_broken_chimney_spills_and_puts_the_fire_out() {
        let mut furnace = loaded(6, 7);
        assert!(furnace.light());
        assert_eq!(furnace.spill(2), []);
        let spilled = furnace.spill(1);
        let sum = |wanted: Part| -> i32 {
            spilled.iter().filter(|(part, _)| *part == wanted).map(|(_, count)| count).sum()
        };
        assert_eq!((sum(Part::Feed(ingot())), sum(Part::Flux), sum(Part::Coke)), (2, 2, 2));
        assert_eq!((furnace.metals(), furnace.coke, furnace.lit), (4, 4, false));
        furnace.tick(1);
        assert_eq!((furnace.burn_ticks, furnace.burn_temperature), (0, 0));
    }

    /// O coque para em 1415 graus, abaixo dos 1535 do ferro.
    #[test]
    fn without_bellows_nothing_melts() {
        let mut furnace = loaded(4, 4);
        assert!(furnace.light());
        let mut hottest = 0;
        let mut ticks = 0;
        while furnace.lit {
            ticks += 1;
            furnace.tick(ticks);
            hottest = hottest.max(furnace.temperature);
        }
        // Quatro coques de 4400 ticks, queimando quatro vezes mais rapido.
        assert_eq!((ticks, hottest), (4 * 1_100, 1_415 * DEGREE));
        assert_eq!((furnace.metals(), furnace.pig_mb), (4, 0));
    }

    #[test]
    fn bellows_melt_the_charge_into_pig_iron_without_losing_any() {
        let mut furnace = loaded(4, 4);
        assert!(furnace.light());
        let (mut worn, mut now) = (0, 0);
        while !furnace.charge.is_empty() {
            now += 1;
            assert!(now < 3_000, "nunca derreteu");
            if furnace.air_ticks < 400 {
                furnace.blow(200);
            }
            worn += i32::from(furnace.tick(now).wears);
        }
        assert_eq!(furnace.pig_mb, 4 * INGOT_MB);
        // O lingote ganha (2,5 - 0,5) / 1,429 grau por tick, e o forno sobe na frente dele.
        assert!((1_090..=1_110).contains(&now), "derreteu no tick {now}");
        // Um uso por segundo de ar, passados os 400 graus.
        assert!((40..=50).contains(&worn), "{worn} usos");
        // Com fole, cada coque dura 550 ticks. O primeiro queima desde o comeco.
        assert!(furnace.lit);
        assert_eq!(i64::from(furnace.coke), 4 - 1 - now / 550);
    }

    #[test]
    fn a_furnace_without_coke_does_not_light() {
        let mut furnace = loaded(4, 0);
        assert!(!furnace.light());
        assert_eq!(furnace, loaded(4, 0));
        assert!(BlastFurnace::default().is_idle());
    }

    #[test]
    fn the_column_shows_eight_items_a_level() {
        assert_eq!(BlastFurnace::default().column(), [0; 5]);
        assert_eq!(loaded(1, 0).column(), [1, 0, 0, 0, 0]);
        assert_eq!(loaded(4, 4).column(), [4, 0, 0, 0, 0]);
        assert_eq!(loaded(8, 4).column(), [4, 2, 0, 0, 0]);
        assert_eq!(loaded(20, 20).column(), [4; 5]);
    }

    #[test]
    fn the_tank_never_overflows() {
        let mut furnace = loaded(4, 4);
        furnace.pig_mb = TANK - 10;
        furnace.temperature = 1_700 * DEGREE;
        for (_, heat) in &mut furnace.charge {
            heat.set(0, Metal::CastIron.melting_point());
        }
        furnace.tick(0);
        assert_eq!((furnace.pig_mb, furnace.metals()), (TANK, 0));
    }
}
