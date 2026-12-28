// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! Vaso pequeno e moldes como itens. O estado da simulacao vive em componentes
//! proprios da pilha, entao acompanha o item em baus, no chao e entre sessoes.
//!
//! Sem telas nesta etapa: a outra mao faz o papel do espaco que a referencia mostra na tela.

use mod_api::{
    Component, Compound, Host, HostSide, InteractionResult, ItemKey, ItemPart, ItemStack, LevelRef,
    OnUseTickEvent, PlayerRef, RandomSource, Registrar, ServerHost, Tag, Text, UseDurationEvent,
    UseItemEvent,
};

use crate::metal;
use crate::player::{hold, other, say, spend};
use crate::sim::casting::{self, Cast, INGOT_MB, LOADS, Load, MOLDS, Mold, Turns, Vessel};
use crate::sim::item_heat::{ItemHeat, MICRO_DEGREE, MicroC};
use crate::sim::metal::{Alloy, Metal};

pub const VESSEL_ITEM: &str = "frg:ceramic_vessel";
/// Um molde comum quebra em 10% das vezes ao desenformar.
const BREAK_ONE_IN: i32 = 10;
/// Enquanto o botao estiver apertado, como um escudo.
const HELD: i32 = 72_000;

pub const COMPONENTS: [&str; 2] = [VesselData::ID, MoldData::ID];

/// Nome do metal, nos dados do molde e em cada parte da mistura do vaso.
const KIND: &str = "Kind";

struct VesselData;
struct MoldData;

impl VesselData {
    const ID: &str = "frg:vessel";
}

impl MoldData {
    const ID: &str = "frg:mold";
}

impl Component for VesselData {
    type Value = Vessel;

    fn id(&self) -> &str {
        Self::ID
    }

    fn decode(&self, value: &Tag) -> Option<Vessel> {
        let Tag::Compound(data) = value else { return None };
        let ores = match data.get(&"Ores".into()) {
            Some(Tag::List(saved)) => saved.iter().filter_map(decode_load).collect::<Vec<_>>(),
            _ => Vec::new(),
        };
        Some(Vessel {
            ores: ores.into_iter().take(casting::VESSEL_SLOTS).collect(),
            metal: decode_alloy(data, casting::VESSEL_MB),
            heat: decode_heat(data),
        })
    }

    fn encode(&self, vessel: Vessel) -> Tag {
        let ores = vessel.ores.iter().map(|(ore, count)| {
            Tag::Compound(Compound::from([
                ("Item".into(), Tag::String(ore.item.into())),
                ("Count".into(), Tag::Int(*count)),
            ]))
        });
        let mut data = encode_heat(vessel.heat);
        data.insert("Ores".into(), Tag::List(ores.collect()));
        encode_alloy(&vessel.metal, &mut data);
        Tag::Compound(data)
    }
}

impl Component for MoldData {
    type Value = Mold;

    fn id(&self) -> &str {
        Self::ID
    }

    fn decode(&self, value: &Tag) -> Option<Mold> {
        let Tag::Compound(data) = value else { return None };
        let amount = int(data, "Metal").clamp(0, INGOT_MB);
        // Antes do bronze o molde so levava cobre, e nao dizia qual metal era.
        let metal = match data.get(&KIND.into()) {
            None => Some(Metal::Copper),
            saved => decode_metal(saved),
        };
        Some(Mold {
            content: metal.filter(|_| amount > 0).map(|metal| (metal, amount)),
            heat: decode_heat(data),
        })
    }

    fn encode(&self, mold: Mold) -> Tag {
        let mut data = encode_heat(mold.heat);
        data.insert("Metal".into(), Tag::Int(mold.amount()));
        if let Some((metal, _)) = mold.content {
            data.insert(KIND.into(), Tag::String(metal.name().into()));
        }
        Tag::Compound(data)
    }
}

pub fn int(data: &Compound, name: &str) -> i32 {
    match data.get(&name.into()) {
        Some(Tag::Int(value)) => *value,
        _ => 0,
    }
}

