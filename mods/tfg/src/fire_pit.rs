//! A fogueira no mundo: cliques, tick, dados salvos e o que cai ao quebrar.

use mod_api::{
    BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent, BlockPart,
    BlockUpdateFlags, Compound, EquipmentSlot, Hand, Host, HostBlockStates, InteractionResult, ItemKey, ItemStack, LevelRandomHost,
    LevelRef, PlayerRef, PreRemoveSideEffectsEvent, Registrar, ServerHost, Tag, Text,
    UseItemOnEvent, UseWithoutItemEvent,
};

use crate::sim::fire_pit::{FUEL_SLOTS, FirePit, TickOutcome};
use crate::sim::fuel::{self, Fuel};
use crate::sim::heat::DEGREE;

const IGNITER: &str = "minecraft:flint_and_steel";
const LIT: &str = "lit";

pub fn register(registrar: &mut dyn Registrar) {
    let fire = Fire {
        igniter: registrar.item_key(IGNITER),
        fuels: fuel::FIRE_PIT_FUELS.map(|fuel| (registrar.item_key(fuel.item), fuel)),
    };
    // Ja liga tambem os cliques do bloco: todo BlockEntityPart e um BlockPart. Um block_part a
    // mais faz o jogo recusar o mod por parte repetida.
    let kind = registrar.block_entity_type("fire_pit").blocks(&["fire_pit"]).build();
    registrar.block_entity_part(&kind, fire).expect("tipo de block entity proprio");
}

/// O comportamento da fogueira. Os itens sao resolvidos uma vez, no registro.
struct Fire {
    igniter: ItemKey,
    fuels: [(ItemKey, Fuel); fuel::FIRE_PIT_FUELS.len()],
}

#[mod_api::horizon_part]
impl BlockPart for Fire {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let stack = event.click.stack?;
        let item = stack.item();
        let player = host.player(event.click.player)?;
        let level = player.level(host)?;
        let pos = event.click.pos;

        if let Some((_, fuel)) = self.fuels.into_iter().find(|(key, _)| *key == item) {
            let mut pit = load(host, level, pos)?;
            if !pit.add_fuel(fuel) {
                say(host, player, Text::translate("tfg.fire_pit.full", vec![]));
                return Some(InteractionResult::Consume);
            }
            if !store(host, level, pos, &pit) {
                return Some(InteractionResult::Fail);
            }
            // So consome a tora depois de guardada, para nunca sumir com o item do jogador.
            if player.has_infinite_materials(host) != Some(true)
                && let Some(living) = host.living(player.entity())
            {
                let left = stack.clone().shrink(1);
                let _ = living.set_hand_item(host, event.click.hand, left);
            }
            say(host, player, status(&pit));
            return Some(InteractionResult::SuccessServer);
        }
        if item == self.igniter {
            let mut pit = load(host, level, pos)?;
            let was_lit = pit.lit;
            if !pit.light() {
                say(host, player, Text::translate("tfg.fire_pit.no_fuel", vec![]));
                return Some(InteractionResult::Consume);
            }
            if !store(host, level, pos, &pit) {
                return Some(InteractionResult::Fail);
            }
            if !was_lit {
                show_lit(host, level, pos, true);
                wear(host, player, event.click.hand);
            }
            say(host, player, status(&pit));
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
        let pit = load(host, level, event.click.pos)?;
        say(host, player, status(&pit));
        Some(InteractionResult::SuccessServer)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Fire {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        let level = host.level(host.dimension());
        let mut pit = decode(&event.entity.nbt);
        let raining = pit.lit
            && level.and_then(|level| level.is_raining_at(host, event.pos)) == Some(true);
        match pit.tick(raining) {
            // Fria e apagada: nao suja o chunk nem reescreve os dados.
            TickOutcome::Idle => *event.reply = BlockEntityTickReply::Unchanged,
            TickOutcome::Active => event.entity.nbt = encode(&pit),
            TickOutcome::WentOut => {
                event.entity.nbt = encode(&pit);
                if let Some(level) = level {
                    show_lit(host, level, event.pos, false);
                }
            }
        }
    }

    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        // As toras ainda nao queimadas voltam ao mundo; a que esta queimando se perde.
        for saved in decode(&event.entity.nbt).fuel {
            let found = self.fuels.into_iter().find(|(_, fuel)| *fuel == saved);
            event.drops.extend(found.map(|(key, _)| ItemStack::of(key)));
        }
    }
}

