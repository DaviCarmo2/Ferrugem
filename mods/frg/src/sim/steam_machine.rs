// SPDX-License-Identifier: LGPL-3.0-only
// Origem: GregTech CEu Modern, https://github.com/GregTechCEu/GregTech-Modern
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! Maquinas a vapor de alta pressao: a fornalha de ligas e o compressor.
//!
//! Referencia de comportamento: `SimpleSteamMachine` e `SteamEnergyRecipeHandler` do GregTech CEu
//! Modern 7.5.3, com as receitas do TerraFirmaGreg. Numeros e fontes em
//! `docs/reference/RUBBER.md`, secao 8.

use super::press::RAW_RUBBER;

/// Capacidade do tanque de vapor, em mB.
pub const TANK: i32 = 16_000;
/// mB de vapor por EU, na alta pressao.
const STEAM_PER_EU: i32 = 2;
/// Dano em quem esta na frente da saida de vapor.
pub const SCALD: f32 = 12.0;
/// Entradas de uma receita.
pub const INPUTS: usize = 2;

/// Um item da receita, quantos e se ele se gasta. O molde fica na maquina.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Input {
    pub item: &'static str,
    pub count: u32,
    pub is_kept: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Recipe {
    /// Nome na referencia. Tambem e a chave salva no mundo.
    pub id: &'static str,
    pub inputs: &'static [Input],
    pub result: &'static str,
    pub ticks: i32,
    /// Energia por tick, em EU.
    pub power: i32,
}

const fn uses(item: &'static str, count: u32) -> Input {
    Input { item, count, is_kept: false }
}

const fn mold(item: &'static str) -> Input {
    Input { item, count: 1, is_kept: true }
}

pub static ALLOYS: [Recipe; 4] = [
    Recipe {
        id: "tfg:rubber_ingot",
        inputs: &[uses("frg:sulfur_powder", 4), uses(RAW_RUBBER, 3)],
        result: "frg:rubber_ingot",
        ticks: 100,
        power: 7,
    },
    Recipe {
        id: "gtceu:alloy_smelter/rubber_sheet",
        inputs: &[uses("frg:rubber_ingot", 2), mold("frg:plate_mold")],
        result: "frg:rubber_plate",
        ticks: 10,
        power: 7,
    },
    Recipe {
        id: "gtceu:alloy_smelter/glass_tube",
        inputs: &[uses("frg:glass_dust", 1), mold("frg:ball_mold")],
        result: "frg:glass_tube",
        ticks: 160,
        power: 16,
    },
    Recipe {
        id: "tfg:clear_glass_block_from_batch",
        inputs: &[uses("frg:silica_glass_batch", 1), mold("frg:block_mold")],
        result: "minecraft:glass",
        ticks: 240,
        power: 16,
    },
];

pub static PRESSED: [Recipe; 1] = [Recipe {
    id: "gtceu:compressor/wood_mdf",
    inputs: &[uses("frg:chipboard_composite", 1)],
    result: "frg:wood_plate",
    ticks: 200,
    power: 7,
}];

impl Recipe {
    /// De qual espaco sai cada entrada, com `held` dizendo o item e a quantidade de cada um. `None`
    /// se faltar alguma.
    pub fn takes(&self, held: [Option<(&str, u32)>; INPUTS]) -> Option<Vec<usize>> {
        let mut slots = Vec::new();
        for input in self.inputs {
            let has = |slot: &usize| {
                held[*slot].is_some_and(|(item, count)| item == input.item && count >= input.count)
            };
            slots.push((0..INPUTS).filter(|slot| !slots.contains(slot)).find(has)?);
        }
        Some(slots)
    }
}

/// Um trabalho em andamento. As entradas ja foram gastas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Job {
    pub recipe: &'static Recipe,
    pub progress: i32,
}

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
    use super::*;

    #[test]
    fn a_glass_tube_takes_160_ticks_and_5120_mb_of_steam() {
        let mut machine = Machine { steam: 5_120, ..Machine::default() };
        machine.start(&ALLOYS[2]);
        assert!((0..159).all(|_| machine.tick() == Event::None));
        assert_eq!(machine.tick(), Event::Finished(&ALLOYS[2]));
        assert_eq!(machine, Machine { steam: 0, job: None, vents: true });
        assert_eq!(machine.tick(), Event::None);
    }

    #[test]
    fn without_steam_the_work_goes_back_to_the_start() {
        let mut machine = Machine { steam: 14 * 50, ..Machine::default() };
        machine.start(&ALLOYS[0]);
        (0..50).for_each(|_| _ = machine.tick());
        assert_eq!(machine.job.unwrap().progress, 50);
        assert_eq!(machine.tick(), Event::Starved);
        assert_eq!(machine.job.unwrap().progress, 1);
    }

    #[test]
    fn inputs_are_found_in_either_slot_and_in_the_right_amount() {
        let [sulfur, rubber] = [("frg:sulfur_powder", 4), (RAW_RUBBER, 3)];
        let ingot = &ALLOYS[0];
        assert_eq!(ingot.takes([Some(sulfur), Some(rubber)]), Some(vec![0, 1]));
        assert_eq!(ingot.takes([Some(rubber), Some(sulfur)]), Some(vec![1, 0]));
        assert_eq!(ingot.takes([Some(sulfur), Some((RAW_RUBBER, 2))]), None);
        assert_eq!(ingot.takes([Some(sulfur), None]), None);
        assert_eq!(PRESSED[0].takes([None, Some(("frg:chipboard_composite", 5))]), Some(vec![1]));
    }

    #[test]
    fn only_molds_are_kept() {
        for input in ALLOYS.iter().chain(&PRESSED).flat_map(|recipe| recipe.inputs) {
            assert_eq!(input.is_kept, input.item.ends_with("_mold"), "{}", input.item);
        }
    }
}
