// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! Aparelhos que queimam combustivel: fila, chama, ar e temperatura.
//!
//! Referencia de comportamento: `AbstractFirepitBlockEntity` e `CharcoalForgeBlockEntity` do
//! TerraFirmaCraft embutido no TerraFirmaGreg Core 0.9.38. Ainda fora desta etapa: a
//! fumaca (pureza) e o avanco pelo calendario enquanto o chunk esta descarregado.

use std::marker::PhantomData;

use super::fuel::{FIRE_PIT_FUELS, FORGE_FUELS, Fuel};
use super::heat::{self, DEGREE, MilliC};

/// Teto de ar que o fole acumula.
const MAX_AIR: i32 = 600;
/// Quanta cinza cabe embaixo do fogo.
pub const MAX_ASH: i32 = 8;
/// Chama com que a forja nasce da pilha de carvao, em ticks e temperatura. E o prazo para o
/// jogador por o primeiro combustivel.
const PILE_FLAME: (i32, MilliC) = (200, 500 * DEGREE);

/// O que distingue um aparelho do outro.
pub trait Kind {
    /// Espacos de combustivel. Cada um guarda uma unidade.
    const SLOTS: usize;
    const FUELS: &'static [Fuel];
    /// Apagar tambem dispersa o ar do fole.
    const LOSES_AIR: bool;
    /// Se o que queima pode deixar cinza.
    const LEAVES_ASH: bool;
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Pit;

impl Kind for Pit {
    const SLOTS: usize = 4;
    const FUELS: &'static [Fuel] = &FIRE_PIT_FUELS;
    const LOSES_AIR: bool = true;
    const LEAVES_ASH: bool = true;
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Forge;

impl Kind for Forge {
    const SLOTS: usize = 5;
    const FUELS: &'static [Fuel] = &FORGE_FUELS;
    const LOSES_AIR: bool = false;
    const LEAVES_ASH: bool = false;
}

pub type FirePit = Hearth<Pit>;
pub type CharcoalForge = Hearth<Forge>;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Hearth<K> {
    pub temperature: MilliC,
    pub burn_temperature: MilliC,
    pub burn_ticks: i32,
    pub air_ticks: i32,
    pub lit: bool,
    /// O primeiro e o proximo a queimar.
    pub fuel: Vec<Fuel>,
    /// O que ja queimou e ainda nao foi sorteado em [`Hearth::settle`].
    pub burnt: i32,
    pub ash: i32,
    pub kind: PhantomData<K>,
}

/// O que um tick mudou e o mundo precisa saber.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TickOutcome {
    /// Apagado e frio: nada mudou.
    Idle,
    /// A temperatura ou o combustivel mudou.
    Active,
    /// O combustivel acabou neste tick.
    WentOut,
}

impl<K: Kind> Hearth<K> {
    #[cfg(test)]
    pub fn fuels() -> &'static [Fuel] {
        K::FUELS
    }

    /// Guarda um combustivel. Devolve `false`, sem mudar nada, quando nao ha espaco.
    pub fn add_fuel(&mut self, fuel: Fuel) -> bool {
        if self.fuel.len() >= K::SLOTS {
            return false;
        }
        self.fuel.push(fuel);
        true
    }

    /// Tenta acender. Sem combustivel, continua apagado.
    pub fn light(&mut self) -> bool {
        self.lit = self.burn_ticks > 0 || self.consume_fuel();
        self.lit
    }

    /// Ar de um fole.
    pub fn blow(&mut self, ticks: i32) {
        self.air_ticks = self.air_ticks.saturating_add(ticks).clamp(0, MAX_AIR);
    }

    fn consume_fuel(&mut self) -> bool {
        if !self.fuel.is_empty() {
            let fuel = self.fuel.remove(0);
            self.burn_ticks += fuel.duration;
            self.burn_temperature = fuel.temperature;
            self.burnt += i32::from(K::LEAVES_ASH);
        }
        self.burn_ticks > 0
    }

    /// Cada combustivel que queimou deixa uma cinza se `falls` disser que sim. O que passa do
    /// limite se perde.
    pub fn settle(&mut self, mut falls: impl FnMut() -> bool) {
        for _ in 0..std::mem::take(&mut self.burnt) {
            self.ash = (self.ash + i32::from(falls())).min(MAX_ASH);
        }
    }

    pub fn extinguish(&mut self) {
        self.lit = false;
        self.burn_ticks = 0;
        self.burn_temperature = 0;
        if K::LOSES_AIR {
            self.air_ticks = 0;
        }
    }

    /// Avanca um tick do servidor.
    pub fn tick(&mut self, raining: bool) -> TickOutcome {
        if !self.lit && self.temperature == 0 && self.air_ticks == 0 {
            return TickOutcome::Idle;
        }
        let mut went_out = false;
        if self.lit {
            // Fole ou chuva dobram o consumo.
            self.burn_ticks -= if self.air_ticks > 0 || raining { 2 } else { 1 };
            if self.burn_ticks <= 0 && !self.consume_fuel() {
                self.extinguish();
                went_out = true;
            }
        }
        self.air_ticks = (self.air_ticks - 1).max(0);
        self.temperature =
            heat::device_step(self.temperature, self.burn_temperature, self.air_ticks, raining);
        if went_out { TickOutcome::WentOut } else { TickOutcome::Active }
    }
}

