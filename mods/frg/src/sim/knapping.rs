// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! Lascamento: uma grade 5x5 cheia, da qual cada clique tira uma celula.
//!
//! Referencia de comportamento: `KnappingPattern` e `KnappingContainer` do TerraFirmaCraft
//! embutido no TerraFirmaGreg Core 0.9.38, com os padroes de argila de `recipes/clay_knapping` e
//! os de pedra de `kubejs/server_scripts/tfg/primitive/recipes.knapping.js`. Implementacao
//! propria. Ainda fora desta etapa: silex, couro e os moldes das outras ferramentas.

pub const SIDE: usize = 5;
pub const CELLS: usize = SIDE * SIDE;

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
}

/// Algo que se lasca na mao.
#[derive(Debug, PartialEq, Eq)]
pub struct Material {
    pub item: &'static str,
    /// Quantos precisam estar na mao para comecar.
    pub needed: u32,
    /// Quantos uma peca gasta, seja qual for o desenho.
    pub cost: u32,
    /// Gasto no primeiro golpe, mesmo que nada saia. Sem isto, so ao receber a peca.
    pub pays_first: bool,
    /// O que se espera das celulas fora do desenho: mantidas ou tiradas.
    outside: bool,
    pub recipes: &'static [Recipe],
}

#[derive(Debug, PartialEq, Eq)]
pub struct Recipe {
    pub result: &'static str,
    pub count: u32,
    /// `X` e celula mantida.
    rows: &'static [&'static str],
}

/// Tres tijolos, de argila comum ou refrataria.
const BRICKS: &[&str] = &["XXXXX", "     ", "XXXXX", "     ", "XXXXX"];

pub static CLAY: Material = Material {
    item: "minecraft:clay_ball",
    needed: 5,
    cost: 5,
    pays_first: false,
    outside: true,
    recipes: &[
        Recipe {
            result: "frg:unfired_ceramic_vessel",
            count: 1,
            rows: &[" XXX ", "XXXXX", "XXXXX", "XXXXX", " XXX "],
        },
        Recipe {
            result: "frg:unfired_ceramic_ingot_mold",
            count: 2,
            rows: &["XXXX", "X  X", "X  X", "X  X", "XXXX"],
        },
        Recipe {
            result: "frg:unfired_ceramic_pickaxe_head_mold",
            count: 1,
            rows: &["XXXXX", "X   X", " XXX ", "XXXXX"],
        },
        Recipe {
            result: "frg:unfired_ceramic_axe_head_mold",
            count: 1,
            rows: &["X XXX", "    X", "     ", "    X", "X XXX"],
        },
        Recipe {
            result: "frg:unfired_ceramic_shovel_head_mold",
            count: 1,
            rows: &["X   X", "X   X", "X   X", "X   X", "XX XX"],
        },
        Recipe {
            result: "frg:unfired_ceramic_hoe_head_mold",
            count: 1,
            rows: &["XXXXX", "     ", "  XXX", "XXXXX"],
        },
        Recipe {
            result: "frg:unfired_ceramic_pot",
            count: 1,
            rows: &["X   X", "X   X", "X   X", "XXXXX", " XXX "],
        },
        Recipe { result: "frg:unfired_brick", count: 3, rows: BRICKS },
    ],
};

pub static FIRE_CLAY: Material = Material {
    item: "frg:fire_clay",
    needed: 5,
    cost: 5,
    pays_first: false,
    outside: true,
    recipes: &[
        Recipe {
            result: "frg:unfired_crucible",
            count: 1,
            rows: &["X   X", "X   X", "X   X", "X   X", "XXXXX"],
        },
        Recipe {
            result: "frg:unfired_fire_brick",
            count: 3,
            rows: BRICKS,
        },
    ],
};

pub static ROCK: Material = Material {
    item: "frg:loose_rock",
    needed: 2,
    cost: 1,
    pays_first: true,
    outside: false,
    recipes: &[
        Recipe {
            result: "frg:stone_axe_head",
            count: 1,
            rows: &[" X   ", "XXXX ", "XXXXX", "XXXX ", " X   "],
        },
        Recipe {
            result: "frg:stone_hammer_head",
            count: 1,
            rows: &["XXXXX", "XXXXX", "  X  "],
        },
        Recipe { result: "frg:stone_hoe_head", count: 1, rows: &["XXXXX", "   XX"] },
        Recipe {
            result: "frg:stone_hoe_head",
            count: 2,
            rows: &["XXXXX", "XX   ", "     ", "XXXXX", "XX   "],
        },
        Recipe {
            result: "frg:stone_hoe_head",
            count: 2,
            rows: &["XXXXX", "XX   ", "     ", "XXXXX", "   XX"],
        },
        Recipe {
            result: "frg:stone_knife_head",
            count: 1,
            rows: &["X ", "XX", "XX", "XX", "XX"],
        },
        Recipe {
            result: "frg:stone_knife_head",
            count: 2,
            rows: &["X  X ", "XX XX", "XX XX", "XX XX", "XX XX"],
        },
        Recipe {
            result: "frg:stone_knife_head",
            count: 2,
            rows: &["X   X", "XX XX", "XX XX", "XX XX", "XX XX"],
        },
        Recipe {
            result: "frg:stone_knife_head",
            count: 2,
            rows: &[" X X ", "XX XX", "XX XX", "XX XX", "XX XX"],
        },
        Recipe {
            result: "frg:stone_shovel_head",
            count: 1,
            rows: &["XXX", "XXX", "XXX", "XXX", " X "],
        },
    ],
};

