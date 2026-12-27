//! TerraFirmaGreg Rust: adaptador entre a simulacao ([`sim`]) e o Horizon.
//!
//! Este arquivo so registra conteudo. Cada aparelho tem seu modulo, que traduz eventos do jogo
//! em chamadas da simulacao e guarda o estado dela no block entity ou no item.

mod anvil;
mod bellows;
mod blocks;
mod charcoal_forge;
mod charcoal_pile;
mod fire_pit;
mod harvest;
mod hearth;
mod ignition;
mod knapping;
mod log_pile;
mod loose;
mod metal;
mod pit_kiln;
mod player;
mod pottery;
mod sim;
mod world;

use std::sync::{Arc, OnceLock};

use mod_api::{
    self, ComponentTypesEvent, Flow, Hand, Hooks, Host, HostSide, InteractionResult, ItemKey,
    MenuClickedEvent, MenuClosedEvent, PlayerBreakSpeedEvent, Registrar, RegistrationContext, ServerHost,
    UseItemOnBlockEvent, UsePhase,
};

use blocks::Blocks;

#[derive(Default)]
struct Tfg {
    /// Os blocos conhecidos e o acendedor, que passa por eles.
    known: OnceLock<(Blocks, ItemKey)>,
    knapping: OnceLock<Arc<knapping::Knapping>>,
}

#[mod_api::horizon_mod]
impl Hooks for Tfg {
    fn component_types(&self, _: &RegistrationContext, event: &mut ComponentTypesEvent<'_>) {
        let known = [&pottery::COMPONENTS[..], &metal::COMPONENTS, &anvil::COMPONENTS];
        event.types.extend(known.concat().into_iter().map(String::from));
    }

    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        let blocks = Blocks::of(registrar);
        let _ = self.known.set((blocks, registrar.item_key(ignition::FIRESTARTER)));
        let ignition = ignition::register(registrar, blocks);
        fire_pit::register(registrar, ignition);
        charcoal_pile::register(registrar, blocks, ignition);
        let metals = metal::register(registrar);
        charcoal_forge::register(registrar, blocks, ignition, metals.clone());
        anvil::register(registrar, blocks, &metals);
        pit_kiln::register(registrar, blocks, ignition);
        log_pile::register(registrar, blocks, ignition);
        loose::register(registrar);
        harvest::register(registrar);
        bellows::register(registrar, blocks);
        pottery::register(registrar);
        let _ = self.knapping.set(knapping::register(registrar));
    }

    fn player_break_speed(&self, host: HostSide<'_>, event: &mut PlayerBreakSpeedEvent) -> Flow {
        metal::hasten(host, event);
        Flow::Continue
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
    ///
    /// O acendedor e a excecao: o bloco o deixa passar nos dois lados, para o gesto dele comecar.
    fn use_item_on_block(&self, host: HostSide<'_>, event: &mut UseItemOnBlockEvent<'_>) -> Flow {
        let click = event.click;
        if event.phase != UsePhase::Block || click.hand != Hand::Main {
            return Flow::Continue;
        }
        let look = |host: &dyn Host| {
            let level = host.player(click.player)?.level(host)?;
            world::block_at(host, level, click.pos)
        };
        let (block, is_client) = match &host {
            HostSide::Server(host) => (look(&**host), false),
            HostSide::Client(host) => (look(&**host), true),
        };
        let (Some(block), Some((blocks, firestarter))) = (block, self.known.get()) else {
            return Flow::Continue;
        };
        if !blocks.is_device(block) {
            return Flow::Continue;
        }
        if click.stack.is_some_and(|stack| stack.item() == *firestarter) {
            *event.cancellation_result = InteractionResult::Pass;
            return Flow::Cancel;
        }
        if is_client {
            *event.cancellation_result = InteractionResult::Consume;
            return Flow::Cancel;
        }
        Flow::Continue
    }
}
