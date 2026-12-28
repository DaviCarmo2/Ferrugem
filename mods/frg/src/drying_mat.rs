// SPDX-License-Identifier: LGPL-3.0-only
// Origem: Firmalife, https://github.com/eerussianguy/firmalife
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! A esteira de secagem no mundo. Clique com o item o estende; agachado e de mao vazia, ele sai.

use mod_api::{
    BlockClick, BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply,
    BlockEntityTicksEvent, BlockPart, CanSurviveEvent, CanSurviveV2Event, Host,
    InteractionResult, ItemKey, ItemStack, LevelHost, ModContainer, Registrar, ServerHost, Tag,
    Text, UseItemOnEvent, UseWithoutItemEvent, WorldgenHost,
};

use crate::deployer::held;
use crate::player::{say, spend};
use crate::pottery::{long, number};
use crate::sim::drying::{RAIN_TICKS, RECIPES, begins, left};
use crate::world::{above, is_supported, load, show, store_items};

const NAME: &str = "drying_mat";
const SINCE: &str = "Since";
/// Propriedade do bloco: vazia, com algo molhado ou com algo seco.
const HOLDS: &str = "holds";
const LOOKS: [&str; 3] = ["nothing", "wet", "dry"];

pub fn register(registrar: &mut dyn Registrar) {
    let known = RECIPES.map(|(wet, dry)| (registrar.item_key(wet), registrar.item_key(dry)));
    let kind = registrar.block_entity_type(NAME).blocks(&[NAME]).build();
    registrar.block_entity_part(&kind, Mat { known }).expect("tipo de block entity proprio");
    let block = registrar.block_key(&format!("frg:{NAME}"));
    registrar.block_container(&block, ModContainer { slots: 1, ..ModContainer::default() });
}

struct Mat {
    /// O que seca, e no que vira.
    known: [(ItemKey, ItemKey); RECIPES.len()],
}

impl Mat {
    fn dried(&self, stack: &ItemStack) -> Option<ItemKey> {
        self.known.iter().find(|(wet, _)| *wet == stack.item()).map(|(_, dry)| *dry)
    }

    fn click(
        &self,
        host: &mut dyn ServerHost,
        click: &BlockClick<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(click.player)?;
        let level = player.level(host)?;
        let now = level.game_time(host)?;
        let mut data = load(host, level, click.pos)?;
        let there = held(host, level, click.pos);
        let crouches = player.entity().is_shift_key_down(host) == Some(true);
        match (there, click.stack) {
            (None, Some(stack)) if self.dried(stack).is_some() => {
                let mut one = stack.clone();
                one.set_count(1).ok()?;
                let sees_sky = level.can_see_sky(host, above(click.pos)) == Some(true);
                data.insert(SINCE.into(), Tag::Long(begins(now, sees_sky)));
                store_items(host, level, click.pos, data, &[Some(one)])?;
                spend(host, player, click.hand, stack, 1);
            }
            (Some(there), None) if crouches => {
                store_items(host, level, click.pos, data, &[None])?;
                let _ = player.give_stack(host, there);
            }
            (Some(there), None) if self.dried(&there).is_some() => {
                let minutes = (left(long(&data, SINCE), now) + 1_199) / 1_200;
                let line = vec![number(i32::try_from(minutes).unwrap_or(0))];
                say(host, player, Text::translate("frg.drying_mat.left", line));
            }
            (Some(_), None) => say(host, player, Text::translate("frg.drying_mat.dry", vec![])),
            _ => {}
        }
        Some(InteractionResult::SuccessServer)
    }
}

#[mod_api::horizon_part]
impl BlockPart for Mat {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        self.click(host, event.click)
    }

    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        self.click(host, event.click)
    }

    fn can_survive(&self, level: &dyn LevelHost, event: &mut CanSurviveEvent) -> Option<bool> {
        is_supported(level, event)
    }

    fn can_survive_v2(&self, _: &dyn WorldgenHost, _: &mut CanSurviveV2Event) -> Option<bool> {
        Some(true)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Mat {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let Some(level) = host.level(host.dimension()) else { return };
        let Some(now) = level.game_time(host) else { return };
        let item = event.entity.items.first().and_then(Option::as_ref);
        let dry = item.and_then(|item| self.dried(item));
        let mut look = match (item, dry) {
            (None, _) => 0,
            (Some(_), Some(_)) => 1,
            (Some(_), None) => 2,
        };
        if let Some(dry) = dry {
            if now % RAIN_TICKS == 0 && level.is_raining_at(host, event.pos) == Some(true) {
                event.entity.nbt.insert(SINCE.into(), Tag::Long(now));
                *event.reply = BlockEntityTickReply::Changed;
            } else if left(long(&event.entity.nbt, SINCE), now) == 0 {
                event.entity.items[0] = Some(ItemStack::of(dry));
                *event.reply = BlockEntityTickReply::Changed;
                look = 2;
            }
        }
        if event.entity.data != [look] {
            event.entity.data = vec![look];
            *event.reply = BlockEntityTickReply::Changed;
            show(host, level, event.pos, HOLDS, LOOKS[look as usize]);
        }
    }
}
