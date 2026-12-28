//! Ferramentas de bancada: servem de ingrediente e voltam gastas, em vez de sumir.

use mod_api::{
    CraftingRemainderEvent, Host, ItemKey, ItemPart, PrepareItemCraftResultEvent, Registrar,
};

use crate::metal;
use crate::sim::casting::{WIRE_CUTTER_HEAD, WRENCH_HEAD};

pub const HAMMER: &str = "tfg:stone_hammer";
pub const SCREWDRIVER: &str = "tfg:copper_screwdriver";
pub const WIRE_CUTTER: &str = "tfg:copper_wire_cutter";
pub const WRENCH: &str = "tfg:copper_wrench";
pub const SAW: &str = "tfg:copper_saw";
/// Cada ferramenta e quanto ela gasta por peca feita. A forma de madeira nao se gasta.
const TOOLS: [(&str, u32); 7] = [
    (HAMMER, 1),
    ("tfg:stone_knife", 1),
    (SCREWDRIVER, 4),
    (WIRE_CUTTER, 4),
    (WRENCH, 1),
    (SAW, 2),
    ("tfg:brick_wooden_form", 0),
];

/// O alicate e a chave de boca, cada um com a cabeca de que herda calor e bonus. A receita deles
/// tem forma, e as receitas do jogo base que copiam os dados da entrada nao tem.
#[derive(Clone, Copy)]
pub struct Heir([(ItemKey, ItemKey); 2]);

pub fn register(registrar: &mut dyn Registrar) -> Heir {
    for (tool, wear) in TOOLS {
        let key = registrar.item_key(tool);
        registrar.item_part(key, Reusable { wear });
    }
    let pairs = [(WIRE_CUTTER, WIRE_CUTTER_HEAD), (WRENCH, WRENCH_HEAD)];
    Heir(pairs.map(|(tool, head)| (registrar.item_key(tool), registrar.item_key(head))))
}

impl Heir {
    pub fn inherit(self, event: &mut PrepareItemCraftResultEvent<'_>) {
        let Some(made) = event.result.as_mut() else { return };
        let Some((_, head)) = self.0.into_iter().find(|(tool, _)| *tool == made.item()) else {
            return;
        };
        if let Some(head) = event.inputs.iter().flatten().find(|used| used.item() == head) {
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
        if self.wear == 0 {
            *event.remainder = Some(worn);
            return;
        }
        let damage = worn.damage() + self.wear;
        worn.set_damage(damage);
        let lasts = host.max_damage(worn.item()).is_none_or(|max| damage < max);
        *event.remainder = lasts.then_some(worn);
    }
}
