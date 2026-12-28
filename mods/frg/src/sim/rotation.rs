// SPDX-License-Identifier: LGPL-3.0-only
// Origem: Create, https://github.com/Creators-of-Create/Create
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! Forca de eixo: quais pecas giram juntas e quanto esforco a manivela aguenta.
//!
//! Referencia de comportamento: `RotationPropagator` e `KineticNetwork` do Create, com os numeros
//! do TerraFirmaGreg (`defaultconfigs/create-server.toml:217-315` e `greate-server.toml:54`). Implementacao propria.
//!
//! So ha eixos retos e rodas pequenas. Por isso tudo gira na velocidade da manivela, e nada trava:
//! o sentido de cada peca depende so da casa em que ela esta, como em um tabuleiro de xadrez.

use std::collections::{HashSet, VecDeque};

use super::grid::{Pos, SIDES, beside};

/// Rotacoes por minuto da manivela.
pub const SPEED: i32 = 32;
/// Quantos ticks ela gira a cada clique.
pub const PUSH_TICKS: i32 = 10;
/// O esforco que uma manivela aguenta: 2 por rotacao.
pub const STRENGTH: i32 = 2 * SPEED;
/// O que as maquinas gastam: 0,25, 0,5 e 1 por rotacao.
pub const DEPLOYER_LOAD: i32 = SPEED / 4;
pub const PRESS_LOAD: i32 = SPEED / 2;
pub const PUMP_LOAD: i32 = SPEED;
/// O que a bomba leva por tick, em mB: metade das rotacoes.
pub const PUMP_MB: i32 = SPEED / 2;
/// Uma rede maior do que isto nao gira.
const LARGEST: usize = 256;

/// A altura, na ordem de [`axis_of`].
pub const UPRIGHT: usize = 0;

/// O eixo de um lado: 0 para cima e baixo, 1 para norte e sul, 2 para oeste e leste.
pub fn axis_of(side: usize) -> usize {
    side / 2
}

/// Se a face de normal `face`, em x, y e z, fica em uma das pontas de `axis`.
pub fn is_end(axis: usize, face: Pos) -> bool {
    SIDES.iter().position(|side| *side == face).is_some_and(|side| axis_of(side) == axis)
}

/// Uma peca que gira.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Part {
    /// Os lados em que ha uma ponta de eixo.
    pub ends: [bool; SIDES.len()],
    /// Em torno de que eixo ela tem dentes.
    pub teeth: Option<usize>,
    /// O esforco que gasta.
    pub load: i32,
    /// O esforco que aguenta: so uma manivela em uso.
    pub strength: i32,
}

impl Part {
    /// Um eixo de lado a lado do bloco.
    pub fn shaft(axis: usize) -> Self {
        Self { ends: std::array::from_fn(|side| axis_of(side) == axis), ..Self::default() }
    }

    pub fn cogwheel(axis: usize) -> Self {
        Self { teeth: Some(axis), ..Self::shaft(axis) }
    }

    /// Uma manivela com a ponta do eixo em `side`.
    pub fn crank(side: usize, turns: bool) -> Self {
        let strength = if turns { STRENGTH } else { 0 };
        Self { ends: std::array::from_fn(|end| end == side), strength, ..Self::default() }
    }

    /// Se esta peca move a vizinha do lado `side`: ponta com ponta, ou dente com dente.
    fn drives(&self, side: usize, other: &Self) -> bool {
        let meshes = |axis| axis_of(side) != axis && other.teeth == Some(axis);
        (self.ends[side] && other.ends[side ^ 1]) || self.teeth.is_some_and(meshes)
    }
}

/// O que esta ligado entre si, gire ou nao.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Network {
    pub parts: Vec<Pos>,
    pub load: i32,
    pub strength: i32,
}

impl Network {
    pub fn is_overloaded(&self) -> bool {
        self.load > self.strength || self.parts.len() > LARGEST
    }
}

