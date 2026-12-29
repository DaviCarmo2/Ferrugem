// SPDX-License-Identifier: LGPL-3.0-only
// Origem: TerraFirmaGreg Modern, https://github.com/TerraFirmaGreg-Team/Modpack-Modern
// Reescrito de JavaScript para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! O minerio triturado que cai na agua sai lavado.

use mod_api::{
    BlockKey, Flow, ItemKey, ItemPart, ItemStack, OnEntityItemUpdateEvent, Registrar, ServerHost,
};

use crate::sim::ore::ORES;
use crate::world::block_at;

pub fn register(registrar: &mut dyn Registrar) {
    let water = registrar.block_key("minecraft:water");
    for ore in &ORES {
        let washed = registrar.item_key(ore.washed);
        let crushed = registrar.item_key(ore.crushed);
        registrar.item_part(crushed, Crushed { washed, water });
    }
}

struct Crushed {
    washed: ItemKey,
    water: BlockKey,
}

#[mod_api::horizon_part]
impl ItemPart for Crushed {
    fn on_entity_item_update(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnEntityItemUpdateEvent<'_>,
    ) -> Flow {
        let entity = event.item.entity();
        let place = entity.level(host).zip(entity.position(host));
        if let Some((level, at)) = place
            && block_at(&*host, level, at.map(|axis| axis.floor() as i32)) == Some(self.water)
            && let Some(washed) = ItemStack::new(self.washed, event.stack.count())
        {
            let _ = event.item.set_stack(host, washed);
        }
        Flow::Continue
    }
}
