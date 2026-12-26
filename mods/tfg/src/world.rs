//! O que os aparelhos leem e escrevem no mundo: dados salvos e estado do bloco.

use mod_api::{
    BlockFace, BlockKey, BlockState, BlockUpdateFlags, Compound, Host, HostBlockStates, LevelRef,
    LevelWriteHost, NeighborChangedV2Event, ServerHost, SupportType,
};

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
    if let Ok(state) = BlockState::of(&host.block_states(), block, &[]) {
        set(host, level, pos, state);
    }
}

/// Tira o aparelho do mundo quando o chao some. O conteudo cai por `pre_remove_side_effects`.
pub fn fall_without_floor(level: &mut dyn LevelWriteHost, event: &NeighborChangedV2Event) {
    let pos = [event.pos.x, event.pos.y, event.pos.z];
    if level.face_sturdy(below(pos), BlockFace::Up, SupportType::Full) == Some(false) {
        let _ = level.remove_block(pos, false);
    }
}
