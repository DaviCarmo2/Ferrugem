// SPDX-License-Identifier: LGPL-3.0-only
// Origem: GregTech CEu Modern, https://github.com/GregTechCEu/GregTech-Modern
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! Fios: por onde a energia passa, quanto se perde e quando um fio queima.
//!
//! Referencia de comportamento: `EnergyNetHandler`, `EnergyNetWalker` e `CableBlockEntity` do
//! GregTech CEu Modern 7.5.3. As rotas de cada fio de entrada ficam guardadas e so sao refeitas
//! quando algo muda ao lado de um fio por onde elas passam. Ainda fora desta etapa: a borracha que
//! derrete antes do fio.

use std::collections::{HashMap, HashSet, VecDeque};

use super::power::Tier;

pub type Pos = [i32; 3];

/// Os seis lados, na ordem de direcoes do jogo: baixo, cima, norte, sul, oeste e leste.
pub const SIDES: [Pos; 6] = [[0, -1, 0], [0, 1, 0], [0, 0, -1], [0, 0, 1], [-1, 0, 0], [1, 0, 0]];

pub fn beside([x, y, z]: Pos, side: usize) -> Pos {
    let [dx, dy, dz] = SIDES[side];
    [x + dx, y + dy, z + dz]
}

/// Que lado a chave de boca escolhe ao clicar na face `face`, em `at`, de zero a um dentro do bloco.
/// O meio da face e ela mesma, cada borda e o lado encostado nela, e os cantos, o lado de tras. Assim
/// se alcanca um lado tampado por outra maquina.
pub fn pointed(face: usize, at: [f64; 3]) -> usize {
    let axis = face / 2;
    // Os dois eixos da face, na numeracao de `SIDES`: 0 e o vertical, 1 e norte e sul, 2 e o outro.
    let along = |axis: usize| [at[1], at[2], at[0]][axis];
    let edge = |axis: usize| match along(axis) {
        near if near < 0.25 => Some(2 * axis),
        far if far > 0.75 => Some(2 * axis + 1),
        _ => None,
    };
    let mut edges = (0..3).filter(|other| *other != axis).filter_map(edge);
    match (edges.next(), edges.next()) {
        (Some(_), Some(_)) => face ^ 1,
        (Some(side), None) => side,
        _ => face,
    }
}

/// O que um tipo de fio aguenta e quanto perde.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Conductor {
    pub voltage: i32,
    pub amperage: i32,
    /// Energia perdida por bloco e por ampere. O fio nu perde o dobro do que perde com borracha.
    pub loss: i32,
    /// Sem borracha: da choque em quem encosta.
    pub bare: bool,
}

const MV: i32 = Tier::Medium.volts();
pub const COPPER_WIRE: Conductor = Conductor { voltage: MV, amperage: 1, loss: 4, bare: true };
/// O duplo perde o mesmo por ampere e leva dois; o quadruplo leva quatro, e perde metade a mais.
const COPPER_DOUBLE: Conductor = Conductor { amperage: 2, ..COPPER_WIRE };
const COPPER_QUADRUPLE: Conductor = Conductor { amperage: 4, loss: 6, ..COPPER_WIRE };
/// Da serpentina, mas tambem leva energia, e perde metade do que perde o de cobre.
const CUPRONICKEL_DOUBLE: Conductor = Conductor { amperage: 2, loss: 2, ..COPPER_WIRE };
/// O cabo da media tensao.
pub const COPPER_CABLE: Conductor = Conductor { loss: 2, bare: false, ..COPPER_WIRE };
const TIN_WIRE: Conductor =
    Conductor { voltage: Tier::Low.volts(), amperage: 1, loss: 2, bare: true };
pub const TIN_CABLE: Conductor = Conductor { loss: 1, bare: false, ..TIN_WIRE };

