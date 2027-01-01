// SPDX-License-Identifier: LGPL-3.0-only
// Origem: GregTech CEu Modern, https://github.com/GregTechCEu/GregTech-Modern
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! O alto-forno eletrico: quatro andares de tres por tres, com as portas no lugar de algumas
//! carcacas, e a manutencao que ele pede.
//!
//! Referencia de comportamento: `GTMultiMachines`, `Predicates`, `IMaintenanceMachine` e
//! `EnergyHatchPartMachine` do GregTech CEu Modern 7.5.3. Numeros e fontes em
//! `docs/reference/MEDIUM_VOLTAGE.md`. Ainda fora desta etapa: as outras serpentinas, os gases e
//! as portas de liquido.

use super::electric::{Made, Recipe};
use super::grid::Pos;
use super::power::{LV, Reserve};
use super::workshop::SAPPHIRE;

/// A safira abre o caminho. O po de aluminio, que a mica e a terra de pisao soltam nas maquinas,
/// pede 1700 K e quase toda a energia das duas portas. O do aco pede oxigenio.
pub static BLASTED: [Recipe; 2] = [
    Recipe {
        id: "gtceu:electric_blast_furnace/aluminium_from_sapphire_gem",
        inputs: &[(SAPPHIRE, 1)],
        liquids: &[],
        circuit: None,
        made: Made::Items("frg:aluminium_nugget", 3),
        ticks: 320,
        power: 100,
    },
    Recipe {
        id: "gtceu:electric_blast_furnace/blast_aluminium",
        inputs: &[("frg:aluminium_dust", 1)],
        liquids: &[],
        circuit: None,
        made: Made::Items("frg:aluminium_ingot", 1),
        // A massa do metal vezes a temperatura, por cinquenta.
        ticks: 26 * 1_700 / 50,
        power: 120,
    },
];

/// Kelvin da serpentina de cuproniquel. A safira pede 1200, e o po de aluminio, 1700.
pub const HEAT: i32 = 1_800;
/// Quanto cada porta recebe por tick, em pacotes de baixa tensao, e quanto guarda.
pub const HATCH_AMPS: i32 = 2;
pub const HATCH_CAPACITY: i32 = 16 * LV * HATCH_AMPS;
/// Duas portas de baixa tensao somam uma de media. Uma so nao chega aos 100 EU por tick da safira.
pub const HATCHES: usize = 2;
/// Espacos de uma porta de itens.
pub const BUS_SLOTS: usize = 4;
/// Carcacas que as portas precisam deixar.
pub const LEAST_CASINGS: usize = 9;
pub const FLOORS: i32 = 4;

/// Recebe pacotes na porta de energia e devolve quantos couberam.
pub fn feed(hatch: &mut Reserve, now: i64, volts: i32, offered: i32) -> i32 {
    let room = (HATCH_CAPACITY - hatch.stored).max(0) / volts.max(1);
    hatch.receive(now, volts, offered.min(room), HATCH_AMPS)
}

/// O que ha em um lugar da estrutura.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    Casing,
    Coil,
    Air,
    Muffler,
    Port(Port),
    Other,
}

/// O que ocupa o lugar de uma carcaca.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Port {
    Energy,
    Input,
    Output,
    Maintenance,
}

pub const PORTS: [Port; 4] = [Port::Energy, Port::Input, Port::Output, Port::Maintenance];

impl Port {
    /// Quantas a estrutura pode ter, no minimo e no maximo.
    const fn count(self) -> [usize; 2] {
        match self {
            Self::Energy => [HATCHES; 2],
            Self::Input | Self::Output => [1, 3],
            Self::Maintenance => [1, 1],
        }
    }
}

/// O que um lugar pede.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Asked {
    /// Carcaca ou porta.
    Shell,
    Coil,
    Air,
    Muffler,
}

const ASKED: [Asked; 4] = [Asked::Shell, Asked::Coil, Asked::Air, Asked::Muffler];

impl Asked {
    fn takes(self, cell: Cell) -> bool {
        match self {
            Self::Shell => matches!(cell, Cell::Casing | Cell::Port(_)),
            Self::Coil => cell == Cell::Coil,
            Self::Air => cell == Cell::Air,
            Self::Muffler => cell == Cell::Muffler,
        }
    }
}

