// SPDX-License-Identifier: LGPL-3.0-only
// Origem: GregTech CEu Modern, https://github.com/GregTechCEu/GregTech-Modern
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! O forno de coque no mundo: o controlador trabalha enquanto o cubo de tijolos esta inteiro.

use mod_api::{
    BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent, BlockKey,
    BlockPart, ClientHost, Compound, Direction, Host, InteractionResult, ItemKey, ItemStack,
    LevelRef, MenuContainer, MenuPart, MenuSlotRulesEvent, ModContainer, ParticleKey,
    ParticleOptions, Registrar, Screen, ScreenDrawEvent, ScreenEvent, ScreenTooltipEvent,
    ServerHost, SoundSource, Tag, UseItemOnEvent, fluid_util,
};

use crate::blocks::Blocks;
use crate::hearth::LIT;
use crate::kinds::Kind;
use crate::panel::{self, Gauge, line};
use crate::pottery::int;
use crate::power::front;
use crate::sim::coke_oven::{CAPACITY, CREOSOTE, Cell, CokeOven, Job, RECIPES, Recipe, is_built};
use crate::sim::grid::{Pos, SIDES};
use crate::tanks::{self, Access, Tank};
use crate::world::{block_at, show};

const NAME: &str = "coke_oven";
const MENU: &str = "frg:coke_oven";
const INPUT: usize = 0;
const OUTPUT: usize = 1;
const TANK: Tank = Tank { capacity: CAPACITY, accepts: &[CREOSOTE], access: Access::Drain };
const STACK: u32 = 64;

const JOB: &str = "Recipe";
const PROGRESS: &str = "Progress";
const BUILT: &str = "Built";
/// De quantos em quantos ticks a estrutura e conferida.
const CHECK_TICKS: i64 = 20;

pub fn register(registrar: &mut dyn Registrar, blocks: Blocks) {
    let oven = Oven {
        brick: registrar.block_key("frg:coke_oven_bricks"),
        air: [blocks.air, blocks.cave_air],
        flame: registrar.particle_key("minecraft:flame"),
        known: RECIPES.each_ref().map(|recipe| Known {
            recipe,
            input: Kind::of(registrar, recipe.input),
            result: registrar.item_key(recipe.result),
        }),
    };
    let kind = registrar.block_entity_type(NAME).blocks(&[NAME]).build();
    registrar.block_entity_part(&kind, oven).expect("tipo de block entity proprio");
    let block = registrar.block_key(&format!("frg:{NAME}"));
    // Sem faces: na referencia, quem mexe por fora e a escotilha, que ainda nao existe.
    let container = ModContainer { slots: 2, menu: Some(MENU.into()), ..ModContainer::default() };
    registrar.block_container(&block, container);
    registrar.block_fluids(&block, tanks::declare(&[TANK]));
    registrar.menu_part(MENU, Door);
}

struct Known {
    recipe: &'static Recipe,
    input: Kind,
    result: ItemKey,
}

struct Oven {
    brick: BlockKey,
    air: [BlockKey; 2],
    flame: ParticleKey,
    known: [Known; RECIPES.len()],
}

fn encode(oven: &CokeOven, data: &mut Compound) {
    tanks::set(data, &[(CREOSOTE, oven.creosote)]);
    data.remove(&JOB.into());
    if let Some(job) = oven.job {
        data.insert(JOB.into(), Tag::String(job.recipe.id.into()));
    }
    data.insert(PROGRESS.into(), Tag::Int(oven.job.map_or(0, |job| job.progress)));
}

fn decode(data: &Compound) -> CokeOven {
    let recipe = match data.get(&JOB.into()) {
        Some(Tag::String(id)) => {
            let id = id.to_string_lossy();
            RECIPES.iter().find(|recipe| recipe.id == id)
        }
        _ => None,
    };
    let job = |recipe: &'static Recipe| Job {
        recipe,
        progress: int(data, PROGRESS).clamp(0, recipe.ticks - 1),
    };
    CokeOven { job: recipe.map(job), creosote: tanks::amount(data, 0).min(CAPACITY) }
}

