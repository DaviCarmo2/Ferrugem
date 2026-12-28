// SPDX-License-Identifier: LGPL-3.0-only
// Origem: Create: Vintage Improvements, https://github.com/SSWTLZZ69/Create-Vintage-Improvements
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! A prensa: desce sobre a bacia, trabalha e sobe.
//!
//! Referencia de comportamento: `VacuumChamberBlockEntity` do Create: Vintage Improvements, com a
//! receita da borracha crua do TerraFirmaGreg. Numeros em `docs/reference/RUBBER.md`, secao 6.
//! Implementacao propria. Uma diferenca: sem forca, aqui ela para onde esta, e nao so no trabalho.

use super::heat::{DEGREE, MilliC};
use super::pot::VULCANIZED;
use super::rotation::SPEED;

/// Ticks da cabeca para descer, e outros tantos para subir.
const MOVE_TICKS: i32 = 20;

/// O que a prensa tira de um liquido, com a bacia aquecida.
#[derive(Debug, PartialEq, Eq)]
pub struct Recipe {
    pub fluid: &'static str,
    pub mb: i32,
    pub result: &'static str,
    /// Duracao na referencia, de que sai o tempo de trabalho.
    duration: i32,
}

pub const RAW_RUBBER: &str = "tfg:raw_rubber";

pub static RECIPES: [Recipe; 1] =
    [Recipe { fluid: VULCANIZED, mb: 250, result: RAW_RUBBER, duration: 240 }];

impl Recipe {
    pub fn of(fluid: &str, mb: i32) -> Option<&'static Self> {
        RECIPES.iter().find(|recipe| recipe.fluid == fluid && recipe.mb <= mb)
    }

    /// Ticks de trabalho: cada metade de velocidade a menos soma quinze por centena de duracao.
    pub fn ticks(&self) -> i32 {
        let halves = (512 / SPEED).ilog2() as i32;
        (halves * (self.duration * 15 + 99).div_euclid(100) + 1).clamp(1, 512)
    }
}

/// O que esta embaixo da bacia a aquece a partir daqui: o terceiro dos sete niveis de calor da
/// forja, que vao ate 1600 graus.
pub const HEATED: MilliC = 1_600 * DEGREE / 3;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Press {
    /// Aperta, em vez de puxar o ar. Troca-se com a chave de boca.
    pub presses: bool,
    /// De 0, parada, a [`MOVE_TICKS`], embaixo.
    pub depth: i32,
    /// Ticks de trabalho que faltam. So conta com a cabeca embaixo.
    pub left: i32,
    pub rises: bool,
}

impl Press {
    pub fn is_idle(&self) -> bool {
        self.depth == 0
    }

    /// Troca o modo. So parada.
    pub fn switch(&mut self) -> bool {
        self.presses ^= self.is_idle();
        self.is_idle()
    }

    /// Um tick girando, com a receita que serve agora. Devolve `true` quando ela termina.
    pub fn tick(&mut self, recipe: Option<&Recipe>) -> bool {
        if self.rises {
            self.depth -= 1;
            self.rises = self.depth > 0;
        } else if self.depth == MOVE_TICKS {
            self.left -= 1;
            self.rises = self.left <= 0;
            return self.rises;
        } else if let Some(recipe) = recipe.filter(|_| self.is_idle()) {
            self.depth = 1;
            self.left = recipe.ticks();
        } else if !self.is_idle() {
            self.depth += 1;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RUBBER: &Recipe = &RECIPES[0];

    #[test]
    fn raw_rubber_takes_145_ticks_of_work_on_a_crank() {
        assert_eq!(RUBBER.ticks(), 145);
    }

    #[test]
    fn a_press_goes_down_works_and_comes_back() {
        let mut press = Press { presses: true, ..Press::default() };
        let ticks = 1 + (0..).take_while(|_| !press.tick(Some(RUBBER))).count() as i32;
        assert_eq!(ticks, MOVE_TICKS + 145);
        assert_eq!((press.depth, press.rises), (MOVE_TICKS, true));
        assert!((0..MOVE_TICKS - 1).all(|_| !press.tick(Some(RUBBER)) && !press.is_idle()));
        press.tick(None);
        assert!(press.is_idle() && !press.rises);
        // Sem receita, fica em cima.
        press.tick(None);
        assert!(press.is_idle());
    }

    #[test]
    fn the_mode_changes_only_at_rest() {
        let mut press = Press::default();
        assert!(press.switch() && press.presses);
        press.tick(Some(RUBBER));
        assert!(!press.switch() && press.presses);
    }

    #[test]
    fn a_basin_with_too_little_has_no_recipe() {
        assert_eq!(Recipe::of(VULCANIZED, 250), Some(RUBBER));
        assert_eq!(Recipe::of(VULCANIZED, 249), None);
        assert_eq!(Recipe::of("tfg:latex", 1_000), None);
    }
}
