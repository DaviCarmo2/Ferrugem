//! O que a fogueira e a forja tem em comum no mundo: cliques de combustivel e de fogo, dados
//! salvos e a chama no estado do bloco.

use mod_api::{
    BlockClick, BlockUpdateFlags, Compound, Host, HostBlockStates, InteractionResult, ItemKey,
    ItemStack, LevelRef, PlayerRef, Registrar, ServerHost, Tag, Text,
};

use crate::player::{say, spend, wear};
use crate::sim::fuel::Fuel;
use crate::sim::hearth::{Hearth, Kind};
use crate::sim::heat::DEGREE;

const IGNITER: &str = "minecraft:flint_and_steel";
const LIT: &str = "lit";
/// Onde a simulacao guarda o ar do fole. O fole escreve direto aqui.
pub const AIR: &str = "AirTicks";

/// Itens que o aparelho entende, resolvidos uma vez, no registro.
pub struct Items {
    igniter: ItemKey,
    fuels: Vec<(ItemKey, Fuel)>,
}

impl Items {
    pub fn of<K: Kind>(registrar: &mut dyn Registrar) -> Self {
        Self {
            igniter: registrar.item_key(IGNITER),
            fuels: K::FUELS.iter().map(|fuel| (registrar.item_key(fuel.item), *fuel)).collect(),
        }
    }

    /// O combustivel que ainda nao queimou volta ao mundo; o que esta queimando se perde.
    pub fn unburnt<K: Kind>(&self, data: &Compound) -> impl Iterator<Item = ItemStack> {
        decode::<K>(data).fuel.into_iter().filter_map(|saved| {
            let (key, _) = self.fuels.iter().find(|(_, fuel)| *fuel == saved)?;
            Some(ItemStack::of(*key))
        })
    }

    /// Clique com combustivel ou acendedor. `None` quando o item e outro.
    pub fn use_on<K: Kind>(
        &self,
        host: &mut dyn ServerHost,
        click: &BlockClick<'_>,
        name: &str,
    ) -> Option<InteractionResult> {
        let stack = click.stack?;
        let player = host.player(click.player)?;
        let level = player.level(host)?;
        let mut data = load(host, level, click.pos)?;
        let mut hearth = decode::<K>(&data);

        if let Some((_, fuel)) = self.fuels.iter().find(|(key, _)| *key == stack.item()) {
            if !hearth.add_fuel(*fuel) {
                say(host, player, Text::translate(&format!("tfg.{name}.full"), vec![]));
                return Some(InteractionResult::Consume);
            }
            encode(&hearth, &mut data);
            if !store(host, level, click.pos, data) {
                return Some(InteractionResult::Fail);
            }
            // So consome depois de guardar, para o item nunca sumir.
            spend(host, player, click.hand, stack, 1);
        } else if stack.item() == self.igniter {
            let was_lit = hearth.lit;
            if !hearth.light() {
                say(host, player, Text::translate(&format!("tfg.{name}.no_fuel"), vec![]));
                return Some(InteractionResult::Consume);
            }
            encode(&hearth, &mut data);
            if !store(host, level, click.pos, data) {
                return Some(InteractionResult::Fail);
            }
            if !was_lit {
                show_lit(host, level, click.pos, true);
                wear(host, player, click.hand);
            }
        } else {
            return None;
        }
        tell_status(host, player, name, &hearth);
        Some(InteractionResult::SuccessServer)
    }
}

pub fn tell_status<K>(
    host: &mut dyn ServerHost,
    player: PlayerRef,
    name: &str,
    hearth: &Hearth<K>,
) {
    let flame = if hearth.lit { "tfg.hearth.lit" } else { "tfg.hearth.unlit" };
    let line = Text::translate(
        &format!("tfg.{name}.status"),
        vec![
            Text::literal((hearth.temperature / DEGREE).to_string()),
            Text::literal(hearth.fuel.len().to_string()),
            Text::translate(flame, vec![]),
        ],
    );
    say(host, player, line);
}

pub fn load(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> Option<Compound> {
    host.block_entity(level, pos)?.data(host)
}

pub fn store(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], data: Compound) -> bool {
    host.block_entity(level, pos).is_some_and(|entity| entity.replace_data(host, data).is_ok())
}

