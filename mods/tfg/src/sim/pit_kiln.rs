// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! Forno de cova: ate quatro pecas cobertas de palha e toras, que queimam de uma vez.
//!
//! Referencia de comportamento: `PitKilnBlockEntity` e `PitKilnBlock` do TerraFirmaCraft embutido
//! no TerraFirmaGreg Core 0.9.38, com a duracao de `defaultconfigs/tfc-server.toml:160`.
//! Implementacao propria. Ainda fora desta etapa: acender os fornos vizinhos na diagonal.
//!
//! Tudo sai do tick em que acendeu, entao o tempo passa mesmo com o chunk descarregado.

use super::fuel::FIRE_PIT_FUELS;
use super::item_heat::{ItemHeat, MICRO_DEGREE, MicroC};

pub const PIECES: usize = 4;
pub const STRAW: usize = 8;
pub const LOGS: usize = 8;

const DURATION: i64 = 8_000;
const MAX_TEMPERATURE: MicroC = 1_400 * MICRO_DEGREE;
/// Toda ceramica fica pronta nesta temperatura.
const FIRED_AT: MicroC = 1_399 * MICRO_DEGREE;

/// Uma peca de argila e no que ela vira. Os nomes tambem sao as chaves salvas no mundo.
#[derive(Debug, PartialEq, Eq)]
pub struct Ceramic {
    pub raw: &'static str,
    pub fired: &'static str,
}

pub const CERAMICS: [Ceramic; 11] = [
    Ceramic { raw: "tfg:unfired_ceramic_vessel", fired: "tfg:ceramic_vessel" },
    Ceramic { raw: "tfg:unfired_ceramic_ingot_mold", fired: "tfg:ceramic_ingot_mold" },
    Ceramic {
        raw: "tfg:unfired_ceramic_pickaxe_head_mold",
        fired: "tfg:ceramic_pickaxe_head_mold",
    },
    Ceramic { raw: "tfg:unfired_ceramic_axe_head_mold", fired: "tfg:ceramic_axe_head_mold" },
    Ceramic { raw: "tfg:unfired_ceramic_shovel_head_mold", fired: "tfg:ceramic_shovel_head_mold" },
    Ceramic { raw: "tfg:unfired_ceramic_hoe_head_mold", fired: "tfg:ceramic_hoe_head_mold" },
    Ceramic { raw: "tfg:unfired_ceramic_pot", fired: "tfg:ceramic_pot" },
    Ceramic { raw: "tfg:unfired_crucible", fired: "tfg:crucible" },
    Ceramic { raw: "tfg:unfired_fire_brick", fired: "tfg:fire_brick" },
    // O queimado e o do jogo base, como na referencia.
    Ceramic { raw: "tfg:unfired_brick", fired: "minecraft:brick" },
    Ceramic { raw: "tfg:compressed_coke_clay", fired: "tfg:coke_oven_brick" },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    pub ceramic: &'static Ceramic,
    pub fired: bool,
    /// So tem sentido depois de queimada: a peca crua nao guarda calor nesta etapa.
    pub heat: ItemHeat,
}

impl Piece {
    pub fn raw(ceramic: &'static Ceramic) -> Self {
        Self { ceramic, fired: false, heat: ItemHeat::default() }
    }

    pub fn item(&self) -> &'static str {
        if self.fired { self.ceramic.fired } else { self.ceramic.raw }
    }
}

/// Toras aceitas: as mesmas especies da fogueira.
pub fn log_by_item(item: &str) -> Option<&'static str> {
    FIRE_PIT_FUELS.into_iter().map(|fuel| fuel.item).find(|log| *log == item)
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PitKiln {
    pub pieces: Vec<Piece>,
    pub straw: usize,
    pub logs: Vec<&'static str>,
    /// Tick do mundo em que acendeu.
    pub lit_at: Option<i64>,
}