impl CharcoalForge {
    /// Acabou de nascer de uma pilha de carvao acesa.
    pub fn from_pile() -> Self {
        let (burn_ticks, burn_temperature) = PILE_FLAME;
        Self { lit: true, burn_ticks, burn_temperature, ..Self::default() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn oak() -> Fuel {
        FIRE_PIT_FUELS.into_iter().find(|fuel| fuel.item == "minecraft:oak_log").unwrap()
    }

    fn lit_with(logs: usize) -> FirePit {
        let mut pit = FirePit::default();
        for _ in 0..logs {
            assert!(pit.add_fuel(oak()));
        }
        assert!(pit.light());
        pit
    }

    #[test]
    fn does_not_light_without_fuel() {
        let mut pit = FirePit::default();
        assert!(!pit.light());
        assert_eq!(pit, FirePit::default());
        assert_eq!(pit.tick(false), TickOutcome::Idle);
    }

    #[test]
    fn holds_four_logs_and_refuses_the_fifth() {
        let mut pit = FirePit::default();
        assert!((0..Pit::SLOTS).all(|_| pit.add_fuel(oak())));
        assert!(!pit.add_fuel(oak()));
        assert_eq!(pit.fuel.len(), Pit::SLOTS);
    }

    #[test]
    fn heats_to_the_fuel_temperature_and_holds_it() {
        let mut pit = lit_with(1);
        for _ in 0..728 {
            pit.tick(false);
        }
        assert_eq!(pit.temperature, 728 * DEGREE);
        pit.tick(false);
        assert_eq!(pit.temperature, 728 * DEGREE);
    }

    #[test]
    fn one_oak_log_lasts_exactly_its_duration() {
        let mut pit = lit_with(1);
        for tick in 1..oak().duration {
            assert_eq!(pit.tick(false), TickOutcome::Active, "tick {tick}");
        }
        assert_eq!(pit.tick(false), TickOutcome::WentOut);
        assert!(!pit.lit);
    }

    #[test]
    fn burns_every_log_then_cools_back_to_zero() {
        let mut pit = lit_with(3);
        let burning = (1..).find(|_| pit.tick(false) == TickOutcome::WentOut).unwrap();
        assert_eq!(burning, 3 * oak().duration);
        // Apagou no pico: o tick em que apaga ja esfria um grau.
        assert_eq!(pit.temperature, 727 * DEGREE);
        let cooling = (1..).find(|_| pit.tick(false) == TickOutcome::Idle).unwrap();
        assert_eq!(cooling, 727 + 1);
        assert_eq!(pit, FirePit { burnt: 3, ..FirePit::default() });
    }

    #[test]
    fn every_log_may_leave_one_ash_and_the_pit_holds_eight() {
        let mut pit = lit_with(3);
        // A primeira tora queima ao acender.
        assert_eq!((pit.burnt, pit.ash), (1, 0));
        while pit.tick(false) != TickOutcome::WentOut {}
        let mut rolls = [true, false, true].into_iter();
        pit.settle(|| rolls.next().unwrap());
        assert_eq!((pit.burnt, pit.ash), (0, 2));
        // Cada tora e sorteada uma vez so.
        pit.settle(|| unreachable!());
        pit.burnt = 40;
        pit.settle(|| true);
        assert_eq!(pit.ash, MAX_ASH);
    }

    #[test]
    fn charcoal_in_the_forge_leaves_no_ash() {
        let mut forge = CharcoalForge::default();
        assert!(forge.add_fuel(FORGE_FUELS[0]) && forge.light());
        assert_eq!(forge.burnt, 0);
    }

    #[test]
    fn rain_doubles_consumption() {
        let mut pit = lit_with(1);
        let ticks = (1..).find(|_| pit.tick(true) == TickOutcome::WentOut).unwrap();
        assert_eq!(ticks, oak().duration / 2);
    }

    #[test]
    fn the_same_inputs_give_the_same_state() {
        let run = || {
            let mut pit = lit_with(2);
            pit.air_ticks = 40;
            for tick in 0..1_000 {
                pit.tick(tick % 7 == 0);
            }
            pit
        };
        assert_eq!(run(), run());
    }

    #[test]
    fn a_new_forge_burns_briefly_without_fuel_but_needs_it_to_relight() {
        let mut forge = CharcoalForge::from_pile();
        let ticks = (1..).find(|_| forge.tick(false) == TickOutcome::WentOut).unwrap();
        assert_eq!(ticks, 200);
        assert!(!forge.light());
        forge.add_fuel(FORGE_FUELS[0]);
        assert!(forge.light());
    }

    #[test]
    fn charcoal_takes_the_forge_past_the_melting_point_and_the_bellows_further() {
        let mut forge = CharcoalForge::default();
        while forge.add_fuel(FORGE_FUELS[0]) {}
        assert_eq!(forge.fuel.len(), Forge::SLOTS);
        assert!(forge.light());
        for _ in 0..2_000 {
            forge.tick(false);
        }
        assert_eq!(forge.temperature, 1_350 * DEGREE);
        for _ in 0..600 {
            forge.blow(200);
            forge.tick(false);
        }
        assert_eq!(forge.air_ticks, MAX_AIR - 1);
        assert!(forge.temperature > 1_900 * DEGREE);
    }

    #[test]
    fn relighting_a_burning_forge_does_not_reset_the_flame() {
        let mut forge = CharcoalForge::from_pile();
        forge.tick(false);
        forge.light();
        assert_eq!(forge.burn_ticks, 199);
    }
}
