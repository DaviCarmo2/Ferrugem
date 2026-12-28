// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! Fazer fogo com o acendedor: quanto dura o gesto, o que precisa estar no chao e a chance.
//!
//! Referencia de comportamento: `FirestarterItem` do TerraFirmaCraft embutido no TerraFirmaGreg
//! Core 0.9.38. Implementacao propria.

/// Ticks esfregando os gravetos. O efeito vem no ultimo.
pub const USE_TICKS: i32 = 72;
/// Total sobre o qual [`Tinder::chance`] e sorteada.
pub const CERTAIN: i32 = 1_000;

const STICKS: u32 = 3;
const CHANCE: i32 = 500;
const CHANCE_IN_RAIN: i32 = 150;
const PER_KINDLING: u32 = 100;
const KINDLING_LIMIT: u32 = 500;

/// Itens soltos em volta do ponto escolhido.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Tinder {
    pub sticks: u32,
    pub kindling: u32,
    pub has_log: bool,
}

impl Tinder {
    /// Chance de a fogueira pegar, em milesimos. `None` quando falta graveto ou tora.
    pub fn chance(self, raining: bool) -> Option<i32> {
        if self.sticks < STICKS || !self.has_log {
            return None;
        }
        let kindling = self.kindling.saturating_mul(PER_KINDLING).min(KINDLING_LIMIT);
        Some(if raining { CHANCE_IN_RAIN } else { CHANCE } + kindling.cast_signed())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const READY: Tinder = Tinder { sticks: 3, kindling: 0, has_log: true };

    #[test]
    fn needs_three_sticks_and_a_log() {
        assert_eq!(READY.chance(false), Some(500));
        assert_eq!(Tinder { sticks: 2, ..READY }.chance(false), None);
        assert_eq!(Tinder { has_log: false, kindling: 9, ..READY }.chance(false), None);
    }

    #[test]
    fn five_kindling_make_it_certain_unless_it_rains() {
        let with = |kindling| Tinder { kindling, ..READY };
        assert_eq!(with(2).chance(false), Some(700));
        assert_eq!(with(5).chance(false), Some(CERTAIN));
        assert_eq!(with(u32::MAX).chance(false), Some(CERTAIN));
        assert_eq!(with(0).chance(true), Some(150));
        assert_eq!(with(5).chance(true), Some(650));
    }
}