/// O que impede a estrutura de fechar. O lugar vem com o andar, de zero, e a casa dele no quadrado
/// de tres por tres, da frente para tras e da esquerda para a direita de quem olha a frente.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Flaw {
    Place { asked: Asked, floor: i32, spot: i32 },
    TooFew(Port),
    TooMany(Port),
    FewCasings,
}

/// O lugar do controlador: no meio da frente do primeiro andar.
const CONTROLLER: [i32; 2] = [0, 1];
const MIDDLE: i32 = 4;

/// O que cada lugar pede. `None` e o do controlador.
fn asked(floor: i32, spot: i32) -> Option<Asked> {
    Some(match floor {
        0 if [floor, spot] == CONTROLLER => return None,
        0 => Asked::Shell,
        floor if floor == FLOORS - 1 && spot == MIDDLE => Asked::Muffler,
        floor if floor == FLOORS - 1 => Asked::Shell,
        _ if spot == MIDDLE => Asked::Air,
        _ => Asked::Coil,
    })
}

/// Onde fica o lugar, com o controlador em `pos` virado para `out`.
pub fn place(pos: Pos, out: Pos, floor: i32, spot: i32) -> Pos {
    let (depth, across) = (spot / 3, spot % 3 - 1);
    // De frente para o controlador, a direita de quem olha.
    let right = [out[2], 0, -out[0]];
    [0, 1, 2].map(|axis| {
        let up = if axis == 1 { floor } else { 0 };
        pos[axis] - depth * out[axis] + across * right[axis] + up
    })
}

/// Cada lugar da estrutura menos o do controlador, de baixo para cima, com o que ele pede.
pub fn places(pos: Pos, out: Pos) -> impl Iterator<Item = (Pos, Asked, [i32; 2])> {
    (0..FLOORS * 9).filter_map(move |at| {
        let (floor, spot) = (at / 9, at % 9);
        Some((place(pos, out, floor, spot), asked(floor, spot)?, [floor, spot]))
    })
}

/// Onde esta cada porta de uma estrutura inteira.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ports(Vec<(Port, Pos)>);

impl Ports {
    pub fn of(&self, port: Port) -> impl Iterator<Item = Pos> {
        self.0.iter().filter(move |(kind, _)| *kind == port).map(|(_, pos)| *pos)
    }
}

/// Confere a estrutura. `None` com parte dela fora do alcance.
pub fn inspect(
    pos: Pos,
    out: Pos,
    look: impl Fn(Pos) -> Option<Cell>,
) -> Option<Result<Ports, Flaw>> {
    let mut ports = Vec::new();
    let mut casings = 0;
    let mut flaw = None;
    for (at, asked, [floor, spot]) in places(pos, out) {
        let cell = look(at)?;
        match cell {
            Cell::Port(port) => ports.push((port, at)),
            Cell::Casing => casings += 1,
            _ => {}
        }
        if !asked.takes(cell) {
            flaw = flaw.or(Some(Flaw::Place { asked, floor, spot }));
        }
    }
    if let Some(flaw) = flaw {
        return Some(Err(flaw));
    }
    for port in PORTS {
        let count = ports.iter().filter(|(kind, _)| *kind == port).count();
        let [least, most] = port.count();
        if count < least {
            return Some(Err(Flaw::TooFew(port)));
        }
        if count > most {
            return Some(Err(Flaw::TooMany(port)));
        }
    }
    Some(if casings < LEAST_CASINGS { Err(Flaw::FewCasings) } else { Ok(Ports(ports)) })
}

/// A falha em um numero so, para a tela. Zero e nenhuma.
impl Flaw {
    pub fn code(self) -> i32 {
        let port_at = |port| PORTS.iter().position(|known| *known == port).unwrap_or(0) as i32;
        match self {
            Self::Place { asked, floor, spot } => {
                let asked = ASKED.iter().position(|known| *known == asked).unwrap_or(0) as i32;
                100 + asked * 36 + floor * 9 + spot
            }
            Self::TooFew(port) => 10 + port_at(port),
            Self::TooMany(port) => 20 + port_at(port),
            Self::FewCasings => 1,
        }
    }