pub fn long(data: &Compound, name: &str) -> i64 {
    match data.get(&name.into()) {
        Some(Tag::Long(value)) => *value,
        _ => 0,
    }
}

/// Grava as partes de uma mistura e quanto ha dela.
pub fn encode_alloy(metal: &Alloy, data: &mut Compound) {
    let parts = metal.parts().iter().map(|(metal, weight)| {
        Tag::Compound(Compound::from([
            (KIND.into(), Tag::String(metal.name().into())),
            ("Weight".into(), Tag::Long(*weight)),
        ]))
    });
    data.insert("Parts".into(), Tag::List(parts.collect()));
    data.insert("Metal".into(), Tag::Int(metal.amount()));
}

fn decode_metal(tag: Option<&Tag>) -> Option<Metal> {
    let Some(Tag::String(name)) = tag else { return None };
    Metal::by_name(&name.to_string_lossy())
}

/// Le uma mistura salva de ate `most` mB.
pub fn decode_alloy(data: &Compound, most: i32) -> Alloy {
    let amount = int(data, "Metal").clamp(0, most);
    // Antes do bronze o vaso so derretia cobre, e nao dizia de que era o metal.
    let Some(Tag::List(saved)) = data.get(&"Parts".into()) else {
        return Alloy::of(Metal::Copper, amount);
    };
    let parts = saved.iter().filter_map(|part| {
        let Tag::Compound(part) = part else { return None };
        Some((decode_metal(part.get(&KIND.into()))?, long(part, "Weight")))
    });
    Alloy::restore(parts, amount)
}

fn decode_load(tag: &Tag) -> Option<(Load, i32)> {
    let Tag::Compound(data) = tag else { return None };
    let Some(Tag::String(item)) = data.get(&"Item".into()) else { return None };
    let ore = casting::load_by_item(&item.to_string_lossy())?;
    let count = int(data, "Count").min(casting::VESSEL_STACK);
    (count > 0).then_some((ore, count))
}

pub fn decode_heat(data: &Compound) -> ItemHeat {
    ItemHeat {
        temperature: long(data, "Temperature").max(0),
        measured_at: long(data, "MeasuredAt"),
    }
}

pub fn encode_heat(heat: ItemHeat) -> Compound {
    Compound::from([
        ("Temperature".into(), Tag::Long(heat.temperature)),
        ("MeasuredAt".into(), Tag::Long(heat.measured_at)),
    ])
}

pub fn vessel(stack: &ItemStack) -> Vessel {
    stack.get(&VesselData).unwrap_or_default()
}

pub fn set_vessel(stack: &mut ItemStack, vessel: Vessel) {
    let _ = stack.set(&VesselData, vessel);
}

pub fn mold(stack: &ItemStack) -> Mold {
    stack.get(&MoldData).unwrap_or_default()
}

pub fn set_mold(stack: &mut ItemStack, mold: Mold) {
    let _ = stack.set(&MoldData, mold);
}

/// Calor de um vaso ou molde que acabou de sair do forno. As outras pecas saem frias.
pub fn set_heat(stack: &mut ItemStack, item: &str, heat: ItemHeat) {
    if item == VESSEL_ITEM {
        set_vessel(stack, Vessel { heat, ..Vessel::default() });
    } else if MOLDS.contains(&item) {
        set_mold(stack, Mold { heat, ..Mold::default() });
    }
}

pub fn number(value: impl ToString) -> Text {
    Text::literal(value.to_string())
}

pub fn degrees(temperature: MicroC) -> Text {
    number(temperature / MICRO_DEGREE)
}

pub fn register(registrar: &mut dyn Registrar) {
    let vessel = registrar.item_key(VESSEL_ITEM);
    let molds = MOLDS.map(|mold| (registrar.item_key(mold), mold));
    for (key, mold) in molds {
        let casts = Metal::ALL.into_iter().filter_map(|metal| Cast::of(mold, metal));
        let results = casts.map(|cast| (cast.metal, registrar.item_key(cast.result))).collect();
        registrar.item_part(key, MoldPart { results });
    }
    let ores = LOADS.map(|ore| (registrar.item_key(ore.item), ore));
    registrar.item_part(vessel, VesselPart { molds, ores });
}

