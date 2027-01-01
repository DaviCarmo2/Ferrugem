// SPDX-License-Identifier: LGPL-3.0-only

//! Blocos que mais de um modulo precisa reconhecer ou colocar.

use mod_api::{BlockKey, Registrar};

use crate::sim::casting::{GEARS, TOOL_METALS};
use crate::sim::electric;
use crate::sim::grid::{CONDUCTORS, Conductor};

#[derive(Clone, Copy)]
pub struct Blocks {
    pub air: BlockKey,
    pub cave_air: BlockKey,
    pub fire: BlockKey,
    pub fire_pit: BlockKey,
    pub pot: BlockKey,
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
    /// A de baixa e a de media tensao.
    pub steam_turbines: [BlockKey; 2],
    pub transformer: BlockKey,
    /// Na ordem de [`electric::KINDS`].
    pub electric: [BlockKey; electric::KINDS.len()],
    /// O alto-forno eletrico: o controlador e as portas em que se mexe.
    pub electric_blast_furnace: BlockKey,
    pub energy_hatch: BlockKey,
    pub maintenance_hatch: BlockKey,
    pub buses: [BlockKey; 2],
    pub steel_crate: BlockKey,
    pub quern: BlockKey,
    pub crucible: BlockKey,
    pub blast_furnace: BlockKey,
    pub barrel: BlockKey,
    pub coke_oven: BlockKey,
    pub hand_crank: BlockKey,
    pub shaft: BlockKey,
    pub cogwheel: BlockKey,
    pub basin: BlockKey,
    pub vacuum_chamber: BlockKey,
    pub depot: BlockKey,
    pub deployer: BlockKey,
    pub pump: BlockKey,
    pub spout: BlockKey,
    pub drying_mat: BlockKey,
    pub scraping: BlockKey,
    pub steam_machines: [BlockKey; 2],
    pub artisan_table: BlockKey,
}

impl Blocks {
    pub fn of(registrar: &mut dyn Registrar) -> Self {
        Self {
            air: registrar.block_key("minecraft:air"),
            cave_air: registrar.block_key("minecraft:cave_air"),
            fire: registrar.block_key("minecraft:fire"),
            fire_pit: registrar.block_key("frg:fire_pit"),
            pot: registrar.block_key("frg:pot"),
            charcoal_pile: registrar.block_key("frg:charcoal_pile"),
            charcoal_forge: registrar.block_key("frg:charcoal_forge"),
            pit_kiln: registrar.block_key("frg:pit_kiln"),
            log_pile: registrar.block_key("frg:log_pile"),
            bellows: registrar.block_key("frg:bellows"),
            bloomery: registrar.block_key("frg:bloomery"),
            molten: registrar.block_key("frg:molten"),
            bloom: registrar.block_key("frg:bloom"),
            rock_anvil: registrar.block_key("frg:rock_anvil"),
            metal_anvils: GEARS
                .each_ref()
                .map(|gear| registrar.block_key(&format!("frg:{}", gear.anvil))),
            conductors: CONDUCTORS.map(|(name, _)| registrar.block_key(name)),
            steam_boiler: registrar.block_key("frg:steam_boiler"),
            steam_turbines: [
                registrar.block_key("frg:steam_turbine"),
                registrar.block_key("frg:mv_steam_turbine"),
            ],
            transformer: registrar.block_key("frg:lv_transformer"),
            electric: electric::KINDS
                .each_ref()
                .map(|kind| registrar.block_key(&format!("frg:{}", kind.name))),
            electric_blast_furnace: registrar.block_key("frg:electric_blast_furnace"),
            energy_hatch: registrar.block_key("frg:lv_energy_hatch"),
            maintenance_hatch: registrar.block_key("frg:maintenance_hatch"),
            buses: [
                registrar.block_key("frg:lv_input_bus"),
                registrar.block_key("frg:lv_output_bus"),
            ],
            steel_crate: registrar.block_key("frg:steel_crate"),
            quern: registrar.block_key("frg:quern"),
            crucible: registrar.block_key("frg:crucible"),
            blast_furnace: registrar.block_key("frg:blast_furnace"),
            barrel: registrar.block_key("frg:barrel"),
            coke_oven: registrar.block_key("frg:coke_oven"),
            hand_crank: registrar.block_key("frg:hand_crank"),
            shaft: registrar.block_key("frg:steel_shaft"),
            cogwheel: registrar.block_key("frg:steel_cogwheel"),
            basin: registrar.block_key("frg:basin"),
            vacuum_chamber: registrar.block_key("frg:vacuum_chamber"),
            depot: registrar.block_key("frg:depot"),
            deployer: registrar.block_key("frg:deployer"),
            pump: registrar.block_key("frg:steel_mechanical_pump"),
            spout: registrar.block_key("frg:spout"),
            drying_mat: registrar.block_key("frg:drying_mat"),
            scraping: registrar.block_key("frg:scraping"),
            steam_machines: [
                registrar.block_key("frg:steam_alloy_smelter"),
                registrar.block_key("frg:steam_compressor"),
            ],
            artisan_table: registrar.block_key("frg:artisan_table"),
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
            self.hand_crank,
            self.basin,
            self.depot,
            self.deployer,
            self.spout,
            self.drying_mat,
            self.scraping,
            self.maintenance_hatch,
        ]
        .contains(&block)
    }

    /// Blocos que abrem uma tela com qualquer coisa na mao.
    pub fn has_screen(&self, block: BlockKey) -> bool {
        let others = [
            self.pot,
            self.rock_anvil,
            self.steam_boiler,
            self.crucible,
            self.blast_furnace,
            self.barrel,
            self.coke_oven,
            self.artisan_table,
            self.electric_blast_furnace,
            self.steel_crate,
        ];
        others.contains(&block)
            || self.steam_turbines.contains(&block)
            || self.buses.contains(&block)
            || self.metal_anvils.contains(&block)
            || self.steam_machines.contains(&block)
            || self.electric.contains(&block)
    }
}
