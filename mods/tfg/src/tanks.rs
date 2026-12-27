//! Tanques de fluido das maquinas, no formato em que o proprio jogo os salva e os expoe a baldes e
//! a outros mods.

use mod_api::{Compound, ModFluidTanks, Tag};

pub const STEAM: &str = "tfg:steam";
pub const WATER: &str = "minecraft:water";
const TANKS: &str = "fluids";
const FLUID: &str = "Fluid";
const AMOUNT: &str = "Amount";
const EMPTY: &str = "minecraft:empty";

/// Um tanque: capacidade em mB, o fluido ou a etiqueta que aceita, e se alguem de fora o enche.
pub struct Tank {
    pub capacity: i32,
    pub accepts: &'static str,
    pub fills: bool,
}

/// Declara os tanques, ao alcance de qualquer lado. Os que ninguem enche por fora podem ser
/// esvaziados.
pub fn declare(tanks: &[Tank]) -> ModFluidTanks {
    let numbered = |fills| (0..tanks.len()).filter(|at| tanks[*at].fills == fills).collect();
    let mut declared = ModFluidTanks::default();
    declared.tanks = tanks.iter().map(|tank| tank.capacity).collect();
    declared.filters = tanks.iter().map(|tank| vec![tank.accepts.into()]).collect();
    declared.faces = std::array::from_fn(|_| (0..tanks.len()).collect());
    declared.inputs = numbered(true);
    declared.outputs = numbered(false);
    declared
}

/// Quanto ha no tanque numero `tank`.
pub fn amount(data: &Compound, tank: usize) -> i32 {
    let Some(Tag::List(tanks)) = data.get(&TANKS.into()) else { return 0 };
    let Some(Tag::Compound(tank)) = tanks.get(tank) else { return 0 };
    match tank.get(&AMOUNT.into()) {
        Some(Tag::Int(amount)) => (*amount).max(0),
        _ => 0,
    }
}

/// Grava todos os tanques do aparelho, cada um com seu fluido e quantidade.
pub fn set(data: &mut Compound, tanks: &[(&str, i32)]) {
    let tanks = tanks.iter().map(|(fluid, amount)| {
        let fluid = if *amount > 0 { fluid } else { EMPTY };
        Tag::Compound(Compound::from([
            (FLUID.into(), Tag::String(fluid.into())),
            (AMOUNT.into(), Tag::Int(*amount)),
        ]))
    });
    data.insert(TANKS.into(), Tag::List(tanks.collect()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn amounts_survive_a_round_trip_and_an_empty_tank_keeps_its_place() {
        let mut data = Compound::new();
        set(&mut data, &[(WATER, 0), (STEAM, 640)]);
        assert_eq!((amount(&data, 0), amount(&data, 1), amount(&data, 2)), (0, 640, 0));
        let Some(Tag::List(saved)) = data.get(&TANKS.into()) else { panic!("sem lista") };
        let Some(Tag::Compound(first)) = saved.first() else { panic!("sem tanque") };
        assert_eq!(first.get(&FLUID.into()), Some(&Tag::String(EMPTY.into())));
        assert_eq!(amount(&Compound::new(), 0), 0);
    }

    #[test]
    fn only_the_tanks_filled_from_outside_take_fluid() {
        let declared = declare(&[
            Tank { capacity: 5, accepts: "#minecraft:water", fills: true },
            Tank { capacity: 7, accepts: STEAM, fills: false },
        ]);
        assert_eq!((declared.inputs, declared.outputs), (vec![0], vec![1]));
        assert_eq!(declared.tanks, [5, 7]);
        assert!(declared.faces.iter().all(|face| *face == [0, 1]));
    }
}
