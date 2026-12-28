// SPDX-License-Identifier: EUPL-1.2
// Origem: ArborFirmaCraft, https://github.com/Therighthon/ArborFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! Torneira: a seiva que uma arvore viva pinga no recipiente debaixo dela.
//!
//! Referencia de comportamento: `TapBlockEntity` do ArborFirmaCraft, com as arvores e os volumes do
//! TerraFirmaGreg (`kubejs/server_scripts/tfg/primitive/recipes.rubber.js` e `recipes.wax.js`).
//! Numeros e fontes em `docs/reference/RUBBER.md`. Implementacao propria.
//!
//! As arvores ainda sao do jogo base: a da selva faz o papel da sumauma, e o pinheiro, o do
//! abeto-vermelho. A temperatura minima da referencia nao entra, porque os biomas em que as duas
//! nascem ja a cumprem.

/// Uma torneira sozinha na tora pinga a cada tantos ticks. Varias dividem a mesma seiva.
pub const DRIP_TICKS: i64 = 20;
/// Ate onde o tronco e seguido para cima. A arvore mais alta do jogo base tem 31 toras.
const TALLEST: i32 = 48;

pub const LATEX: &str = "tfg:latex";
pub const PITCH: &str = "tfg:conifer_pitch";

/// O que uma arvore da.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sap {
    pub log: &'static str,
    pub fluid: &'static str,
    /// mB por pingo.
    pub mb: i32,
}

pub const SAPS: [Sap; 2] = [
    Sap { log: "minecraft:jungle_log", fluid: LATEX, mb: 4 },
    Sap { log: "minecraft:spruce_log", fluid: PITCH, mb: 4 },
];

/// Se cai um pingo neste tick, com `taps` torneiras na mesma tora.
pub fn drips(now: i64, taps: usize) -> bool {
    now.rem_euclid(DRIP_TICKS * (taps as i64).max(1)) == 0
}

/// O que ha em volta do tronco.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    /// Tora em pe, igual a da torneira.
    Trunk,
    /// Folha que nasceu com a arvore, e nao posta por alguem.
    Leaves,
    Other,
}

/// Se a tora em `pos` e de uma arvore em pe: tem tronco em cima e embaixo, e ele chega a copa.
///
/// A referencia marca as toras que nasceram com a arvore. As do jogo base nao trazem essa marca, e
/// a copa faz o papel dela.
pub fn is_living([x, y, z]: [i32; 3], mut look: impl FnMut([i32; 3]) -> Cell) -> bool {
    if look([x, y + 1, z]) != Cell::Trunk || look([x, y - 1, z]) != Cell::Trunk {
        return false;
    }
    for up in y + 1..y + TALLEST {
        let sides = [[x + 1, up, z], [x - 1, up, z], [x, up, z + 1], [x, up, z - 1]];
        if sides.into_iter().any(|side| look(side) == Cell::Leaves) {
            return true;
        }
        match look([x, up + 1, z]) {
            Cell::Trunk => {}
            top => return top == Cell::Leaves,
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Um tronco de `trunk` alturas em (0, 0), com `leaves` onde houver folha.
    fn tree(trunk: std::ops::Range<i32>, leaves: &[[i32; 3]]) -> impl Fn([i32; 3]) -> Cell {
        move |at @ [x, y, z]| {
            if x == 0 && z == 0 && trunk.contains(&y) {
                Cell::Trunk
            } else if leaves.contains(&at) {
                Cell::Leaves
            } else {
                Cell::Other
            }
        }
    }

    #[test]
    fn many_taps_on_one_log_share_the_same_sap() {
        let [latex, pitch] = SAPS;
        assert_eq!((latex.fluid, pitch.fluid), (LATEX, PITCH));
        for taps in 1..=4 {
            let drips = (1..=24_000).filter(|now| drips(*now, taps)).count() as i32;
            assert_eq!(drips * taps as i32 * latex.mb, 4_800, "{taps} torneiras");
        }
        // Sem nenhuma contada, vale como uma.
        assert!(drips(20, 0) && !drips(21, 0));
    }

    #[test]
    fn a_standing_tree_gives_sap_from_any_log_between_the_ends() {
        let crown = [[0, 8, 0], [1, 6, 0]];
        let tree = tree(0..8, &crown);
        for y in 1..=6 {
            assert!(is_living([0, y, 0], &tree), "tora {y}");
        }
        // A da base e a do topo nao tem tronco dos dois lados.
        assert!(!is_living([0, 0, 0], &tree) && !is_living([0, 7, 0], &tree));
    }

    #[test]
    fn a_bare_or_cut_trunk_gives_nothing() {
        assert!(!is_living([0, 3, 0], tree(0..8, &[])));
        // Cortado no meio: quem ficou debaixo do corte perdeu a copa.
        let cut = |gap: i32| {
            move |at: [i32; 3]| {
                if at == [0, gap, 0] { Cell::Other } else { tree(0..8, &[[0, 8, 0]])(at) }
            }
        };
        assert!(!is_living([0, 3, 0], cut(5)));
        assert!(is_living([0, 4, 0], cut(2)));
        // Uma coluna sem fim nao prende o jogo.
        assert!(!is_living([0, 0, 0], tree(-9..9_999, &[])));
    }
}
