//! Blocos que mais de um modulo precisa reconhecer ou colocar.

use mod_api::{BlockKey, Registrar};

#[derive(Clone, Copy)]
pub struct Blocks {
    pub air: BlockKey,
    pub cave_air: BlockKey,
    pub fire: BlockKey,
    pub fire_pit: BlockKey,
    pub charcoal_pile: BlockKey,
    pub charcoal_forge: BlockKey,
    pub pit_kiln: BlockKey,
    pub log_pile: BlockKey,
    pub bellows: BlockKey,
    pub bloomery: BlockKey,
    pub molten: BlockKey,
    pub bloom: BlockKey,
    pub rock_anvil: BlockKey,
    pub copper_anvil: BlockKey,
    pub bismuth_bronze_anvil: BlockKey,
    pub wrought_iron_anvil: BlockKey,
    pub steel_anvil: BlockKey,
    pub copper_wire: BlockKey,
    pub steam_boiler: BlockKey,
    pub steam_turbine: BlockKey,
    pub wiremill: BlockKey,
    pub quern: BlockKey,
    pub crucible: BlockKey,
    pub blast_furnace: BlockKey,
    pub barrel: BlockKey,
    pub coke_oven: BlockKey,
}

impl Blocks {
    pub fn of(registrar: &mut dyn Registrar) -> Self {
        Self {
            air: registrar.block_key("minecraft:air"),
            cave_air: registrar.block_key("minecraft:cave_air"),
            fire: registrar.block_key("minecraft:fire"),
            fire_pit: registrar.block_key("tfg:fire_pit"),
            charcoal_pile: registrar.block_key("tfg:charcoal_pile"),
            charcoal_forge: registrar.block_key("tfg:charcoal_forge"),
            pit_kiln: registrar.block_key("tfg:pit_kiln"),
            log_pile: registrar.block_key("tfg:log_pile"),
            bellows: registrar.block_key("tfg:bellows"),
            bloomery: registrar.block_key("tfg:bloomery"),
            molten: registrar.block_key("tfg:molten"),
            bloom: registrar.block_key("tfg:bloom"),
            rock_anvil: registrar.block_key("tfg:rock_anvil"),
            copper_anvil: registrar.block_key("tfg:copper_anvil"),
            bismuth_bronze_anvil: registrar.block_key("tfg:bismuth_bronze_anvil"),
            wrought_iron_anvil: registrar.block_key("tfg:wrought_iron_anvil"),
            steel_anvil: registrar.block_key("tfg:steel_anvil"),
            copper_wire: registrar.block_key("tfg:copper_wire"),
            steam_boiler: registrar.block_key("tfg:steam_boiler"),
            steam_turbine: registrar.block_key("tfg:steam_turbine"),
            wiremill: registrar.block_key("tfg:wiremill"),
            quern: registrar.block_key("tfg:quern"),
            crucible: registrar.block_key("tfg:crucible"),
            blast_furnace: registrar.block_key("tfg:blast_furnace"),
            barrel: registrar.block_key("tfg:barrel"),
            coke_oven: registrar.block_key("tfg:coke_oven"),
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
            self.bloomery,
            self.quern,
        ]
        .contains(&block)
    }

    /// Blocos que abrem uma tela com qualquer coisa na mao.
    pub fn has_screen(&self, block: BlockKey) -> bool {
        [
            self.rock_anvil,
            self.copper_anvil,
            self.bismuth_bronze_anvil,
            self.wrought_iron_anvil,
            self.steel_anvil,
            self.steam_boiler,
            self.steam_turbine,
            self.wiremill,
            self.crucible,
            self.blast_furnace,
            self.barrel,
            self.coke_oven,
        ]
        .contains(&block)
    }
}
