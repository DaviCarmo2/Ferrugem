// SPDX-License-Identifier: LGPL-3.0-only

//! Ferramentas de bancada: servem de ingrediente e voltam gastas, em vez de sumir.

use mod_api::{
    CraftingRemainderEvent, Host, ItemKey, ItemPart, PrepareItemCraftResultEvent, Registrar,
};

use crate::metal;
pub use crate::sim::artisan::{HAMMER, SCREWDRIVER, WIRE_CUTTER};
use crate::sim::casting::{WIRE_CUTTER_HEAD, WRENCH_HEAD};

pub const WRENCH: &str = "frg:copper_wrench";
pub const SAW: &str = "frg:copper_saw";
/// Cada ferramenta e quanto ela gasta por peca feita. A forma de madeira nao se gasta.
const TOOLS: [(&str, u32); 21] = [
    (HAMMER, 1),
    ("frg:stone_knife", 1),
    (SCREWDRIVER, 4),
    (WIRE_CUTTER, 4),
    (WRENCH, 1),
    (SAW, 2),
    ("frg:copper_file", 4),
    ("frg:copper_crowbar", 1),
    ("frg:wooden_mallet", 1),
    ("frg:copper_chisel", 1),
    ("frg:bronze_mortar", 2),
    // O machado tira tiras da tora.
    ("frg:stone_axe", 1),
    ("frg:copper_axe", 1),
    ("frg:bismuth_bronze_axe", 1),
    ("frg:bronze_axe", 1),
    ("frg:black_bronze_axe", 1),
    ("frg:wrought_iron_axe", 1),
    ("frg:steel_axe", 1),
    ("frg:black_steel_axe", 1),
    ("frg:red_steel_axe", 1),
    ("frg:brick_wooden_form", 0),
];

/// O que o jogo base monta de um jeito mais facil, e uma peca da receita certa. O papel nao tem
/// receita de bancada: sai da raspagem, e por isso pede a folha que nunca esta na grade.
const STRICT: [(&str, &str); 4] = [
    ("minecraft:bricks", "frg:mortar"),
    ("minecraft:piston", "frg:red_alloy_plate"),
    ("minecraft:glass_pane", SAW),
    ("minecraft:paper", "frg:unrefined_paper"),
];

/// O que a bancada muda no resultado de uma receita, e um arquivo de dados nao sabe dizer.
#[derive(Clone, Copy)]
pub struct Rules {
    /// O alicate e a chave de boca, cada um com a cabeca de que herda calor e bonus. A receita
    /// deles tem forma, e as do jogo base que copiam os dados da entrada nao tem.
    heirs: [(ItemKey, ItemKey); 2],
    /// O que o jogo base faz de um jeito mais facil, e o que a receita daqui pede. Um mod nao pode
    /// trocar a receita dele.
    strict: [(ItemKey, ItemKey); 4],
}

pub fn register(registrar: &mut dyn Registrar) -> Rules {
    for (tool, wear) in TOOLS {
        let key = registrar.item_key(tool);
        registrar.item_part(key, Reusable { wear });
    }
    let pairs = [(WIRE_CUTTER, WIRE_CUTTER_HEAD), (WRENCH, WRENCH_HEAD)];
    Rules {
        heirs: pairs.map(|(tool, head)| (registrar.item_key(tool), registrar.item_key(head))),
        strict: STRICT.map(|(made, needs)| (registrar.item_key(made), registrar.item_key(needs))),
    }
}

impl Rules {
    pub fn apply(self, event: &mut PrepareItemCraftResultEvent<'_>) {
        let Some(made) = event.result.as_mut() else { return };
        let uses = |item| event.inputs.iter().flatten().any(|used| used.item() == item);
        let made_item = made.item();
        if self.strict.into_iter().any(|(item, needs)| item == made_item && !uses(needs)) {
            *event.result = None;
            return;
        }
        let Some((_, head)) = self.heirs.into_iter().find(|(tool, _)| *tool == made.item()) else {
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

#[cfg(test)]
mod tests {
    use std::collections::HashSet;
    use std::fs;
    use std::path::Path;

    /// Nome e texto de cada arquivo de `data/<folder>`.
    fn files(folder: &str) -> Vec<(String, String)> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("data").join(folder);
        fs::read_dir(path)
            .unwrap()
            .map(|file| file.unwrap().path())
            .map(|path| {
                let name = path.file_stem().unwrap().to_string_lossy().into_owned();
                let text = fs::read_to_string(&path).unwrap();
                (name, text.split_whitespace().collect())
            })
            .collect()
    }

    /// O jogo recusa a receita com uma linha mais curta do que as outras.
    #[test]
    fn every_grid_has_rows_of_the_same_width() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("data/frg/recipe");
        for file in fs::read_dir(path).unwrap().map(|file| file.unwrap().path()) {
            let text = fs::read_to_string(&file).unwrap();
            let rows =
                text.split_once(r#""pattern": ["#).and_then(|(_, rest)| rest.split(']').next());
            // Entre aspas: uma linha da grade, uma virgula, outra linha.
            let widths: HashSet<_> =
                rows.unwrap_or_default().split('"').skip(1).step_by(2).map(str::len).collect();
            assert!(widths.len() < 2, "{}: {widths:?}", file.display());
        }
    }

    /// Esvaziar uma etiqueta desliga as receitas do jogo base que a pedem, e as nossas tambem.
    #[test]
    fn no_recipe_of_ours_asks_for_a_tag_that_we_emptied() {
        let mut emptied = files("minecraft/tags/item");
        emptied.retain(|(_, tag)| tag.contains(r#""values":[]"#));
        assert!(!emptied.is_empty());
        let recipes = files("frg/recipe");
        for (tag, _) in &emptied {
            let asks = format!(r##""#minecraft:{tag}""##);
            for (recipe, text) in &recipes {
                assert!(!text.contains(&asks), "{recipe} pede {asks}");
            }
        }
    }
}
