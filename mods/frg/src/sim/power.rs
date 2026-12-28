// SPDX-License-Identifier: LGPL-3.0-only
// Origem: GregTech CEu Modern, https://github.com/GregTechCEu/GregTech-Modern
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! Energia eletrica de baixa tensao: a reserva dos aparelhos e o que entra e sai dela.
//!
//! Referencia de comportamento: `NotifiableEnergyContainer` e `RecipeAmperageEnergyContainer` do
//! GregTech CEu Modern 7.5.3. A energia anda em pacotes do tamanho da tensao, e cada ampere e um
//! pacote por tick. Ainda fora desta etapa: outras tensoes, e com elas a explosao da maquina que
//! recebe mais do que aguenta.

/// Tensao nominal da baixa tensao.
pub const LV: i32 = 32;

/// Energia guardada em um gerador ou maquina de baixa tensao.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Reserve {
    pub stored: i32,
    /// Em que tick chegou o ultimo pacote e quantos chegaram nele.
    pub tick: i64,
    pub amps: i32,
}

impl Reserve {
    /// Sessenta e quatro pacotes.
    pub const CAPACITY: i32 = LV * 64;

    /// Recebe pacotes inteiros de `volts`, ate `limit` por tick, e devolve quantos couberam.
    pub fn receive(&mut self, now: i64, volts: i32, offered: i32, limit: i32) -> i32 {
        if self.tick != now {
            (self.tick, self.amps) = (now, 0);
        }
        let room = (Self::CAPACITY - self.stored) / volts.max(1);
        let taken = offered.min(limit - self.amps).min(room).max(0);
        self.amps += taken;
        self.stored += taken * volts;
        taken
    }

    /// Guarda `energy`, se couber inteira.
    pub fn fill(&mut self, energy: i32) -> bool {
        let fits = self.stored + energy <= Self::CAPACITY;
        if fits {
            self.stored += energy;
        }
        fits
    }

    /// Gasta `energy`, se houver toda ela.
    pub fn spend(&mut self, energy: i32) -> bool {
        let enough = self.stored >= energy;
        if enough {
            self.stored -= energy;
        }
        enough
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_machine_takes_whole_packets_up_to_its_limit_each_tick() {
        let mut reserve = Reserve::default();
        assert_eq!(reserve.receive(1, 28, 5, 2), 2);
        assert_eq!(reserve.receive(1, 28, 5, 2), 0);
        assert_eq!(reserve.stored, 56);
        assert_eq!(reserve.receive(2, 28, 1, 2), 1);
        assert_eq!(reserve.stored, 84);
    }

    #[test]
    fn a_packet_that_does_not_fit_stays_outside() {
        let mut reserve = Reserve { stored: Reserve::CAPACITY - 31, ..Reserve::default() };
        assert_eq!(reserve.receive(1, LV, 1, 1), 0);
        assert_eq!(reserve.receive(1, 31, 1, 1), 1);
        assert_eq!(reserve.stored, Reserve::CAPACITY);
    }

    #[test]
    fn filling_and_spending_are_all_or_nothing() {
        let mut reserve = Reserve { stored: 6, ..Reserve::default() };
        assert!(!reserve.spend(7));
        assert!(reserve.fill(1));
        assert!(reserve.spend(7));
        assert_eq!(reserve.stored, 0);
        assert!(!reserve.fill(Reserve::CAPACITY + 1));
    }
}