impl Oven {
    /// O cubo atras do controlador esta inteiro? `None` com parte dele fora do alcance.
    fn built(&self, host: &dyn Host, level: LevelRef, pos: Pos) -> Option<bool> {
        let out = SIDES[front(host, level, pos)?];
        is_built(pos, out, |at| {
            let block = block_at(host, level, at)?;
            Some(if block == self.brick {
                Cell::Brick
            } else if self.air.contains(&block) {
                Cell::Air
            } else {
                Cell::Other
            })
        })
    }

    /// O espaco de saida com mais um deste resultado. `None` se nao couber.
    fn added(known: &Known, output: Option<&ItemStack>) -> Option<ItemStack> {
        let Some(output) = output else { return ItemStack::new(known.result, 1) };
        let mut more = output.clone();
        let fits = output.item() == known.result && output.count() < STACK;
        (fits && more.set_count(output.count() + 1).is_ok()).then_some(more)
    }

    fn begin(&self, host: &dyn Host, oven: &mut CokeOven, items: &mut [Option<ItemStack>]) {
        let [input, output, ..] = items else { return };
        let Some(stack) = input else { return };
        let known = self.known.iter().find(|known| {
            known.input.holds(host, stack.item())
                && stack.count() >= known.recipe.count
                && oven.has_room(known.recipe)
                && Self::added(known, output.as_ref()).is_some()
        });
        if let Some(known) = known {
            oven.start(known.recipe);
            *input = stack.clone().shrink(known.recipe.count);
        }
    }

    fn finish(&self, recipe: &Recipe, items: &mut [Option<ItemStack>]) {
        let known = self.known.iter().find(|known| known.recipe == recipe);
        if let (Some(known), Some(output)) = (known, items.get_mut(OUTPUT))
            && let Some(more) = Self::added(known, output.as_ref())
        {
            *output = Some(more);
        }
    }

    /// Chama na boca do forno, e de vez em quando o estalo do fogo.
    fn flicker(&self, host: &mut dyn ServerHost, level: LevelRef, pos: Pos, now: i64) {
        let Some(side) = front(&*host, level, pos) else { return };
        let out = SIDES[side];
        let at: [f64; 3] =
            std::array::from_fn(|axis| f64::from(pos[axis]) + 0.5 + 0.55 * f64::from(out[axis]));
        let flame = ParticleOptions::simple(self.flame);
        let _ = level.send_particles(host, &flame, None, at, [0.1; 3], 0.0, 1);
        if now % 60 == 0 {
            let sound = "minecraft:block.furnace.fire_crackle";
            let _ = level.play_sound(host, sound, at, SoundSource::Blocks, 1.0, 1.0);
        }
    }
}

/// O que a tela mostra: progresso, prazo, creosoto e se o cubo esta inteiro.
fn shown(oven: &CokeOven, built: bool) -> Vec<i32> {
    let job = oven.job.map_or([0, 0], |job| [job.progress, job.recipe.ticks]);
    vec![job[0], job[1], oven.creosote, built.into()]
}

