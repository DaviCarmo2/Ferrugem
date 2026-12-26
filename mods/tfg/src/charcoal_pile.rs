//! Pilha de carvao vegetal: ate oito camadas no chao. Com sete ou mais, acesa, vira a forja.

use mod_api::{
    BlockFace, BlockPart, BlockState, CanSurviveEvent, CanSurviveV2Event, Host, HostBlockStates,
    HostSide, InteractionResult, ItemKey, ItemPart, LevelHost, LevelRef, Registrar, ServerHost,
    SupportType, Text, UseItemOnEvent, UseOnEvent, UseWithoutItemEvent, WorldgenHost,
};

use crate::blocks::Blocks;
use crate::charcoal_forge;
use crate::ignition::Ignition;
use crate::player::{say, spend};
use crate::world::{below, place, show};

const CHARCOAL: &str = "minecraft:charcoal";
const LAYERS: &str = "layers";
const FULL: usize = 8;

pub fn register(registrar: &mut dyn Registrar, blocks: Blocks, ignition: Ignition) {
    let charcoal = registrar.item_key(CHARCOAL);
    registrar.block_part(blocks.charcoal_pile, Pile { charcoal, ignition });
    registrar.item_part(charcoal, Charcoal { blocks });
    // O cobre solto so precisa da mesma regra de apoio.
    let copper = registrar.block_key("tfg:small_native_copper");
    registrar.block_part(copper, Loose);
}

/// Camadas em `pos`, ou zero quando nao ha pilha.
pub fn layers(host: &dyn Host, level: LevelRef, pos: [i32; 3], blocks: &Blocks) -> usize {
    let state = level.block_state(host, pos).filter(|state| state.block() == blocks.charcoal_pile);
    state.map_or(0, |state| layers_of(host, state))
}

fn layers_of(host: &dyn Host, state: BlockState) -> usize {
    let states = host.block_states();
    let value = state.property(&states, LAYERS).ok().flatten();
    value.and_then(|value| value.parse().ok()).unwrap_or(0)
}

fn is_supported(level: &dyn LevelHost, event: &CanSurviveEvent) -> Option<bool> {
    let pos = [event.pos.x, event.pos.y, event.pos.z];
    level.face_sturdy(below(pos), BlockFace::Up, SupportType::Full)
}

struct Pile {
    charcoal: ItemKey,
    ignition: Ignition,
}

#[mod_api::horizon_part]
impl BlockPart for Pile {
    /// Sem chao firme, o jogo quebra o bloco e devolve o carvao.
    fn can_survive(&self, level: &dyn LevelHost, event: &mut CanSurviveEvent) -> Option<bool> {
        is_supported(level, event)
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        if let Some(lit) = self.ignition.strike(host, click) {
            if lit {
                charcoal_forge::tell(host, click.player, click.pos);
            }
            return Some(InteractionResult::SuccessServer);
        }
        let stack = click.stack.filter(|stack| stack.item() == self.charcoal);
        let Some(stack) = stack else { return Some(InteractionResult::TryWithEmptyHand) };
        let player = host.player(click.player)?;
        let level = player.level(host)?;
        let count = layers_of(host, level.block_state(host, click.pos)?);
        if count < FULL {
            show(host, level, click.pos, LAYERS, &(count + 1).to_string());
            spend(host, player, click.hand, stack, 1);
            return Some(InteractionResult::SuccessServer);
        }
        Some(InteractionResult::TryWithEmptyHand)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        let count = layers_of(host, level.block_state(host, event.click.pos)?);
        let count = Text::literal(count.to_string());
        say(host, player, Text::translate("tfg.charcoal_pile.status", vec![count]));
        Some(InteractionResult::SuccessServer)
    }
}

/// Peca solta no chao.
struct Loose;

#[mod_api::horizon_part]
impl BlockPart for Loose {
    fn can_survive(&self, level: &dyn LevelHost, event: &mut CanSurviveEvent) -> Option<bool> {
        is_supported(level, event)
    }

    /// Na geracao do mundo nao ha como ler o chao daqui: quem confere e o `placed_feature`.
    fn can_survive_v2(&self, _: &dyn WorldgenHost, _: &mut CanSurviveV2Event) -> Option<bool> {
        Some(true)
    }
}

/// O carvao na mao, usado no chao.
struct Charcoal {
    blocks: Blocks,
}

/// O que o clique faria, igual nos dois lados.
enum Step {
    Start,
    Grow(usize),
}

impl Charcoal {
    fn step(&self, host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<Step> {
        match layers(host, level, pos, &self.blocks) {
            0 => {
                let state = level.block_state(host, pos)?;
                let floor = below(pos);
                let free = host.block_states().replaceable(state) == Some(true)
                    && level.block_face_sturdy(host, floor, BlockFace::Up, SupportType::Full)?;
                free.then_some(Step::Start)
            }
            FULL.. => None,
            count => Some(Step::Grow(count + 1)),
        }
    }
}

#[mod_api::horizon_part]
impl ItemPart for Charcoal {
    /// O clique na propria pilha e dela. Aqui chega o clique no chao ou na parede ao lado.
    fn use_on(
        &self,
        host: HostSide<'_>,
        event: &mut UseOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let [x, y, z] = event.pos;
        let [dx, dy, dz] = event.face;
        let look = |host: &dyn Host| {
            let player = host.player(event.player)?;
            let level = player.level(host)?;
            // Agachado, o clique na pilha chega ao item. Capim e neve fina sao substituidos.
            [[x, y, z], [x + dx, y + dy, z + dz]]
                .into_iter()
                .find_map(|pos| Some((player, level, pos, self.step(host, level, pos)?)))
        };
        let seen = match &host {
            HostSide::Server(host) => look(&**host),
            HostSide::Client(host) => look(&**host),
        };
        let (player, level, pos, step) = seen?;
        let HostSide::Server(host) = host else { return Some(InteractionResult::Consume) };
        match step {
            Step::Start => place(host, level, pos, self.blocks.charcoal_pile),
            Step::Grow(count) => show(host, level, pos, LAYERS, &count.to_string()),
        }
        spend(host, player, event.hand, event.stack, 1);
        Some(InteractionResult::SuccessServer)
    }
}
