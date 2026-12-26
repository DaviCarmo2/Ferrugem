//! TerraFirmaGreg Rust: adaptador entre a simulacao ([`sim`]) e o Horizon.
//!
//! Este arquivo so registra conteudo. Cada aparelho tem seu modulo, que traduz eventos do jogo
//! em chamadas da simulacao e guarda o estado dela no block entity ou no item.

mod bellows;
mod charcoal_forge;
mod fire_pit;
mod hearth;
mod knapping;
mod pit_kiln;
mod player;
mod pottery;
mod sim;
mod world;

use std::sync::{Arc, OnceLock};

use mod_api::{
    self, BlockKey, ComponentTypesEvent, Flow, Hand, Hooks, HostSide, InteractionResult,
    MenuClickedEvent, MenuClosedEvent, Registrar, RegistrationContext, ServerHost,
    UseItemOnBlockEvent, UsePhase,
};

/// Blocos em que todo clique da mao principal e usado pelo proprio bloco.
const DEVICES: [&str; 4] =
    ["tfg:fire_pit", "tfg:charcoal_forge", "tfg:bellows", "tfg:pit_kiln"];

#[derive(Default)]
struct Tfg {
    devices: OnceLock<[BlockKey; DEVICES.len()]>,
    knapping: OnceLock<Arc<knapping::Knapping>>,
}

#[mod_api::horizon_mod]
impl Hooks for Tfg {
    fn component_types(&self, _: &RegistrationContext, event: &mut ComponentTypesEvent<'_>) {
        event.types.extend(pottery::COMPONENTS.map(String::from));
    }

    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        let _ = self.devices.set(DEVICES.map(|id| registrar.block_key(id)));
        fire_pit::register(registrar);
        charcoal_forge::register(registrar);
        bellows::register(registrar);
        pottery::register(registrar);
        pit_kiln::register(registrar);
        let _ = self.knapping.set(knapping::register(registrar));
    }

    fn menu_clicked(&self, host: &mut dyn ServerHost, event: &mut MenuClickedEvent) {
        if let Some(knapping) = self.knapping.get() {
            knapping.clicked(host, event);
        }
    }

    fn menu_closed(&self, host: &mut dyn ServerHost, event: &mut MenuClosedEvent) {
        if let Some(knapping) = self.knapping.get() {
            knapping.closed(host, event);
        }
    }

    /// Repete no cliente que o aparelho usou o clique. As partes de bloco so respondem no
    /// servidor, e sem isto o cliente tentaria tambem o item da outra mao.
    fn use_item_on_block(&self, host: HostSide<'_>, event: &mut UseItemOnBlockEvent<'_>) -> Flow {
        let HostSide::Client(host) = host else { return Flow::Continue };
        let click = event.click;
        if event.phase != UsePhase::Block || click.hand != Hand::Main {
            return Flow::Continue;
        }
        let state = host
            .player(click.player)
            .and_then(|player| player.level(host))
            .and_then(|level| level.block_state(host, click.pos));
        match (state, self.devices.get()) {
            (Some(state), Some(devices)) if devices.contains(&state.block()) => {
                *event.cancellation_result = InteractionResult::Consume;
                Flow::Cancel
            }
            _ => Flow::Continue,
        }
    }
}
