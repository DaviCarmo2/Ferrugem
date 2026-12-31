// SPDX-License-Identifier: LGPL-3.0-only
// Origem: TerraFirmaGreg Modern, https://github.com/TerraFirmaGreg-Team/Modpack-Modern
// Reescrito de JavaScript para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! Do minerio bruto ao po: triturado na mo e lavado na agua, ele rende quase o triplo.
//!
//! Referencia de comportamento: `recipes.material_ores.js` do TerraFirmaGreg Modern. Numeros e
//! fontes em `docs/reference/ORE.md`. Ainda fora desta etapa: o triturador, a lavadora e o que cada
//! minerio solta de outro metal.

use super::barrel::{Gives, WATER};
use super::casting::{Load, Turns};
use super::metal::Metal;
use super::quern::Grist;
use super::{barrel, item_heat::Capacity};

/// Um minerio de veio e tudo o que se faz dele. Os nomes seguem todos a mesma forma.
#[derive(Clone, Copy, Debug)]
pub struct Ore {
    /// O que ele da ao derreter. A terra de pisao nao tem metal, e so vira po.
    pub metal: Option<Metal>,
    /// Quanto do que se derrete e metal, em cem.
    percent: i32,
    /// Quantos triturados da o bruto normal.
    yields: u32,
    /// Pobre, normal e rico.
    pub raw: [&'static str; 3],
    pub crushed: &'static str,
    pub washed: &'static str,
    pub small_dust: &'static str,
    pub dust: &'static str,
    /// A pedrinha da superficie.
    small: &'static str,
    /// O nome da lavagem na referencia.
    wash: &'static str,
}

macro_rules! ore {
    ($name:literal, $metal:ident, $percent:literal) => {
        ore!($name, $metal, $percent, 1)
    };
    ($name:literal, $metal:ident, $percent:literal, $yields:literal) => {
        ore!(@ $name, Some(Metal::$metal), $percent, $yields)
    };
    (@ $name:literal, $metal:expr, $percent:literal, $yields:literal) => {
        Ore {
            metal: $metal,
            percent: $percent,
            yields: $yields,
            raw: [
                concat!("frg:poor_", $name),
                concat!("frg:normal_", $name),
                concat!("frg:rich_", $name),
            ],
            crushed: concat!("frg:crushed_", $name),
            washed: concat!("frg:washed_", $name),
            small_dust: concat!("frg:small_", $name, "_dust"),
            dust: concat!("frg:", $name, "_dust"),
            small: concat!("frg:small_", $name),
            wash: concat!("tfg:instant_barrel/", $name, "_purified_ore"),
        }
    };
}

pub const ORES: [Ore; 13] = [
    ore!("native_copper", Copper, 100),
    ore!("bismuthinite", Bismuth, 100),
    ore!("sphalerite", Zinc, 90),
    ore!("hematite", CastIron, 90),
    ore!("limonite", CastIron, 90),
    ore!("magnetite", CastIron, 90),
    ore!("garnierite", Nickel, 100),
    ore!("native_gold", Gold, 100),
    ore!("native_silver", Silver, 100),
    ore!("cassiterite", Tin, 100),
    ore!("cobaltite", Cobalt, 85),
    ore!("mica", AluminiumSilicate, 40, 2),
    ore!(@ "fullers_earth", None, 0, 2),
];

/// As pedras preciosas: o minerio bruto, pobre, normal ou rico, da a pedra no martelo de forja.
pub const GEMS: [&str; 1] = ["sapphire"];

/// O metal de `mb`, com o arredondamento do pack: um numero par fica, e o resto perde um.
const fn share(mb: i32, percent: i32) -> i32 {
    let hundredths = mb * percent;
    if hundredths % 200 == 0 { hundredths / 100 } else { (hundredths + 50) / 100 - 1 }
}

const LUMP: Capacity = 1_429_000;

impl Ore {
    const fn load(&self, item: &'static str, mb: i32, capacity: Capacity) -> Load {
        match self.metal {
            Some(metal) => {
                Load { item, capacity, turns: Turns::Melts(metal, share(mb, self.percent)) }
            }
            None => Load { item, capacity: 0, turns: Turns::Stays },
        }
    }

