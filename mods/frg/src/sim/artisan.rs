// SPDX-License-Identifier: LGPL-3.0-only
// Origem: TerraFirmaGreg Core, https://github.com/TerraFirmaGreg-Team/Core-Modern
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! Mesa de artesao: dois materiais e duas ferramentas abrem uma grade 6x6 cheia, da qual cada
//! clique tira uma celula.
//!
//! Referencia de comportamento: `ArtisanTableBlockEntity`, `ArtisanPattern` e `ArtisanType` do
//! TerraFirmaGreg Core, com os desenhos de
//! `kubejs/server_scripts/tfg/primitive/recipes.artisan_table.js`. Regras em
//! `docs/reference/FIRST_MACHINES.md`. Implementacao propria. Aqui todo desenho ocupa a grade
//! inteira, entao so falta experimentar o espelhado.

pub const HAMMER: &str = "frg:stone_hammer";
pub const MALLET: &str = "frg:wooden_mallet";
pub const SCREWDRIVER: &str = "frg:copper_screwdriver";
pub const WIRE_CUTTER: &str = "frg:copper_wire_cutter";

pub const SIDE: usize = 6;
pub const CELLS: usize = SIDE * SIDE;
/// Espacos de material, e outros tantos de ferramenta.
pub const PAIR: usize = 2;

/// Um bit por celula, linha a linha. Ligado e a celula que ainda esta la.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grid(u64);

impl Default for Grid {
    fn default() -> Self {
        Self((1 << CELLS) - 1)
    }
}

impl Grid {
    /// O desenho salvo. O que passar da grade e ignorado.
    pub fn from_bits(bits: u64) -> Self {
        Self(bits & Self::default().0)
    }

    pub fn bits(self) -> u64 {
        self.0
    }

    /// Uma linha por numero: os numeros de uma tela so levam 16 bits cada um.
    pub fn rows(self) -> [i32; SIDE] {
        std::array::from_fn(|row| (self.0 >> (row * SIDE) & 0b11_1111) as i32)
    }

    pub fn from_rows(rows: [i32; SIDE]) -> Self {
        let row = |row: i32| (row & 0b11_1111) as u64;
        Self(rows.into_iter().rev().fold(0, |bits, next| bits << SIDE | row(next)))
    }

    pub fn is_kept(self, cell: usize) -> bool {
        cell < CELLS && self.0 >> cell & 1 == 1
    }

    /// Tira a celula. Devolve `false` se ela nao existe ou ja saiu.
    pub fn remove(&mut self, cell: usize) -> bool {
        let kept = self.is_kept(cell);
        if kept {
            self.0 &= !(1 << cell);
        }
        kept
    }
}

/// O que se faz na mesa com um par de ferramentas.
#[derive(Debug, PartialEq, Eq)]
pub struct Craft {
    /// Cada material e quanto uma peca gasta dele.
    pub inputs: &'static [(&'static str, u32)],
    pub tools: [&'static str; PAIR],
    pub recipes: &'static [Recipe],
}

#[derive(Debug, PartialEq, Eq)]
pub struct Recipe {
    pub result: &'static str,
    /// `X` e celula mantida.
    rows: [&'static str; SIDE],
}

/// Moldes de fundicao: bater com o martelo por cima do maco.
pub static CASTING_MOLD: Craft = Craft {
    inputs: &[("frg:empty_mold", 1)],
    tools: [HAMMER, MALLET],
    recipes: &[
        Recipe {
            result: "frg:plate_mold",
            rows: ["XXXXXX", "X    X", "X    X", "X    X", "X    X", "XXXXXX"],
        },
        Recipe {
            result: "frg:ingot_mold",
            rows: ["XXXXXX", "XX  XX", "XX  XX", "XX  XX", "XX  XX", "XXXXXX"],
        },
        Recipe {
            result: "frg:ball_mold",
            rows: ["XXXXXX", "XX  XX", "X    X", "X    X", "XX  XX", "XXXXXX"],
        },
        // O molde vazado de lado a lado: nada fica da grade.
        Recipe { result: "frg:block_mold", rows: ["      "; SIDE] },
    ],
};

/// As trilhas de cobre de uma placa de resina.
pub static RESIN_BOARD: Craft = Craft {
    inputs: &[("frg:resin_circuit_board", 1), ("frg:copper_wire", 8)],
    tools: [SCREWDRIVER, WIRE_CUTTER],
    recipes: &[Recipe {
        result: "frg:resin_printed_circuit_board",
        rows: ["X XXXX", "  XX X", "X  X X", "X XX X", " XXX X", "XXX  X"],
    }],
};

/// As da placa fenolica sao de prata.
pub static PHENOLIC_BOARD: Craft = Craft {
    inputs: &[("frg:phenolic_circuit_board", 1), ("frg:silver_wire", 8)],
    tools: [SCREWDRIVER, WIRE_CUTTER],
    recipes: &[Recipe {
        result: "frg:phenolic_printed_circuit_board",
        rows: ["X  XX ", " XXXX ", "XX X  ", "XX XXX", "XX XX ", "  XX  "],
    }],
};

pub static CRAFTS: [&Craft; 3] = [&CASTING_MOLD, &RESIN_BOARD, &PHENOLIC_BOARD];

impl Craft {
    /// O que estes materiais e estas ferramentas abrem. A ordem dos dois pares nao importa.
    pub fn of(
        materials: [Option<(&str, u32)>; PAIR],
        tools: [Option<&str>; PAIR],
    ) -> Option<&'static Self> {
        CRAFTS.into_iter().find(|craft| {
            craft.spends(materials).is_some()
                && craft.tools.iter().all(|tool| tools.contains(&Some(tool)))
        })
    }

