//! O que os aparelhos leem e escrevem no mundo: dados salvos e estado do bloco.

use mod_api::{
    BlockKey, BlockState, BlockUpdateFlags, Compound, Host, HostBlockStates, LevelRef, ServerHost,
};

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
