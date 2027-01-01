// SPDX-License-Identifier: LGPL-3.0-only

//! O que os aparelhos leem e escrevem no mundo: dados salvos e estado do bloco.

use mod_api::{
    BlockFace, BlockKey, BlockState, BlockUpdateFlags, CanSurviveEvent, Compound,
    ExplosionInteraction, ExplosionSettings, Host, HostBlockStates, ItemStack, LevelHost, LevelRef,
    LevelWriteHost, NeighborChangedV2Event, RandomSource, ServerHost, StateCollision,
    StateConstraint, SupportType, Tag,
};

const FLAMMABLE: &str = "frg:flammable";

pub fn above([x, y, z]: [i32; 3]) -> [i32; 3] {
    [x, y + 1, z]
}

pub fn below([x, y, z]: [i32; 3]) -> [i32; 3] {
    [x, y - 1, z]
}

/// Os quatro lados e o chao.
pub fn walls_and_floor([x, y, z]: [i32; 3]) -> [[i32; 3]; 5] {
    [[x, y - 1, z], [x + 1, y, z], [x - 1, y, z], [x, y, z + 1], [x, y, z - 1]]
}

pub fn block_at(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<BlockKey> {
    level.block_state(host, pos).map(|state| state.block())
}

pub fn load(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<Compound> {
    host.block_entity(level, pos)?.data(host)
}

pub fn store(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], data: Compound) -> bool {
    host.block_entity(level, pos).is_some_and(|entity| entity.replace_data(host, data).is_ok())
}

/// Grava `data` com estes itens nos espacos do bloco, no formato em que o jogo os salva.
pub fn store_items(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    mut data: Compound,
    items: &[Option<ItemStack>],
) -> Option<()> {
    let mut saved = Vec::new();
    for (slot, item) in items.iter().enumerate() {
        let Some(item) = item else { continue };
        let mut item = item.to_nbt(host)?;
        item.insert("Slot".into(), Tag::Byte(i8::try_from(slot).ok()?));
        saved.push(Tag::Compound(item));
    }
    data.insert("Items".into(), Tag::List(saved));
    store(host, level, pos, data).then_some(())
}

fn set(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], state: BlockState) {
    let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
    let _ = level.set_block(host, pos, state, flags);
}

/// Muda uma propriedade do bloco, de onde saem o modelo, a forma e a luz.
pub fn show(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], name: &str, value: &str) {
    let Some(state) = level.block_state(host, pos) else { return };
    if let Ok(state) = state.with(&host.block_states(), name, value) {
        set(host, level, pos, state);
    }
}

/// Coloca `block` em seu estado padrao.
pub fn place(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], block: BlockKey) {
    place_with(host, level, pos, block, &[]);
}

/// Coloca `block` com as propriedades dadas.
pub fn place_with(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    block: BlockKey,
    properties: &[(&str, &str)],
) {
    let properties: Vec<_> =
        properties.iter().map(|(name, value)| StateConstraint::new(*name, *value)).collect();
    if let Ok(state) = BlockState::of(&host.block_states(), block, &properties) {
        set(host, level, pos, state);
    }
}

/// O aparelho em `pos` some, e a explosao leva os blocos em volta.
pub fn burst(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], air: BlockKey, force: f32) {
    place(host, level, pos, air);
    let at = pos.map(|axis| f64::from(axis) + 0.5);
    let settings = ExplosionSettings::default();
    let _ = level.explode(host, None, at, force, false, ExplosionInteraction::Block, settings);
}

/// Sorteia: da certo em `chance` de cada cem vezes.
pub fn lucky(host: &mut dyn ServerHost, level: LevelRef, chance: i32) -> bool {
    let roll = level.with_random(host, |random| random.next_int_bound(100));
    matches!(roll, Some(Ok(roll)) if roll < chance)
}

/// Cubo inteiro que o fogo nao consome: serve de parede, de chao e de tampa.
pub fn holds_fire(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> bool {
    let Some(state) = level.block_state(host, pos) else { return false };
    let full = matches!(
        host.block_states().collision(state),
        Some(StateCollision::Fixed(boxes)) if boxes == [[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]]
    );
    full && host.block_in_tag(state.block(), FLAMMABLE) != Some(true)
}

/// Se ha chao firme embaixo, para blocos que caem sem ele.
pub fn is_supported(level: &dyn LevelHost, event: &CanSurviveEvent) -> Option<bool> {
    let pos = [event.pos.x, event.pos.y, event.pos.z];
    level.face_sturdy(below(pos), BlockFace::Up, SupportType::Full)
}

/// Tira o aparelho do mundo quando o chao some. O conteudo cai por `pre_remove_side_effects`.
pub fn fall_without_floor(level: &mut dyn LevelWriteHost, event: &NeighborChangedV2Event) {
    let pos = [event.pos.x, event.pos.y, event.pos.z];
    if level.face_sturdy(below(pos), BlockFace::Up, SupportType::Full) == Some(false) {
        let _ = level.remove_block(pos, false);
    }
}
