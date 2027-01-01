// SPDX-License-Identifier: LGPL-3.0-only

//! Regras do jogo sem dependencia do motor.
//!
//! O mod compila esta pasta como `mod sim`; a crate `frg-sim` compila a mesma pasta como
//! biblioteca, para testar sem o SDK do Horizon. Nada aqui pode usar `mod_api`.
//!
//! Temperaturas sao inteiros ([`heat::MilliC`] e [`item_heat::MicroC`]), para que a mesma
//! sequencia de ticks de sempre o mesmo resultado.

pub mod artisan;
pub mod barrel;
pub mod blast_furnace;
pub mod bloomery;
pub mod boiler;
pub mod casting;
pub mod chemistry;
pub mod coke_oven;
pub mod crucible;
pub mod deployer;
pub mod drying;
pub mod electric;
pub mod electric_blast;
pub mod fire_starting;
pub mod forging;
pub mod fuel;
pub mod grid;
pub mod hearth;
pub mod heat;
pub mod item_heat;
pub mod java_random;
pub mod knapping;
pub mod log_pile;
pub mod metal;
pub mod ore;
pub mod pit_kiln;
pub mod pot;
pub mod power;
pub mod press;
pub mod quern;
pub mod refining;
pub mod rotation;
pub mod scraping;
pub mod spout;
pub mod steam_machine;
pub mod tap;
pub mod transformer;
pub mod turbine;
pub mod vein;
pub mod workshop;
