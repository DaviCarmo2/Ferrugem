// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! Acender: o que isqueiro e acendedor tem em comum, e o acendedor em si.

use mod_api::{
    BlockClick, BlockFace, EntityRef, Host, HostSide, ItemKey, ItemPart, ItemStack, LevelRef,
    OnUseTickEvent, PlayerRef, RandomSource, Registrar, ServerHost, SupportType, Text,
    UseAnimation, UseAnimationV2Event, UseDurationEvent,
};

use crate::blocks::Blocks;
use crate::player::{say, wear};
use crate::sim::fire_starting::{CERTAIN, Tinder, USE_TICKS};
use crate::sim::fuel::{FIRE_PIT_FUELS, Fuel};
use crate::world::above;
use crate::{blast_furnace, bloomery, charcoal_forge, fire_pit, log_pile, pit_kiln};

pub const FIRESTARTER: &str = "frg:firestarter";
const FLINT_AND_STEEL: &str = "minecraft:flint_and_steel";
const KINDLING: [&str; 3] = ["frg:straw", "minecraft:paper", "minecraft:book"];
/// Alcance do jogador no modo sobrevivencia, em blocos.
const REACH: f64 = 4.5;

/// O que aconteceu ao tentar acender um aparelho.
pub enum Flame {
    Lit,
    /// Ja queimava. Nada muda, nem a durabilidade.
    Burning,
    /// Nao pegou. O texto diz o que falta.
    Refused(&'static str),
}

#[derive(Clone, Copy)]
pub struct Ignition {
    blocks: Blocks,
    flint_and_steel: ItemKey,
}

impl Ignition {
    /// Tenta acender o que esta em `pos`. `None` quando o bloco nao e um aparelho de fogo.
    fn light(&self, host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3]) -> Option<Flame> {
        let block = level.block_state(host, pos)?.block();
        let light = if block == self.blocks.fire_pit || block == self.blocks.pot {
            fire_pit::light
        } else if block == self.blocks.charcoal_pile {
            charcoal_forge::light_pile
        } else if block == self.blocks.charcoal_forge {
            charcoal_forge::light
        } else if block == self.blocks.pit_kiln {
            pit_kiln::light
        } else if block == self.blocks.log_pile {
            log_pile::light
        } else if block == self.blocks.bloomery {
            bloomery::light
        } else if block == self.blocks.blast_furnace {
            blast_furnace::light
        } else {
            return None;
        };
        Some(light(host, &self.blocks, level, pos))
    }

    /// Clique com o isqueiro em um aparelho. `None` quando o item e outro; senao, se ha fogo.
    pub fn strike(&self, host: &mut dyn ServerHost, click: &BlockClick<'_>) -> Option<bool> {
        if click.stack?.item() != self.flint_and_steel {
            return None;
        }
        let player = host.player(click.player)?;
        let level = player.level(host)?;
        match self.light(host, level, click.pos)? {
            Flame::Lit => wear(host, player, click.hand),
            Flame::Burning => {}
            Flame::Refused(reason) => {
                say(host, player, Text::translate(reason, vec![]));
                return Some(false);
            }
        }
        Some(true)
    }
}

pub fn register(registrar: &mut dyn Registrar, blocks: Blocks) -> Ignition {
    let ignition =
        Ignition { blocks, flint_and_steel: registrar.item_key(FLINT_AND_STEEL) };
    let firestarter = Firestarter {
        ignition,
        stick: registrar.item_key("minecraft:stick"),
        kindling: KINDLING.map(|item| registrar.item_key(item)),
        logs: FIRE_PIT_FUELS.map(|fuel| (registrar.item_key(fuel.item), fuel)),
    };
    let item = registrar.item_key(FIRESTARTER);
    registrar.item_part(item, firestarter);
    ignition
}

struct Firestarter {
    ignition: Ignition,
    stick: ItemKey,
    kindling: [ItemKey; KINDLING.len()],
    logs: [(ItemKey, Fuel); FIRE_PIT_FUELS.len()],
}