/// Espelha a chama no estado do bloco, de onde saem o modelo e a luz.
pub fn show_lit(host: &mut dyn ServerHost, level: LevelRef, pos: [i32; 3], lit: bool) {
    let Some(state) = level.block_state(host, pos) else { return };
    let value = if lit { "true" } else { "false" };
    if let Ok(state) = state.with(&host.block_states(), LIT, value) {
        let flags = BlockUpdateFlags::NEIGHBORS | BlockUpdateFlags::CLIENTS;
        let _ = level.set_block(host, pos, state, flags);
    }
}

/// Versao do formato salvo. Aumente ao mudar um campo e converta os antigos em [`decode`].
const DATA_VERSION: i32 = 1;

/// Escreve o aparelho por cima de `data`, sem tocar nos campos que nao sao dele.
pub fn encode<K>(hearth: &Hearth<K>, data: &mut Compound) {
    let fuel = hearth.fuel.iter().map(|fuel| Tag::String(fuel.item.into())).collect();
    for (name, value) in [
        ("DataVersion", Tag::Int(DATA_VERSION)),
        ("Temperature", Tag::Int(hearth.temperature)),
        ("BurnTemperature", Tag::Int(hearth.burn_temperature)),
        ("BurnTicks", Tag::Int(hearth.burn_ticks)),
        (AIR, Tag::Int(hearth.air_ticks)),
        ("Lit", Tag::Byte(i8::from(hearth.lit))),
        ("Fuel", Tag::List(fuel)),
    ] {
        data.insert(name.into(), value);
    }
}

/// Le o aparelho salvo. Campos ausentes ou invalidos voltam ao valor de um aparelho novo.
pub fn decode<K: Kind>(data: &Compound) -> Hearth<K> {
    let int = |name: &str| match data.get(&name.into()) {
        Some(Tag::Int(value)) => (*value).max(0),
        _ => 0,
    };
    let fuel = match data.get(&"Fuel".into()) {
        Some(Tag::List(saved)) => saved
            .iter()
            .filter_map(|tag| match tag {
                Tag::String(item) => {
                    let item = item.to_string_lossy();
                    K::FUELS.iter().find(|fuel| fuel.item == item).copied()
                }
                _ => None,
            })
            .take(K::SLOTS)
            .collect(),
        _ => Vec::new(),
    };
    Hearth {
        temperature: int("Temperature"),
        burn_temperature: int("BurnTemperature"),
        burn_ticks: int("BurnTicks"),
        air_ticks: int(AIR),
        lit: matches!(data.get(&"Lit".into()), Some(Tag::Byte(1))),
        fuel,
        kind: std::marker::PhantomData,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::hearth::{CharcoalForge, FirePit, Forge, Pit};

    #[test]
    fn saved_state_survives_a_round_trip() {
        let mut pit = FirePit::default();
        for fuel in &Pit::FUELS[..3] {
            assert!(pit.add_fuel(*fuel));
        }
        assert!(pit.light());
        for _ in 0..137 {
            pit.tick(false);
        }
        pit.air_ticks = 9;
        let mut data = Compound::new();
        encode(&pit, &mut data);
        assert_eq!(decode::<Pit>(&data), pit);
    }

    #[test]
    fn writing_the_hearth_keeps_what_it_does_not_own() {
        let mut data = Compound::from([("Vessel".into(), Tag::Int(7))]);
        encode(&CharcoalForge::default(), &mut data);
        assert_eq!(data.get(&"Vessel".into()), Some(&Tag::Int(7)));
    }

    #[test]
    fn an_empty_or_damaged_compound_is_a_new_hearth() {
        assert_eq!(decode::<Pit>(&Compound::new()), FirePit::default());
        let damaged = Compound::from([
            ("Temperature".into(), Tag::String("quente".into())),
            ("BurnTicks".into(), Tag::Int(-5)),
            ("Fuel".into(), Tag::List(vec![Tag::String("minecraft:tnt".into()), Tag::Int(3)])),
        ]);
        assert_eq!(decode::<Pit>(&damaged), FirePit::default());
    }

    #[test]
    fn saved_fuel_never_exceeds_the_slots_nor_crosses_devices() {
        let logs = vec![Tag::String("minecraft:oak_log".into()); 40];
        let data = Compound::from([("Fuel".into(), Tag::List(logs))]);
        assert_eq!(decode::<Pit>(&data).fuel.len(), Pit::SLOTS);
        assert!(decode::<Forge>(&data).fuel.is_empty());
    }
}