/// Os condutores, pelo nome do bloco de cada um.
pub const CONDUCTORS: [(&str, Conductor); 7] = [
    ("frg:copper_wire", COPPER_WIRE),
    ("frg:copper_double_wire", COPPER_DOUBLE),
    ("frg:copper_quadruple_wire", COPPER_QUADRUPLE),
    ("frg:cupronickel_double_wire", CUPRONICKEL_DOUBLE),
    ("frg:copper_cable", COPPER_CABLE),
    ("frg:tin_wire", TIN_WIRE),
    ("frg:tin_cable", TIN_CABLE),
];

/// O que ha em uma posicao, para quem segue os fios.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Node {
    /// Um fio e os lados em que ele se liga.
    Wire(Conductor, [bool; 6]),
    /// Um aparelho que consome energia.
    Machine,
    Nothing,
    /// O jogo nao carregou esta parte do mundo.
    Unloaded,
}

pub trait World {
    fn node(&mut self, pos: Pos) -> Node;
    /// Oferece os pacotes a face `face` do aparelho e devolve quantos ele aceitou.
    fn deliver(&mut self, machine: Pos, face: usize, packets: Packets) -> i32;
}

/// Pacotes de um tick: a tensao de cada um, e quantos.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Packets {
    pub volts: i32,
    pub amps: i32,
}

/// O que saiu do gerador.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Sent {
    pub amps: i32,
    /// Fios que passaram do ponto de fusao e viram fogo.
    pub melted: Vec<Pos>,
}

/// Quantos ticks entram na corrente media.
pub const WINDOW: i64 = 20;
/// Calor por ampere acima do limite, por tick, em kelvin.
const EXCESS_HEAT: i32 = 40;
/// Calor de um pacote uma tensao acima da que o fio aguenta: `ln(1) * 45 + 36,5`, sem a fracao.
const OVERVOLTAGE_HEAT: i32 = 36;
/// Da temperatura ambiente, 293 K, ate a de fusao, 3000 K.
const MELTING_HEAT: i32 = 2_707;
/// Prazo para tentar de novo as rotas que pararam em uma parte do mundo fora da memoria.
const RETRY_TICKS: i64 = 100;

/// Um fio por onde alguma rota passa.
#[derive(Debug)]
struct Wire {
    conductor: Conductor,
    /// Os fios de entrada cujas rotas passam por aqui.
    entries: Vec<Pos>,
    tick: i64,
    /// Corrente de cada um dos ultimos ticks, e a tensao do ultimo pacote.
    amps: [i32; WINDOW as usize],
    volts: i32,
    /// Quanto esta acima do ambiente e o ultimo tick em que esquentou.
    heat: i32,
    heated_at: i64,
}

impl Wire {
    fn new(conductor: Conductor) -> Self {
        Self {
            conductor,
            entries: Vec::new(),
            tick: 0,
            amps: [0; WINDOW as usize],
            volts: 0,
            heat: 0,
            heated_at: 0,
        }
    }

    fn slot(tick: i64) -> usize {
        tick.rem_euclid(WINDOW) as usize
    }

    /// Zera a corrente dos ticks que passaram sem uso.
    fn advance(&mut self, now: i64) {
        for quiet in 0..now.saturating_sub(self.tick).clamp(0, WINDOW) {
            self.amps[Self::slot(now - quiet)] = 0;
        }
        self.tick = self.tick.max(now);
    }

    /// Conduz os pacotes e diz se derreteu.
    fn carry(&mut self, now: i64, packets: Packets) -> bool {
        self.advance(now);
        self.volts = packets.volts;
        let current = &mut self.amps[Self::slot(now)];
        *current += packets.amps;
        let excess = (*current - self.conductor.amperage).max(0);
        let is_over = packets.volts > self.conductor.voltage;
        let warmth = excess * EXCESS_HEAT + if is_over { OVERVOLTAGE_HEAT } else { 0 };
        if warmth == 0 {
            return false;
        }
        // So os ticks sem excesso esfriam.
        self.heat = cooled(self.heat, now - self.heated_at - 1) + warmth;
        self.heated_at = now;
        let melted = self.heat >= MELTING_HEAT;
        if melted {
            self.heat = 0;
        }
        melted
    }
}