    pub fn of(code: i32) -> Option<Self> {
        let port = |at: i32| PORTS.get(usize::try_from(at).ok()?).copied();
        Some(match code {
            1 => Self::FewCasings,
            10..20 => Self::TooFew(port(code - 10)?),
            20..30 => Self::TooMany(port(code - 20)?),
            100.. => {
                let at = code - 100;
                let asked = *ASKED.get(usize::try_from(at / 36).ok()?)?;
                Self::Place { asked, floor: at % 36 / 9, spot: at % 9 }
            }
            _ => return None,
        })
    }
}

/// O que conserta cada problema da manutencao, na ordem em que a porta os guarda.
pub const REPAIRS: [&str; 6] = [
    "frg:copper_wrench",
    "frg:copper_screwdriver",
    "frg:wooden_mallet",
    "frg:stone_hammer",
    "frg:copper_wire_cutter",
    "frg:copper_crowbar",
];
/// Todos os consertos feitos. A porta nova nao tem nenhum.
pub const SOUND: i32 = (1 << REPAIRS.len()) - 1;
/// De quantos em quantos ticks de trabalho algo pode quebrar, e a chance, uma em tantas.
pub const WEAR_TICKS: i32 = 1_000;
pub const WEAR_ODDS: i32 = 6_000;

