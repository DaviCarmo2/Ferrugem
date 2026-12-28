// SPDX-License-Identifier: LGPL-3.0-only
// Origem: Firmalife, https://github.com/eerussianguy/firmalife
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! A esteira de secagem: um item por vez, ao sol.
//!
//! Referencia de comportamento: `DryingMatBlockEntity` do Firmalife, com o prazo do TerraFirmaGreg
//! (`defaultconfigs/firmalife-server.toml:13`). Implementacao propria.

/// Quanto leva ao ar livre. Sob um teto, o dobro.
const TICKS: i64 = 12_000;
/// De quantos em quantos ticks a chuva manda recomecar.
pub const RAIN_TICKS: i64 = 60;

/// O que seca, e no que vira.
pub static RECIPES: [(&str, &str); 1] = [("frg:soaked_unrefined_paper", UNREFINED_PAPER)];
pub const UNREFINED_PAPER: &str = "frg:unrefined_paper";

/// O tick de que se conta o prazo de um item posto agora.
pub fn begins(now: i64, sees_sky: bool) -> i64 {
    if sees_sky { now } else { now + TICKS }
}

/// Quanto falta.
pub fn left(since: i64, now: i64) -> i64 {
    (TICKS - (now - since)).max(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paper_dries_in_half_a_day_outside_and_in_a_whole_day_inside() {
        assert_eq!(left(begins(700, true), 700), 12_000);
        assert_eq!(left(begins(700, false), 700), 24_000);
        assert_eq!((left(begins(0, true), 11_999), left(begins(0, true), 12_000)), (1, 0));
        assert_eq!(left(0, 90_000), 0);
    }
}
