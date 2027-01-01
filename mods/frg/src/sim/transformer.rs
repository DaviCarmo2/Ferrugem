// SPDX-License-Identifier: LGPL-3.0-only
// Origem: GregTech CEu Modern, https://github.com/GregTechCEu/GregTech-Modern
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! O transformador de baixa tensao: a frente e sempre o lado de media tensao, com um ampere, e as
//! outras cinco faces, o de baixa, com quatro. A chave de fenda troca o sentido.
//!
//! Referencia de comportamento: `TransformerMachine` do GregTech CEu Modern 7.5.3.

use super::grid::Packets;
use super::power::{LV, Reserve, Tier};

/// Quantos pacotes de baixa tensao valem um de media.
pub const AMPS: i32 = Tier::Medium.volts() / LV;
pub const CAPACITY: i32 = 8 * LV * AMPS;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Transformer {
    pub reserve: Reserve,
    /// Junta quatro pacotes de baixa tensao em um de media. Ao contrario, parte um em quatro.
    pub up: bool,
}

/// Os dois lados: a media tensao na frente, e a baixa em volta.
const HIGH: Packets = Packets { volts: Tier::Medium.volts(), amps: 1 };
const AROUND: Packets = Packets { volts: LV, amps: AMPS };

impl Transformer {
    /// O maior pacote que entra, e quantos por tick.
    pub fn takes(&self) -> Packets {
        if self.up { AROUND } else { HIGH }
    }

    /// O pacote que sai, e quantos por tick.
    pub fn gives(&self) -> Packets {
        if self.up { HIGH } else { AROUND }
    }

    /// Se a energia entra por esta face. Pelas outras, ela sai.
    pub fn is_inlet(&self, is_front: bool) -> bool {
        is_front != self.up
    }

    /// Recebe os pacotes e devolve quantos couberam.
    pub fn receive(&mut self, now: i64, packets: Packets) -> i32 {
        let limit = self.takes().amps;
        self.reserve.receive_up_to(CAPACITY, now, packets.volts, packets.amps, limit)
    }

    /// Quantos pacotes inteiros pode mandar agora.
    pub fn ready(&self) -> i32 {
        let Packets { volts, amps } = self.gives();
        (self.reserve.stored / volts).min(amps)
    }

    /// Desconta os pacotes que alguem aceitou.
    pub fn sent(&mut self, amps: i32) {
        self.reserve.spend(amps * self.gives().volts);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_low_packets_become_a_medium_one_and_back() {
        let mut up = Transformer { up: true, ..Transformer::default() };
        // O quinto ampere do mesmo tick fica de fora.
        assert_eq!(up.receive(1, Packets { volts: LV, amps: 5 }), 4);
        assert_eq!((up.reserve.stored, up.ready()), (128, 1));
        up.sent(1);
        assert_eq!((up.reserve.stored, up.ready()), (0, 0));
        let mut down = Transformer::default();
        assert_eq!(down.receive(1, Packets { volts: 128, amps: 2 }), 1);
        assert_eq!(down.ready(), 4);
        down.sent(3);
        assert_eq!((down.reserve.stored, down.ready()), (32, 1));
    }

    #[test]
    fn the_front_is_always_the_medium_side() {
        for up in [false, true] {
            let machine = Transformer { up, ..Transformer::default() };
            let front = if machine.is_inlet(true) { machine.takes() } else { machine.gives() };
            let back = if machine.is_inlet(false) { machine.takes() } else { machine.gives() };
            assert_eq!((front, back), (HIGH, AROUND));
            assert_ne!(machine.is_inlet(true), machine.is_inlet(false));
        }
    }

    /// Oito pacotes de media tensao cabem, e o nono espera do lado de fora.
    #[test]
    fn a_full_transformer_takes_nothing() {
        let mut down = Transformer::default();
        let taken: i32 = (1..20).map(|now| down.receive(now, HIGH)).sum();
        assert_eq!((taken, down.reserve.stored), (8, CAPACITY));
    }

    /// Quatro turbinas com um cabo de estanho cada sustentam os 120 EU por tick de uma maquina
    /// encostada, menos um fio.
    #[test]
    fn four_turbines_feed_a_medium_machine() {
        let mut up = Transformer { up: true, ..Transformer::default() };
        let mut sent = 0;
        for now in 0..1_000 {
            up.receive(now, Packets { volts: LV - 1, amps: 4 });
            let ready = up.ready();
            up.sent(ready);
            sent += ready * 128;
        }
        assert!((120_000..=124_000).contains(&sent), "{sent}");
    }
}
