// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! O que a fogueira e a forja tem em comum no mundo: combustivel, fogo, dados salvos e a chama no
//! estado do bloco.

use mod_api::{
    BlockClick, Compound, ItemKey, ItemStack, LevelRef, Registrar, ServerHost, SoundSource, Tag,
    Text,
};

use crate::ignition::Flame;
use crate::player::{say, spend};
use crate::sim::fuel::Fuel;
use crate::sim::hearth::{Hearth, Kind, MAX_ASH, Pit};
use crate::sim::heat::DEGREE;
use crate::world::{load, lucky, show, store};

/// Propriedade do bloco que espelha a chama.
pub const LIT: &str = "lit";
/// Onde a simulacao guarda o ar do fole. O fole escreve direto aqui.
pub const AIR: &str = "AirTicks";
pub const FUEL: &str = "Fuel";
pub const ASH: &str = "Ash";
const ASH_ITEM: &str = "tfg:wood_ash";
/// De cada cem toras, quantas deixam cinza.
const ASH_CHANCE: i32 = 50;

/// Combustiveis que o aparelho entende, e a cinza deles, resolvidos uma vez, no registro.
pub struct Fuels {
    known: Vec<(ItemKey, Fuel)>,
    ash: ItemKey,
}

impl Fuels {
    pub fn of<K: Kind>(registrar: &mut dyn Registrar) -> Self {
        Self {
            known: K::FUELS.iter().map(|fuel| (registrar.item_key(fuel.item), *fuel)).collect(),
            ash: registrar.item_key(ASH_ITEM),
        }
    }

    /// O combustivel que ainda nao queimou e a cinza voltam ao mundo; o que esta queimando se
    /// perde.
    pub fn leftovers<K: Kind>(&self, data: &Compound) -> impl Iterator<Item = ItemStack> {
        let hearth = decode::<K>(data);
        let ash = ItemStack::new(self.ash, hearth.ash.unsigned_abs());
        let unburnt = hearth.fuel.into_iter().filter_map(|saved| {
            let (key, _) = self.known.iter().find(|(_, fuel)| *fuel == saved)?;
            Some(ItemStack::of(*key))
        });
        unburnt.chain(ash)
    }

    /// Da ao jogador a cinza de uma fogueira apagada. `None` quando esta acesa ou limpa.
    pub fn rake(&self, host: &mut dyn ServerHost, player: u128, pos: [i32; 3]) -> Option<()> {
        let player = host.player(player)?;
        let level = player.level(host)?;
        let mut data = load(host, level, pos)?;
        let mut pit = decode::<Pit>(&data);
        if pit.lit || pit.ash == 0 {
            return None;
        }
        let ash = std::mem::take(&mut pit.ash);
        encode(&pit, &mut data);
        // So entrega depois de guardar, para a cinza nunca dobrar.
        store(host, level, pos, data).then_some(())?;
        if let Some(ash) = ItemStack::new(self.ash, ash.unsigned_abs()) {
            let _ = player.give_stack(host, ash);
        }
        let at = pos.map(|at| f64::from(at) + 0.5);
        let sound = "minecraft:block.sand.break";
        let _ = level.play_sound(host, sound, at, SoundSource::Blocks, 1.0, 1.0);
        Some(())
    }

    /// Clique com combustivel. `None` quando o item e outro.
    pub fn add<K: Kind>(
        &self,
        host: &mut dyn ServerHost,
        click: &BlockClick<'_>,
        name: &str,
    ) -> Option<()> {
        let stack = click.stack?;
        let (_, fuel) = self.known.iter().find(|(key, _)| *key == stack.item())?;
        let player = host.player(click.player)?;
        let level = player.level(host)?;
        let mut data = load(host, level, click.pos)?;
        let mut hearth = decode::<K>(&data);
        if !hearth.add_fuel(*fuel) {
            say(host, player, Text::translate(&format!("tfg.{name}.full"), vec![]));
            return Some(());
        }
        encode(&hearth, &mut data);
        if store(host, level, click.pos, data) {
            // So consome depois de guardar, para o item nunca sumir.
            spend(host, player, click.hand, stack, 1);
            tell::<K>(host, click.player, click.pos, name);
        }
        Some(())
    }
}

/// Acende o aparelho guardado em `pos`, se houver combustivel.
pub fn light<K: Kind>(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    no_fuel: &'static str,
) -> Flame {
    let Some(mut data) = load(host, level, pos) else { return Flame::Refused(no_fuel) };
    let mut hearth = decode::<K>(&data);
    if hearth.lit {
        return Flame::Burning;
    }
    if !hearth.light() {
        return Flame::Refused(no_fuel);
    }
    encode(&hearth, &mut data);
    kindle(host, level, pos, data, no_fuel)
}

/// Grava um aparelho ja aceso e mostra a chama.
pub fn kindle(
    host: &mut dyn ServerHost,
    level: LevelRef,
    pos: [i32; 3],
    data: Compound,
    failed: &'static str,
) -> Flame {
    if !store(host, level, pos, data) {
        return Flame::Refused(failed);
    }
    show(host, level, pos, LIT, "true");
    Flame::Lit
}

/// Sorteia a cinza das toras que acabaram de queimar.
pub fn settle(host: &mut dyn ServerHost, level: Option<LevelRef>, pit: &mut Hearth<Pit>) {
    if let Some(level) = level {
        pit.settle(|| lucky(host, level, ASH_CHANCE));
    }
}

/// Mostra ao jogador a temperatura, o combustivel e a chama.
pub fn tell<K: Kind>(host: &mut dyn ServerHost, player: u128, pos: [i32; 3], name: &str) {
    let Some(player) = host.player(player) else { return };
    let data = player.level(host).and_then(|level| load(host, level, pos));
    let Some(hearth) = data.map(|data| decode::<K>(&data)) else { return };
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
        (FUEL, Tag::List(fuel)),
        ("Burnt", Tag::Int(hearth.burnt)),
        (ASH, Tag::Int(hearth.ash)),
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
    let fuel = match data.get(&FUEL.into()) {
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
        burnt: int("Burnt").min(K::SLOTS as i32),
        ash: int(ASH).min(MAX_ASH),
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
        pit.ash = 5;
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
            ("Ash".into(), Tag::Int(-1)),
            ("Fuel".into(), Tag::List(vec![Tag::String("minecraft:tnt".into()), Tag::Int(3)])),
        ]);
        assert_eq!(decode::<Pit>(&damaged), FirePit::default());
    }

    #[test]
    fn saved_fuel_never_exceeds_the_slots_nor_crosses_devices() {
        let logs = vec![Tag::String("minecraft:oak_log".into()); 40];
        let data = Compound::from([("Fuel".into(), Tag::List(logs))]);
        assert_eq!(decode::<Pit>(&data).fuel.len(), Pit::SLOTS);
        let heap = Compound::from([(ASH.into(), Tag::Int(900))]);
        assert_eq!(decode::<Pit>(&heap).ash, MAX_ASH);
        assert!(decode::<Forge>(&data).fuel.is_empty());
    }
}
