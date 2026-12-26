//! O forno de cova no mundo. Nasce ao pousar uma peca crua no chao, recebe palha e toras e queima
//! com fogo por cima.

use mod_api::{
    BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent, BlockKey,
    BlockPart, Compound, Host, HostBlockStates, HostSide, InteractionResult, ItemKey, ItemPart,
    ItemStack, LevelRandomHost, LevelRef, PlayerRef, PreRemoveSideEffectsEvent, Registrar,
    ServerHost, StateCollision, Tag, Text, UseItemOnEvent, UseOnEvent, UseWithoutItemEvent,
};

use crate::hearth::IGNITER;
use crate::player::{say, spend, wear};
use crate::pottery;
use crate::sim::fuel::FIRE_PIT_FUELS;
use crate::sim::pit_kiln::{
    self, CERAMICS, Ceramic, LOGS, PIECES, Piece, PitKiln, STRAW, Taken, TickOutcome,
};
use crate::world::{load, place, show, store};

const NAME: &str = "pit_kiln";
const STAGE: &str = "stage";
const FLAMMABLE: &str = "tfg:pit_kiln_flammable";
const UP: [i32; 3] = [0, 1, 0];

pub fn register(registrar: &mut dyn Registrar) {
    let kiln = registrar.block_key("tfg:pit_kiln");
    let items = Items {
        igniter: registrar.item_key(IGNITER),
        straw: registrar.item_key("tfg:straw"),
        logs: FIRE_PIT_FUELS.map(|fuel| (registrar.item_key(fuel.item), fuel.item)),
        raw: CERAMICS.each_ref().map(|ceramic| (registrar.item_key(ceramic.raw), ceramic)),
        fired: CERAMICS.each_ref().map(|ceramic| (registrar.item_key(ceramic.fired), ceramic)),
    };
    for (key, ceramic) in items.raw {
        registrar.item_part(key, RawPiece { kiln, ceramic });
    }
    let part = Kiln {
        items,
        air: registrar.block_key("minecraft:air"),
        fire: registrar.block_key("minecraft:fire"),
    };
    let kind = registrar.block_entity_type(NAME).blocks(&[NAME]).build();
    registrar.block_entity_part(&kind, part).expect("tipo de block entity proprio");
}