pub static MATERIALS: [&Material; 3] = [&CLAY, &ROCK, &FIRE_CLAY];

impl Material {
    /// O que o desenho faz, se fizer algo.
    pub fn result(&self, grid: Grid) -> Option<&'static Recipe> {
        self.recipes.iter().find(|recipe| recipe.matches(grid, self.outside))
    }
}

impl Recipe {
    /// Vale em qualquer posicao da grade, inclusive espelhado na horizontal.
    fn matches(&self, grid: Grid, outside: bool) -> bool {
        let (width, height) = (self.rows[0].len(), self.rows.len());
        (0..=SIDE - width).any(|x| {
            (0..=SIDE - height).any(|y| {
                [false, true].into_iter().any(|mirror| self.drawn(x, y, mirror, outside) == grid)
            })
        })
    }

    /// A grade com este desenho a partir de (`left`, `top`).
    fn drawn(&self, left: usize, top: usize, mirror: bool, outside: bool) -> Grid {
        let (width, height) = (self.rows[0].len(), self.rows.len());
        let kept = |cell: &usize| {
            let (x, y) = (cell % SIDE, cell / SIDE);
            if !(left..left + width).contains(&x) || !(top..top + height).contains(&y) {
                return outside;
            }
            let column = if mirror { width - 1 - (x - left) } else { x - left };
            self.rows[y - top].as_bytes()[column] == b'X'
        };
        Grid((0..CELLS).filter(kept).fold(0, |cells, cell| cells | 1 << cell))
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
        for material in MATERIALS {
            assert_eq!(material.result(Grid::default()), None);
            assert_eq!(material.result(carve(["     "; SIDE])), None);
        }
    }

    #[test]
    fn four_corners_make_a_vessel() {
        let grid = carve([" XXX ", "XXXXX", "XXXXX", "XXXXX", " XXX "]);
        assert_eq!(CLAY.result(grid), Some(&CLAY.recipes[0]));
    }

    #[test]
    fn the_mold_works_on_either_side_of_the_grid() {
        for rows in [
            ["XXXXX", "X  XX", "X  XX", "X  XX", "XXXXX"],
            ["XXXXX", "XX  X", "XX  X", "XX  X", "XXXXX"],
        ] {
            let recipe = CLAY.result(carve(rows)).unwrap();
            assert_eq!((recipe.result, recipe.count), ("frg:unfired_ceramic_ingot_mold", 2));
        }
    }

    /// Na pedra, o que esta fora da cabeca tambem sai.
    #[test]
    fn stone_heads_are_what_is_left_of_the_rock() {
        let axe = carve([" X   ", "XXXX ", "XXXXX", "XXXX ", " X   "]);
        assert_eq!(ROCK.result(axe), Some(&ROCK.recipes[0]));
        let knife = ROCK.result(carve(["  X  ", "  XX ", "  XX ", "  XX ", "  XX "])).unwrap();
        assert_eq!((knife.result, knife.count), ("frg:stone_knife_head", 1));
        let two = ROCK.result(carve(["X   X", "XX XX", "XX XX", "XX XX", "XX XX"])).unwrap();
        assert_eq!((two.result, two.count), ("frg:stone_knife_head", 2));
        let hoe = carve(["XXXXX", "XX   ", "XXXXX", "XXXXX", "XXXXX"]);
        assert_eq!(ROCK.result(hoe), None, "sobrou pedra fora do desenho");
    }

    /// Cada desenho faz a propria peca em qualquer lugar da grade, dos dois lados do espelho.
    #[test]
    fn every_pattern_makes_only_its_own_piece() {
        for material in MATERIALS {
            for recipe in material.recipes {
                let (width, height) = (recipe.rows[0].len(), recipe.rows.len());
                assert!(recipe.rows.iter().all(|row| row.len() == width));
                for (x, y) in
                    (0..=SIDE - width).flat_map(|x| (0..=SIDE - height).map(move |y| (x, y)))
                {
                    for mirror in [false, true] {
                        let grid = recipe.drawn(x, y, mirror, material.outside);
                        assert_eq!(material.result(grid), Some(recipe));
                    }
                }
            }
        }
    }

    #[test]
    fn one_cell_too_many_spoils_it() {
        let mut grid = carve([" XXX ", "XXXXX", "XXXXX", "XXXXX", " XXX "]);
        assert!(grid.remove(12));
        assert_eq!(CLAY.result(grid), None);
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