/// Segue tudo o que se liga a peca em `start`. `look` diz o que ha em cada posicao.
pub fn follow(start: Pos, mut look: impl FnMut(Pos) -> Option<Part>) -> Network {
    let mut network = Network::default();
    let Some(first) = look(start) else { return network };
    let mut seen = HashSet::from([start]);
    let mut queue = VecDeque::from([(start, first)]);
    while let Some((pos, part)) = queue.pop_front() {
        network.parts.push(pos);
        network.load += part.load;
        network.strength += part.strength;
        if network.parts.len() > LARGEST {
            break;
        }
        for side in 0..SIDES.len() {
            let at = beside(pos, side);
            if seen.contains(&at) {
                continue;
            }
            if let Some(other) = look(at).filter(|other| part.drives(side, other)) {
                seen.insert(at);
                queue.push_back((at, other));
            }
        }
    }
    network
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    const DOWN: usize = 0;
    const EAST: usize = 5;

    fn press() -> Part {
        Part { teeth: Some(UPRIGHT), load: PRESS_LOAD, ..Part::default() }
    }

    fn turned(start: Pos, parts: &[(Pos, Part)]) -> Option<Vec<Pos>> {
        let parts: HashMap<_, _> = parts.iter().copied().collect();
        let mut network = follow(start, |pos| parts.get(&pos).copied());
        network.parts.sort();
        (!network.is_overloaded()).then_some(network.parts)
    }

    #[test]
    fn a_shaft_ends_on_two_faces_of_its_block() {
        assert!(is_end(UPRIGHT, [0, 1, 0]) && is_end(UPRIGHT, [0, -1, 0]));
        assert!(!is_end(UPRIGHT, [0, 0, 1]) && !is_end(UPRIGHT, [1, 0, 0]));
        assert!(is_end(axis_of(EAST), [-1, 0, 0]) && !is_end(axis_of(EAST), [0, 0, -1]));
    }

    #[test]
    fn a_crank_on_a_cogwheel_turns_the_press_beside_it() {
        let parts = [
            ([0, 1, 0], Part::crank(DOWN, true)),
            ([0, 0, 0], Part::cogwheel(UPRIGHT)),
            ([1, 0, 0], press()),
            // A prensa nao tem ponta de eixo em cima.
            ([1, 1, 0], Part::shaft(UPRIGHT)),
        ];
        assert_eq!(turned([0, 1, 0], &parts).unwrap(), [[0, 0, 0], [0, 1, 0], [1, 0, 0]]);
    }

    #[test]
    fn shafts_carry_the_turn_only_along_their_own_axis() {
        let along = Part::shaft(axis_of(EAST));
        let parts = [
            ([0, 0, 0], Part::crank(EAST, true)),
            ([1, 0, 0], along),
            ([2, 0, 0], along),
            ([2, 1, 0], along),
            ([3, 0, 0], Part::shaft(UPRIGHT)),
        ];
        assert_eq!(turned([0, 0, 0], &parts).unwrap(), [[0, 0, 0], [1, 0, 0], [2, 0, 0]]);
    }

    #[test]
    fn cogwheels_mesh_side_by_side_and_only_on_the_same_axis() {
        let crank = ([0, 1, 0], Part::crank(DOWN, true));
        let upright = Part::cogwheel(UPRIGHT);
        let row = [crank, ([0, 0, 0], upright), ([1, 0, 0], upright), ([1, 0, 1], upright)];
        assert_eq!(turned([0, 1, 0], &row).unwrap().len(), 4);
        let lying = Part::cogwheel(axis_of(EAST));
        assert_eq!(turned([0, 1, 0], &[crank, row[1], ([1, 0, 0], lying)]).unwrap().len(), 2);
    }

    #[test]
    fn a_crank_holds_four_presses_and_two_cranks_hold_eight() {
        // Prensas em fila ao lado de uma fila de rodas, com as manivelas em cima das rodas.
        let row = |presses: i32, cranks: i32| {
            let wheels = (0..presses).map(|at| ([at, 0, 0], Part::cogwheel(UPRIGHT)));
            let presses = (0..presses).map(|at| ([at, 0, 1], press()));
            let cranks = (0..cranks).map(|at| ([at, 1, 0], Part::crank(DOWN, true)));
            let parts: Vec<_> = wheels.chain(presses).chain(cranks).collect();
            turned([0, 1, 0], &parts)
        };
        assert!(row(4, 1).is_some() && row(8, 2).is_some());
        assert_eq!((row(5, 1), row(9, 2)), (None, None));
    }

    #[test]
    fn a_crank_turns_two_pumps_and_a_pump_takes_the_turn_only_by_its_teeth() {
        let along = axis_of(EAST);
        let pump = Part { teeth: Some(along), load: PUMP_LOAD, ..Part::default() };
        let base = [
            ([0, 0, 0], Part::crank(EAST, true)),
            ([1, 0, 0], Part::cogwheel(along)),
            ([1, 1, 0], pump),
            ([1, 0, 1], pump),
        ];
        assert_eq!(turned([0, 0, 0], &base).unwrap().len(), 4);
        let third = [&base[..], &[([1, 0, -1], pump)]].concat();
        assert_eq!(turned([0, 0, 0], &third), None);
        assert_eq!(turned([0, 0, 0], &[base[0], ([1, 0, 0], pump)]).unwrap().len(), 1);
    }

    #[test]
    fn a_crank_at_rest_gives_no_strength() {
        let parts = [
            ([0, 1, 0], Part::crank(DOWN, false)),
            ([0, 0, 0], Part::cogwheel(UPRIGHT)),
            ([1, 0, 0], press()),
        ];
        assert_eq!(turned([0, 1, 0], &parts), None);
        // Sem maquina, a roda gira ate sozinha.
        assert!(turned([0, 1, 0], &parts[..2]).is_some());
    }

    #[test]
    fn a_huge_network_does_not_turn() {
        let endless = |[x, y, z]: Pos| (y == 0 && z == 0 && x >= 0).then(|| Part::shaft(2));
        assert!(follow([0, 0, 0], endless).is_overloaded());
    }
}
