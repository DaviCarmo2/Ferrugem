// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! A mo: uma pedra gira sobre a outra e moi um item por volta.
//!
//! Referencia de comportamento: `QuernBlockEntity` e `QuernBlock` do TerraFirmaCraft embutido no
//! TerraFirmaGreg Core 0.9.38. Numeros e fontes em `docs/reference/STEEL.md`. Implementacao
//! propria. Ainda fora desta etapa: a mo movida por eixo.

use super::ore;

/// Ticks de uma volta.
pub const TURN: i32 = 90;

/// O que a mo faz com um item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Grist {
    pub input: &'static str,
    pub result: &'static str,
    pub count: u32,
}

const OWN_GRISTS: [Grist; 4] = [
    Grist { input: "frg:raw_graphite", result: "frg:crushed_graphite", count: 1 },
    Grist { input: "frg:graphite_dust", result: "frg:graphite_powder", count: 4 },
    Grist { input: "minecraft:charcoal", result: "frg:charcoal_powder", count: 4 },
    Grist { input: "frg:soaked_hardwood_strip", result: "frg:small_hardwood_dust", count: 2 },
];

/// Com o minerio, que ela tritura.
pub const GRISTS: [Grist; OWN_GRISTS.len() + ore::GRISTS.len()] = {
    let mut all = [OWN_GRISTS[0]; OWN_GRISTS.len() + ore::GRISTS.len()];
    let mut at = 0;
    while at < all.len() {
        let own = at < OWN_GRISTS.len();
        all[at] = if own { OWN_GRISTS[at] } else { ore::GRISTS[at - OWN_GRISTS.len()] };
        at += 1;
    }
    all
};

/// A parte da mo em que o jogador clicou.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    Handle,
    /// O monte de itens por moer.
    Input,
    Handstone,
    Base,
}

/// O que ha na mo e na mao de quem clica.
#[derive(Clone, Copy, Debug, Default)]
pub struct Seen {
    pub has_handstone: bool,
    pub turning: bool,
    pub has_input: bool,
    pub holds_handstone: bool,
    pub holds_other: bool,
}

/// Caixas em dezesseis avos de bloco: menor canto e maior canto.
type Bounds = [[f64; 3]; 2];
const HANDLE: Bounds = [[4.34, 13.76, 4.34], [5.36, 16.24, 5.36]];
const INPUT: Bounds = [[6.0, 13.76, 6.0], [10.0, 16.24, 10.0]];
const HANDSTONE: Bounds = [[3.0, 10.0, 3.0], [13.0, 13.76, 13.0]];
/// Um centesimo de bloco de folga, para a propria face da caixa contar.
const SLACK: f64 = 0.16;

fn holds([least, most]: Bounds, at: [f64; 3]) -> bool {
    (0..3).all(|axis| {
        (least[axis] - SLACK..=most[axis] + SLACK).contains(&(at[axis] * 16.0))
    })
}

/// A parte clicada, com `at` medido a partir do canto do bloco.
pub fn spot(at: [f64; 3], seen: Seen) -> Spot {
    let holds_any = seen.holds_handstone || seen.holds_other;
    if seen.has_handstone && !seen.turning && holds(HANDLE, at) {
        Spot::Handle
    } else if seen.has_handstone
        && (!seen.turning && holds_any || seen.has_input && holds(INPUT, at))
    {
        Spot::Input
    } else if (seen.has_handstone || seen.holds_handstone) && holds(HANDSTONE, at) {
        Spot::Handstone
    } else {
        Spot::Base
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ON_HANDLE: [f64; 3] = [0.30, 0.95, 0.30];
    const ON_PILE: [f64; 3] = [0.5, 0.86, 0.5];
    const ON_STONE: [f64; 3] = [0.75, 0.86, 0.75];
    const ON_BASE: [f64; 3] = [0.0, 0.3, 0.5];

    #[test]
    fn an_empty_hand_reaches_each_part_of_the_quern() {
        let ready = Seen { has_handstone: true, has_input: true, ..Seen::default() };
        for (at, part) in [
            (ON_HANDLE, Spot::Handle),
            (ON_PILE, Spot::Input),
            (ON_STONE, Spot::Handstone),
            (ON_BASE, Spot::Base),
        ] {
            assert_eq!(spot(at, ready), part, "{at:?}");
        }
        assert_eq!(spot(ON_PILE, Seen { has_input: false, ..ready }), Spot::Handstone);
    }

    #[test]
    fn an_item_in_hand_goes_in_wherever_it_lands() {
        let seen = Seen { has_handstone: true, holds_other: true, ..Seen::default() };
        for at in [ON_STONE, ON_BASE] {
            assert_eq!(spot(at, seen), Spot::Input);
            assert_ne!(spot(at, Seen { turning: true, ..seen }), Spot::Input);
        }
        // Sem a pedra de mao nao ha onde por o item.
        assert_eq!(spot(ON_BASE, Seen { has_handstone: false, ..seen }), Spot::Base);
    }

    /// Sem pedra, o bloco so tem a base, de 10/16 de altura: o clique em cima dela a encaixa.
    #[test]
    fn the_handstone_goes_on_top_of_the_base() {
        let seen = Seen { holds_handstone: true, ..Seen::default() };
        assert_eq!(spot([0.5, 0.625, 0.5], seen), Spot::Handstone);
        assert_eq!(spot([0.5, 0.3, 0.0], seen), Spot::Base);
    }

    /// O grafite bruto da quatro pos, contando o golpe de martelo entre as duas moagens.
    #[test]
    fn no_grist_feeds_itself() {
        for grist in &GRISTS {
            assert_ne!(grist.input, grist.result);
            assert!(grist.count >= 1);
        }
    }
}
