//! Lascamento: uma grade 5x5 cheia, da qual cada clique tira uma celula.
//!
//! Referencia de comportamento: `KnappingPattern` e `KnappingContainer` do TerraFirmaCraft
//! embutido no TerraFirmaGreg Core 0.9.38, com os padroes de `recipes/clay_knapping`.
//! Implementacao propria. Ainda fora desta etapa: pedra, silex, couro e os moldes das outras
//! ferramentas.

pub const SIDE: usize = 5;
pub const CELLS: usize = SIDE * SIDE;
/// Argila gasta por peca, seja qual for o padrao.
pub const CLAY_COST: u32 = 5;

/// Um bit por celula, linha a linha. Ligado e a celula que ainda esta la.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grid(u32);

impl Default for Grid {
    fn default() -> Self {
        Self((1 << CELLS) - 1)
    }
}

impl Grid {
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

    /// O que o desenho atual faz, se fizer algo.
    pub fn result(self) -> Option<&'static Recipe> {
        CLAY.iter().find(|recipe| recipe.matches(self))
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct Recipe {
    pub result: &'static str,
    pub count: u32,
    /// `X` e celula mantida. Celulas fora do desenho tambem precisam ser mantidas.
    rows: &'static [&'static str],
}

pub const CLAY: [Recipe; 6] = [
    Recipe {
        result: "tfg:unfired_ceramic_vessel",
        count: 1,
        rows: &[" XXX ", "XXXXX", "XXXXX", "XXXXX", " XXX "],
    },
    Recipe {
        result: "tfg:unfired_ceramic_ingot_mold",
        count: 2,
        rows: &["XXXX", "X  X", "X  X", "X  X", "XXXX"],
    },
    Recipe {
        result: "tfg:unfired_ceramic_pickaxe_head_mold",
        count: 1,
        rows: &["XXXXX", "X   X", " XXX ", "XXXXX"],
    },
    Recipe {
        result: "tfg:unfired_ceramic_axe_head_mold",
        count: 1,
        rows: &["X XXX", "    X", "     ", "    X", "X XXX"],
    },
    Recipe {
        result: "tfg:unfired_ceramic_shovel_head_mold",
        count: 1,
        rows: &["X   X", "X   X", "X   X", "X   X", "XX XX"],
    },
    Recipe {
        result: "tfg:unfired_ceramic_hoe_head_mold",
        count: 1,
        rows: &["XXXXX", "     ", "  XXX", "XXXXX"],
    },
];

impl Recipe {
    /// Vale em qualquer posicao da grade, inclusive espelhado na horizontal.
    fn matches(&self, grid: Grid) -> bool {
        let (width, height) = (self.rows[0].len(), self.rows.len());
        (0..=SIDE - width).any(|x| {
            (0..=SIDE - height)
                .any(|y| self.matches_at(grid, x, y, false) || self.matches_at(grid, x, y, true))
        })
    }

    fn matches_at(&self, grid: Grid, left: usize, top: usize, mirror: bool) -> bool {
        let (width, height) = (self.rows[0].len(), self.rows.len());
        (0..CELLS).all(|cell| {
            let (x, y) = (cell % SIDE, cell / SIDE);
            let inside = (left..left + width).contains(&x) && (top..top + height).contains(&y);
            let kept = !inside || {
                let column = if mirror { width - 1 - (x - left) } else { x - left };
                self.rows[y - top].as_bytes()[column] == b'X'
            };
            grid.is_kept(cell) == kept
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tira as celulas marcadas com espaco.
    fn carve(rows: [&str; SIDE]) -> Grid {
        let mut grid = Grid::default();
        for (y, row) in rows.iter().enumerate() {
            for (x, cell) in row.bytes().enumerate() {
                if cell == b' ' {
                    assert!(grid.remove(y * SIDE + x));
                }
            }
        }
        grid
    }

    #[test]
    fn a_full_or_empty_grid_makes_nothing() {
        assert_eq!(Grid::default().result(), None);
        assert_eq!(carve(["     "; SIDE]).result(), None);
    }

    #[test]
    fn four_corners_make_a_vessel() {
        let grid = carve([" XXX ", "XXXXX", "XXXXX", "XXXXX", " XXX "]);
        assert_eq!(grid.result(), Some(&CLAY[0]));
    }

    #[test]
    fn the_mold_works_on_either_side_of_the_grid() {
        for rows in [
            ["XXXXX", "X  XX", "X  XX", "X  XX", "XXXXX"],
            ["XXXXX", "XX  X", "XX  X", "XX  X", "XXXXX"],
        ] {
            let recipe = carve(rows).result().unwrap();
            assert_eq!((recipe.result, recipe.count), ("tfg:unfired_ceramic_ingot_mold", 2));
        }
    }

    /// Cada desenho faz a propria peca, encostado no topo ou na base, dos dois lados do espelho.
    #[test]
    fn every_pattern_makes_only_its_own_piece() {
        for recipe in &CLAY {
            let (width, height) = (recipe.rows[0].len(), recipe.rows.len());
            for top in [0, SIDE - height] {
                for mirror in [false, true] {
                    let mut grid = Grid::default();
                    for (y, row) in recipe.rows.iter().enumerate() {
                        assert_eq!(row.len(), width);
                        for (x, _) in row.bytes().enumerate().filter(|(_, cell)| *cell == b' ') {
                            let x = if mirror { width - 1 - x } else { x };
                            assert!(grid.remove((top + y) * SIDE + x));
                        }
                    }
                    assert_eq!(grid.result(), Some(recipe));
                }
            }
        }
    }

    #[test]
    fn one_cell_too_many_spoils_it() {
        let mut grid = carve([" XXX ", "XXXXX", "XXXXX", "XXXXX", " XXX "]);
        assert!(grid.remove(12));
        assert_eq!(grid.result(), None);
    }

    #[test]
    fn a_cell_leaves_only_once_and_strangers_are_refused() {
        let mut grid = Grid::default();
        assert!(grid.remove(24));
        assert!(!grid.remove(24));
        assert!(!grid.remove(25));
        assert!(!grid.remove(usize::MAX));
    }
}
