// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! Veios no mundo gerado: o minerio na rocha e os sinais dele na superficie e nas cavernas.
//!
//! E um tipo de `feature` que o mod registra. O jogo o chama uma vez por pedaco de mapa, em varias
//! linhas de execucao, e cada pedaco so desenha a sua parte.

use mod_api::{
    BlockFace, BlockKey, BlockUpdateFlags, DatapackField, DatapackFieldKind, DatapackValue,
    FeatureContext, FeatureError, FeatureType, HeightmapType, Registrar, SupportType,
};

use crate::sim::vein::{Column, KINDS, Kind};

const NAME: &str = "frg:cluster_vein";
/// Que veio, pelo nome em [`KINDS`].
const VEIN: &str = "vein";
/// Um sinal cai a menos de tantos blocos da coluna dele, em cada eixo.
const SPREAD: i32 = 15;
/// Rochas do jogo base em que ha minerio. As do TerraFirmaCraft ainda nao existem.
const ROCKS: [&str; 6] = [
    "minecraft:stone",
    "minecraft:granite",
    "minecraft:diorite",
    "minecraft:andesite",
    "minecraft:tuff",
    "minecraft:deepslate",
];
/// Tentativas de por um sinal nas cavernas, por coluna com minerio.
const CAVE_TRIES: i32 = 200;
/// De cada tantas, uma vinga.
const CAVE_RARITY: i32 = 40;
/// Quanto abaixo da superficie uma caverna precisa estar.
const CAVE_DEPTH: i32 = 5;
/// Chao em que o sinal nao fica: no gelo ele apareceria no meio de um mar congelado.
const ICES: [&str; 3] = ["minecraft:ice", "minecraft:packed_ice", "minecraft:blue_ice"];

pub fn register(registrar: &mut dyn Registrar) {
    let kinds = KINDS.map(|kind| Known {
        kind,
        ore: registrar.block_key(kind.ore),
        sign: registrar.block_key(kind.sign),
    });
    let rocks = ROCKS.map(|rock| registrar.block_key(rock));
    let ices = ICES.map(|ice| registrar.block_key(ice));
    let config = vec![DatapackField::required(VEIN, DatapackFieldKind::Text { max_len: 32 })];
    registrar.register_feature_type(NAME, config, ClusterVein { kinds, rocks, ices });
}

struct Known {
    kind: Kind,
    ore: BlockKey,
    sign: BlockKey,
}

struct ClusterVein {
    kinds: [Known; KINDS.len()],
    rocks: [BlockKey; ROCKS.len()],
    ices: [BlockKey; ICES.len()],
}

impl FeatureType for ClusterVein {
    fn place(
        &self,
        context: &mut dyn FeatureContext,
        origin: [i32; 3],
    ) -> Result<bool, FeatureError> {
        let Some(DatapackValue::Text(name)) = context.config().get(VEIN) else { return Ok(false) };
        let Some(known) = self.kinds.iter().find(|known| known.kind.name == name) else {
            return Ok(false);
        };
        let Some(seed) = context.seed() else { return Ok(false) };
        let chunk = [origin[0], origin[2]].map(|at| at.div_euclid(16));
        let random = context.random();
        let columns = known.kind.columns(seed, chunk, &mut |chance| random.next_float() < chance);
        for column in &columns {
            if let Some(top) = self.fill(context, known, column) {
                self.mark(context, known, [column.x, top, column.z]);
                self.mark_caves(context, known, [column.x, column.z]);
            }
        }
        Ok(!columns.is_empty())
    }
}

impl ClusterVein {
    /// Troca a rocha da coluna por minerio. Devolve a altura do bloco mais alto do veio.
    fn fill(
        &self,
        context: &mut dyn FeatureContext,
        known: &Known,
        column: &Column,
    ) -> Option<i32> {
        let Column { x, z, heights } = column;
        let surface = match known.kind.from_surface {
            true => context.height(HeightmapType::OceanFloorWg, *x, *z)?,
            false => 0,
        };
        let ore = context.state(known.ore);
        let mut top = None;
        for y in heights.iter().map(|height| surface + height) {
            let at = [*x, y, *z];
            let is_rock =
                context.block(at).is_some_and(|state| self.rocks.contains(&state.block()));
            if !is_rock {
                continue;
            }
            // O que seria de outro minerio fica rocha, mas o veio esta ali.
            top = Some(y);
            if is_share(context, known.kind.share) {
                context.set_block(at, ore, WRITE);
            }
        }
        top
    }

    /// Deixa, as vezes, um minerio pequeno na superficie, perto de `top`, o alto de uma coluna.
    fn mark(&self, context: &mut dyn FeatureContext, known: &Known, top: [i32; 3]) {
        let Kind { sign_rarity, sign_depth, share, .. } = known.kind;
        if context.random().next_int_bound(sign_rarity) != 0 {
            return;
        }
        let random = context.random();
        let mut near = |at: i32| at + random.next_int_bound(SPREAD) - random.next_int_bound(SPREAD);
        let [x, z] = [near(top[0]), near(top[2])];
        let Some(y) = context.height(HeightmapType::OceanFloorWg, x, z) else { return };
        if (y - top[1]).abs() >= sign_depth || !is_share(context, share) {
            return;
        }
        self.leave_sign(context, known, [x, y, z]);
    }

    /// Deixa sinais no chao das cavernas em volta da coluna, um pouco mais acima do que abaixo. Como
    /// na referencia, a faixa e a do mundo ate nos veios que seguem a superficie.
    fn mark_caves(&self, context: &mut dyn FeatureContext, known: &Known, [x, z]: [i32; 2]) {
        let Kind { min_y, max_y, share, .. } = known.kind;
        for _ in 0..CAVE_TRIES {
            let random = context.random();
            if random.next_int_bound(CAVE_RARITY) != 0 {
                continue;
            }
            let mut near =
                |at: i32| at + random.next_int_bound(SPREAD) - random.next_int_bound(SPREAD);
            let (x, z) = (near(x), near(z));
            let y = min_y + random.next_int_bound(max_y - min_y) + random.next_int_bound(32)
                - random.next_int_bound(8);
            let top = context.height(HeightmapType::OceanFloorWg, x, z);
            if top.is_some_and(|top| y <= top - CAVE_DEPTH) && is_share(context, share) {
                self.leave_sign(context, known, [x, y, z]);
            }
        }
    }

    /// Poe o sinal, se o lugar esta livre e o chao e firme.
    fn leave_sign(&self, context: &mut dyn FeatureContext, known: &Known, at: [i32; 3]) {
        let [x, y, z] = at;
        let floor = [x, y - 1, z];
        let is_free = context.block(at).is_some_and(|state| context.is_air(state));
        let on_ice = context.block(floor).is_none_or(|state| self.ices.contains(&state.block()));
        let is_firm = context.is_face_sturdy(floor, BlockFace::Up, SupportType::Full);
        if is_free && !on_ice && is_firm == Some(true) {
            let sign = context.state(known.sign);
            context.set_block(at, sign, WRITE);
        }
    }
}

const WRITE: BlockUpdateFlags = BlockUpdateFlags::CLIENTS;

/// Sorteia se este bloco do veio e do minerio que existe aqui.
fn is_share(context: &mut dyn FeatureContext, [ours, all]: [i32; 2]) -> bool {
    ours == all || context.random().next_int_bound(all) < ours
}
