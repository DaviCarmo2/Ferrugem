// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! O que cada ferramenta colhe: toras so saem com machado.

use mod_api::{BlockPart, CanHarvestBlockEvent, Hand, Host, HostSide, Identifier, Registrar};

const LOGS: &str = "minecraft:logs";
const AXES: &str = "minecraft:axes";

pub fn register(registrar: &mut dyn Registrar) {
    registrar.block_part_tag(LOGS, NeedsAxe);
}

struct NeedsAxe;

#[mod_api::horizon_part]
impl BlockPart for NeedsAxe {
    /// Vale nos dois lados: sem machado, o golpe tambem fica mais lento.
    fn can_harvest_block(&self, host: HostSide<'_>, event: &mut CanHarvestBlockEvent) {
        let holds_axe = |host: &dyn Host| {
            let living = host.living(host.entity(event.player)?)?;
            let axes = host.tags().key(&Identifier::parse(AXES).ok()?)?;
            match living.hand_item(host, Hand::Main) {
                Some(held) => host.tags().is_in_tag(held.item(), axes),
                None => Some(false),
            }
        };
        let holds_axe = match &host {
            HostSide::Server(host) => holds_axe(&**host),
            HostSide::Client(host) => holds_axe(&**host),
        };
        if holds_axe == Some(false) {
            event.can_harvest = false;
        }
    }
}