type Known = [(ItemKey, &'static Ceramic); CERAMICS.len()];

struct Items {
    igniter: ItemKey,
    straw: ItemKey,
    logs: [(ItemKey, &'static str); FIRE_PIT_FUELS.len()],
    raw: Known,
    fired: Known,
}

impl Items {
    fn stack(&self, taken: Taken) -> Option<ItemStack> {
        match taken {
            Taken::Straw => Some(ItemStack::of(self.straw)),
            Taken::Log(log) => {
                self.logs.iter().find(|(_, item)| *item == log).map(|(key, _)| ItemStack::of(*key))
            }
            Taken::Piece(piece) => {
                let known = if piece.fired { &self.fired } else { &self.raw };
                let (key, _) = known.iter().find(|(_, ceramic)| *ceramic == piece.ceramic)?;
                let mut stack = ItemStack::of(*key);
                if piece.fired {
                    pottery::set_heat(&mut stack, piece.item(), piece.heat);
                }
                Some(stack)
            }
        }
    }
}

struct Kiln {
    items: Items,
    air: BlockKey,
    fire: BlockKey,
}

/// Cubo inteiro que o fogo nao consome: serve de parede e de chao.
fn holds_fire(host: &dyn Host, level: LevelRef, pos: [i32; 3]) -> bool {
    let Some(state) = level.block_state(host, pos) else { return false };
    let full = matches!(
        host.block_states().collision(state),
        Some(StateCollision::Fixed(boxes)) if boxes == [[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]]
    );
    full && host.block_in_tag(state.block(), FLAMMABLE) != Some(true)
}

fn is_enclosed(host: &dyn Host, level: LevelRef, [x, y, z]: [i32; 3]) -> bool {
    [[x, y - 1, z], [x + 1, y, z], [x - 1, y, z], [x, y, z + 1], [x, y, z - 1]]
        .into_iter()
        .all(|pos| holds_fire(host, level, pos))
}

fn above([x, y, z]: [i32; 3]) -> [i32; 3] {
    [x, y + 1, z]
}

fn stage(kiln: &PitKiln) -> &'static str {
    match kiln {
        PitKiln { lit_at: Some(_), .. } => "lit",
        PitKiln { logs, .. } if !logs.is_empty() => "logs",
        PitKiln { straw: 1.., .. } => "straw",
        _ => "pieces",
    }
}

fn status(kiln: &PitKiln, now: i64) -> Text {
    if kiln.lit_at.is_some() {
        let progress = Text::literal(kiln.progress(now).to_string());
        return Text::translate("tfg.pit_kiln.burning", vec![progress]);
    }
    let fired = kiln.pieces.iter().filter(|piece| piece.fired).count();
    let counts = [
        (kiln.pieces.len(), PIECES),
        (kiln.straw, STRAW),
        (kiln.logs.len(), LOGS),
    ];
    let mut parts: Vec<Text> =
        counts.map(|(have, room)| Text::literal(format!("{have}/{room}"))).to_vec();
    parts.push(Text::literal(fired.to_string()));
    Text::translate("tfg.pit_kiln.status", parts)
}

impl Kiln {
    fn is(&self, host: &dyn Host, level: LevelRef, pos: [i32; 3], block: BlockKey) -> bool {
        level.block_state(host, pos).is_some_and(|state| state.block() == block)
    }

    /// Acende se a cova estiver fechada e o ceu, livre.
    fn light(
        &self,
        host: &mut dyn ServerHost,
        level: LevelRef,
        pos: [i32; 3],
        kiln: &mut PitKiln,
        now: i64,
    ) -> Result<(), &'static str> {
        if kiln.lit_at.is_some() {
            return Ok(());
        }
        if !kiln.is_ready() {
            return Err("tfg.pit_kiln.not_ready");
        }
        if !is_enclosed(host, level, pos) || !self.is(host, level, above(pos), self.air) {
            return Err("tfg.pit_kiln.open");
        }
        kiln.light(now);
        Ok(())
    }

    fn save(
        &self,
        host: &mut dyn ServerHost,
        level: LevelRef,
        pos: [i32; 3],
        kiln: &PitKiln,
    ) -> bool {
        let stored = store(host, level, pos, encode(kiln));
        if stored {
            show(host, level, pos, STAGE, stage(kiln));
        }
        stored
    }
}

struct Click {
    player: PlayerRef,
    level: LevelRef,
    now: i64,
    kiln: PitKiln,
}

fn look(host: &dyn Host, player: u128, pos: [i32; 3]) -> Option<Click> {
    let player = host.player(player)?;
    let level = player.level(host)?;
    let kiln = decode(&load(host, level, pos)?);
    Some(Click { player, level, now: level.game_time(host)?, kiln })
}

#[mod_api::horizon_part]
impl BlockPart for Kiln {
    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let click = event.click;
        let stack = click.stack?;
        let item = stack.item();
        let Click { player, level, now, mut kiln } = look(host, click.player, click.pos)?;

        if item == self.items.igniter {
            let was_lit = kiln.lit_at.is_some();
            if let Err(reason) = self.light(host, level, click.pos, &mut kiln, now) {
                say(host, player, Text::translate(reason, vec![]));
                return Some(InteractionResult::Consume);
            }
            if !was_lit {
                if !self.save(host, level, click.pos, &kiln) {
                    return Some(InteractionResult::Fail);
                }
                place(host, level, above(click.pos), self.fire);
                wear(host, player, click.hand);
            }
        } else {
            let added = if item == self.items.straw {
                kiln.add_straw()
            } else if let Some((_, log)) = self.items.logs.iter().find(|(key, _)| *key == item) {
                kiln.add_log(log)
            } else if let Some((_, ceramic)) = self.items.raw.iter().find(|(key, _)| *key == item) {
                kiln.add_piece(Piece::raw(ceramic))
            } else {
                return Some(InteractionResult::TryWithEmptyHand);
            };
            if added {
                if !self.save(host, level, click.pos, &kiln) {
                    return Some(InteractionResult::Fail);
                }
                spend(host, player, click.hand, stack, 1);
            }
        }
        say(host, player, status(&kiln, now));
        Some(InteractionResult::SuccessServer)
    }

    /// De mao vazia, tira o que entrou por ultimo. Com qualquer outro item, so mostra o estado.
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let pos = event.click.pos;
        let Click { player, level, now, mut kiln } = look(host, event.click.player, pos)?;
        if event.click.stack.is_none() && let Some(taken) = kiln.take() {
            // Salva a retirada antes de entregar: uma falha no meio nunca duplica o item.
            if !self.save(host, level, pos, &kiln) {
                return Some(InteractionResult::Fail);
            }
            if kiln.pieces.is_empty() {
                place(host, level, pos, self.air);
            }
            if let Some(stack) = self.items.stack(taken) {
                let _ = player.give_stack(host, stack);
            }
        }
        if !kiln.pieces.is_empty() {
            say(host, player, status(&kiln, now));
        }
        Some(InteractionResult::SuccessServer)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Kiln {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let mut kiln = decode(&event.entity.nbt);
        let level = host.level(host.dimension());
        let Some(level) = level.filter(|_| kiln.lit_at.is_some()) else { return };
        let Some(now) = level.game_time(host) else { return };

        let top = above(event.pos);
        if self.is(host, level, top, self.air) {
            place(host, level, top, self.fire);
        }
        let burning = self.is(host, level, top, self.fire);
        let standing = burning && is_enclosed(host, level, event.pos);
        match kiln.tick(now, standing) {
            TickOutcome::Idle | TickOutcome::Burning => return,
            TickOutcome::Fired => {}
            TickOutcome::Ended => {
                if burning {
                    place(host, level, top, self.air);
                }
                show(host, level, event.pos, STAGE, stage(&kiln));
            }
        }
        event.entity.nbt = encode(&kiln);
        *event.reply = BlockEntityTickReply::Changed;
    }

    /// Aceso, a palha e as toras se perdem. As pecas sempre voltam.
    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        let mut kiln = decode(&event.entity.nbt);
        if kiln.lit_at.take().is_some() {
            kiln.straw = 0;
            kiln.logs.clear();
        }
        let taken = std::iter::from_fn(|| kiln.take());
        event.drops.extend(taken.filter_map(|taken| self.items.stack(taken)));
    }
}

