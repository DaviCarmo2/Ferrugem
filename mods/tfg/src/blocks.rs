//! Blocos que mais de um modulo precisa reconhecer ou colocar.

use mod_api::{BlockKey, Registrar};

#[derive(Clone, Copy)]
pub struct Blocks {
    pub air: BlockKey,
    pub fire: BlockKey,
    pub fire_pit: BlockKey,
    pub charcoal_pile: BlockKey,
    pub charcoal_forge: BlockKey,
    pub pit_kiln: BlockKey,
    pub log_pile: BlockKey,
    pub bellows: BlockKey,
    pub rock_anvil: BlockKey,
}

impl Blocks {
    pub fn of(registrar: &mut dyn Registrar) -> Self {
        Self {
            air: registrar.block_key("minecraft:air"),
            fire: registrar.block_key("minecraft:fire"),
            fire_pit: registrar.block_key("tfg:fire_pit"),
            charcoal_pile: registrar.block_key("tfg:charcoal_pile"),
            charcoal_forge: registrar.block_key("tfg:charcoal_forge"),
            pit_kiln: registrar.block_key("tfg:pit_kiln"),
            log_pile: registrar.block_key("tfg:log_pile"),
            bellows: registrar.block_key("tfg:bellows"),
            rock_anvil: registrar.block_key("tfg:rock_anvil"),
        }
    }

    /// Blocos em que todo clique da mao principal e usado pelo proprio bloco.
    pub fn is_device(&self, block: BlockKey) -> bool {
        [
            self.fire_pit,
            self.charcoal_pile,
            self.charcoal_forge,
            self.pit_kiln,
            self.log_pile,
            self.bellows,
        ]
        .contains(&block)
    }
}