/// Gasta um ponto do acendedor, exceto no modo criativo.
fn wear(host: &mut dyn ServerHost, player: PlayerRef, hand: Hand) {
    let slot = match hand {
        Hand::Main => EquipmentSlot::MainHand,
        Hand::Off => EquipmentSlot::OffHand,
    };
    if player.has_infinite_materials(host) != Some(true)
        && let Some(living) = host.living(player.entity())
    {
        living.hurt_and_break(host, slot, 1);
    }
}

fn say(host: &mut dyn ServerHost, player: PlayerRef, line: Text) {
    let _ = player.tell(host, line);
}

fn status(pit: &FirePit) -> Text {
    let flame = if pit.lit { "tfg.fire_pit.lit" } else { "tfg.fire_pit.unlit" };
    Text::translate(
        "tfg.fire_pit.status",
        vec![
            Text::literal((pit.temperature / DEGREE).to_string()),
            Text::literal(pit.fuel.len().to_string()),
            Text::translate(flame, vec![]),
        ],
    )
}

fn load(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<FirePit> {
    Some(decode(&host.block_entity(level, pos)?.data(host)?))
}

fn store(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], pit: &FirePit) -> bool {
    host.block_entity(level, pos)
        .is_some_and(|entity| entity.replace_data(host, encode(pit)).is_ok())
}

/// Espelha a chama no estado do bloco, de onde saem o modelo e a luz.
fn show_lit(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], lit: bool) {
    let Some(state) = level.block_state(host, pos) else { return };
    let value = if lit { "true" } else { "false" };
    if let Ok(state) = state.with(&host.block_states(), LIT, value) {
        let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
        let _ = level.set_block(host, pos, state, flags);
    }
}

/// Versao do formato salvo. Aumente ao mudar um campo e converta os antigos em [`decode`].
const DATA_VERSION: i32 = 1;

fn encode(pit: &FirePit) -> Compound {
    let fuel = pit.fuel.iter().map(|fuel| Tag::String(fuel.item.into())).collect();
    Compound::from([
        ("DataVersion".into(), Tag::Int(DATA_VERSION)),
        ("Temperature".into(), Tag::Int(pit.temperature)),
        ("BurnTemperature".into(), Tag::Int(pit.burn_temperature)),
        ("BurnTicks".into(), Tag::Int(pit.burn_ticks)),
        ("AirTicks".into(), Tag::Int(pit.air_ticks)),
        ("Lit".into(), Tag::Byte(i8::from(pit.lit))),
        ("Fuel".into(), Tag::List(fuel)),
    ])
}

/// Le o estado salvo. Campos ausentes ou invalidos voltam ao valor de uma fogueira nova.
fn decode(data: &Compound) -> FirePit {
    let int = |name: &str| match data.get(&name.into()) {
        Some(Tag::Int(value)) => (*value).max(0),
        _ => 0,
    };
    let fuel = match data.get(&"Fuel".into()) {
        Some(Tag::List(saved)) => saved
            .iter()
            .filter_map(|tag| match tag {
                Tag::String(item) => fuel::by_item(&item.to_string_lossy()),
                _ => None,
            })
            .take(FUEL_SLOTS)
            .collect(),
        _ => Vec::new(),
    };
    FirePit {
        temperature: int("Temperature"),
        burn_temperature: int("BurnTemperature"),
        burn_ticks: int("BurnTicks"),
        air_ticks: int("AirTicks"),
        lit: matches!(data.get(&"Lit".into()), Some(Tag::Byte(1))),
        fuel,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saved_state_survives_a_round_trip() {
        let mut pit = FirePit::default();
        for item in ["minecraft:oak_log", "minecraft:birch_log", "minecraft:spruce_log"] {
            assert!(pit.add_fuel(fuel::by_item(item).unwrap()));
        }
        assert!(pit.light());
        for _ in 0..137 {
            pit.tick(false);
        }
        pit.air_ticks = 9;
        assert_eq!(decode(&encode(&pit)), pit);
    }

    #[test]
    fn an_empty_or_damaged_compound_is_a_new_fire_pit() {
        assert_eq!(decode(&Compound::new()), FirePit::default());
        let damaged = Compound::from([
            ("Temperature".into(), Tag::String("quente".into())),
            ("BurnTicks".into(), Tag::Int(-5)),
            ("Fuel".into(), Tag::List(vec![Tag::String("minecraft:tnt".into()), Tag::Int(3)])),
        ]);
        assert_eq!(decode(&damaged), FirePit::default());
    }

    #[test]
    fn saved_fuel_never_exceeds_the_slots() {
        let logs = vec![Tag::String("minecraft:oak_log".into()); 40];
        let data = Compound::from([("Fuel".into(), Tag::List(logs))]);
        assert_eq!(decode(&data).fuel.len(), FUEL_SLOTS);
    }
}
