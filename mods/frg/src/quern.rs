// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! A mo no mundo: sem tela, cada clique vale pela parte do bloco em que cai.

use mod_api::{
    BlockClick, BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent,
    BlockPart, CanPlaceItemEvent, Host, InteractionResult, ItemKey, ItemStack, LevelRef,
    ModContainer, PlayerRef, Registrar, ServerHost, SoundSource, Tag, Text, UseItemOnEvent,
    UseWithoutItemEvent,
};

use crate::player::{hold, say};
use crate::pottery::{int, number};
use crate::sim::quern::{GRISTS, Grist, Seen, Spot, TURN, spot};
use crate::world::{load, show, store, store_items};

const NAME: &str = "quern";
const HANDSTONE_ITEM: &str = "frg:handstone";
/// Propriedade do bloco: se a pedra de cima esta posta.
const HAS_HANDSTONE: &str = "handstone";
/// Ticks que faltam para a volta acabar.
const TURNING: &str = "Turning";

const HANDSTONE: usize = 0;
const INPUT: usize = 1;
const OUTPUT: usize = 2;
const SLOTS: usize = 3;
const STACK: u32 = 64;
const PICKUP_DELAY: u32 = 10;

pub fn register(registrar: &mut dyn Registrar) {
    let quern = Quern {
        handstone: registrar.item_key(HANDSTONE_ITEM),
        grists: GRISTS.each_ref().map(|grist| Known {
            input: registrar.item_key(grist.input),
            result: registrar.item_key(grist.result),
            grist,
        }),
    };
    let kind = registrar.block_entity_type(NAME).blocks(&[NAME]).build();
    registrar.block_entity_part(&kind, quern).expect("tipo de block entity proprio");
    let block = registrar.block_key(&format!("frg:{NAME}"));
    // Funil enche pelos lados e esvazia por baixo, como na referencia.
    let mut faces: [Vec<usize>; 6] = std::array::from_fn(|_| vec![HANDSTONE, INPUT]);
    faces[0] = vec![OUTPUT];
    faces[1].clear();
    registrar.block_container(
        &block,
        ModContainer {
            slots: SLOTS,
            faces,
            inputs: vec![HANDSTONE, INPUT],
            outputs: vec![OUTPUT],
            ..ModContainer::default()
        },
    );
}

struct Known {
    input: ItemKey,
    result: ItemKey,
    grist: &'static Grist,
}

struct Quern {
    handstone: ItemKey,
    grists: [Known; GRISTS.len()],
}

/// Quem clicou, onde e com que mao.
#[derive(Clone, Copy)]
struct Miller {
    player: PlayerRef,
    level: LevelRef,
    pos: [i32; 3],
}

impl Miller {
    fn play(self, host: &mut dyn ServerHost, sound: &str) {
        play(host, self.level, self.pos, sound);
    }
}

fn play(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], sound: &str) {
    let at = pos.map(|axis| f64::from(axis) + 0.5);
    let _ = level.play_sound(host, sound, at, SoundSource::Blocks, 0.6, 1.0);
}

impl Quern {
    fn known(&self, item: ItemKey) -> Option<&Known> {
        self.grists.iter().find(|known| known.input == item)
    }

    fn click(
        &self,
        host: &mut dyn ServerHost,
        click: &BlockClick<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(click.player)?;
        let level = player.level(host)?;
        let miller = Miller { player, level, pos: click.pos };
        let entity = host.block_entity(level, click.pos)?;
        let mut items: Vec<_> = (0..SLOTS as u32)
            .map(|slot| entity.item_slot(host, slot).ok().flatten())
            .collect();
        let mut data = load(host, level, click.pos)?;
        let held = click.stack;
        let turning = int(&data, TURNING) > 0;
        let at = std::array::from_fn(|axis| click.hit.point[axis] - f64::from(click.pos[axis]));
        let seen = Seen {
            has_handstone: items[HANDSTONE].is_some(),
            turning,
            has_input: items[INPUT].is_some(),
            holds_handstone: held.is_some_and(|held| held.item() == self.handstone),
            holds_other: held.is_some_and(|held| held.item() != self.handstone),
        };
        let crouches = player.entity().is_shift_key_down(host) == Some(true);
        // Girando, so sai o que ja esta pronto.
        let spot = if turning { Spot::Base } else { spot(at, seen) };
        let mut pile = None;
        let taken = match spot {
            Spot::Input if held.is_some() => {
                self.add(host, miller, click, &mut items[INPUT]);
                None
            }
            Spot::Handstone if seen.holds_handstone && items[HANDSTONE].is_none() => {
                items[HANDSTONE] = held.cloned();
                hold(host, player, click.hand, None);
                None
            }
            Spot::Input => items[INPUT].take(),
            // Agachado, a pedra sai, e com ela o que estava por moer.
            Spot::Handstone if crouches => {
                pile = items[INPUT].take();
                items[HANDSTONE].take()
            }
            Spot::Handle | Spot::Handstone => {
                let pile = items[INPUT].as_ref();
                let grinds = pile.is_some_and(|pile| self.known(pile.item()).is_some());
                if grinds && items[HANDSTONE].is_some() {
                    data.insert(TURNING.into(), Tag::Int(TURN));
                    if store(host, level, click.pos, data) {
                        miller.play(host, "minecraft:block.grindstone.use");
                    }
                    return Some(InteractionResult::SuccessServer);
                }
                None
            }
            Spot::Base => items[OUTPUT].take(),
        };
        // Tira da mo antes de entregar: uma falha no meio nunca duplica.
        store_items(host, level, click.pos, data, &items)?;
        let has_handstone = if items[HANDSTONE].is_some() { "true" } else { "false" };
        show(host, level, click.pos, HAS_HANDSTONE, has_handstone);
        for taken in [taken, pile].into_iter().flatten() {
            let _ = player.give_stack(host, taken);
        }
        self.tell(host, player, &items);
        Some(InteractionResult::SuccessServer)
    }