    /// Quanto sai de cada espaco de material por peca, se der para fazer uma.
    pub fn spends(&self, materials: [Option<(&str, u32)>; PAIR]) -> Option<[u32; PAIR]> {
        let mut spent = [0; PAIR];
        for (item, count) in self.inputs {
            // As duas pilhas podem ser do mesmo material, e a conta soma as duas.
            let mut left = *count;
            for (held, spent) in materials.iter().zip(&mut spent) {
                if let Some((_, held)) = held.filter(|(held, _)| held == item) {
                    let used = left.min(held);
                    *spent += used;
                    left -= used;
                }
            }
            if left > 0 {
                return None;
            }
        }
        Some(spent)
    }

    /// O que o desenho faz, se fizer algo.
    pub fn result(&self, grid: Grid) -> Option<&'static Recipe> {
        self.recipes
            .iter()
            .find(|recipe| [false, true].into_iter().any(|mirror| recipe.drawn(mirror) == grid))
    }
}

impl Recipe {
    pub fn drawn(&self, mirror: bool) -> Grid {
        let kept = |cell: &usize| {
            let column = if mirror { SIDE - 1 - cell % SIDE } else { cell % SIDE };
            self.rows[cell / SIDE].as_bytes()[column] == b'X'
        };
        Grid((0..CELLS).filter(kept).fold(0, |cells, cell| cells | 1 << cell))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOARD: Option<(&str, u32)> = Some(("frg:resin_circuit_board", 3));
    const WIRES: Option<(&str, u32)> = Some(("frg:copper_wire", 8));
    const CUTTERS: [Option<&str>; PAIR] = [Some(WIRE_CUTTER), Some(SCREWDRIVER)];

    #[test]
    fn the_order_of_the_slots_does_not_matter() {
        for materials in [[BOARD, WIRES], [WIRES, BOARD]] {
            assert_eq!(Craft::of(materials, CUTTERS), Some(&RESIN_BOARD));
        }
        assert_eq!(RESIN_BOARD.spends([BOARD, WIRES]), Some([1, 8]));
        assert_eq!(RESIN_BOARD.spends([WIRES, BOARD]), Some([8, 1]));
        let mold = [None, Some(("frg:empty_mold", 1))];
        assert_eq!(Craft::of(mold, [Some(HAMMER), Some(MALLET)]), Some(&CASTING_MOLD));
        assert_eq!(CASTING_MOLD.spends(mold), Some([0, 1]));
    }

    #[test]
    fn a_missing_wire_or_tool_keeps_the_grid_closed() {
        let seven = Some(("frg:copper_wire", 7));
        assert_eq!(Craft::of([BOARD, seven], CUTTERS), None);
        assert_eq!(Craft::of([BOARD, None], CUTTERS), None);
        assert_eq!(Craft::of([BOARD, WIRES], [Some(SCREWDRIVER), None]), None);
        assert_eq!(Craft::of([BOARD, WIRES], [Some(SCREWDRIVER); PAIR]), None);
        assert_eq!(Craft::of([None; PAIR], [None; PAIR]), None);
    }

    /// As duas placas usam as mesmas ferramentas: o fio e que diz qual e.
    #[test]
    fn each_board_asks_for_its_own_wire() {
        let silver = Some(("frg:silver_wire", 8));
        let phenolic = Some(("frg:phenolic_circuit_board", 1));
        assert_eq!(Craft::of([phenolic, silver], CUTTERS), Some(&PHENOLIC_BOARD));
        assert_eq!(Craft::of([phenolic, WIRES], CUTTERS), None);
        assert_eq!(Craft::of([BOARD, silver], CUTTERS), None);
    }

    /// Um tipo sem segundo material nao se importa com o que esta no outro espaco.
    #[test]
    fn two_piles_of_the_same_material_count_together() {
        let half = Some(("frg:copper_wire", 5));
        assert_eq!(RESIN_BOARD.spends([half, half]), None, "falta a placa");
        let molds = [Some(("frg:empty_mold", 2)), Some(("frg:empty_mold", 1))];
        assert_eq!(CASTING_MOLD.spends(molds), Some([1, 0]));
        assert_eq!(CASTING_MOLD.spends([molds[0], WIRES]), Some([1, 0]));
    }

    #[test]
    fn every_pattern_makes_only_its_own_piece_and_mirrors_it() {
        for craft in CRAFTS {
            assert_eq!(craft.result(Grid::default()), None);
            for recipe in craft.recipes {
                assert!(recipe.rows.iter().all(|row| row.len() == SIDE));
                for mirror in [false, true] {
                    let mut grid = recipe.drawn(mirror);
                    assert_eq!(craft.result(grid), Some(recipe));
                    // So o molde de bloco sai da grade vazia.
                    let Some(kept) = (0..CELLS).find(|cell| grid.is_kept(*cell)) else {
                        assert_eq!(recipe.result, "frg:block_mold");
                        continue;
                    };
                    assert!(grid.remove(kept));
                    assert_ne!(craft.result(grid), Some(recipe), "uma celula a menos estraga");
                }
            }
        }
    }

    #[test]
    fn the_grid_survives_the_numbers_of_the_screen_and_a_damaged_save() {
        let mut grid = RESIN_BOARD.recipes[0].drawn(false);
        assert_eq!(Grid::from_rows(grid.rows()), grid);
        assert_eq!(Grid::from_rows(Grid::default().rows()), Grid::default());
        assert_eq!(Grid::from_bits(u64::MAX), Grid::default());
        assert!(grid.remove(35));
        assert!(!grid.remove(35));
        assert!(!grid.remove(CELLS));
        assert!(!grid.remove(usize::MAX));
        assert!(grid.rows().into_iter().all(|row| (0..64).contains(&row)));
    }
}
