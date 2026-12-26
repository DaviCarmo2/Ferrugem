//! TerraFirmaGreg Rust: adaptador entre a simulacao ([`sim`]) e o Horizon.
//!
//! Este arquivo so registra conteudo. Cada aparelho tem seu modulo, que traduz eventos do jogo
//! em chamadas da simulacao e guarda o estado dela no block entity.

mod fire_pit;
mod sim;

use mod_api::{self, Hooks, Registrar, RegistrationContext};

#[derive(Default)]
struct Tfg;

#[mod_api::horizon_mod]
impl Hooks for Tfg {
    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        fire_pit::register(registrar);
    }
}