    /// O que cada forma rende ao derreter. O bruto, o pack e o TerraFirmaCraft dizem com
    /// capacidades diferentes; vale a do pack, como no lingote.
    const fn loads(&self) -> [Load; 7] {
        [
            self.load(self.raw[0], 24, LUMP),
            self.load(self.raw[1], 36, LUMP),
            self.load(self.raw[2], 48, LUMP),
            self.load(self.crushed, 80, LUMP),
            self.load(self.washed, 100, LUMP),
            self.load(self.small_dust, 36, LUMP / 2),
            self.load(self.dust, 144, LUMP),
        ]
    }

    /// O que a mo tira da pedrinha, do pobre, do normal e do rico. Um triturado do pobre seria
    /// metade de um, e o pack da dois punhados de po no lugar.
    const fn grists(&self) -> [Grist; 4] {
        let poor = match self.yields {
            1 => Grist { input: self.raw[0], result: self.small_dust, count: 2 },
            more => Grist { input: self.raw[0], result: self.crushed, count: more / 2 },
        };
        [
            Grist { input: self.small, result: self.small_dust, count: 1 },
            poor,
            Grist { input: self.raw[1], result: self.crushed, count: self.yields },
            Grist { input: self.raw[2], result: self.crushed, count: 2 * self.yields },
        ]
    }

    /// No barril aberto, com 10 mB de agua cada.
    const fn bath(&self) -> barrel::Recipe {
        barrel::Recipe {
            id: self.wash,
            input: self.crushed,
            fluid: WATER,
            amount: 10,
            gives: Gives::Item(self.washed, 1),
            sealed_ticks: None,
        }
    }
}

/// Tudo o que vem de minerio, na ordem de [`ORES`].
pub const LOADS: [Load; 7 * ORES.len()] = {
    let mut all = [ORES[0].load("", 0, 0); 7 * ORES.len()];
    let mut at = 0;
    while at < all.len() {
        all[at] = ORES[at / 7].loads()[at % 7];
        at += 1;
    }
    all
};

pub const GRISTS: [Grist; 4 * ORES.len()] = {
    let mut all = [Grist { input: "", result: "", count: 0 }; 4 * ORES.len()];
    let mut at = 0;
    while at < all.len() {
        all[at] = ORES[at / 4].grists()[at % 4];
        at += 1;
    }
    all
};

pub const BATHS: [barrel::Recipe; ORES.len()] = {
    let mut all = [ORES[0].bath(); ORES.len()];
    let mut at = 0;
    while at < all.len() {
        all[at] = ORES[at].bath();
        at += 1;
    }
    all
};

#[cfg(test)]
mod tests {
    use super::super::casting;
    use super::*;

    /// Os numeros que o pack da, contados a parte com a funcao dele.
    #[test]
    fn each_form_melts_into_what_the_pack_says() {
        for (percent, expected) in [
            (100, [24, 36, 48, 80, 100, 36, 144]),
            (90, [21, 31, 42, 72, 90, 31, 129]),
            (85, [19, 30, 40, 68, 84, 30, 121]),
            (40, [9, 13, 18, 32, 40, 13, 57]),
        ] {
            assert_eq!([24, 36, 48, 80, 100, 36, 144].map(|mb| share(mb, percent)), expected);
            for ore in ORES.iter().filter(|ore| ore.percent == percent) {
                let melted = ore.loads().map(|load| match load.turns {
                    Turns::Melts(metal, mb) if Some(metal) == ore.metal => mb,
                    _ => panic!("{} nao derrete", load.item),
                });
                assert_eq!(melted, expected, "{}", ore.crushed);
            }
        }
    }

    /// O caminho longo rende mais em cada passo, de qualquer minerio de veio.
    #[test]
    fn the_quern_and_the_water_always_pay() {
        let melted = |item: &str| {
            let load = casting::load_by_item(item).unwrap();
            let Turns::Melts(_, mb) = load.turns else { panic!("{item} nao derrete") };
            mb.unsigned_abs()
        };
        let has_metal = |item: &str| {
            let load = casting::load_by_item(item).unwrap();
            matches!(load.turns, Turns::Melts(..))
        };
        let mined = GRISTS
            .iter()
            .filter(|grist| !grist.input.starts_with("frg:small_") && has_metal(grist.input));
        for grist in mined {
            let ground = grist.count * melted(grist.result);
            assert!(ground > 2 * melted(grist.input), "{}", grist.input);
        }
        for bath in BATHS.iter().filter(|bath| has_metal(bath.input)) {
            let Gives::Item(washed, 1) = bath.gives else { panic!("{} some", bath.input) };
            assert!(melted(washed) > melted(bath.input), "{}", bath.input);
        }
    }
}
