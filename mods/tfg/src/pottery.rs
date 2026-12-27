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
use crate::sim::copper::{self, CASTS, INGOT_MB, Mold, ORES, Ore, Vessel};
use crate::sim::item_heat::{ItemHeat, MICRO_DEGREE, MicroC};

pub const VESSEL_ITEM: &str = "tfg:ceramic_vessel";
/// Um molde comum quebra em 10% das vezes ao desenformar.
const BREAK_ONE_IN: i32 = 10;
/// Enquanto o botao estiver apertado, como um escudo.
const HELD: i32 = 72_000;

pub const COMPONENTS: [&str; 2] = [VesselData::ID, MoldData::ID];

struct VesselData;
struct MoldData;

impl VesselData {
    const ID: &str = "tfg:vessel";
}

impl MoldData {
    const ID: &str = "tfg:mold";
}

impl Component for VesselData {
    type Value = Vessel;

    fn id(&self) -> &str {
        Self::ID
    }

    fn decode(&self, value: &Tag) -> Option<Vessel> {
        let Tag::Compound(data) = value else { return None };
        let ores = match data.get(&"Ores".into()) {
            Some(Tag::List(saved)) => saved.iter().filter_map(decode_ore).collect::<Vec<_>>(),
            _ => Vec::new(),
        };
        Some(Vessel {
            ores: ores.into_iter().take(copper::VESSEL_SLOTS).collect(),
            metal_mb: int(data, "Metal").clamp(0, copper::VESSEL_MB),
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
        data.insert("Metal".into(), Tag::Int(vessel.metal_mb));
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
        Some(Mold {
            metal_mb: int(data, "Metal").clamp(0, INGOT_MB),
            heat: decode_heat(data),
        })
    }

    fn encode(&self, mold: Mold) -> Tag {
        let mut data = encode_heat(mold.heat);
        data.insert("Metal".into(), Tag::Int(mold.metal_mb));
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

fn decode_ore(tag: &Tag) -> Option<(Ore, i32)> {
    let Tag::Compound(data) = tag else { return None };
    let Some(Tag::String(item)) = data.get(&"Item".into()) else { return None };
    let ore = copper::ore_by_item(&item.to_string_lossy())?;
    let count = int(data, "Count").min(copper::VESSEL_STACK);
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

fn mold(stack: &ItemStack) -> Mold {
    stack.get(&MoldData).unwrap_or_default()
}

fn set_mold(stack: &mut ItemStack, mold: Mold) {
    let _ = stack.set(&MoldData, mold);
}

/// Calor de uma peca que acabou de sair do forno.
pub fn set_heat(stack: &mut ItemStack, item: &str, heat: ItemHeat) {
    if item == VESSEL_ITEM {
        set_vessel(stack, Vessel { heat, ..Vessel::default() });
    } else {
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
    let molds = CASTS.map(|cast| registrar.item_key(cast.mold));
    for (mold, cast) in molds.into_iter().zip(CASTS) {
        let result = registrar.item_key(cast.result);
        registrar.item_part(mold, MoldPart { result });
    }
    let ores = ORES.map(|ore| (registrar.item_key(ore.item), ore));
    registrar.item_part(vessel, VesselPart { molds, ores });
}

pub fn tell_vessel(host: &mut dyn ServerHost, player: PlayerRef, stack: &ItemStack) {
    let Some((_, now)) = clock(host, player) else { return };
    let vessel = vessel(stack);
    let state = match (vessel.metal_mb, vessel.is_molten(now)) {
        (0, _) => "tfg.metal.none",
        (_, true) => "tfg.metal.molten",
        (_, false) => "tfg.metal.solid",
    };
    let ores: i32 = vessel.ores.iter().map(|(_, count)| count).sum();
    let line = Text::translate(
        "tfg.ceramic_vessel.status",
        vec![
            degrees(vessel.temperature(now)),
            number(ores),
            number(vessel.metal_mb),
            Text::translate(state, vec![]),
        ],
    );
    say(host, player, line);
}

fn clock(host: &dyn Host, player: PlayerRef) -> Option<(LevelRef, i64)> {
    let level = player.level(host)?;
    Some((level, level.game_time(host)?))
}

struct VesselPart {
    molds: [ItemKey; CASTS.len()],
    ores: [(ItemKey, Ore); ORES.len()],
}

impl VesselPart {
    fn is_mold(&self, stack: &ItemStack) -> bool {
        self.molds.contains(&stack.item())
    }
}

#[mod_api::horizon_part]
impl ItemPart for VesselPart {
    /// Com metal derretido e um molde na outra mao, comeca a verter. Com minerio, guarda. Caso
    /// contrario, mostra o estado.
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
            Some((player, now, host.living(player.entity())?.hand_item(host, hand)))
        };
        let seen = match &host {
            HostSide::Server(host) => look(&**host),
            HostSide::Client(host) => look(&**host),
        };
        let Some((player, now, held)) = seen else { return Some(InteractionResult::Consume) };
        let mut state = vessel(event.stack);

        let mold = held.as_ref().filter(|held| self.is_mold(held)).map(mold);
        if state.is_molten(now) && mold.is_some_and(|mold| mold.metal_mb < INGOT_MB) {
            return None;
        }
        let HostSide::Server(host) = host else { return Some(InteractionResult::Consume) };
        if let Some(held) = &held
            && let Some((_, ore)) = self.ores.iter().find(|(key, _)| *key == held.item())
        {
            if state.is_too_hot(now) {
                say(host, player, Text::translate("tfg.ceramic_vessel.too_hot", vec![]));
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
        let target = living.hand_item(host, other(hand)).filter(|held| self.is_mold(held));
        let (Some(mut source), Some(mut target)) = (living.hand_item(host, hand), target) else {
            return;
        };
        let (mut from, mut into) = (vessel(&source), mold(&target));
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
    /// O que sai do molde: um lingote ou uma cabeca de ferramenta.
    result: ItemKey,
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
        if !state.is_ready(now) {
            let line = Text::translate(
                "tfg.mold.status",
                vec![degrees(state.temperature(now)), number(state.metal_mb), number(INGOT_MB)],
            );
            say(host, player, line);
            return Some(InteractionResult::Consume);
        }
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
            say(host, player, Text::translate("tfg.mold.broke", vec![]));
        }
        // A peca sai com o calor do molde.
        let mut made = ItemStack::of(self.result);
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
        let mut full = Vessel { metal_mb: 321, ..Vessel::default() };
        full.ores.push((ORES[0], 7));
        full.heat = ItemHeat { temperature: 1_080_123_456, measured_at: 9_876_543_210 };
        assert_eq!(VesselData.decode(&VesselData.encode(full.clone())), Some(full));
        let half = Mold {
            metal_mb: 72,
            heat: ItemHeat { temperature: 900_000_001, measured_at: 5 },
        };
        assert_eq!(MoldData.decode(&MoldData.encode(half)), Some(half));
    }

    #[test]
    fn damaged_data_never_creates_metal() {
        let huge = Compound::from([
            ("Metal".into(), Tag::Int(i32::MAX)),
            ("Temperature".into(), Tag::Long(-1)),
            ("Ores".into(), Tag::List(vec![Tag::Int(1), Tag::Compound(Compound::new())])),
        ]);
        let vessel = VesselData.decode(&Tag::Compound(huge.clone())).unwrap();
        assert_eq!((vessel.metal_mb, vessel.ores.len()), (copper::VESSEL_MB, 0));
        assert_eq!(vessel.heat.temperature, 0);
        assert_eq!(MoldData.decode(&Tag::Compound(huge)).unwrap().metal_mb, INGOT_MB);
        assert_eq!(VesselData.decode(&Tag::Int(3)), None);
    }
}