/// `heat` depois de esfriar por `ticks`. A cada tick sai `heat^0,35`, arredondado para cima: o
/// menor `k` tal que `k^20 >= heat^7`.
fn cooled(mut heat: i32, ticks: i64) -> i32 {
    for _ in 0..ticks {
        if heat <= 0 {
            return 0;
        }
        let power = (heat as u128).pow(7);
        let drop = (1u128..).find(|step| step.pow(20) >= power).unwrap_or(1);
        heat -= drop as i32;
    }
    heat.max(0)
}

#[derive(Debug, PartialEq, Eq)]
struct Route {
    machine: Pos,
    /// Por que face dela a energia entra. Sem fio no caminho, quem diz e o gerador.
    face: Option<usize>,
    loss: i32,
    /// Do fio de entrada ao que toca a maquina.
    wires: Vec<Pos>,
}

/// As rotas que saem de um fio de entrada, da mais curta para a mais longa.
#[derive(Debug)]
struct Net {
    routes: Vec<Route>,
    /// Quando refazer, se a busca parou em uma parte do mundo fora da memoria.
    retry_at: Option<i64>,
}

/// Os fios em uso em um mundo. Nada aqui e salvo: tudo se refaz seguindo os fios.
#[derive(Debug, Default)]
pub struct Grid {
    wires: HashMap<Pos, Wire>,
    nets: HashMap<Pos, Net>,
}

impl Grid {
    /// Manda os pacotes para o que ha em `entry`, pela face `face` dele: um fio ou a propria
    /// maquina. Quem manda desconta um pacote inteiro por ampere aceito; a perda do caminho sai do
    /// que chega, e um fio de tensao menor so deixa passar a dele.
    pub fn send(
        &mut self,
        now: i64,
        (entry, face): (Pos, usize),
        packets: Packets,
        world: &mut impl World,
    ) -> Sent {
        let stale =
            self.nets.get(&entry).is_none_or(|net| net.retry_at.is_some_and(|at| at <= now));
        if stale {
            self.explore(now, entry, world);
        }
        let mut sent = Sent::default();
        let Some(net) = self.nets.get(&entry) else { return sent };
        for route in &net.routes {
            if sent.amps == packets.amps {
                break;
            }
            if route.loss >= packets.volts {
                continue;
            }
            let limits = route.wires.iter().filter_map(|pos| self.wires.get(pos));
            let limit = limits.map(|wire| wire.conductor.voltage).min().unwrap_or(i32::MAX);
            let volts = (packets.volts - route.loss).min(limit);
            let offered = Packets { volts, amps: packets.amps - sent.amps };
            let taken = world.deliver(route.machine, route.face.unwrap_or(face), offered);
            if taken == 0 {
                continue;
            }
            sent.amps += taken;
            let carried = Packets { volts: packets.volts, amps: taken };
            for pos in &route.wires {
                let melted = self.wires.get_mut(pos).is_some_and(|wire| wire.carry(now, carried));
                if melted {
                    sent.melted.push(*pos);
                }
            }
        }
        sent
    }

    /// Algo mudou em `pos` ou ao lado do fio que esta la: as rotas que passam por ele, ou que
    /// comecam nele, se refazem na proxima vez.
    pub fn disturb(&mut self, pos: Pos) {
        self.nets.remove(&pos);
        let Some(wire) = self.wires.get_mut(&pos) else { return };
        for entry in std::mem::take(&mut wire.entries) {
            self.nets.remove(&entry);
        }
    }

    /// Quantos amperes passaram por este fio nos ultimos [`WINDOW`] ticks, somados, e a tensao.
    pub fn recent(&mut self, now: i64, wire: Pos) -> Packets {
        self.wires.get_mut(&wire).map_or(Packets { volts: 0, amps: 0 }, |wire| {
            wire.advance(now);
            Packets { volts: wire.volts, amps: wire.amps.iter().sum() }
        })
    }