/// As ferramentas que ainda faltam, com `fixed` guardando um bit por conserto feito.
pub fn unfixed(fixed: i32) -> impl Iterator<Item = usize> {
    (0..REPAIRS.len()).filter(move |at| fixed & (1 << at) == 0)
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::super::grid::CONDUCTORS;
    use super::*;

    const OUT: [Pos; 4] = [[0, 0, -1], [0, 0, 1], [-1, 0, 0], [1, 0, 0]];
    const AT: Pos = [10, 64, -7];

    /// Uma estrutura inteira, com as portas na base e a manutencao no topo.
    fn whole(out: Pos) -> HashMap<Pos, Cell> {
        let mut world: HashMap<Pos, Cell> = places(AT, out)
            .map(|(pos, asked, _)| {
                let cell = match asked {
                    Asked::Shell => Cell::Casing,
                    Asked::Coil => Cell::Coil,
                    Asked::Air => Cell::Air,
                    Asked::Muffler => Cell::Muffler,
                };
                (pos, cell)
            })
            .collect();
        for (floor, spot, port) in [
            (0, 0, Port::Energy),
            (0, 2, Port::Energy),
            (0, 3, Port::Input),
            (0, 5, Port::Output),
            (3, 1, Port::Maintenance),
        ] {
            world.insert(place(AT, out, floor, spot), Cell::Port(port));
        }
        world
    }

    fn check(world: &HashMap<Pos, Cell>, out: Pos) -> Result<Ports, Flaw> {
        inspect(AT, out, |pos| world.get(&pos).copied()).expect("tudo carregado")
    }

    #[test]
    fn it_takes_sixteen_shells_sixteen_coils_two_hollows_and_a_muffler() {
        let count = |wanted| places(AT, OUT[0]).filter(|(_, asked, _)| *asked == wanted).count();
        assert_eq!(ASKED.map(count), [16, 16, 2, 1]);
        for out in OUT {
            let world = whole(out);
            assert_eq!(world.len(), 35);
            // O controlador fica no meio da frente, e nada passa dela.
            assert!(!world.contains_key(&AT));
            let front = [0, 1, 2].map(|axis| AT[axis] + out[axis]);
            assert!(!world.contains_key(&front));
            let ports = check(&world, out).unwrap();
            let counts = PORTS.map(|port| ports.of(port).count());
            assert_eq!(counts, [2, 1, 1, 1]);
        }
    }

    /// De quem olha o controlador, a casa zero fica embaixo, na frente e a esquerda.
    #[test]
    fn the_first_spot_is_at_the_left_hand_of_whoever_faces_it() {
        // A frente aponta para o norte: quem olha esta ao norte, virado para o sul, com o leste a
        // esquerda.
        assert_eq!(place(AT, [0, 0, -1], 0, 0), [11, 64, -7]);
        assert_eq!(place(AT, [0, 0, -1], 0, 1), AT);
        assert_eq!(place(AT, [0, 0, -1], 1, 8), [9, 65, -5]);
    }

    #[test]
    fn each_wrong_place_and_each_missing_port_has_its_own_message() {
        let out = OUT[0];
        for (pos, asked, [floor, spot]) in places(AT, out) {
            let mut world = whole(out);
            world.insert(pos, Cell::Other);
            let flaw = check(&world, out).unwrap_err();
            assert_eq!(flaw, Flaw::Place { asked, floor, spot });
            assert_eq!(Flaw::of(flaw.code()), Some(flaw));
        }
        for port in PORTS {
            for flaw in [Flaw::TooFew(port), Flaw::TooMany(port), Flaw::FewCasings] {
                assert_eq!(Flaw::of(flaw.code()), Some(flaw));
            }
            let mut world = whole(out);
            for cell in world.values_mut().filter(|cell| **cell == Cell::Port(port)) {
                *cell = Cell::Casing;
            }
            assert_eq!(check(&world, out), Err(Flaw::TooFew(port)));
        }
        assert_eq!([Flaw::of(0), Flaw::of(-3), Flaw::of(900)], [None; 3]);
    }

    #[test]
    fn it_asks_for_enough_casings_and_not_too_many_ports() {
        let out = OUT[2];
        let shells: Vec<_> = places(AT, out)
            .filter(|(pos, asked, _)| *asked == Asked::Shell && whole(out)[pos] == Cell::Casing)
            .map(|(pos, ..)| pos)
            .collect();
        assert_eq!(shells.len(), 11);
        let mut world = whole(out);
        world.insert(shells[0], Cell::Port(Port::Energy));
        assert_eq!(check(&world, out), Err(Flaw::TooMany(Port::Energy)));
        let mut world = whole(out);
        for (at, pos) in shells.iter().take(3).enumerate() {
            let port = [Port::Input, Port::Output][at % 2];
            world.insert(*pos, Cell::Port(port));
        }
        assert_eq!(check(&world, out), Err(Flaw::FewCasings));
        // Com parte dela fora do alcance, nada se decide.
        let far = |pos: Pos| (pos[1] < 67).then_some(Cell::Casing);
        assert_eq!(inspect(AT, out, far), None);
    }

    /// Duas portas de energia de baixa tensao, com um fio duplo de cuproniquel em cada uma,
    /// sustentam tudo o que o forno faz, e uma so nao. O po de aluminio gasta tudo o que chega, e
    /// com o duplo de cobre nu, que perde o dobro, falta energia.
    #[test]
    fn two_hatches_carry_every_recipe_and_one_does_not() {
        let per_hatch = |wire: &str| {
            let (_, conductor) = CONDUCTORS.iter().find(|(name, _)| *name == wire).unwrap();
            (LV - conductor.loss) * conductor.amperage.min(HATCH_AMPS)
        };
        let best = per_hatch("frg:cupronickel_double_wire");
        for recipe in &BLASTED {
            assert!(best < recipe.power && recipe.power <= HATCHES as i32 * best);
        }
        let most = BLASTED.iter().map(|recipe| recipe.power).max().unwrap();
        assert!(HATCHES as i32 * per_hatch("frg:copper_double_wire") < most);
        let mut hatch = Reserve::default();
        assert_eq!(feed(&mut hatch, 1, LV, 5), HATCH_AMPS);
        assert_eq!(feed(&mut hatch, 1, LV, 5), 0);
        for now in 2..40 {
            feed(&mut hatch, now, LV, 5);
        }
        assert_eq!(hatch.stored, HATCH_CAPACITY);
        // As duas juntas cabem na reserva de uma maquina.
        assert!(HATCHES as i32 * HATCH_CAPACITY <= Reserve::CAPACITY);
    }

    #[test]
    fn a_new_hatch_needs_all_six_tools() {
        assert_eq!(unfixed(0).count(), REPAIRS.len());
        assert_eq!(unfixed(SOUND).count(), 0);
        assert_eq!(unfixed(SOUND & !(1 << 5)).collect::<Vec<_>>(), [5]);
    }
}
