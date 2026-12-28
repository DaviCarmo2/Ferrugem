// SPDX-License-Identifier: LGPL-3.0-only
// Origem: Create, https://github.com/Creators-of-Create/Create
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! O braco mecanico e as pecas que se montam aplicando um item de cada vez.
//!
//! Referencia de comportamento: `DeployerBlockEntity`, `BeltDeployerCallbacks` e
//! `SequencedAssemblyRecipe` do Create, com a receita do TerraFirmaGreg
//! (`kubejs/server_scripts/create/recipes.js:1416-1422`). Implementacao propria.

use super::rotation::SPEED;

/// O caminho do braco, e quanto dele se vence por tick.
const REACH: i32 = 1_000;
const PER_TICK: i32 = 2 * SPEED;

/// Uma montagem: a base recebe cada item na ordem, tantas voltas.
#[derive(Debug, PartialEq, Eq)]
pub struct Assembly {
    pub base: &'static str,
    /// O que a base e enquanto nao fica pronta.
    pub unfinished: &'static str,
    pub steps: &'static [&'static str],
    pub loops: i32,
    pub result: &'static str,
}

pub static ASSEMBLIES: [Assembly; 1] = [Assembly {
    base: "tfg:gold_plate",
    unfinished: "tfg:incomplete_precision_mechanism",
    steps: &["tfg:gold_small_spring", "tfg:brass_small_gear", "tfg:wrought_iron_bolt"],
    loops: 3,
    result: "tfg:precision_mechanism",
}];

impl Assembly {
    /// Quantas aplicacoes ela leva ao todo.
    pub fn length(&self) -> i32 {
        self.steps.len() as i32 * self.loops
    }

    /// O item que falta depois de `done` aplicacoes.
    pub fn next(&self, done: i32) -> &'static str {
        self.steps[done.rem_euclid(self.steps.len() as i32) as usize]
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Deployer {
    /// O que falta do caminho deste movimento. Zero, parado.
    pub left: i32,
    /// Ja tocou a peca e esta voltando.
    pub returns: bool,
}

impl Deployer {
    /// Um tick girando. `ready` diz se ha o que fazer embaixo. Devolve `true` no tick em que toca a
    /// peca.
    pub fn tick(&mut self, ready: bool) -> bool {
        if self.left > 0 {
            self.left -= PER_TICK;
            if self.left > 0 {
                return false;
            }
            self.left = if self.returns { 0 } else { REACH };
            self.returns = !self.returns;
            return self.returns;
        }
        if ready {
            self.left = REACH;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_arm_touches_the_piece_once_every_33_ticks() {
        let mut arm = Deployer::default();
        let touches: Vec<_> = (0..100).filter(|_| arm.tick(true)).collect();
        assert_eq!(touches, [16, 49, 82]);
    }

    #[test]
    fn with_nothing_below_the_arm_comes_back_and_waits() {
        let mut arm = Deployer::default();
        assert!(!arm.tick(false) && arm == Deployer::default());
        arm.tick(true);
        assert_eq!((0..40).filter(|_| arm.tick(false)).count(), 1);
        assert_eq!(arm, Deployer::default());
    }

    #[test]
    fn a_precision_mechanism_takes_nine_pieces_in_order() {
        let assembly = &ASSEMBLIES[0];
        assert_eq!(assembly.length(), 9);
        let order: Vec<_> = (0..9).map(|done| assembly.next(done)).collect();
        assert_eq!(order[..3], *assembly.steps);
        assert_eq!(order[..3], order[6..]);
    }
}