/// Uma peca crua na mao: pousada no chao, comeca um forno.
struct RawPiece {
    kiln: BlockKey,
    ceramic: &'static Ceramic,
}

#[mod_api::horizon_part]
impl ItemPart for RawPiece {
    fn use_on(
        &self,
        host: HostSide<'_>,
        event: &mut UseOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let pos = above(event.pos);
        let look = |host: &dyn Host| {
            let player = host.player(event.player)?;
            let level = player.level(host)?;
            let states = host.block_states();
            let free = states.is_air(level.block_state(host, pos)?) == Some(true);
            (free && holds_fire(host, level, event.pos)).then_some((player, level))
        };
        let seen = match &host {
            HostSide::Server(host) => look(&**host),
            HostSide::Client(host) => look(&**host),
        };
        let (player, level) = seen.filter(|_| event.face == UP)?;
        let HostSide::Server(host) = host else { return Some(InteractionResult::Consume) };

        place(host, level, pos, self.kiln);
        let kiln = PitKiln { pieces: vec![Piece::raw(self.ceramic)], ..PitKiln::default() };
        if !store(host, level, pos, encode(&kiln)) {
            return Some(InteractionResult::Fail);
        }
        spend(host, player, event.hand, event.stack, 1);
        Some(InteractionResult::SuccessServer)
    }
}