    /// Segue os fios a partir de `entry`, em largura: a primeira rota ate cada maquina e a mais
    /// curta.
    fn explore(&mut self, now: i64, entry: Pos, world: &mut impl World) {
        let mut routes = Vec::new();
        let mut unloaded = false;
        let mut seen = HashSet::from([entry]);
        // Cada fio visitado, de onde se chegou a ele e a perda ate aqui.
        let mut visited: Vec<(Pos, Option<usize>, i32)> = Vec::new();
        let mut edge = VecDeque::from([(entry, None, 0, None)]);
        while let Some((pos, from, loss, face)) = edge.pop_front() {
            match world.node(pos) {
                Node::Wire(conductor, sides) => {
                    let wire = self.wires.entry(pos).or_insert_with(|| Wire::new(conductor));
                    wire.conductor = conductor;
                    if !wire.entries.contains(&entry) {
                        wire.entries.push(entry);
                    }
                    let at = visited.len();
                    let loss = loss + conductor.loss;
                    visited.push((pos, from, loss));
                    let next = (0..SIDES.len()).filter(|side| sides[*side]);
                    for side in next {
                        let next = beside(pos, side);
                        if seen.insert(next) {
                            edge.push_back((next, Some(at), loss, Some(side ^ 1)));
                        }
                    }
                }
                Node::Machine => {
                    let mut wires = Vec::new();
                    let mut step = from;
                    while let Some(at) = step {
                        wires.push(visited[at].0);
                        step = visited[at].1;
                    }
                    wires.reverse();
                    routes.push(Route { machine: pos, face, loss, wires });
                }
                Node::Nothing => {}
                Node::Unloaded => unloaded = true,
            }
        }
        let retry_at = unloaded.then_some(now + RETRY_TICKS);
        self.nets.insert(entry, Net { routes, retry_at });
    }
}

#[cfg(test)]
mod tests {
    use super::super::power::LV;
    use super::*;

    impl Grid {
        /// Baixa tensao, por cima do que houver em `entry`.
        fn push(&mut self, now: i64, entry: Pos, amps: i32, world: &mut impl World) -> Sent {
            self.send(now, (entry, 1), Packets { volts: LV, amps }, world)
        }
    }

    /// Um mundo de teste. Cada fio se liga a tudo o que tem ao lado.
    #[derive(Default)]
    struct Bench {
        wires: HashMap<Pos, Conductor>,
        /// Quantos pacotes cada maquina ainda aceita, e o que recebeu.
        machines: HashMap<Pos, (i32, i32)>,
        /// Por que face o ultimo pacote entrou, e com que tensao.
        last: Option<(usize, i32)>,
        unloaded: HashSet<Pos>,
        reads: usize,
    }

    impl Bench {
        /// Fios em linha para o leste, de `from` ate antes de `to`.
        fn line(mut self, conductor: Conductor, from: i32, to: i32) -> Self {
            self.wires.extend((from..to).map(|x| ([x, 0, 0], conductor)));
            self
        }

        fn machine(mut self, pos: Pos, wants: i32) -> Self {
            self.machines.insert(pos, (wants, 0));
            self
        }

        fn received(&self, pos: Pos) -> i32 {
            self.machines[&pos].1
        }
    }

    impl World for Bench {
        fn node(&mut self, pos: Pos) -> Node {
            self.reads += 1;
            if self.unloaded.contains(&pos) {
                return Node::Unloaded;
            }
            if self.machines.contains_key(&pos) {
                return Node::Machine;
            }
            self.wires.get(&pos).map_or(Node::Nothing, |wire| Node::Wire(*wire, [true; 6]))
        }

        fn deliver(&mut self, machine: Pos, face: usize, packets: Packets) -> i32 {
            let Some((wants, received)) = self.machines.get_mut(&machine) else { return 0 };
            let taken = packets.amps.min(*wants);
            *wants -= taken;
            *received += taken * packets.volts;
            self.last = Some((face, packets.volts));
            taken
        }
    }

    const ENTRY: Pos = [0, 0, 0];

