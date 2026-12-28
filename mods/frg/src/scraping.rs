// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! A folha aberta sobre uma tora. A faca raspa o ponto em que se clica; pronta ou nao, ela sai ao
//! ser quebrada.

use mod_api::{
    BlockClick, BlockEntityPart, BlockPart, CanSurviveEvent, CanSurviveV2Event, Compound, Host,
    HostSide, InteractionResult, ItemKey, ItemPart, ItemStack, LevelHost, ModContainer, Registrar,
    ServerHost, SoundSource, Tag, Text, UseItemOnEvent, UseOnEvent, UseWithoutItemEvent,
    WorldgenHost,
};

use crate::blocks::Blocks;
use crate::deployer::held;
use crate::player::{say, spend, wear};
use crate::pottery::{int, number};
use crate::sim::scraping::{RECIPES, Scraped};
use crate::world::{above, below, block_at, load, place, show, store_items};

const NAME: &str = "scraping";
const KNIFE: &str = "frg:stone_knife";
const SCRAPED: &str = "Scraped";
const LOGS: &str = "minecraft:logs";
/// Quantos dos quatro pontos de cada quarto da folha ja estao raspados.
const QUARTERS: [&str; 4] = ["northwest", "northeast", "southwest", "southeast"];

pub fn register(registrar: &mut dyn Registrar, blocks: Blocks) {
    let known = RECIPES.map(|(raw, done)| (registrar.item_key(raw), registrar.item_key(done)));
    let kind = registrar.block_entity_type(NAME).blocks(&[NAME]).build();
    let sheet = Sheet { known, knife: registrar.item_key(KNIFE) };
    registrar.block_entity_part(&kind, sheet).expect("tipo de block entity proprio");
    let block = registrar.block_key(&format!("frg:{NAME}"));
    registrar.block_container(&block, ModContainer { slots: 1, ..ModContainer::default() });
    for (raw, _) in known {
        registrar.item_part(raw, Spread(blocks));
    }
}

struct Sheet {
    /// O que se raspa, e no que vira.
    known: [(ItemKey, ItemKey); RECIPES.len()],
    knife: ItemKey,
}

fn decode(data: &Compound) -> Scraped {
    Scraped(u16::try_from(int(data, SCRAPED)).unwrap_or(0))
}

impl Sheet {
    fn click(
        &self,
        host: &mut dyn ServerHost,
        click: &BlockClick<'_>,
    ) -> Option<InteractionResult> {
        let player = host.player(click.player)?;
        let level = player.level(host)?;
        let mut data = load(host, level, click.pos)?;
        let there = held(host, level, click.pos)?;
        let Some((_, done)) = self.known.iter().find(|(raw, _)| *raw == there.item()) else {
            say(host, player, Text::translate("frg.scraping.done", vec![]));
            return Some(InteractionResult::SuccessServer);
        };
        let mut scraped = decode(&data);
        if click.stack.is_some_and(|stack| stack.item() == self.knife) {
            let at = |axis: usize| click.hit.point[axis] - f64::from(click.pos[axis]);
            if scraped.scrape(at(0), at(2)) {
                data.insert(SCRAPED.into(), Tag::Int(scraped.0.into()));
                let item = if scraped.is_done() { ItemStack::of(*done) } else { there };
                store_items(host, level, click.pos, data, &[Some(item)])?;
                wear(host, player, click.hand);
                for (quarter, count) in QUARTERS.into_iter().zip(scraped.quarters()) {
                    show(host, level, click.pos, quarter, &count.to_string());
                }
                let at = click.pos.map(|axis| f64::from(axis) + 0.5);
                let sound = "minecraft:item.axe.strip";
                let _ = level.play_sound(host, sound, at, SoundSource::Blocks, 0.5, 1.4);
            }
        }
        let line = Text::translate("frg.scraping.status", vec![number(scraped.count())]);
        say(host, player, line);
        Some(InteractionResult::SuccessServer)
    }
}

#[mod_api::horizon_part]
impl BlockPart for Sheet {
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

    /// Sem a tora embaixo, o jogo quebra a folha e devolve o item.
    fn can_survive(&self, level: &dyn LevelHost, event: &mut CanSurviveEvent) -> Option<bool> {
        let under = level.block_state(below([event.pos.x, event.pos.y, event.pos.z]))?;
        level.block_in_tag(under.block(), LOGS)
    }

    fn can_survive_v2(&self, _: &dyn WorldgenHost, _: &mut CanSurviveV2Event) -> Option<bool> {
        Some(true)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Sheet {}

/// Uma folha que se abre em cima de uma tora.
struct Spread(Blocks);

#[mod_api::horizon_part]
impl ItemPart for Spread {
    fn use_on(
        &self,
        host: HostSide<'_>,
        event: &mut UseOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let look = |host: &dyn Host| {
            let level = host.player(event.player)?.level(host)?;
            let is_log = host.block_in_tag(block_at(host, level, event.pos)?, LOGS)?;
            let open = block_at(host, level, above(event.pos)) == Some(self.0.air);
            (is_log && open && event.face == [0, 1, 0]).then_some(level)
        };
        match host {
            HostSide::Client(host) => look(host).map(|_| InteractionResult::Consume),
            HostSide::Server(host) => {
                let level = look(host)?;
                let player = host.player(event.player)?;
                let at = above(event.pos);
                place(host, level, at, self.0.scraping);
                let mut one = event.stack.clone();
                one.set_count(1).ok()?;
                let data = load(host, level, at)?;
                store_items(host, level, at, data, &[Some(one)])?;
                spend(host, player, event.hand, event.stack, 1);
                Some(InteractionResult::SuccessServer)
            }
        }
    }
}
