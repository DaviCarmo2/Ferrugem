//! Ferrugem: adaptador entre a simulacao ([`sim`]) e o Horizon.
//!
//! Este arquivo so registra conteudo. Cada aparelho tem seu modulo, que traduz eventos do jogo
//! em chamadas da simulacao e guarda o estado dela no block entity ou no item.

mod anvil;
mod artisan_table;
mod barrel;
mod bellows;
mod blast_furnace;
mod blocks;
mod bloomery;
mod boiler;
mod charcoal_forge;
mod charcoal_pile;
mod chimney;
mod coke_oven;
mod crafting;
mod crucible;
mod deployer;
mod drying_mat;
mod electric;
mod fire_pit;
mod harvest;
mod hearth;
mod ignition;
mod kinds;
mod knapping;
mod log_pile;
mod loose;
mod metal;
mod panel;
mod pit_kiln;
mod player;
mod pot;
mod pottery;
mod power;
mod press;
mod pump;
mod quern;
#[cfg(test)]
mod reach;
mod rotation;
mod scraping;
mod sim;
mod spout;
mod steam_machine;
mod tanks;
mod tap;
mod turbine;
mod vein;
mod washing;
mod world;

use std::sync::{Arc, OnceLock};

use mod_api::{
    self, ComponentTypesEvent, Flow, Hand, Hooks, Host, HostSide, InteractionResult, ItemKey,
    MenuClickedEvent, MenuClosedEvent, PlayerBreakSpeedEvent, PrepareItemCraftResultEvent,
    Registrar, RegistrationContext, ServerHost, ServerStoppedEvent, ServerTickEvent,
    UseItemOnBlockEvent, UsePhase,
};

use blocks::Blocks;

/// A hora dele e a de todas as dimensoes.
const OVERWORLD: &str = "minecraft:overworld";

#[derive(Default)]
struct Frg {
    /// Os blocos conhecidos e o acendedor, que passa por eles.
    known: OnceLock<(Blocks, ItemKey)>,
    knapping: OnceLock<Arc<knapping::Knapping>>,
    grids: OnceLock<power::Grids>,
    bench: OnceLock<crafting::Rules>,
    spins: OnceLock<rotation::Spins>,
}

#[mod_api::horizon_mod]
impl Hooks for Frg {
    fn component_types(&self, _: &RegistrationContext, event: &mut ComponentTypesEvent<'_>) {
        let known = [&pottery::COMPONENTS[..], &metal::COMPONENTS, &anvil::COMPONENTS];
        event.types.extend(known.concat().into_iter().map(String::from));
    }

    fn register(&self, registrar: &mut dyn Registrar, _: &RegistrationContext) {
        let blocks = Blocks::of(registrar);
        let _ = self.known.set((blocks, registrar.item_key(ignition::FIRESTARTER)));
        let ignition = ignition::register(registrar, blocks);
        fire_pit::register(registrar, blocks, ignition);
        pot::register(registrar, blocks, ignition);
        tap::register(registrar);
        drying_mat::register(registrar);
        scraping::register(registrar, blocks);
        charcoal_pile::register(registrar, blocks, ignition);
        let metals = metal::register(registrar);
        charcoal_forge::register(registrar, blocks, ignition, metals.clone());
        anvil::register(registrar, blocks, &metals);
        crucible::register(registrar, blocks, metals);
        artisan_table::register(registrar);
        quern::register(registrar);
        barrel::register(registrar);
        washing::register(registrar);
        coke_oven::register(registrar, blocks);
        pit_kiln::register(registrar, blocks, ignition);
        log_pile::register(registrar, blocks, ignition);
        chimney::register(registrar, blocks);
        bloomery::register(registrar, blocks, ignition);
        blast_furnace::register(registrar, blocks, ignition);
        loose::register(registrar);
        vein::register(registrar);
        harvest::register(registrar);
        bellows::register(registrar, blocks);
        pottery::register(registrar);
        let _ = self.bench.set(crafting::register(registrar));
        let spins = rotation::register(registrar, blocks);
        press::register(registrar, blocks, spins.clone());
        deployer::register(registrar, blocks, spins.clone());
        pump::register(registrar, spins.clone());
        spout::register(registrar, blocks);
        let _ = self.spins.set(spins);
        steam_machine::register(registrar, blocks);
        let grids = power::register(registrar, blocks);
        boiler::register(registrar, blocks);
        turbine::register(registrar, grids.clone());
        electric::register(registrar);
        let _ = self.grids.set(grids);
        let _ = self.knapping.set(knapping::register(registrar));
    }

    fn player_break_speed(&self, host: HostSide<'_>, event: &mut PlayerBreakSpeedEvent) -> Flow {
        metal::hasten(host, event);
        Flow::Continue
    }

    fn server_tick(&self, host: &mut dyn ServerHost, _: &mut ServerTickEvent) {
        let now = host.level(OVERWORLD).and_then(|level| level.game_time(host));
        if let (Some(grids), Some(now)) = (self.grids.get(), now) {
            grids.set_clock(now);
        }
    }

    fn server_stopped(&self, _: &mut dyn ServerHost, _: &mut ServerStoppedEvent) {
        if let Some(grids) = self.grids.get() {
            grids.clear();
        }
        if let Some(spins) = self.spins.get() {
            spins.clear();
        }
    }

    fn prepare_item_craft_result(
        &self,
        _: &mut dyn ServerHost,
        event: &mut PrepareItemCraftResultEvent<'_>,
    ) {
        if let Some(rules) = self.bench.get() {
            rules.apply(event);
        }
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
    /// servidor, e sem isto o cliente tentaria tambem o item da outra mao, ou poria o bloco da mao
    /// ao lado de uma maquina que o servidor vai abrir.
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
        let has_screen = blocks.has_screen(block);
        if !has_screen && !blocks.is_device(block) {
            return Flow::Continue;
        }
        let lights = !has_screen || block == blocks.pot;
        if lights && click.stack.is_some_and(|stack| stack.item() == *firestarter) {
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
