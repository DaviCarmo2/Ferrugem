// SPDX-License-Identifier: LGPL-3.0-only
// Origem: Create, https://github.com/Creators-of-Create/Create
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! O bocal: derrama liquido na peca que esta no suporte, dois blocos abaixo. Nao gasta forca.
//!
//! Referencia de comportamento: `SpoutBlockEntity` do Create. Implementacao propria.

/// Quanto liquido cabe, em mB.
pub const CAPACITY: i32 = 1_000;
/// Um derrame, e o que falta dele quando o liquido chega na peca.
const TICKS: i32 = 20;
const LANDS: i32 = 5;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Spout {
    /// O que falta do derrame. Zero, parado.
    pub left: i32,
}

impl Spout {
    /// Um tick. `ready` diz se ha uma peca a encher e liquido para ela. Devolve `true` no tick em
    /// que o liquido chega.
    pub fn tick(&mut self, ready: bool) -> bool {
        if self.left > 0 {
            self.left -= 1;
            return self.left == LANDS;
        }
        if ready {
            self.left = TICKS;
        }
        false
    }

    /// Se o jato aparece.
    pub fn pours(self) -> bool {
        self.left > LANDS
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_glue_lands_15_ticks_after_the_jet_starts_and_then_the_spout_rests() {
        let mut spout = Spout::default();
        let lands: Vec<_> = (0..60).filter(|_| spout.tick(true)).collect();
        assert_eq!(lands, [15, 36, 57]);
    }

    #[test]
    fn with_nothing_to_fill_it_waits() {
        let mut spout = Spout::default();
        assert!((0..40).all(|_| !spout.tick(false)) && spout == Spout::default());
        spout.tick(true);
        assert!(spout.pours());
        assert_eq!((0..40).filter(|_| spout.tick(false)).count(), 1);
        assert_eq!(spout, Spout::default());
    }
}