    #[test]
    fn the_wrench_reaches_every_side_from_one_face() {
        let [down, up, north, south, west, east] = [0, 1, 2, 3, 4, 5];
        // Na face norte, x vai de oeste a leste e y sobe.
        let on_north = |x, y| pointed(north, [x, y, 0.0]);
        assert_eq!(on_north(0.5, 0.5), north);
        assert_eq!([on_north(0.1, 0.5), on_north(0.9, 0.5)], [west, east]);
        assert_eq!([on_north(0.5, 0.1), on_north(0.5, 0.9)], [down, up]);
        for (x, y) in [(0.1, 0.1), (0.1, 0.9), (0.9, 0.1), (0.9, 0.9)] {
            assert_eq!(on_north(x, y), south);
        }
        let on_top = |x, z| pointed(up, [x, 1.0, z]);
        assert_eq!([on_top(0.5, 0.1), on_top(0.5, 0.9)], [north, south]);
        assert_eq!([on_top(0.1, 0.5), on_top(0.9, 0.5), on_top(0.9, 0.9)], [west, east, down]);
        assert_eq!(pointed(east, [1.0, 0.5, 0.9]), south);
    }

    #[test]
    fn each_wire_on_the_way_takes_its_share() {
        let mut bench = Bench::default().line(COPPER_WIRE, 0, 3).machine([3, 0, 0], 9);
        let sent = Grid::default().push(1, ENTRY, 1, &mut bench);
        assert_eq!(sent, Sent { amps: 1, melted: vec![] });
        // 32 menos 4 por bloco, contando o de entrada.
        assert_eq!(bench.received([3, 0, 0]), 20);
    }

    #[test]
    fn a_route_that_loses_the_whole_packet_is_left_alone() {
        for (conductor, reach) in [(COPPER_WIRE, 7), (TIN_WIRE, 15), (TIN_CABLE, 31)] {
            let sends = |length| {
                let mut bench =
                    Bench::default().line(conductor, 0, length).machine([length, 0, 0], 9);
                Grid::default().push(1, ENTRY, 1, &mut bench).amps
            };
            assert_eq!((sends(reach), sends(reach + 1)), (1, 0), "{conductor:?}");
        }
    }

    /// Fios diferentes se ligam, e cada um tira a sua parte.
    #[test]
    fn a_line_may_mix_wires() {
        let mut bench =
            Bench::default().line(COPPER_WIRE, 0, 2).line(TIN_CABLE, 2, 10).machine([10, 0, 0], 9);
        assert_eq!(Grid::default().push(1, ENTRY, 1, &mut bench).amps, 1);
        assert_eq!(bench.received([10, 0, 0]), LV - 2 * 4 - 8);
    }

    #[test]
    fn the_nearest_machine_is_served_first_and_the_rest_passes_on() {
        let (near, far) = ([1, 1, 0], [4, 0, 0]);
        let mut bench = Bench::default().line(COPPER_WIRE, 0, 4).machine(near, 1).machine(far, 9);
        let mut grid = Grid::default();
        assert_eq!(grid.push(1, ENTRY, 1, &mut bench).amps, 1);
        assert_eq!((bench.received(near), bench.received(far)), (24, 0));
        assert_eq!(grid.push(2, ENTRY, 1, &mut bench).amps, 1);
        assert_eq!((bench.received(near), bench.received(far)), (24, 16));
    }

    #[test]
    fn a_loop_of_wires_reaches_each_machine_once() {
        let mut bench = Bench::default().line(COPPER_WIRE, 0, 3).machine([3, 0, 0], 1);
        bench.wires.extend([[0, 0, 1], [1, 0, 1], [2, 0, 1]].map(|pos| (pos, COPPER_WIRE)));
        let mut grid = Grid::default();
        assert_eq!(grid.push(1, ENTRY, 4, &mut bench).amps, 1);
        assert_eq!(grid.nets[&ENTRY].routes.len(), 1);
        assert_eq!(bench.received([3, 0, 0]), 20);
    }