/// O que saiu do forno na mao do jogador.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Taken {
    Log(&'static str),
    Straw,
    Piece(Piece),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TickOutcome {
    /// Apagado.
    Idle,
    /// Queimando, sem nada novo para salvar.
    Burning,
    /// A ceramica ficou pronta neste tick. O fogo continua.
    Fired,
    /// Acabou ou desmoronou: palha e toras se foram.
    Ended,
}

impl PitKiln {
    /// As pecas entram antes da palha.
    pub fn add_piece(&mut self, piece: Piece) -> bool {
        let fits = self.straw == 0 && self.pieces.len() < PIECES;
        if fits {
            self.pieces.push(piece);
        }
        fits
    }

    pub fn add_straw(&mut self) -> bool {
        let fits = !self.pieces.is_empty() && self.straw < STRAW;
        self.straw += usize::from(fits);
        fits
    }

    /// As toras entram sobre a palha completa.
    pub fn add_log(&mut self, log: &'static str) -> bool {
        let fits = self.straw == STRAW && self.logs.len() < LOGS;
        if fits {
            self.logs.push(log);
        }
        fits
    }

    /// Tira o que entrou por ultimo. Aceso, nao solta nada.
    pub fn take(&mut self) -> Option<Taken> {
        if self.lit_at.is_some() {
            return None;
        }
        if let Some(log) = self.logs.pop() {
            return Some(Taken::Log(log));
        }
        if self.straw > 0 {
            self.straw -= 1;
            return Some(Taken::Straw);
        }
        self.pieces.pop().map(Taken::Piece)
    }

    pub fn is_ready(&self) -> bool {
        self.lit_at.is_none() && self.logs.len() == LOGS
    }

    /// Acende. Falta combustivel ou ja esta aceso: devolve `false`, sem mudar nada.
    pub fn light(&mut self, now: i64) -> bool {
        let ready = self.is_ready();
        if ready {
            self.lit_at = Some(now);
        }
        ready
    }

    /// Ticks desde que acendeu, sem passar da duracao.
    fn elapsed(&self, now: i64) -> i64 {
        self.lit_at.map_or(0, |lit_at| now.saturating_sub(lit_at).clamp(0, DURATION))
    }

    /// Porcentagem da queima.
    pub fn progress(&self, now: i64) -> i64 {
        self.elapsed(now) * 100 / DURATION
    }

    /// Chega ao maximo em oito nonos da duracao e fica la.
    pub fn temperature(&self, now: i64) -> MicroC {
        (MAX_TEMPERATURE * 9 * self.elapsed(now) / (8 * DURATION)).min(MAX_TEMPERATURE)
    }

    /// Avanca ate `now`. `standing` diz se paredes, chao e fogo continuam no lugar.
    pub fn tick(&mut self, now: i64, standing: bool) -> TickOutcome {
        if self.lit_at.is_none() {
            return TickOutcome::Idle;
        }
        let temperature = self.temperature(now);
        // Conferir a estrutura antes de queimar: quem desmoronou longe do jogador nao termina.
        let fires = standing && temperature >= FIRED_AT && self.pieces.iter().any(|p| !p.fired);
        if fires {
            for piece in &mut self.pieces {
                piece.fired = true;
            }
        }
        if !standing || self.elapsed(now) >= DURATION {
            for piece in self.pieces.iter_mut().filter(|piece| piece.fired) {
                piece.heat.set(now, temperature);
            }
            self.straw = 0;
            self.logs.clear();
            self.lit_at = None;
            return TickOutcome::Ended;
        }
        if fires { TickOutcome::Fired } else { TickOutcome::Burning }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = "minecraft:oak_log";

    fn loaded() -> PitKiln {
        let mut kiln = PitKiln::default();
        assert!(kiln.add_piece(Piece::raw(&CERAMICS[0])));
        assert!(kiln.add_piece(Piece::raw(&CERAMICS[1])));
        assert!((0..STRAW).all(|_| kiln.add_straw()));
        assert!((0..LOGS).all(|_| kiln.add_log(LOG)));
        kiln
    }

    #[test]
    fn fills_in_order_and_refuses_the_excess() {
        let mut kiln = PitKiln::default();
        assert!(!kiln.add_straw(), "palha sem peca");
        assert!((0..PIECES).all(|_| kiln.add_piece(Piece::raw(&CERAMICS[1]))));
        assert!(!kiln.add_piece(Piece::raw(&CERAMICS[1])));
        assert!(!kiln.add_log(LOG), "tora sem palha");
        assert!(!kiln.light(0));
        let mut kiln = loaded();
        assert!(!kiln.add_straw());
        assert!(!kiln.add_log(LOG));
        assert!(!kiln.add_piece(Piece::raw(&CERAMICS[0])));
    }

    #[test]
    fn gives_everything_back_in_reverse() {
        let mut kiln = loaded();
        assert!((0..LOGS).all(|_| kiln.take() == Some(Taken::Log(LOG))));
        assert!((0..STRAW).all(|_| kiln.take() == Some(Taken::Straw)));
        assert_eq!(kiln.take(), Some(Taken::Piece(Piece::raw(&CERAMICS[1]))));
        assert_eq!(kiln.take(), Some(Taken::Piece(Piece::raw(&CERAMICS[0]))));
        assert_eq!((kiln.take(), kiln), (None, PitKiln::default()));
    }

    /// `first_tick_at_or_above_1399` e `duration_ticks` de `docs/reference/copper_chain.json`.
    #[test]
    fn fires_and_ends_when_the_reference_says() {
        let mut kiln = loaded();
        assert!(kiln.light(100));
        assert!(!kiln.light(200), "ja aceso");
        assert_eq!(kiln.take(), None);
        let fired = (101..).find(|now| kiln.tick(*now, true) == TickOutcome::Fired).unwrap();
        assert_eq!(fired - 100, 7_107);
        let ended = (fired + 1..).find(|now| kiln.tick(*now, true) == TickOutcome::Ended).unwrap();
        assert_eq!(ended - 100, 8_000);
        assert_eq!((kiln.straw, kiln.logs.len(), kiln.lit_at), (0, 0, None));
        for piece in &kiln.pieces {
            assert_eq!(piece.item(), piece.ceramic.fired);
            assert_eq!(piece.heat, ItemHeat { temperature: MAX_TEMPERATURE, measured_at: ended });
        }
    }

    #[test]
    fn a_collapse_burns_the_fuel_and_leaves_the_clay_raw() {
        let mut kiln = loaded();
        kiln.light(0);
        assert_eq!(kiln.tick(7_000, true), TickOutcome::Burning);
        assert_eq!(kiln.tick(7_001, false), TickOutcome::Ended);
        assert_eq!((kiln.straw, kiln.logs.len()), (0, 0));
        assert!(kiln.pieces.iter().all(|piece| piece.item() == piece.ceramic.raw));
    }

    #[test]
    fn time_passes_while_the_chunk_is_away() {
        let mut kiln = loaded();
        kiln.light(0);
        assert_eq!(kiln.tick(1_000_000, true), TickOutcome::Ended);
        assert!(kiln.pieces.iter().all(|piece| piece.fired));
        // Desmoronou enquanto ninguem via: nao termina.
        let mut kiln = loaded();
        kiln.light(0);
        assert_eq!(kiln.tick(1_000_000, false), TickOutcome::Ended);
        assert!(kiln.pieces.iter().all(|piece| !piece.fired));
    }

    #[test]
    fn temperature_follows_the_reference_curve() {
        let mut kiln = loaded();
        kiln.light(0);
        assert_eq!(kiln.temperature(-5), 0);
        assert_eq!(kiln.temperature(4_000), 787_500_000);
        assert_eq!(kiln.temperature(7_112), MAX_TEMPERATURE);
        assert_eq!((kiln.progress(4_000), kiln.progress(90_000)), (50, 100));
    }

    /// O lascamento so entrega pecas que o forno conhece.
    #[test]
    fn every_carved_piece_can_be_fired() {
        for recipe in super::super::knapping::CLAY.recipes {
            assert!(CERAMICS.iter().any(|ceramic| ceramic.raw == recipe.result));
        }
    }

    /// E todo molde que recebe metal sai do forno.
    #[test]
    fn every_mold_comes_out_of_the_kiln() {
        for mold in super::super::casting::MOLDS {
            assert!(CERAMICS.iter().any(|ceramic| ceramic.fired == mold));
        }
    }
}
