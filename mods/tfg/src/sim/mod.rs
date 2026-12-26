//! Regras do jogo sem dependencia do motor.
//!
//! O mod compila esta pasta como `mod sim`; a crate `tfg-sim` compila a mesma pasta como
//! biblioteca, para testar sem o SDK do Horizon. Nada aqui pode usar `mod_api`.
//!
//! Temperaturas sao inteiros em milesimos de grau Celsius ([`heat::MilliC`]), para que a mesma
//! sequencia de ticks de sempre o mesmo resultado.

pub mod fire_pit;
pub mod fuel;
pub mod heat;