    #[test]
    fn routes_are_kept_until_something_changes_beside_them() {
        let end = [3, 0, 0];
        let mut bench = Bench::default().line(COPPER_WIRE, 0, 3).machine(end, 99);
        let mut grid = Grid::default();
        grid.push(1, ENTRY, 1, &mut bench);
        let explored = bench.reads;
        grid.push(2, ENTRY, 1, &mut bench);
        assert_eq!(bench.reads, explored);

        // Corta o fio do meio: o vizinho avisa.
        bench.wires.remove(&[1, 0, 0]);
        grid.disturb([2, 0, 0]);
        assert_eq!(grid.push(3, ENTRY, 1, &mut bench).amps, 0);
        bench.wires.insert([1, 0, 0], COPPER_WIRE);
        grid.disturb(ENTRY);
        assert_eq!(grid.push(4, ENTRY, 1, &mut bench).amps, 1);
    }

    #[test]
    fn a_machine_touching_the_generator_gets_the_whole_packet() {
        let mut bench = Bench::default();
        let mut grid = Grid::default();
        assert_eq!(grid.push(1, ENTRY, 1, &mut bench), Sent::default());
        bench.machines.insert(ENTRY, (1, 0));
        grid.disturb(ENTRY);
        assert_eq!(grid.push(2, ENTRY, 1, &mut bench).amps, 1);
        assert_eq!(bench.received(ENTRY), LV);
    }

    #[test]
    fn a_change_elsewhere_keeps_the_other_networks() {
        let mut bench = Bench::default().line(COPPER_WIRE, 0, 2).machine([2, 0, 0], 99);
        bench.wires.insert([0, 9, 0], COPPER_WIRE);
        bench.machines.insert([1, 9, 0], (99, 0));
        let mut grid = Grid::default();
        grid.push(1, ENTRY, 1, &mut bench);
        grid.push(1, [0, 9, 0], 1, &mut bench);
        grid.disturb([0, 9, 0]);
        assert!(grid.nets.contains_key(&ENTRY) && !grid.nets.contains_key(&[0, 9, 0]));
    }

    #[test]
    fn a_route_cut_by_an_unloaded_chunk_is_tried_again() {
        let mut bench = Bench::default().line(COPPER_WIRE, 0, 3).machine([3, 0, 0], 99);
        bench.unloaded.insert([2, 0, 0]);
        let mut grid = Grid::default();
        assert_eq!(grid.push(0, ENTRY, 1, &mut bench).amps, 0);
        bench.unloaded.clear();
        assert_eq!(grid.push(RETRY_TICKS - 1, ENTRY, 1, &mut bench).amps, 0);
        assert_eq!(grid.push(RETRY_TICKS, ENTRY, 1, &mut bench).amps, 1);
        assert_eq!(grid.nets[&ENTRY].retry_at, None);
    }

    /// Dois geradores no mesmo fio de cobre, um ampere cada.
    #[test]
    fn two_generators_burn_a_shared_copper_wire_in_68_ticks() {
        let entries = [[0, 0, 0], [0, 0, 1]];
        let mut bench = Bench::default().line(COPPER_WIRE, 0, 2).machine([2, 0, 0], i32::MAX);
        bench.wires.insert(entries[1], COPPER_WIRE);
        let mut grid = Grid::default();
        let melted = (1..).find_map(|now| {
            let burnt = entries.map(|entry| grid.push(now, entry, 1, &mut bench).melted).concat();
            (!burnt.is_empty()).then_some((now, burnt))
        });
        // Os dois fios em comum. O do segundo gerador leva um ampere so.
        assert_eq!(melted, Some((68, vec![[0, 0, 0], [1, 0, 0]])));
    }

    #[test]
    fn one_ampere_never_heats_a_copper_wire() {
        let mut bench = Bench::default().line(COPPER_WIRE, 0, 1).machine([1, 0, 0], i32::MAX);
        let mut grid = Grid::default();
        for now in 0..2_000 {
            assert!(grid.push(now, ENTRY, 1, &mut bench).melted.is_empty());
        }
        assert_eq!(grid.wires[&ENTRY].heat, 0);
    }