const DATA_VERSION: i32 = 1;

fn encode(kiln: &PitKiln) -> Compound {
    let pieces = kiln.pieces.iter().map(|piece| {
        let mut saved = pottery::encode_heat(piece.heat);
        saved.insert("Item".into(), Tag::String(piece.item().into()));
        Tag::Compound(saved)
    });
    let logs = kiln.logs.iter().map(|log| Tag::String((*log).into()));
    let mut data = Compound::from([
        ("DataVersion".into(), Tag::Int(DATA_VERSION)),
        ("Pieces".into(), Tag::List(pieces.collect())),
        ("Straw".into(), Tag::Int(kiln.straw as i32)),
        ("Logs".into(), Tag::List(logs.collect())),
    ]);
    if let Some(lit_at) = kiln.lit_at {
        data.insert("LitAt".into(), Tag::Long(lit_at));
    }
    data
}

/// Le o forno salvo. O que for desconhecido ou passar do limite fica de fora.
fn decode(data: &Compound) -> PitKiln {
    let list = |name: &str| match data.get(&name.into()) {
        Some(Tag::List(saved)) => saved.as_slice(),
        _ => &[],
    };
    let piece = |tag: &Tag| {
        let Tag::Compound(saved) = tag else { return None };
        let Some(Tag::String(item)) = saved.get(&"Item".into()) else { return None };
        let item = item.to_string_lossy();
        let ceramic = CERAMICS.iter().find(|c| item == c.raw || item == c.fired)?;
        let heat = pottery::decode_heat(saved);
        Some(Piece { ceramic, fired: item == ceramic.fired, heat })
    };
    let log = |tag: &Tag| match tag {
        Tag::String(item) => pit_kiln::log_by_item(&item.to_string_lossy()),
        _ => None,
    };
    PitKiln {
        pieces: list("Pieces").iter().filter_map(piece).take(PIECES).collect(),
        straw: usize::try_from(pottery::int(data, "Straw")).unwrap_or(0).min(STRAW),
        logs: list("Logs").iter().filter_map(log).take(LOGS).collect(),
        lit_at: match data.get(&"LitAt".into()) {
            Some(Tag::Long(tick)) => Some(*tick),
            _ => None,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::item_heat::ItemHeat;

    #[test]
    fn saved_kiln_survives_a_round_trip() {
        let mut kiln = PitKiln::default();
        kiln.add_piece(Piece::raw(&CERAMICS[0]));
        kiln.add_piece(Piece::raw(&CERAMICS[1]));
        kiln.pieces[1].fired = true;
        kiln.pieces[1].heat = ItemHeat { temperature: 1_400_000_000, measured_at: 77 };
        while kiln.add_straw() {}
        while kiln.add_log("minecraft:birch_log") {}
        assert_eq!(decode(&encode(&kiln)), kiln);
        kiln.light(-3);
        assert_eq!(decode(&encode(&kiln)), kiln);
    }

    #[test]
    fn damaged_data_never_creates_items() {
        assert_eq!(decode(&Compound::new()), PitKiln::default());
        let strange = Compound::from([("Item".into(), Tag::String("minecraft:diamond".into()))]);
        let data = Compound::from([
            ("Pieces".into(), Tag::List(vec![Tag::Compound(strange), Tag::Int(1)])),
            ("Straw".into(), Tag::Int(-4)),
            ("Logs".into(), Tag::List(vec![Tag::String("minecraft:oak_log".into()); 99])),
        ]);
        let kiln = decode(&data);
        assert_eq!((kiln.pieces.len(), kiln.straw, kiln.logs.len()), (0, 0, LOGS));
    }
}
