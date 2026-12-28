// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! O que a forja de lupas e o alto-forno tem em comum: o que cai na chamine e a coluna derretida,
//! que so mostra a carga e some sem o aparelho.

use mod_api::{
    BlockPart, BlockState, Host, ItemStack, LevelHost, LevelRef, LevelTicksHost, Registrar,
    ServerHost, UpdateShapeEvent,
};

use crate::blocks::Blocks;
use crate::bloomery;
use crate::hearth::LIT;
use crate::sim::bloomery::COLUMN_LAYERS;
use crate::world::{below, block_at, place, place_with};

/// Altura de cada bloco da coluna, em quartos.
pub const LAYERS: &str = "layers";

pub fn register(registrar: &mut dyn Registrar, blocks: Blocks) {
    registrar.block_part(blocks.molten, Column { blocks });
}

/// Puxa o que caiu em uma coluna de `height` blocos a partir de `base`. `part` diz o que cada monte
/// e, e `wanted`, quanto entra de cada monte. Devolve o que saiu do chao.
pub fn swallow<T: Clone>(
    host: &mut dyn ServerHost,
    level: LevelRef,
    base: [i32; 3],
    height: i32,
    part: impl Fn(&dyn Host, &ItemStack) -> Option<T>,
    wanted: impl FnOnce(&[(T, i32)]) -> Vec<i32>,
) -> Vec<(T, i32)> {
    let [x, y, z] = base.map(f64::from);
    let max = [x + 1.0, y + f64::from(height), z + 1.0];
    let around = level.entities_in(host, [x, y, z], max).unwrap_or_default();
    let found: Vec<_> = around
        .into_iter()
        .filter_map(|entity| {
            let item = host.item_entity(entity)?;
            let stack = item.stack(host)?;
            Some((entity, item, part(&*host, &stack)?, stack))
        })
        .collect();
    let count = |stack: &ItemStack| i32::try_from(stack.count()).unwrap_or(i32::MAX);
    let heaps: Vec<_> =
        found.iter().map(|(.., part, stack)| (part.clone(), count(stack))).collect();
    let mut swallowed = Vec::new();
    for ((entity, item, part, stack), taken) in found.into_iter().zip(wanted(&heaps)) {
        if taken <= 0 {
            continue;
        }
        // Quem chama so guarda o que saiu do chao: uma falha no meio nunca duplica nada.
        let gone = match stack.shrink(taken.unsigned_abs()) {
            Some(left) => item.set_stack(host, left) == Ok(true),
            None => entity.discard(host),
        };
        if gone {
            swallowed.push((part, taken));
        }
    }
    swallowed
}

/// Mostra `layers`, uma altura por andar a partir de `base`. De cima para baixo: sem o bloco de
/// baixo, o de cima cai.
pub fn show_column(
    host: &mut dyn ServerHost,
    blocks: &Blocks,
    level: LevelRef,
    base: [i32; 3],
    layers: &[i32],
    lit: bool,
) {
    let lit = if lit { "true" } else { "false" };
    let [x, y, z] = base;
    for (y, layers) in (y..).zip(layers).collect::<Vec<_>>().into_iter().rev() {
        let pos = [x, y, z];
        if *layers > 0 {
            let look = [(LAYERS, &*layers.to_string()), (LIT, lit)];
            place_with(host, level, pos, blocks.molten, &look);
        } else if block_at(host, level, pos) == Some(blocks.molten) {
            place(host, level, pos, blocks.air);
        }
    }
}

/// Fere quem pisa na coluna acesa. Quem nao queima, ou anda no gelo, o jogo base poupa.
pub fn scorch(host: &mut dyn ServerHost, level: LevelRef, base: [i32; 3], layers: &[i32]) {
    const REACH: f64 = 0.1;
    let height = f64::from(layers.iter().sum::<i32>()) / f64::from(COLUMN_LAYERS);
    let [x, y, z] = base.map(f64::from);
    let (min, max) = ([x, y + height - REACH, z], [x + 1.0, y + height + REACH, z + 1.0]);
    for entity in level.entities_in(host, min, max).unwrap_or_default() {
        if host.living(entity).is_some() {
            let _ = entity.hurt(host, "minecraft:hot_floor", 1.0, None, None);
        }
    }
}

/// Um bloco da coluna.
struct Column {
    blocks: Blocks,
}

#[mod_api::horizon_part]
impl BlockPart for Column {
    /// So existe em cima de outro pedaco da coluna ou do alto-forno, ou atras do portao da forja.
    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        let level: &dyn LevelHost = &*level;
        let states = level.block_states();
        let pos = [event.pos.x, event.pos.y, event.pos.z];
        let under = level.block_state(below(pos))?.block();
        let stands = [self.blocks.molten, self.blocks.blast_furnace].contains(&under)
            || bloomery::has_gate(level, &self.blocks, pos);
        if stands { Some(event.state) } else { BlockState::of(&states, self.blocks.air, &[]).ok() }
    }
}