pub fn tell_vessel(host: &mut dyn ServerHost, player: PlayerRef, stack: &ItemStack) {
    let Some((_, now)) = clock(host, player) else { return };
    let vessel = vessel(stack);
    let metal = vessel.metal.metal().map_or_else(
        || Text::translate("frg.metal.none", vec![]),
        |metal| {
            let is_molten = vessel.molten(now).is_some();
            let state = if is_molten { "frg.metal.molten" } else { "frg.metal.solid" };
            let state = Text::translate(state, vec![]);
            let values = vec![number(vessel.metal.amount()), metal_name(metal), state];
            Text::translate("frg.ceramic_vessel.metal", values)
        },
    );
    let ores: i32 = vessel.ores.iter().map(|(_, count)| count).sum();
    let values = vec![degrees(vessel.temperature(now)), number(ores), metal];
    say(host, player, Text::translate("frg.ceramic_vessel.status", values));
    if ores > 0 {
        let list = vessel.ores.iter().enumerate().fold(
            Text::translate("frg.ceramic_vessel.ores", vec![]),
            |line, (at, (ore, count))| {
                let gap = if at == 0 { " " } else { ", " };
                let kind = if matches!(ore.turns, Turns::Melts(..)) { "block" } else { "item" };
                let name = format!("{kind}.{}", ore.item.replace(':', "."));
                line.append(Text::literal(format!("{gap}{count} ")))
                    .append(Text::translate(name, vec![]))
            },
        );
        say(host, player, list);
    }
}

pub fn metal_name(metal: Metal) -> Text {
    Text::translate(format!("frg.metal.name.{}", metal.name()), vec![])
}

fn clock(host: &dyn Host, player: PlayerRef) -> Option<(LevelRef, i64)> {
    let level = player.level(host)?;
    Some((level, level.game_time(host)?))
}

struct VesselPart {
    molds: [(ItemKey, &'static str); MOLDS.len()],
    ores: [(ItemKey, Load); LOADS.len()],
}

impl VesselPart {
    fn mold_name(&self, stack: &ItemStack) -> Option<&'static str> {
        self.molds.iter().find(|(key, _)| *key == stack.item()).map(|(_, mold)| *mold)
    }

    /// Se este molde leva o metal, pelo formato e pelo que ja tem dentro.
    fn accepts(&self, target: &ItemStack, metal: Metal) -> bool {
        self.mold_name(target).is_some_and(|name| Cast::of(name, metal).is_some())
            && mold(target).has_room_for(metal)
    }
}

#[mod_api::horizon_part]
impl ItemPart for VesselPart {
    /// Com metal derretido e um molde na outra mao, comeca a verter. Com minerio, guarda.
    /// Agachado e com a outra mao livre, devolve a ultima pilha de minerio. Caso contrario, mostra
    /// o estado.
    ///
    /// Os dois lados precisam responder igual: se so o servidor disser que usou o item, o cliente
    /// tenta tambem a outra mao no mesmo clique.
    fn use_item(
        &self,
        host: HostSide<'_>,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let hand = other(event.hand);
        let look = |host: &dyn Host| {
            let player = host.player(event.player)?;
            let (_, now) = clock(host, player)?;
            let held = host.living(player.entity())?.hand_item(host, hand);
            let crouches = player.entity().is_shift_key_down(host) == Some(true);
            Some((player, now, held, crouches))
        };
        let seen = match &host {
            HostSide::Server(host) => look(&**host),
            HostSide::Client(host) => look(&**host),
        };
        let Some((player, now, held, crouches)) = seen else {
            return Some(InteractionResult::Consume);
        };
        let mut state = vessel(event.stack);

        let molten = state.molten(now);
        let target = held.as_ref().filter(|held| self.mold_name(held).is_some());
        if let (Some(metal), Some(target)) = (molten, target)
            && self.accepts(target, metal)
        {
            return None;
        }
        let HostSide::Server(host) = host else { return Some(InteractionResult::Consume) };
        if let (Some(metal), Some(target)) = (molten, target)
            && mold(target).amount() < INGOT_MB
        {
            say(host, player, Text::translate("frg.mold.refuses", vec![metal_name(metal)]));
            return Some(InteractionResult::Consume);
        }
        if crouches
            && held.is_none()
            && let Some((ore, count)) = state.take(now)
            && let Some((key, _)) = self.ores.iter().find(|(_, known)| *known == ore)
            && let Some(ores) = ItemStack::new(*key, count.unsigned_abs())
        {
            // Sai do vaso antes de ir para a mao: uma falha no meio nunca duplica.
            let mut stack = event.stack.clone();
            set_vessel(&mut stack, state);
            tell_vessel(host, player, &stack);
            hold(host, player, event.hand, Some(stack));
            let _ = player.give_stack(host, ores);
            return Some(InteractionResult::SuccessServer);
        }
        if let Some(held) = &held
            && let Some((_, ore)) = self.ores.iter().find(|(key, _)| *key == held.item())
        {
            if state.is_too_hot(now) {
                say(host, player, Text::translate("frg.ceramic_vessel.too_hot", vec![]));
                return Some(InteractionResult::Consume);
            }
            let count = i32::try_from(held.count()).unwrap_or(i32::MAX);
            let moved = state.insert(now, *ore, count);
            if moved > 0 {
                let mut stack = event.stack.clone();
                set_vessel(&mut stack, state);
                spend(host, player, hand, held, moved.unsigned_abs());
                tell_vessel(host, player, &stack);
                hold(host, player, event.hand, Some(stack));
                return Some(InteractionResult::SuccessServer);
            }
        }
        tell_vessel(host, player, event.stack);
        Some(InteractionResult::Consume)
    }