    #[test]
    fn a_hot_wire_cools_as_in_the_reference() {
        // `(int) (T - Math.pow(T - 293, 0.35))`, feito fora do projeto.
        assert_eq!(cooled(1, 1), 0);
        assert_eq!(cooled(2, 1), 0);
        assert_eq!(cooled(40, 1), 36);
        assert_eq!(cooled(1_000, 1), 988);
        assert_eq!(cooled(2_706, 1), 2_690);
        assert_eq!(cooled(2_706, 100_000), 0);
        assert_eq!(cooled(500, -1), 500);
    }

    #[test]
    fn the_current_is_remembered_for_one_second() {
        let mut bench = Bench::default().line(COPPER_WIRE, 0, 1).machine([1, 0, 0], 99);
        let mut grid = Grid::default();
        for now in 1..=30 {
            grid.push(now, ENTRY, 1, &mut bench);
        }
        assert_eq!(grid.recent(30, ENTRY).amps, 20);
        assert_eq!(grid.recent(35, ENTRY).amps, 15);
        assert_eq!(grid.recent(50, ENTRY).amps, 0);
        assert_eq!(grid.recent(50, [9, 9, 9]).amps, 0);
    }

    /// O que sai do gerador e o que chega mais o que os fios comem, em uma rede com ramos.
    #[test]
    fn no_energy_appears_from_nowhere() {
        let machines = [[5, 0, 0], [2, 1, 0], [3, 0, 1]];
        let mut bench = Bench::default().line(COPPER_WIRE, 0, 5);
        for (index, pos) in machines.into_iter().enumerate() {
            bench.machines.insert(pos, (40 + 25 * index as i32, 0));
        }
        let mut grid = Grid::default();
        let sent: i32 = (0..500).map(|now| grid.push(now, ENTRY, 1, &mut bench).amps).sum();
        assert_eq!(sent, 40 + 65 + 90);
        let received: i32 = machines.iter().map(|pos| bench.received(*pos)).sum();
        // Cinco, tres e quatro fios ate cada maquina.
        let lost = 4 * (5 * 40 + 3 * 65 + 4 * 90);
        assert_eq!(sent * LV, received + lost);
    }

    /// O pacote de media tensao perde o mesmo por bloco, e por isso vai quatro vezes mais longe.
    #[test]
    fn a_medium_packet_crosses_a_copper_cable_whole() {
        let medium = Packets { volts: 128, amps: 1 };
        let mut bench = Bench::default().line(COPPER_CABLE, 0, 4).machine([4, 0, 0], 9);
        let sent = Grid::default().send(1, (ENTRY, 1), medium, &mut bench);
        assert_eq!(sent, Sent { amps: 1, melted: vec![] });
        // Chega pelo lado oeste da maquina, com dois a menos por bloco.
        assert_eq!(bench.last, Some((4, 120)));
        // Sem fio no meio, a face e a que o gerador toca.
        let mut beside = Bench::default().machine(ENTRY, 9);
        Grid::default().send(1, (ENTRY, 3), medium, &mut beside);
        assert_eq!(beside.last, Some((3, 128)));
    }

    /// O cabo de estanho segura a tensao por um tempo, e depois vira fogo.
    #[test]
    fn a_tin_cable_lets_only_its_own_voltage_through_and_burns() {
        let medium = Packets { volts: 128, amps: 1 };
        let mut bench = Bench::default().line(TIN_CABLE, 0, 1).machine([1, 0, 0], i32::MAX);
        let mut grid = Grid::default();
        let burnt = (1..).find(|now| {
            let sent = grid.send(*now, (ENTRY, 1), medium, &mut bench);
            assert_eq!(bench.last, Some((4, 32)));
            !sent.melted.is_empty()
        });
        // 2707 graus, 36 por tick.
        assert_eq!(burnt, Some(76));
    }
}
