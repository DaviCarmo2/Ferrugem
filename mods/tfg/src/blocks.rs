//! Blocos que mais de um modulo precisa reconhecer ou colocar.

use mod_api::{BlockKey, Registrar};

use crate::sim::casting::{GEARS, TOOL_METALS};
use crate::sim::grid::{CONDUCTORS, Conductor};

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
    pub metal_anvils: [BlockKey; TOOL_METALS],
    /// Na ordem de [`CONDUCTORS`].
    pub conductors: [BlockKey; CONDUCTORS.len()],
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
            metal_anvils: GEARS
                .each_ref()
                .map(|gear| registrar.block_key(&format!("tfg:{}", gear.anvil))),
            conductors: CONDUCTORS.map(|(name, _)| registrar.block_key(name)),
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

    /// O fio que este bloco e.
    pub fn conductor(&self, block: BlockKey) -> Option<Conductor> {
        let at = self.conductors.iter().position(|wire| *wire == block)?;
        Some(CONDUCTORS[at].1)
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
        let others = [
            self.rock_anvil,
            self.steam_boiler,
            self.steam_turbine,
            self.wiremill,
            self.crucible,
            self.blast_furnace,
            self.barrel,
            self.coke_oven,
        ];
        others.contains(&block) || self.metal_anvils.contains(&block)
    }
}
