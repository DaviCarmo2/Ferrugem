//! Ferramentas de bancada: servem de ingrediente e voltam gastas, em vez de sumir.

use mod_api::{
    CraftingRemainderEvent, Host, ItemKey, ItemPart, PrepareItemCraftResultEvent, Registrar,
};

use crate::metal;
use crate::sim::casting::WIRE_CUTTER_HEAD;

pub const HAMMER: &str = "tfg:stone_hammer";
pub const SCREWDRIVER: &str = "tfg:copper_screwdriver";
pub const WIRE_CUTTER: &str = "tfg:copper_wire_cutter";
/// Cada ferramenta e quanto ela gasta por peca feita. As do GregTech gastam 4.
const TOOLS: [(&str, u32); 3] = [(HAMMER, 1), (SCREWDRIVER, 4), (WIRE_CUTTER, 4)];

/// O alicate e a cabeca de que ele herda calor e bonus. A receita dele tem forma, e as receitas
/// do jogo base que copiam os dados da entrada nao tem.
#[derive(Clone, Copy)]
pub struct Heir {
    tool: ItemKey,
    head: ItemKey,
}

pub fn register(registrar: &mut dyn Registrar) -> Heir {
    for (tool, wear) in TOOLS {
        let key = registrar.item_key(tool);
        registrar.item_part(key, Reusable { wear });
    }
    Heir { tool: registrar.item_key(WIRE_CUTTER), head: registrar.item_key(WIRE_CUTTER_HEAD) }
}

impl Heir {
    pub fn inherit(self, event: &mut PrepareItemCraftResultEvent<'_>) {
        let Some(made) = event.result.as_mut().filter(|made| made.item() == self.tool) else {
            return;
        };
        if let Some(head) = event.inputs.iter().flatten().find(|used| used.item() == self.head) {
            metal::inherit(made, head);
        }
    }
}

struct Reusable {
    wear: u32,
}

#[mod_api::horizon_part]
impl ItemPart for Reusable {
    fn crafting_remainder(&self, host: &dyn Host, event: &mut CraftingRemainderEvent<'_>) {
        let mut worn = event.stack.clone();
        if worn.set_count(1).is_err() {
            return;
        }
        let damage = worn.damage() + self.wear;
        worn.set_damage(damage);
        let lasts = host.max_damage(worn.item()).is_none_or(|max| damage < max);
        *event.remainder = lasts.then_some(worn);
    }
}
