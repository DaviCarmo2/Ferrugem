// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! Temperatura de aparelhos.
//!
//! Comportamento de referencia: TerraFirmaCraft 1.20.1 (commit 5170d84), classe
//! `HeatCapability`, com `deviceHeatingModifier = 1.0`, valor que o TerraFirmaGreg mantem em
//! `defaultconfigs/tfc-server.toml:653`. Implementacao propria, em aritmetica inteira.

/// Temperatura em milesimos de grau Celsius.
pub type MilliC = i32;

/// Um grau Celsius.
pub const DEGREE: MilliC = 1_000;

/// Quanto um aparelho se aproxima do alvo por tick, sem fole.
const STEP: MilliC = DEGREE;
/// Com fole, aquece duas vezes mais rapido e esfria pela metade.
const STEP_UP_WITH_AIR: MilliC = 2 * DEGREE;
const STEP_DOWN_WITH_AIR: MilliC = DEGREE / 2;
/// Cada tick de ar soma 4 graus ao alvo, ate 600 graus ou metade do alvo, o que for menor.
const AIR_PER_TICK: MilliC = 4 * DEGREE;
const AIR_MAX: MilliC = 600 * DEGREE;
/// A chuva tira 300 graus do alvo.
const RAIN_PENALTY: MilliC = 300 * DEGREE;

/// Temperatura para a qual o aparelho tende, dado o calor do combustivel, o fole e a chuva.
pub fn device_target(base: MilliC, air_ticks: i32, raining: bool) -> MilliC {
    let mut target = base;
    if air_ticks > 0 {
        let influence = air_ticks.saturating_mul(AIR_PER_TICK).min(AIR_MAX);
        target += influence.min(target / 2);
    }
    if raining {
        target = (target - RAIN_PENALTY).max(0);
    }
    target
}

/// Temperatura do aparelho depois de um tick.
pub fn device_step(current: MilliC, base: MilliC, air_ticks: i32, raining: bool) -> MilliC {
    let target = device_target(base, air_ticks, raining);
    let (up, down) = if air_ticks > 0 {
        (STEP_UP_WITH_AIR, STEP_DOWN_WITH_AIR)
    } else {
        (STEP, STEP)
    };
    if current < target {
        (current + up).min(target)
    } else {
        (current - down).max(target)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn heats_one_degree_per_tick_and_stops_at_the_target() {
        assert_eq!(device_step(0, 728 * DEGREE, 0, false), DEGREE);
        assert_eq!(device_step(727_500, 728 * DEGREE, 0, false), 728 * DEGREE);
        assert_eq!(device_step(728 * DEGREE, 728 * DEGREE, 0, false), 728 * DEGREE);
    }

    #[test]
    fn cools_one_degree_per_tick_and_never_goes_below_the_target() {
        assert_eq!(device_step(10 * DEGREE, 0, 0, false), 9 * DEGREE);
        assert_eq!(device_step(400, 0, 0, false), 0);
    }

    #[test]
    fn bellows_raise_the_target_up_to_half_of_it() {
        // 10 ticks de ar: 40 graus. 100 ticks: 400, mas metade de 728 e 364.
        assert_eq!(device_target(728 * DEGREE, 10, false), 768 * DEGREE);
        assert_eq!(device_target(728 * DEGREE, 100, false), 1_092 * DEGREE);
        // Teto absoluto de 600 graus para combustiveis muito quentes.
        assert_eq!(device_target(1_415 * DEGREE, 600, false), 2_015 * DEGREE);
    }

    #[test]
    fn bellows_double_heating_and_halve_cooling() {
        assert_eq!(device_step(0, 728 * DEGREE, 5, false), 2 * DEGREE);
        assert_eq!(device_step(900 * DEGREE, 0, 5, false), 899_500);
    }

    #[test]
    fn rain_lowers_the_target_without_going_negative() {
        assert_eq!(device_target(728 * DEGREE, 0, true), 428 * DEGREE);
        assert_eq!(device_target(199 * DEGREE, 0, true), 0);
    }
}
