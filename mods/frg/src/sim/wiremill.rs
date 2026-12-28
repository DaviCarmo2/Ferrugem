// SPDX-License-Identifier: LGPL-3.0-only
// Origem: GregTech CEu Modern, https://github.com/GregTechCEu/GregTech-Modern
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! Trefila de baixa tensao: puxa lingotes em fios.
//!
//! Referencia de comportamento: `RecipeLogic` e `WireRecipeHandler` do GregTech CEu Modern 7.5.3.
//! Ainda fora desta etapa: fios finos e grossos, e os outros metais.

use super::casting::COPPER_INGOT;
use super::power::Reserve;

/// O maior numero do circuito programado. Zero e sem circuito.
pub const CIRCUITS: i32 = 32;

#[derive(Debug, PartialEq, Eq)]
pub struct Recipe {
    /// Nome na referencia. Tambem e a chave salva no mundo.
    pub id: &'static str,
    pub input: &'static str,
    pub circuit: i32,
    pub result: &'static str,
    pub count: u32,
    pub ticks: i32,
    /// Energia por tick.
    pub power: i32,
}

pub static RECIPES: [Recipe; 1] = [Recipe {
    id: "gtceu:wiremill/mill_copper_wire",
    input: COPPER_INGOT,
    circuit: 1,
    result: "frg:copper_wire",
    count: 2,
    // A massa do cobre: 29 protons e 34 neutrons.
    ticks: 63,
    power: 7,
}];

/// Espera depois de cada falta de energia seguida, e o maximo delas que conta.
const WAIT_TICKS: i32 = 60;
const MAX_FAILURES: i32 = 5;

/// Uma peca sendo trabalhada. A entrada ja foi gasta.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Job {
    pub recipe: &'static Recipe,
    pub progress: i32,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Wiremill {
    pub reserve: Reserve,
    pub job: Option<Job>,
    /// Faltas de energia seguidas, e quanto falta para tentar de novo.
    pub failures: i32,
    pub wait: i32,
}

impl Wiremill {
    /// Quantos pacotes aceita por tick: mais um enquanto trabalha com menos da metade.
    pub fn amperage(&self) -> i32 {
        1 + i32::from(self.job.is_some() && self.reserve.stored < Reserve::CAPACITY / 2)
    }

    pub fn is_starved(&self) -> bool {
        self.wait > 0
    }

    pub fn start(&mut self, recipe: &'static Recipe) {
        self.job = Some(Job { recipe, progress: 0 });
    }

    /// Trabalha um tick e devolve a receita que terminou nele. Sem energia, o trabalho volta
    /// quase ao comeco.
    pub fn tick(&mut self) -> Option<&'static Recipe> {
        let job = self.job.as_mut()?;
        if self.wait > 0 {
            self.wait -= 1;
            return None;
        }
        if !self.reserve.spend(job.recipe.power) {
            job.progress = job.progress.min(1);
            self.failures = (self.failures + 1).min(MAX_FAILURES);
            self.wait = self.failures * WAIT_TICKS;
            return None;
        }
        job.progress += 1;
        if job.progress < job.recipe.ticks {
            return None;
        }
        self.failures = 0;
        self.job.take().map(|job| job.recipe)
    }
}

#[cfg(test)]
mod tests {
    use super::super::grid::COPPER_WIRE;
    use super::super::power::LV;
    use super::super::turbine::Turbine;
    use super::*;

    const WIRE: &Recipe = &RECIPES[0];

    fn with(stored: i32) -> Wiremill {
        let mut mill =
            Wiremill { reserve: Reserve { stored, ..Reserve::default() }, ..Wiremill::default() };
        mill.start(WIRE);
        mill
    }

    #[test]
    fn a_copper_ingot_takes_63_ticks_and_441_eu() {
        let mut mill = with(441);
        assert!((0..62).all(|_| mill.tick().is_none()));
        assert_eq!(mill.tick(), Some(WIRE));
        assert_eq!((mill.job, mill.reserve.stored), (None, 0));
        assert_eq!(mill.tick(), None);
    }

    #[test]
    fn running_out_of_energy_throws_the_work_back() {
        let mut mill = with(7 * 40 + 6);
        (0..40).for_each(|_| _ = mill.tick());
        assert_eq!(mill.job.unwrap().progress, 40);
        assert!(!mill.is_starved());
        mill.tick();
        assert_eq!(mill.job.unwrap().progress, 1);
        assert!(mill.is_starved());
        // A espera cresce a cada falta seguida, ate 300 ticks.
        for wait in [60, 120, 180, 240, 300, 300] {
            assert_eq!(mill.wait, wait);
            (0..=wait).for_each(|_| _ = mill.tick());
        }
    }

    #[test]
    fn a_finished_job_forgets_the_failures() {
        let mut mill = Wiremill { failures: 4, ..with(Reserve::CAPACITY) };
        (0..63).for_each(|_| _ = mill.tick());
        assert_eq!(mill.failures, 0);
    }

    #[test]
    fn it_asks_for_a_second_ampere_while_working_with_a_low_reserve() {
        let half = Reserve::CAPACITY / 2;
        assert_eq!([with(half - 1).amperage(), with(half).amperage()], [2, 1]);
        assert_eq!(Wiremill::default().amperage(), 1);
    }

    /// Quantos lingotes a linha termina em uma hora com `steam` mB por tick e `wires` fios.
    fn ingots_in_an_hour(steam: i32, wires: i32) -> i32 {
        let (mut turbine, mut mill) = (Turbine::default(), Wiremill::default());
        let mut done = 0;
        for now in 0..72_000 {
            turbine.steam += steam;
            turbine.tick();
            if turbine.ready() > 0 {
                let volts = LV - wires * COPPER_WIRE.loss;
                let taken = mill.reserve.receive(now, volts, turbine.ready(), mill.amperage());
                turbine.sent(taken);
            }
            if mill.job.is_none() {
                mill.start(WIRE);
            }
            done += i32::from(mill.tick().is_some());
        }
        done
    }

    /// Uma caldeira no topo, a 15 mB por tick, sustenta a trefila so sem fio no meio.
    #[test]
    fn one_boiler_feeds_one_wiremill_only_without_wire_between() {
        let nonstop = 72_000 / 63;
        assert!(ingots_in_an_hour(15, 0) >= nonstop - 5);
        assert!(ingots_in_an_hour(15, 1) < nonstop * 9 / 10);
        assert!(ingots_in_an_hour(30, 1) >= nonstop - 5);
    }
}
