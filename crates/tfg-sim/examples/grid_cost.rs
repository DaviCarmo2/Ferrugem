//! Mede quanto custa um tick da rede de fios. Uso:
//! cargo run --release -p tfg-sim --example grid_cost
//!
//! So a conta da simulacao: ler e gravar os aparelhos no mundo do jogo fica de fora.

use std::collections::HashMap;
use std::time::{Duration, Instant};

use tfg_sim::grid::{COPPER_WIRE, Conductor, Grid, Node, Pos, World};
use tfg_sim::power::{LV, Reserve};
use tfg_sim::turbine::Turbine;
use tfg_sim::wiremill::{RECIPES, Wiremill};

const TIN_CABLE: Conductor = Conductor { voltage: 32, amperage: 1, loss: 1 };
const TICKS: usize = 2_000;

struct Factory {
    now: i64,
    wires: HashMap<Pos, Conductor>,
    mills: HashMap<Pos, Wiremill>,
    /// Cada turbina e o fio que ela toca.
    turbines: Vec<(Turbine, Pos)>,
    grid: Grid,
}

struct Floor<'a> {
    now: i64,
    wires: &'a HashMap<Pos, Conductor>,
    mills: &'a mut HashMap<Pos, Wiremill>,
}

impl World for Floor<'_> {
    fn node(&mut self, pos: Pos) -> Node {
        if self.mills.contains_key(&pos) {
            return Node::Machine;
        }
        self.wires.get(&pos).map_or(Node::Nothing, |wire| Node::Wire(*wire, [true; 6]))
    }

    fn deliver(&mut self, machine: Pos, volts: i32, amps: i32) -> i32 {
        let Some(mill) = self.mills.get_mut(&machine) else { return 0 };
        let limit = mill.amperage();
        mill.reserve.receive(self.now, volts, amps, limit)
    }
}

impl Factory {
    fn new() -> Self {
        Self {
            now: 0,
            wires: HashMap::new(),
            mills: HashMap::new(),
            turbines: Vec::new(),
            grid: Grid::default(),
        }
    }

    /// `count` linhas soltas: turbina, `length` fios e uma trefila.
    fn lines(count: i32, length: i32) -> Self {
        let mut factory = Self::new();
        for index in 0..count {
            let (y, z) = (index / 100 * 2, index % 100 * 2);
            factory.wires.extend((0..length).map(|x| ([x, y, z], COPPER_WIRE)));
            factory.mills.insert([length, y, z], Wiremill::default());
            factory.turbines.push((Turbine::default(), [0, y, z]));
        }
        factory
    }

    /// Uma rede so, com `count` turbinas de um lado e trefilas do outro de uma placa de fios.
    fn plate(count: i32) -> Self {
        let mut factory = Self::new();
        for x in 0..count {
            factory.wires.extend((0..6).map(|z| ([x, 0, z], TIN_CABLE)));
            factory.mills.insert([x, 0, 6], Wiremill::default());
            factory.turbines.push((Turbine::default(), [x, 0, 0]));
        }
        factory
    }

    fn tick(&mut self) {
        self.now += 1;
        for (turbine, entry) in &mut self.turbines {
            turbine.steam = 16_000;
            turbine.tick();
            if turbine.ready() > 0 {
                let mut floor =
                    Floor { now: self.now, wires: &self.wires, mills: &mut self.mills };
                turbine.sent(self.grid.send(self.now, *entry, turbine.ready(), &mut floor).amps);
            }
        }
        for mill in self.mills.values_mut() {
            if mill.job.is_none() {
                mill.start(&RECIPES[0]);
            }
            mill.tick();
        }
    }
}

fn time(mut run: impl FnMut()) -> Duration {
    let start = Instant::now();
    run();
    start.elapsed()
}

fn report(name: &str, mut factory: Factory) {
    let first = time(|| factory.tick());
    // Depois de cheias as reservas, so passa o que as maquinas gastam.
    let warm_up = (Reserve::CAPACITY / LV * 8) as usize;
    (0..warm_up).for_each(|_| factory.tick());
    let mut ticks: Vec<_> = (0..TICKS).map(|_| time(|| factory.tick())).collect();
    ticks.sort();
    let entry = factory.turbines[0].1;
    factory.grid.disturb(entry);
    let rebuilt = time(|| factory.tick());
    println!(
        "{name:<44} primeiro {first:>10.1?}  mediana {:>9.1?}  p99 {:>9.1?}  um fio mudou {rebuilt:>9.1?}",
        ticks[TICKS / 2],
        ticks[TICKS * 99 / 100],
    );
}

fn main() {
    for count in [100, 1_000, 10_000] {
        report(&format!("{count} linhas, 5 fios cada"), Factory::lines(count, 5));
    }
    for count in [10, 30, 100] {
        report(&format!("uma rede de {count} turbinas e {} cabos", count * 6), Factory::plate(count));
    }
}