    /// Poe na entrada o que couber da pilha na mao.
    fn add(
        &self,
        host: &mut dyn ServerHost,
        miller: Miller,
        click: &BlockClick<'_>,
        pile: &mut Option<ItemStack>,
    ) {
        let Some(held) = click.stack.filter(|held| self.known(held.item()).is_some()) else {
            return;
        };
        let there = match pile {
            Some(pile) if pile.item() != held.item() => return,
            Some(pile) => pile.count(),
            None => 0,
        };
        let moved = held.count().min(STACK - there.min(STACK));
        let mut more = held.clone();
        if moved == 0 || more.set_count(there + moved).is_err() {
            return;
        }
        *pile = Some(more);
        hold(host, miller.player, click.hand, held.clone().shrink(moved));
    }

    fn tell(&self, host: &mut dyn ServerHost, player: PlayerRef, items: &[Option<ItemStack>]) {
        let count = |slot: usize| number(items[slot].as_ref().map_or(0, ItemStack::count));
        let values = vec![count(INPUT), count(OUTPUT)];
        let key = if items[HANDSTONE].is_some() { "frg.quern.status" } else { "frg.quern.bare" };
        say(host, player, Text::translate(key, values));
    }

    /// A volta acabou: moi um item. Devolve o que nao coube na saida.
    fn grind(&self, items: &mut [Option<ItemStack>]) -> Option<ItemStack> {
        let [_, input, output, ..] = items else { return None };
        let known = self.known(input.as_ref()?.item())?;
        *input = input.take()?.shrink(1);
        let made = known.grist.count;
        let there = match output {
            Some(output) if output.item() != known.result => STACK,
            Some(output) => output.count(),
            None => 0,
        };
        let fits = made.min(STACK - there.min(STACK));
        if fits > 0 {
            *output = ItemStack::new(known.result, there + fits);
        }
        ItemStack::new(known.result, made - fits).filter(|_| made > fits)
    }
}

#[mod_api::horizon_part]
impl BlockPart for Quern {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        event.click.stack?;
        self.click(host, event.click)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        self.click(host, event.click)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Quern {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let left = int(&event.entity.nbt, TURNING);
        if left <= 0 {
            *event.reply = BlockEntityTickReply::Unchanged;
            return;
        }
        event.entity.nbt.insert(TURNING.into(), Tag::Int(left - 1));
        if left > 1 {
            return;
        }
        let spilled = self.grind(&mut event.entity.items);
        let Some(level) = host.level(host.dimension()) else { return };
        let worn = event.entity.items[HANDSTONE].take();
        let worn = worn.and_then(|stone| stone.hurt_and_break(host, level, 1, None).ok().flatten());
        play(host, level, event.pos, "minecraft:entity.armor_stand.fall");
        if worn.is_none() {
            play(host, level, event.pos, "minecraft:entity.item.break");
            show(host, level, event.pos, HAS_HANDSTONE, "false");
        }
        event.entity.items[HANDSTONE] = worn;
        if let Some(spilled) = spilled {
            let [x, y, z] = event.pos.map(f64::from);
            let motion = [0.0, 0.1, 0.0];
            let (x, y, z) = (x + 0.5, y + 1.0, z + 0.5);
            let _ = level.spawn_item_with_motion(host, x, y, z, spilled, motion, PICKUP_DELAY);
        }
    }

    fn can_place_item(&self, event: &mut CanPlaceItemEvent<'_>) -> Option<bool> {
        let item = event.stack.item();
        Some(match event.slot as usize {
            HANDSTONE => item == self.handstone,
            INPUT => self.known(item).is_some(),
            _ => false,
        })
    }
}