    /// So comeca quando `use_item` deixa: com molde e metal derretido.
    fn use_duration(&self, _: &dyn Host, event: &mut UseDurationEvent<'_>) {
        event.duration = HELD;
    }

    /// Verte 1 mB por tick no molde da outra mao, enquanto o botao estiver apertado.
    fn on_use_tick(&self, host: HostSide<'_>, event: &mut OnUseTickEvent<'_>) {
        let HostSide::Server(host) = host else { return };
        if event.entity.is_some() {
            return;
        }
        let Some(player) = host.players().acting_player() else { return };
        let Some((_, now)) = clock(host, player) else { return };
        let Some(living) = host.living(player.entity()) else { return };
        let Some(hand) = living.used_item_hand(host) else { return };
        let (Some(mut source), Some(mut target)) =
            (living.hand_item(host, hand), living.hand_item(host, other(hand)))
        else {
            return;
        };
        let (mut from, mut into) = (vessel(&source), mold(&target));
        if !from.molten(now).is_some_and(|metal| self.accepts(&target, metal)) {
            return;
        }
        // Terminou: o uso segue parado ate soltar o botao. Encerrar aqui faria o jogo clicar de
        // novo, com o botao ainda apertado, e desenformar sem o jogador pedir.
        if !from.pour(now, &mut into) {
            return;
        }
        set_vessel(&mut source, from);
        set_mold(&mut target, into);
        hold(host, player, hand, Some(source));
        hold(host, player, other(hand), Some(target));
    }
}

struct MoldPart {
    /// O que sai do molde com cada metal: um lingote ou uma cabeca de ferramenta.
    results: Vec<(Metal, ItemKey)>,
}

#[mod_api::horizon_part]
impl ItemPart for MoldPart {
    /// Cheio e solido, desenforma. Caso contrario, mostra o estado.
    fn use_item(
        &self,
        host: HostSide<'_>,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let HostSide::Server(host) = host else { return Some(InteractionResult::Consume) };
        let player = host.player(event.player)?;
        let (level, now) = clock(host, player)?;
        let state = mold(event.stack);
        let ready = state.ready(now).and_then(|ready| {
            self.results.iter().find(|(metal, _)| *metal == ready).map(|(_, result)| *result)
        });
        let Some(result) = ready else {
            let mut values =
                vec![degrees(state.temperature(now)), number(state.amount()), number(INGOT_MB)];
            let mut key = "frg.mold.status";
            if let Some((metal, _)) = state.content {
                values.push(metal_name(metal));
                key = "frg.mold.holds";
            }
            say(host, player, Text::translate(key, values));
            return Some(InteractionResult::Consume);
        };
        let broke = level.with_random(host, |random| random.next_int_bound(BREAK_ONE_IN));
        let broke = matches!(broke, Some(Ok(0)));
        // Esvazia ou quebra o molde antes de entregar a peca: uma falha no meio nunca duplica.
        let empty = (!broke).then(|| {
            let mut stack = event.stack.clone();
            stack.remove(&MoldData);
            stack
        });
        hold(host, player, event.hand, empty);
        if broke {
            say(host, player, Text::translate("frg.mold.broke", vec![]));
        }
        // A peca sai com o calor do molde.
        let mut made = ItemStack::of(result);
        let heat = ItemHeat { temperature: state.temperature(now), measured_at: now };
        metal::set_heat(&mut made, heat);
        let _ = player.give_stack(host, made);
        Some(InteractionResult::SuccessServer)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vessel_and_mold_survive_a_round_trip() {
        let mut full = Vessel::default();
        for (metal, amount) in [(Metal::Copper, 200), (Metal::Zinc, 70), (Metal::Bismuth, 51)] {
            full.metal.add(metal, amount);
        }
        full.metal.remove(17);
        full.ores.extend([(LOADS[0], 7), (LOADS[2], 16)]);
        full.heat = ItemHeat { temperature: 1_080_123_456, measured_at: 9_876_543_210 };
        let back = VesselData.decode(&VesselData.encode(full.clone())).unwrap();
        assert_eq!(back.metal.metal(), Some(Metal::BismuthBronze));
        assert_eq!(back, full);
        let half = Mold {
            content: Some((Metal::BismuthBronze, 72)),
            heat: ItemHeat { temperature: 900_000_001, measured_at: 5 },
        };
        assert_eq!(MoldData.decode(&MoldData.encode(half)), Some(half));
        assert_eq!(MoldData.decode(&MoldData.encode(Mold::default())), Some(Mold::default()));
    }

    /// Mundos salvos antes do bronze so tinham cobre.
    #[test]
    fn an_old_save_holds_copper() {
        let old = Tag::Compound(Compound::from([("Metal".into(), Tag::Int(100))]));
        assert_eq!(VesselData.decode(&old).unwrap().metal, Alloy::of(Metal::Copper, 100));
        assert_eq!(MoldData.decode(&old).unwrap().content, Some((Metal::Copper, 100)));
    }

    #[test]
    fn damaged_data_never_creates_metal() {
        let mut data = Compound::from([
            ("Metal".into(), Tag::Int(i32::MAX)),
            ("Temperature".into(), Tag::Long(-1)),
            ("Ores".into(), Tag::List(vec![Tag::Int(1), Tag::Compound(Compound::new())])),
        ]);
        let vessel = VesselData.decode(&Tag::Compound(data.clone())).unwrap();
        assert_eq!((vessel.metal.amount(), vessel.ores.len()), (casting::VESSEL_MB, 0));
        assert_eq!(vessel.heat.temperature, 0);
        assert_eq!(MoldData.decode(&Tag::Compound(data.clone())).unwrap().amount(), INGOT_MB);
        // Um metal que nao existe, ou uma mistura sem partes, nao vira cobre.
        data.insert(KIND.into(), Tag::String("ouro_falso".into()));
        data.insert("Parts".into(), Tag::List(vec![Tag::Int(1)]));
        let vessel = VesselData.decode(&Tag::Compound(data.clone())).unwrap();
        assert_eq!(vessel.metal, Alloy::default());
        assert_eq!(MoldData.decode(&Tag::Compound(data)).unwrap().content, None);
        assert_eq!(VesselData.decode(&Tag::Int(3)), None);
    }
}
