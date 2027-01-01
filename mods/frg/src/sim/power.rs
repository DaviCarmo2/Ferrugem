// SPDX-License-Identifier: LGPL-3.0-only
// Origem: GregTech CEu Modern, https://github.com/GregTechCEu/GregTech-Modern
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! Energia eletrica: as tensoes, a reserva dos aparelhos e o que entra e sai dela.
//!
//! Referencia de comportamento: `NotifiableEnergyContainer` e `RecipeAmperageEnergyContainer` do
//! GregTech CEu Modern 7.5.3. A energia anda em pacotes do tamanho da tensao, e cada ampere e um
//! pacote por tick. O aparelho que recebe um pacote maior do que aguenta explode.

/// As tensoes que o mod tem, da mais baixa para a mais alta.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tier {
    #[default]
    Low,
    Medium,
}

impl Tier {
    /// O tamanho do pacote.
    pub const fn volts(self) -> i32 {
        match self {
            Self::Low => 32,
            Self::Medium => 128,
        }
    }

    /// A menor que aguenta `volts`.
    pub const fn of(volts: i32) -> Self {
        if volts <= Self::Low.volts() { Self::Low } else { Self::Medium }
    }

    /// Com que forca estoura o aparelho que a recebe sem aguentar. E o lugar dela na referencia, que
    /// conta tambem a ultrabaixa, mais um. O choque de um fio nu usa o mesmo numero.
    pub const fn force(self) -> u8 {
        match self {
            Self::Low => 2,
            Self::Medium => 3,
        }
    }
}

/// Tensao nominal da baixa tensao.
pub const LV: i32 = Tier::Low.volts();

/// Energia guardada em um gerador ou maquina.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Reserve {
    pub stored: i32,
    /// Em que tick chegou o ultimo pacote e quantos chegaram nele.
    pub tick: i64,
    pub amps: i32,
    /// A tensao do aparelho.
    pub tier: Tier,
}

impl Reserve {
    pub fn empty(tier: Tier) -> Self {
        Self { tier, ..Self::default() }
    }

    /// Sessenta e quatro pacotes.
    pub const fn capacity(&self) -> i32 {
        self.tier.volts() * 64
    }

    /// Recebe pacotes inteiros de `volts`, ate `limit` por tick, e devolve quantos couberam.
    pub fn receive(&mut self, now: i64, volts: i32, offered: i32, limit: i32) -> i32 {
        self.receive_up_to(self.capacity(), now, volts, offered, limit)
    }

    /// O mesmo, para o aparelho que guarda outra quantidade.
    pub fn receive_up_to(
        &mut self,
        capacity: i32,
        now: i64,
        volts: i32,
        offered: i32,
        limit: i32,
    ) -> i32 {
        if self.tick != now {
            (self.tick, self.amps) = (now, 0);
        }
        let room = (capacity - self.stored).max(0) / volts.max(1);
        let taken = offered.min(limit - self.amps).min(room).max(0);
        self.amps += taken;
        self.stored += taken * volts;
        taken
    }

    /// Guarda `energy`, se couber inteira.
    pub fn fill(&mut self, energy: i32) -> bool {
        let fits = self.stored + energy <= self.capacity();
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
        let full = Reserve::default().capacity();
        let mut reserve = Reserve { stored: full - 31, ..Reserve::default() };
        assert_eq!(reserve.receive(1, LV, 1, 1), 0);
        assert_eq!(reserve.receive(1, 31, 1, 1), 1);
        assert_eq!(reserve.stored, full);
    }

    #[test]
    fn filling_and_spending_are_all_or_nothing() {
        let mut reserve = Reserve { stored: 6, ..Reserve::default() };
        assert!(!reserve.spend(7));
        assert!(reserve.fill(1));
        assert!(reserve.spend(7));
        assert_eq!(reserve.stored, 0);
        assert!(!reserve.fill(reserve.capacity() + 1));
    }

    #[test]
    fn each_tier_is_four_times_the_one_below() {
        assert_eq!(Tier::Medium.volts(), 4 * LV);
        assert_eq!(Reserve::empty(Tier::Medium).capacity(), 8_192);
        // A perda do caminho nao rebaixa o pacote.
        let tiers = [1, 32, 33, 100, 128].map(Tier::of);
        assert_eq!(tiers, [Tier::Low, Tier::Low, Tier::Medium, Tier::Medium, Tier::Medium]);
        assert!(Tier::Low < Tier::Medium && Tier::Low.force() < Tier::Medium.force());
    }
}