#[mod_api::horizon_part]
impl BlockPart for Oven {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let player = host.player(click.player)?;
        let level = player.level(host)?;
        let side = Direction::ALL.into_iter().find(|side| side.normal() == click.hit.face);
        let moved = fluid_util::interact_with_fluid_handler(
            host, player, click.hand, level, click.pos, side,
        );
        moved.then_some(InteractionResult::SuccessServer)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Oven {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let Some(level) = host.level(host.dimension()) else { return };
        let Some(now) = level.game_time(host) else { return };
        let was_built = int(&event.entity.nbt, BUILT) != 0;
        let built = if now % CHECK_TICKS == 0 || event.entity.data.is_empty() {
            self.built(host, level, event.pos).unwrap_or(was_built)
        } else {
            was_built
        };
        let entity = &mut *event.entity;
        let before = decode(&entity.nbt);
        let mut oven = before;
        if built {
            if oven.job.is_none() {
                self.begin(host, &mut oven, &mut entity.items);
            }
            if let Some(recipe) = oven.tick() {
                self.finish(recipe, &mut entity.items);
                // Emenda no proximo, sem apagar entre um e outro.
                self.begin(host, &mut oven, &mut entity.items);
            }
        } else {
            // Aberto, o que estava assando se perde, como na referencia.
            oven.job = None;
        }
        let shown = shown(&oven, built);
        if oven != before || built != was_built || shown != entity.data {
            encode(&oven, &mut entity.nbt);
            entity.nbt.insert(BUILT.into(), Tag::Int(built.into()));
            entity.data = shown;
            *event.reply = BlockEntityTickReply::Changed;
        }
        if oven.job.is_some() != before.job.is_some() {
            show(host, level, event.pos, LIT, if oven.job.is_some() { "true" } else { "false" });
        }
        if oven.job.is_some() && now % 10 == 0 {
            self.flicker(host, level, event.pos, now);
        }
    }

    fn screen(&self, _: &dyn Host, _: &mut ScreenEvent<'_>) -> Option<Screen> {
        Some(panel::screen(&SLOTS_AT.map(Some)))
    }

    fn screen_tooltip(&self, host: &dyn ClientHost, event: &mut ScreenTooltipEvent<'_>) {
        let at = |index: usize| event.data.get(index).copied().unwrap_or(0);
        if VAT.holds(event.at) {
            event.lines.push(line(host, "block.frg.creosote", &[]));
            event.lines.push(line(host, "frg.barrel.amount", &[at(2), CAPACITY]));
        } else if WORK.holds(event.at) && at(1) > 0 {
            event.lines.push(line(host, "frg.machine.progress", &[100 * at(0) / at(1)]));
        }
    }

    fn screen_draw(&self, host: &dyn ClientHost, event: &mut ScreenDrawEvent<'_>) {
        let at = |index: usize| event.data.get(index).copied().unwrap_or(0);
        WORK.draw(event.draw, event.origin, at(0), at(1));
        VAT.draw(event.draw, event.origin, at(2), CAPACITY);
        if at(3) == 0 {
            let text = line(host, "frg.coke_oven.open", &[]);
            panel::centered(event.draw, event.origin, &text, OPEN_Y, panel::WARNING);
        }
    }
}

const SLOTS_AT: [[f32; 2]; 2] = [[52.0, 30.0], [103.0, 30.0]];
const WORK: Gauge = Gauge { at: [74.0, 34.0], size: [24.0, 8.0], color: panel::HEAT };
const VAT: Gauge = Gauge { at: [140.0, 17.0], size: [18.0, 52.0], color: 0xFF5A_3A12 };
const OPEN_Y: f32 = 56.0;

/// Nada entra pela saida.
struct Door;

#[mod_api::horizon_part]
impl MenuPart for Door {
    fn menu_slot_rules(&self, _: &dyn Host, event: &mut MenuSlotRulesEvent<'_>) {
        event.may_place &= event.container != MenuContainer::Main || event.slot == INPUT;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_oven_survives_a_round_trip_and_damaged_data() {
        let job = Job { recipe: &RECIPES[1], progress: 431 };
        let oven = CokeOven { job: Some(job), creosote: 1_250 };
        let mut data = Compound::new();
        encode(&oven, &mut data);
        assert_eq!(decode(&data), oven);
        data.insert(PROGRESS.into(), Tag::Int(-5));
        assert_eq!(decode(&data).job.unwrap().progress, 0);
        data.insert(JOB.into(), Tag::String("frg:gone".into()));
        assert_eq!(decode(&data).job, None);
        assert_eq!(decode(&Compound::new()), CokeOven::default());
    }

    #[test]
    fn nothing_on_the_screen_overlaps() {
        // O aviso, no meio, cabe entre os espacos e o tanque.
        let warning = [48.0, OPEN_Y, 80.0, 9.0];
        panel::assert_apart(&SLOTS_AT, &[WORK.bounds(), VAT.bounds(), warning]);
    }
}
