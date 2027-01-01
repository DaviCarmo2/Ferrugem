// SPDX-License-Identifier: LGPL-3.0-only
// Origem: Create, https://github.com/Creators-of-Create/Create
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! O braco mecanico e as pecas que se montam aplicando um item de cada vez.
//!
//! Referencia de comportamento: `DeployerBlockEntity`, `BeltDeployerCallbacks` e
//! `SequencedAssemblyRecipe` do Create, com a receita do TerraFirmaGreg
//! (`kubejs/server_scripts/create/recipes.js:1416-1422`), a da valvula a vacuo e a do circuito
//! e a do de media tensao (`kubejs/server_scripts/tfg/machines/recipes.components.js:77-123`). Implementacao propria.

use super::press::GLUE;
use super::rotation::SPEED;

/// O caminho do braco, e quanto dele se vence por tick.
const REACH: i32 = 1_000;
const PER_TICK: i32 = 2 * SPEED;

/// Um passo de uma montagem.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// O braco aplica este item, no suporte.
    Item(&'static str),
    /// A prensa puxa o ar, na bacia. Leva a duracao na referencia.
    Vacuum(i32),
    /// O bocal derrama tantos mB deste liquido, no suporte.
    Fill(&'static str, i32),
}

use Step::{Fill, Item, Vacuum};

/// Uma montagem: a base passa por cada passo na ordem, tantas voltas.
#[derive(Debug, PartialEq, Eq)]
pub struct Assembly {
    pub base: &'static str,
    /// O que a base e enquanto nao fica pronta.
    pub unfinished: &'static str,
    pub steps: &'static [Step],
    pub loops: i32,
    pub result: &'static str,
}

pub static ASSEMBLIES: [Assembly; 4] = [
    Assembly {
        base: "frg:gold_plate",
        unfinished: "frg:incomplete_precision_mechanism",
        steps: &[
            Item("frg:gold_small_spring"),
            Item("frg:brass_small_gear"),
            Item("frg:wrought_iron_bolt"),
        ],
        loops: 3,
        result: "frg:precision_mechanism",
    },
    Assembly {
        base: "frg:resin_circuit_board",
        unfinished: "frg:unfinished_vacuum_tube",
        steps: &[
            Item("frg:steel_bolt"),
            Item("frg:copper_wire"),
            Item("frg:copper_wire"),
            Item("frg:glass_tube"),
            Vacuum(80),
        ],
        loops: 1,
        result: "frg:vacuum_tube",
    },
    Assembly {
        base: "frg:resin_printed_circuit_board",
        unfinished: "frg:unfinished_basic_electronic_circuit",
        steps: &[
            Item("frg:resistor"),
            Item("frg:resistor"),
            Item("frg:vacuum_tube"),
            Item("frg:vacuum_tube"),
            Item("frg:electron_tube"),
            Fill(GLUE, 50),
            Item("frg:steel_plate"),
        ],
        loops: 1,
        result: "frg:basic_electronic_circuit",
    },
    Assembly {
        base: "frg:phenolic_printed_circuit_board",
        unfinished: "frg:unfinished_good_electronic_circuit",
        steps: &[
            Item("frg:diode"),
            Item("frg:diode"),
            Item("frg:copper_wire"),
            Item("frg:copper_wire"),
            Item("frg:basic_electronic_circuit"),
            Item("frg:basic_electronic_circuit"),
            Item("frg:basic_electronic_circuit"),
            Item("frg:steel_plate"),
        ],
        loops: 1,
        result: "frg:good_electronic_circuit",
    },
];

impl Assembly {
    /// Quantos passos ela leva ao todo.
    pub fn length(&self) -> i32 {
        self.steps.len() as i32 * self.loops
    }

    /// O passo que falta depois de `done` passos.
    pub fn next(&self, done: i32) -> Step {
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

    #[test]
    fn a_vacuum_tube_takes_four_pieces_and_then_the_press() {
        let assembly = &ASSEMBLIES[1];
        let order: Vec<_> = (0..assembly.length()).map(|done| assembly.next(done)).collect();
        assert!(order[..4].iter().all(|step| matches!(step, Item(_))));
        assert_eq!(order[4..], [Vacuum(80)]);
    }

    #[test]
    fn a_circuit_takes_glue_before_its_last_plate() {
        let assembly = &ASSEMBLIES[2];
        let order: Vec<_> = (0..assembly.length()).map(|done| assembly.next(done)).collect();
        assert_eq!(order[5..], [Fill(GLUE, 50), Item("frg:steel_plate")]);
        let tubes = order.iter().filter(|step| **step == Item("frg:vacuum_tube")).count();
        assert_eq!((order.len(), tubes), (7, 2));
    }

    #[test]
    fn a_medium_voltage_circuit_takes_three_basic_ones() {
        let assembly = &ASSEMBLIES[3];
        let steps = |item| assembly.steps.iter().filter(|step| **step == Item(item)).count();
        let parts = ["frg:diode", "frg:copper_wire", ASSEMBLIES[2].result, "frg:steel_plate"];
        assert_eq!(parts.map(steps), [2, 2, 3, 1]);
        assert_eq!(assembly.length(), 8);
    }
}
