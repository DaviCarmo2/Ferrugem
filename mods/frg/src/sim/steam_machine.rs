// SPDX-License-Identifier: LGPL-3.0-only
// Origem: GregTech CEu Modern, https://github.com/GregTechCEu/GregTech-Modern
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! Maquinas a vapor de alta pressao: a fornalha de ligas e o compressor.
//!
//! Referencia de comportamento: `SimpleSteamMachine` e `SteamEnergyRecipeHandler` do GregTech CEu
//! Modern 7.5.3. Numeros e fontes em `docs/reference/RUBBER.md`, secao 8. As receitas sao as mesmas
//! das maquinas eletricas, em [`super::workshop`].

use super::electric::{Job, Recipe};

/// Capacidade do tanque de vapor, em mB.
pub const TANK: i32 = 16_000;
/// mB de vapor por EU, na alta pressao.
const STEAM_PER_EU: i32 = 2;
/// Dano em quem esta na frente da saida de vapor.
pub const SCALD: f32 = 12.0;
/// Entradas de uma receita.
pub const INPUTS: usize = 2;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Machine {
    pub steam: i32,
    pub job: Option<Job>,
    /// Terminou e ainda precisa soltar o vapor usado.
    pub vents: bool,
}

/// O que aconteceu em um tick.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    None,
    /// Falta vapor: o trabalho volta quase ao comeco.
    Starved,
    Finished(&'static Recipe),
}

impl Machine {
    /// Comeca `recipe`. Quem chama confere antes se ha vapor usado por soltar.
    pub fn start(&mut self, recipe: &'static Recipe) {
        self.job = Some(Job { recipe, progress: 0 });
    }

    pub fn tick(&mut self) -> Event {
        let Some(job) = self.job.as_mut() else { return Event::None };
        let cost = job.recipe.power * STEAM_PER_EU;
        if self.steam < cost {
            job.progress = job.progress.min(1);
            return Event::Starved;
        }
        self.steam -= cost;
        job.progress += 1;
        if job.progress < job.recipe.ticks {
            return Event::None;
        }
        let recipe = job.recipe;
        self.job = None;
        self.vents = true;
        Event::Finished(recipe)
    }
}

#[cfg(test)]
mod tests {
    use super::super::workshop::{ALLOYED, PRESSED};
    use super::*;

    #[test]
    fn a_glass_tube_takes_160_ticks_and_5120_mb_of_steam() {
        let mut machine = Machine { steam: 5_120, ..Machine::default() };
        machine.start(&ALLOYED[2]);
        assert!((0..159).all(|_| machine.tick() == Event::None));
        assert_eq!(machine.tick(), Event::Finished(&ALLOYED[2]));
        assert_eq!(machine, Machine { steam: 0, job: None, vents: true });
        assert_eq!(machine.tick(), Event::None);
    }

    #[test]
    fn without_steam_the_work_goes_back_to_the_start() {
        let mut machine = Machine { steam: 14 * 50, ..Machine::default() };
        machine.start(&ALLOYED[0]);
        (0..50).for_each(|_| _ = machine.tick());
        assert_eq!(machine.job.unwrap().progress, 50);
        assert_eq!(machine.tick(), Event::Starved);
        assert_eq!(machine.job.unwrap().progress, 1);
    }

    /// O que elas fazem cabe nos dois espacos e na forca do vapor de alta pressao.
    #[test]
    fn the_electric_recipes_fit_a_steam_machine() {
        for recipe in ALLOYED.iter().chain(&PRESSED) {
            assert!((1..=INPUTS).contains(&recipe.inputs.len()), "{}", recipe.id);
            assert!(recipe.liquids.is_empty() && recipe.circuit.is_none(), "{}", recipe.id);
            assert!(recipe.power <= 32 && recipe.power * STEAM_PER_EU <= TANK, "{}", recipe.id);
        }
    }
}
