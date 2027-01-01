// SPDX-License-Identifier: LGPL-3.0-only
// Origem: TerraFirmaGreg Modern, https://github.com/TerraFirmaGreg-Team/Modpack-Modern
// Reescrito de JavaScript para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! O minerio triturado que cai na agua sai lavado, e o po dele, limpo.

use mod_api::{
    BlockKey, Flow, ItemKey, ItemPart, ItemStack, OnEntityItemUpdateEvent, Registrar, ServerHost,
};

use crate::sim::ore::ORES;
use crate::world::block_at;

pub fn register(registrar: &mut dyn Registrar) {
    let water = registrar.block_key("minecraft:water");
    for ore in &ORES {
        for [dirty, clean] in ore.soaks() {
            let [dirty, clean] = [dirty, clean].map(|item| registrar.item_key(item));
            registrar.item_part(dirty, Dirty { clean, water });
        }
    }
}

struct Dirty {
    clean: ItemKey,
    water: BlockKey,
}

#[mod_api::horizon_part]
impl ItemPart for Dirty {
    fn on_entity_item_update(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnEntityItemUpdateEvent<'_>,
    ) -> Flow {
        let entity = event.item.entity();
        let place = entity.level(host).zip(entity.position(host));
        if let Some((level, at)) = place
            && block_at(&*host, level, at.map(|axis| axis.floor() as i32)) == Some(self.water)
            && let Some(clean) = ItemStack::new(self.clean, event.stack.count())
        {
            let _ = event.item.set_stack(host, clean);
        }
        Flow::Continue
    }
}
