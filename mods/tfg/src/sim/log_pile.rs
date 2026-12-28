// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! Carvoaria: toras empilhadas, acesas e cobertas, viram carvao vegetal.
//!
//! Referencia de comportamento: `LogPileBlock`, `BurningLogPileBlock` e
//! `BurningLogPileBlockEntity` do TerraFirmaCraft embutido no TerraFirmaGreg Core 0.9.38, com
//! `charcoalTicks = 18000` (`defaultconfigs/tfc-server.toml:154`). Implementacao propria.

/// Quatro espacos de quatro toras.
pub const ROOM: usize = 16;
/// Uma pilha de carvao cheia, em camadas.
pub const LAYERS: usize = 8;
/// O carvao fica pronto no tick seguinte a este tempo.
const BURN_TICKS: i64 = 18_000;
/// Quanto o fogo leva para passar de uma pilha a outra.
pub const SPREAD_TICKS: i64 = 30;
/// Uma pilha acesa sem tampa valida se perde, em media, a cada tantas conferencias.
pub const COLLAPSE_ONE_IN: i32 = 7;
/// Sorteio que decide o rendimento: a precisao de um `nextFloat`.
pub const ROLL: i32 = 1 << 24;

/// As toras do jogo base. Todas rendem igual.
pub const KINDS: [&str; 9] = [
    "minecraft:oak_log",
    "minecraft:spruce_log",
    "minecraft:birch_log",
    "minecraft:jungle_log",
    "minecraft:acacia_log",
    "minecraft:dark_oak_log",
    "minecraft:mangrove_log",
    "minecraft:cherry_log",
    "minecraft:pale_oak_log",
];

pub fn kind_by_item(item: &str) -> Option<&'static str> {
    KINDS.into_iter().find(|kind| *kind == item)
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LogPile {
    pub logs: Vec<&'static str>,
    /// Tick do mundo em que o fogo pega. Pode estar no futuro, quando vem de uma pilha vizinha.
    pub fire_at: Option<i64>,
}

impl LogPile {
    /// Guarda ate `count` toras e devolve quantas couberam. Com fogo a caminho, nenhuma.
    pub fn add(&mut self, log: &'static str, count: usize) -> usize {
        if self.fire_at.is_some() {
            return 0;
        }
        let moved = count.min(ROOM - self.logs.len().min(ROOM));
        self.logs.extend(std::iter::repeat_n(log, moved));
        moved
    }

    /// Tira a ultima tora. Com fogo a caminho, nenhuma.
    pub fn take(&mut self) -> Option<&'static str> {
        if self.fire_at.is_some() { None } else { self.logs.pop() }
    }

    /// Marca quando o fogo pega. Um fogo que ja vinha antes continua valendo.
    pub fn light(&mut self, at: i64) -> bool {
        let sooner = self.fire_at.is_none_or(|known| at < known);
        if sooner {
            self.fire_at = Some(at);
        }
        sooner
    }

    pub fn is_lit(&self, now: i64) -> bool {
        self.fire_at.is_some_and(|at| now >= at)
    }

    pub fn is_done(&self, now: i64) -> bool {
        self.fire_at.is_some_and(|at| now - at > BURN_TICKS)
    }

    /// Quanto da queima ja passou, em por cento.
    pub fn progress(&self, now: i64) -> i64 {
        self.fire_at.map_or(0, |at| ((now - at) * 100 / BURN_TICKS).clamp(0, 100))
    }
}

/// Carvao que `logs` toras rendem: de um quarto a metade, com `roll` de 0 a [`ROLL`].
pub fn charcoal(logs: usize, roll: i32) -> usize {
    let whole = i64::from(ROLL);
    let made = logs as i64 * (whole + i64::from(roll)) / (4 * whole);
    usize::try_from(made).unwrap_or(0).min(LAYERS)
}

/// Como o carvao de uma coluna assenta: completa antes a pilha que ja estava embaixo, com `below`
/// camadas, e depois enche os blocos de baixo para cima. Devolve as camadas somadas a pilha de
/// baixo e as de cada um dos `height` blocos.
pub fn settle(mut charcoal: usize, below: Option<usize>, height: usize) -> (usize, Vec<usize>) {
    let mut pour = |room: usize| {
        let layers = charcoal.min(room);
        charcoal -= layers;
        layers
    };
    let onto = below.map_or(0, |layers| pour(LAYERS.saturating_sub(layers)));
    (onto, (0..height).map(|_| pour(LAYERS)).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn full() -> LogPile {
        let mut pile = LogPile::default();
        assert_eq!(pile.add(KINDS[0], 20), ROOM);
        pile
    }

    #[test]
    fn a_pile_holds_sixteen_logs_and_gives_them_back() {
        let mut pile = full();
        assert_eq!(pile.add(KINDS[1], 1), 0);
        assert_eq!(pile.take(), Some(KINDS[0]));
        assert_eq!(pile.add(KINDS[1], 5), 1);
        assert_eq!(pile.take(), Some(KINDS[1]));
    }

    #[test]
    fn fire_closes_the_pile_and_the_first_one_counts() {
        let mut pile = full();
        pile.take();
        assert!(pile.light(130));
        assert!(!pile.is_lit(129) && pile.is_lit(130));
        assert_eq!((pile.add(KINDS[0], 1), pile.take()), (0, None));
        assert!(!pile.light(200), "um fogo mais tarde nao reinicia a queima");
        assert!(pile.light(110));
        assert_eq!(pile.fire_at, Some(110));
    }

    #[test]
    fn burns_for_more_than_eighteen_thousand_ticks() {
        let mut pile = full();
        assert!(!pile.is_done(i64::MAX));
        pile.light(100);
        assert!(!pile.is_done(18_100) && pile.is_done(18_101));
        assert_eq!((pile.progress(100), pile.progress(9_100), pile.progress(20_000)), (0, 50, 100));
    }

    #[test]
    fn logs_yield_from_a_quarter_to_half() {
        assert_eq!((charcoal(16, 0), charcoal(16, ROLL - 1)), (4, 7));
        assert_eq!((charcoal(8, 0), charcoal(8, ROLL - 1)), (2, 3));
        assert_eq!((charcoal(3, 0), charcoal(3, ROLL - 1)), (0, 1));
    }

    #[test]
    fn charcoal_settles_from_the_bottom_up() {
        assert_eq!(settle(11, None, 2), (0, vec![8, 3]));
        assert_eq!(settle(11, Some(6), 2), (2, vec![8, 1]));
        assert_eq!(settle(5, Some(1), 1), (5, vec![0]));
        assert_eq!(settle(5, Some(8), 1), (0, vec![5]));
    }
}
