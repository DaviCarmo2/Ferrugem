// SPDX-License-Identifier: LGPL-3.0-only
// Origem: GregTech CEu Modern, https://github.com/GregTechCEu/GregTech-Modern
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! Tanques de fluido das maquinas, no formato em que o proprio jogo os salva e os expoe a baldes e
//! a outros mods.

use std::convert::Infallible;

use mod_api::{
    Compound, Direction, FLUIDS, FluidKey, FluidResource, FluidStack, HostTransaction, LevelRef,
    ModFluidTanks, ServerHost, Tag,
};

use crate::sim::grid::{Pos, beside};

pub const STEAM: &str = "frg:steam";
pub const WATER: &str = "minecraft:water";
const TANKS: &str = "fluids";
const FLUID: &str = "Fluid";
const AMOUNT: &str = "Amount";
const EMPTY: &str = "minecraft:empty";

/// O que baldes e canos podem fazer com um tanque.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    Fill,
    Drain,
    Both,
}

/// Um tanque: capacidade em mB, os fluidos ou etiquetas que aceita, e quem mexe nele por fora.
pub struct Tank {
    pub capacity: i32,
    pub accepts: &'static [&'static str],
    pub access: Access,
}

/// Declara os tanques, ao alcance de qualquer lado.
pub fn declare(tanks: &[Tank]) -> ModFluidTanks {
    let all_but = |access| (0..tanks.len()).filter(|at| tanks[*at].access != access).collect();
    let mut declared = ModFluidTanks::default();
    declared.tanks = tanks.iter().map(|tank| tank.capacity).collect();
    let accepted = |tank: &Tank| tank.accepts.iter().map(|id| (*id).into()).collect();
    declared.filters = tanks.iter().map(accepted).collect();
    declared.faces = std::array::from_fn(|_| (0..tanks.len()).collect());
    declared.inputs = all_but(Access::Drain);
    declared.outputs = all_but(Access::Fill);
    declared
}

/// Passa ate `amount` mB aos vizinhos dos lados `sides` que aceitarem. Devolve o que sobrou.
pub fn push(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: Pos,
    sides: impl Iterator<Item = usize>,
    fluid: FluidKey,
    mut amount: i32,
) -> i32 {
    let resource = FluidResource::of(&FluidStack::new(fluid, 1));
    for side in sides {
        let back = Direction::ALL[side ^ 1];
        let Some(tank) = level.capability(host, &FLUIDS, beside(pos, side), Some(back)) else {
            continue;
        };
        let offered = amount.max(0) as u32;
        let moved = host.transaction(|host, tx| {
            Ok::<_, Infallible>(tank.insert_any(host, tx, &resource, offered))
        });
        amount -= moved.map_or(0, |moved| moved as i32);
    }
    amount
}

/// O fluido do tanque numero `tank`. Vazio, nenhum.
pub fn fluid(data: &Compound, tank: usize) -> Option<String> {
    let Some(Tag::List(tanks)) = data.get(&TANKS.into()) else { return None };
    let Some(Tag::Compound(tank)) = tanks.get(tank) else { return None };
    match tank.get(&FLUID.into()) {
        Some(Tag::String(fluid)) => Some(fluid.to_string_lossy()),
        _ => None,
    }
    .filter(|fluid| fluid != EMPTY)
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
        assert_eq!(fluid(&data, 0), None);
        assert_eq!(fluid(&data, 1).as_deref(), Some(STEAM));
        assert_eq!(amount(&Compound::new(), 0), 0);
    }

    #[test]
    fn each_tank_moves_fluid_only_the_way_it_allows() {
        let declared = declare(&[
            Tank { capacity: 5, accepts: &["#minecraft:water"], access: Access::Fill },
            Tank { capacity: 7, accepts: &[STEAM], access: Access::Drain },
            Tank { capacity: 9, accepts: &[STEAM], access: Access::Both },
        ]);
        assert_eq!((declared.inputs, declared.outputs), (vec![0, 2], vec![1, 2]));
        assert_eq!(declared.tanks, [5, 7, 9]);
        assert!(declared.faces.iter().all(|face| *face == [0, 1, 2]));
    }
}