/// Itens no chao que virariam uma fogueira.
#[derive(Default)]
struct Heap {
    tinder: Tinder,
    used: Vec<EntityRef>,
    log: Option<Fuel>,
}

impl Firestarter {
    /// Junta os itens soltos sobre `pos`, em uma caixa meio bloco maior para cada lado.
    fn heap(&self, host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Heap {
        let [x, y, z] = pos.map(f64::from);
        let (min, max) = ([x - 0.5, y, z - 0.5], [x + 1.5, y + 1.0, z + 1.5]);
        let mut heap = Heap::default();
        for entity in level.entities_in(host, min, max).unwrap_or_default() {
            let stack = host.item_entity(entity).and_then(|item| item.stack(host));
            let Some(stack) = stack else { continue };
            if self.add(&mut heap, &stack) {
                heap.used.push(entity);
            }
        }
        heap
    }

    /// Conta a pilha. `false` quando ela nao serve ou sobra.
    fn add(&self, heap: &mut Heap, stack: &ItemStack) -> bool {
        let item = stack.item();
        if item == self.stick {
            heap.tinder.sticks += stack.count();
        } else if self.kindling.contains(&item) {
            heap.tinder.kindling += stack.count();
        } else if let Some((_, log)) = self.logs.iter().find(|(key, _)| *key == item)
            && heap.log.is_none()
        {
            heap.log = Some(*log);
            heap.tinder.has_log = true;
        } else {
            return false;
        }
        true
    }

    /// O gesto terminou: monta a fogueira com o que esta no chao ou acende o aparelho apontado.
    fn finish(&self, host: &mut dyn ServerHost, player: PlayerRef) -> Option<()> {
        let level = player.level(host)?;
        let target = player.entity().pick(host, REACH).filter(|hit| !hit.miss)?.block;
        let pos = above(target);

        let blocks = &self.ignition.blocks;
        let is_free = level.block_state(host, pos)?.block() == blocks.air
            && level.block_face_sturdy(host, target, BlockFace::Up, SupportType::Full)?;
        if is_free {
            let raining = level.is_raining_at(host, pos)?;
            let heap = self.heap(host, level, pos);
            if let (Some(chance), Some(log)) = (heap.tinder.chance(raining), heap.log) {
                let roll = level.with_random(host, |random| random.next_int_bound(CERTAIN));
                if !matches!(roll, Some(Ok(roll)) if roll < chance) {
                    say(host, player, Text::translate("frg.firestarter.failed", vec![]));
                    return Some(());
                }
                // Os itens somem antes de a fogueira nascer: uma falha no meio nao duplica nada.
                for entity in heap.used {
                    let _ = entity.discard(host);
                }
                fire_pit::start(host, blocks, level, pos, log);
                return Some(());
            }
        }
        let refused = match self.ignition.light(host, level, target) {
            Some(Flame::Refused(reason)) => reason,
            Some(_) => return Some(()),
            None => "frg.firestarter.missing",
        };
        say(host, player, Text::translate(refused, vec![]));
        Some(())
    }
}

#[mod_api::horizon_part]
impl ItemPart for Firestarter {
    fn use_duration(&self, _: &dyn Host, event: &mut UseDurationEvent<'_>) {
        event.duration = USE_TICKS;
    }

    fn use_animation_v2(&self, _: &dyn Host, event: &mut UseAnimationV2Event<'_>) {
        *event.animation = UseAnimation::Bow;
    }

    /// O efeito vem no ultimo tick e gasta durabilidade mesmo quando o fogo nao pega.
    fn on_use_tick(&self, host: HostSide<'_>, event: &mut OnUseTickEvent<'_>) {
        let HostSide::Server(host) = host else { return };
        if event.entity.is_some() || event.remaining != 1 {
            return;
        }
        let Some(player) = host.players().acting_player() else { return };
        let hand = host.living(player.entity()).and_then(|living| living.used_item_hand(host));
        let Some(hand) = hand else { return };
        wear(host, player, hand);
        let _ = self.finish(host, player);
    }
}
