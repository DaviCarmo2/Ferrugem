// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! Raspagem: um item aberto sobre uma tora, raspado com a faca em 16 pontos.
//!
//! Referencia de comportamento: `ScrapingBlockEntity` do TerraFirmaCraft embutido no TerraFirmaGreg
//! Core 0.9.38. Implementacao propria. Uma diferenca: raspar de novo o mesmo ponto nao gasta a
//! faca. Ainda fora desta etapa: os couros, a cera e as tinturas.

/// Pontos de cada lado da folha.
const SIDE: i32 = 4;

/// O que se raspa, e no que vira.
pub static RECIPES: [(&str, &str); 1] = [(super::drying::UNREFINED_PAPER, "minecraft:paper")];

/// Os pontos ja raspados, um em cada bit.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Scraped(pub u16);

impl Scraped {
    /// Raspa o ponto em `x` e `z`, de 0 a 1 na folha. Falso se ele ja estava raspado.
    pub fn scrape(&mut self, x: f64, z: f64) -> bool {
        let cell = |at: f64| ((at * f64::from(SIDE)) as i32).clamp(0, SIDE - 1);
        let bit = 1 << (cell(x) + cell(z) * SIDE);
        let is_new = self.0 & bit == 0;
        self.0 |= bit;
        is_new
    }

    pub fn is_done(self) -> bool {
        self.0 == u16::MAX
    }

    pub fn count(self) -> i32 {
        self.0.count_ones() as i32
    }

    /// Quantos dos quatro pontos de cada quarto da folha: noroeste, nordeste, sudoeste e sudeste.
    pub fn quarters(self) -> [u32; 4] {
        [0x0033, 0x00CC, 0x3300, 0xCC00].map(|mask| (self.0 & mask).count_ones())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn middle(cell: i32) -> f64 {
        (f64::from(cell) + 0.5) / f64::from(SIDE)
    }

    #[test]
    fn a_sheet_takes_sixteen_different_spots() {
        let mut sheet = Scraped::default();
        for z in 0..SIDE {
            for x in 0..SIDE {
                assert!(!sheet.is_done());
                assert!(sheet.scrape(middle(x), middle(z)));
                assert!(!sheet.scrape(middle(x), middle(z)));
            }
        }
        assert!(sheet.is_done());
        assert_eq!((sheet.count(), sheet.quarters()), (16, [4; 4]));
    }

    #[test]
    fn each_quarter_counts_its_own_spots_and_the_edge_belongs_to_the_last() {
        let mut sheet = Scraped::default();
        sheet.scrape(middle(0), middle(0));
        sheet.scrape(middle(3), middle(0));
        sheet.scrape(middle(2), middle(1));
        sheet.scrape(1.0, 1.0);
        assert_eq!(sheet.quarters(), [1, 2, 0, 1]);
        sheet.scrape(-0.1, middle(3));
        assert_eq!(sheet.quarters(), [1, 2, 1, 1]);
    }
}
