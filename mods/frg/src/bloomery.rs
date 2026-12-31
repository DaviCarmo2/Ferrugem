// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! A forja de lupas no mundo: o portao, a coluna que derrete e o bloco de lupas.
//!
//! O portao guarda a carga e o fogo. A coluna so mostra a carga, e some sem ele.

use mod_api::{
    BlockEntityPart, BlockEntityTickEvent, BlockEntityTickReply, BlockEntityTicksEvent, BlockKey,
    BlockMetadata, BlockPart, BlockState, Compound, Hand, Host, HostBlockStates, InteractionResult,
    ItemKey, ItemStack, LevelHost, LevelRandomHost, LevelRef, LevelTicksHost,
    OnDestroyedByPlayerEvent, PreRemoveSideEffectsEvent, Registrar, ServerHost, SoundSource,
    StateForPlacementEvent, Tag, Text, UpdateShapeEvent, UseItemOnEvent, UseWithoutItemEvent,
};

use crate::blocks::Blocks;
use crate::chimney::{LAYERS, scorch, show_column, swallow};
use crate::hearth::LIT;
use crate::ignition::{Flame, Ignition};
use crate::metal;
use crate::player::{say, wear};
use crate::pottery::{decode_heat, encode_heat, int, number};
use crate::sim::bloomery::{
    Bloomery, CHECK_TICKS, Cell, DURATION, Gate, Input, MAX_LEVELS, PER_LEVEL, bloom_layers, input,
    inputs,
};
use crate::sim::casting::{RAW_BLOOM, piece};
use crate::sim::item_heat::{ItemHeat, MICRO_DEGREE};
use crate::world::{block_at, load, place, place_with, show, store};

const NAME: &str = "bloomery";
const BLOOM: &str = "bloom";
/// Blocos que servem de parede.
const INSULATION: &str = "frg:bloomery_insulation";
const FACING: &str = "facing";
const OPEN: &str = "open";
/// De quantos em quantos ticks a coluna acesa fere quem pisa nela: a folga entre dois danos.
const HURT_TICKS: i64 = 10;

const SIDES: [(&str, [i32; 3]); 4] =
    [("south", [0, 0, 1]), ("west", [-1, 0, 0]), ("north", [0, 0, -1]), ("east", [1, 0, 0])];

pub fn register(registrar: &mut dyn Registrar, blocks: Blocks, ignition: Ignition) {
    let known = inputs().map(|input| (registrar.item_key(input.item), input)).collect();
    let gate = Portal { blocks, ignition, known };
    let kind = registrar.block_entity_type(NAME).blocks(&[NAME]).build();
    registrar.block_entity_part(&kind, gate).expect("tipo de block entity proprio");
    let item = registrar.item_key(RAW_BLOOM);
    let kind = registrar.block_entity_type(BLOOM).blocks(&[BLOOM]).build();
    let heap = Heap { blocks, item };
    registrar.block_entity_part(&kind, heap).expect("tipo de block entity proprio");
}

fn cell(blocks: &Blocks, block: BlockKey, is_wall: impl FnOnce() -> Option<bool>) -> Option<Cell> {
    if [blocks.air, blocks.cave_air, blocks.molten].contains(&block) {
        return Some(Cell::Hollow);
    }
    if block == blocks.bloom {
        return Some(Cell::Bloom);
    }
    Some(if is_wall()? { Cell::Wall } else { Cell::Other })
}

/// Le o mundo para a simulacao, do lado do servidor.
fn seen<'a>(
    host: &'a dyn Host,
    blocks: &'a Blocks,
    level: LevelRef,
) -> impl Fn([i32; 3]) -> Option<Cell> + 'a {
    move |pos| {
        let block = block_at(host, level, pos)?;
        cell(blocks, block, || host.block_in_tag(block, INSULATION))
    }
}

/// O mesmo, de dentro de um evento de bloco.
fn seen_from<'a>(
    level: &'a dyn LevelHost,
    blocks: &'a Blocks,
) -> impl Fn([i32; 3]) -> Option<Cell> + 'a {
    move |pos| {
        let block = level.block_state(pos)?.block();
        cell(blocks, block, || level.block_in_tag(block, INSULATION))
    }
}

/// O portao em `pos`, se `state` tem a frente de um.
fn gate_of(states: &dyn BlockMetadata, state: BlockState, pos: [i32; 3]) -> Option<Gate> {
    let facing = state.property(states, FACING).ok()??;
    let (_, out) = SIDES.into_iter().find(|(name, _)| *name == facing)?;
    Some(Gate { pos, out })
}

fn beside([x, y, z]: [i32; 3], [dx, dy, dz]: [i32; 3]) -> [i32; 3] {
    [x + dx, y + dy, z + dz]
}

/// O portao encostado em `pos` que tem ali o miolo.
fn gate_around(
    states: &dyn BlockMetadata,
    blocks: &Blocks,
    pos: [i32; 3],
    state_at: impl Fn([i32; 3]) -> Option<BlockState>,
) -> Option<Gate> {
    SIDES.into_iter().find_map(|(_, step)| {
        let side = beside(pos, step);
        let state = state_at(side).filter(|state| state.block() == blocks.bloomery)?;
        gate_of(states, state, side).filter(|gate| gate.core() == pos)
    })
}

/// Se ha um portao com o miolo em `pos`.
pub fn has_gate(level: &dyn LevelHost, blocks: &Blocks, pos: [i32; 3]) -> bool {
    gate_around(&level.block_states(), blocks, pos, |side| level.block_state(side)).is_some()
}

/// Larga `stack` no portao, com um empurrao para fora: o que quica para dentro a forja engole.
fn drop_at(host: &mut dyn ServerHost, level: LevelRef, gate: Gate, stack: ItemStack) {
    const PICKUP_DELAY: u32 = 10;
    const PUSH: f64 = 0.1;
    let [x, y, z] = gate.pos.map(f64::from);
    let motion = gate.out.map(|step| f64::from(step) * PUSH);
    let (x, y, z) = (x + 0.5, y + 0.25, z + 0.5);
    let _ = level.spawn_item_with_motion(host, x, y, z, stack, motion, PICKUP_DELAY);
}

fn show_load(
    host: &mut dyn ServerHost,
    blocks: &Blocks,
    level: LevelRef,
    core: [i32; 3],
    bloomery: &Bloomery,
) {
    show_column(host, blocks, level, core, &bloomery.column(), bloomery.lit_at.is_some());
}

pub fn light(host: &mut dyn ServerHost, blocks: &Blocks, level: LevelRef, pos: [i32; 3]) -> Flame {
    const EMPTY: Flame = Flame::Refused("frg.bloomery.no_iron");
    let Some(mut bloomery) = load(host, level, pos).map(|data| decode(&data)) else { return EMPTY };
    let gate =
        level.block_state(host, pos).and_then(|state| gate_of(&host.block_states(), state, pos));
    let (Some(gate), Some(now)) = (gate, level.game_time(host)) else { return EMPTY };
    if bloomery.lit_at.is_some() {
        return Flame::Burning;
    }
    if !bloomery.light(now) || !store(host, level, pos, encode(&bloomery)) {
        return EMPTY;
    }
    show(host, level, pos, OPEN, "false");
    show(host, level, pos, LIT, "true");
    show_load(host, blocks, level, gate.core(), &bloomery);
    Flame::Lit
}

/// Quanto falta, em minutos e segundos.
fn clock(ticks: i64) -> String {
    let seconds = (ticks + 19) / 20;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// O que ha dentro e o que vai sair.
fn status(bloomery: &Bloomery, levels: i32, blooms: i32, now: i64) -> Text {
    let of = |name, values: Vec<Text>| Text::translate(name, values);
    if let Some(left) = bloomery.remaining(now) {
        let values = vec![number(bloomery.yields()), Text::literal(clock(left))];
        return of("frg.bloomery.burning", values);
    }
    if blooms > 0 {
        return of("frg.bloomery.blooms", vec![number(blooms)]);
    }
    if levels == 0 {
        return of("frg.bloomery.not_formed", vec![]);
    }
    let values = [
        bloomery.count(),
        levels * PER_LEVEL,
        bloomery.iron(),
        bloomery.charcoal(),
        bloomery.yields(),
    ];
    of("frg.bloomery.load", values.map(number).to_vec())
}

struct Portal {
    blocks: Blocks,
    ignition: Ignition,
    /// O que a forja aceita.
    known: Vec<(ItemKey, Input)>,
}

impl Portal {
    fn input(&self, item: ItemKey) -> Option<Input> {
        self.known.iter().find(|(key, _)| *key == item).map(|(_, input)| *input)
    }

    fn stack(&self, (input, count): (Input, i32)) -> Option<ItemStack> {
        let (key, _) = self.known.iter().find(|(_, known)| *known == input)?;
        ItemStack::new(*key, u32::try_from(count).ok()?)
    }

    fn tell(&self, host: &mut dyn ServerHost, player: u128, pos: [i32; 3]) -> Option<()> {
        let player = host.player(player)?;
        let level = player.level(host)?;
        let gate = gate_of(&host.block_states(), level.block_state(host, pos)?, pos)?;
        let bloomery = decode(&load(host, level, pos)?);
        let levels = gate.levels(seen(host, &self.blocks, level))?;
        let blooms = Some(gate.core())
            .filter(|core| block_at(host, level, *core) == Some(self.blocks.bloom))
            .and_then(|core| load(host, level, core))
            .map_or(0, |data| Blooms::decode(&data).count);
        let line = status(&bloomery, levels, blooms, level.game_time(host)?);
        say(host, player, line);
        Some(())
    }

    /// Puxa o que caiu na chamine, ate encher.
    fn draw_in(
        &self,
        host: &mut dyn ServerHost,
        level: LevelRef,
        core: [i32; 3],
        levels: i32,
        bloomery: &mut Bloomery,
    ) {
        let part = |_: &dyn Host, stack: &ItemStack| self.input(stack.item());
        let entered = swallow(host, level, core, levels + 1, part, |heaps| {
            bloomery.wanted(heaps, levels * PER_LEVEL)
        });
        for (input, count) in entered {
            bloomery.add(input, count);
        }
    }

    /// Fim da queima: no lugar da coluna fica o bloco de lupas, quente desde o tick em que a
    /// queima acabou, mesmo que a regiao tenha carregado depois.
    fn finish(
        &self,
        host: &mut dyn ServerHost,
        level: LevelRef,
        core: [i32; 3],
        bloomery: &mut Bloomery,
    ) {
        let measured_at = bloomery.lit_at.unwrap_or(0) + DURATION;
        let count = bloomery.finish();
        show_load(host, &self.blocks, level, core, bloomery);
        if count == 0 {
            return;
        }
        let melts = piece(RAW_BLOOM).map_or(0, |piece| piece.metal.melting_point());
        let heat = ItemHeat { temperature: melts - MICRO_DEGREE, measured_at };
        let blooms = Blooms { count, whole: count, heat };
        place_with(host, level, core, self.blocks.bloom, &[(LAYERS, &blooms.layers().to_string())]);
        store(host, level, core, blooms.encode());
    }
}

#[mod_api::horizon_part]
impl BlockPart for Portal {
    /// Fica de frente para quem o poe, no lado mais perto do olhar em que as paredes o seguram.
    fn state_for_placement(
        &self,
        level: &dyn LevelHost,
        event: &mut StateForPlacementEvent<'_>,
    ) -> Option<Option<BlockState>> {
        let at = event.context.pos;
        let pos = [at.x, at.y, at.z];
        let states = level.block_states();
        for (name, out) in facings(event.context.yaw) {
            if (Gate { pos, out }).stands(seen_from(level, &self.blocks))? {
                return Some(event.state.with(&states, FACING, name).ok());
            }
        }
        Some(None)
    }

    /// Sem uma das paredes, o jogo quebra o portao e devolve o item. A carga cai junto, por
    /// `pre_remove_side_effects`.
    fn update_shape(
        &self,
        level: &mut dyn LevelTicksHost,
        event: &mut UpdateShapeEvent,
    ) -> Option<BlockState> {
        let level: &dyn LevelHost = &*level;
        let states = level.block_states();
        let gate = gate_of(&states, event.state, [event.pos.x, event.pos.y, event.pos.z])?;
        if gate.stands(seen_from(level, &self.blocks)) == Some(false) {
            return BlockState::of(&states, self.blocks.air, &[]).ok();
        }
        Some(event.state)
    }

    fn use_item_on(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseItemOnEvent<'_>,
    ) -> Option<InteractionResult> {
        let Some(lit) = self.ignition.strike(host, event.click) else {
            return Some(InteractionResult::TryWithEmptyHand);
        };
        if lit {
            self.tell(host, event.click.player, event.click.pos);
        }
        Some(InteractionResult::SuccessServer)
    }

    /// Abre e fecha, com qualquer coisa na mao. Acesa, so conta quanto falta.
    fn use_without_item(
        &self,
        host: &mut dyn ServerHost,
        event: &mut UseWithoutItemEvent<'_>,
    ) -> Option<InteractionResult> {
        let pos = event.click.pos;
        let level = host.player(event.click.player)?.level(host)?;
        let is = |host: &dyn Host, name| {
            let state = level.block_state(host, pos)?;
            Some(state.property(&host.block_states(), name).ok()?? == "true")
        };
        if !is(host, LIT)? {
            let (value, sound) = if is(host, OPEN)? {
                ("false", "minecraft:block.fence_gate.close")
            } else {
                ("true", "minecraft:block.fence_gate.open")
            };
            show(host, level, pos, OPEN, value);
            let at = pos.map(|axis| f64::from(axis) + 0.5);
            let _ = level.play_sound(host, sound, at, SoundSource::Blocks, 1.0, 1.0);
        }
        self.tell(host, event.click.player, pos);
        Some(InteractionResult::SuccessServer)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Portal {
    fn block_entity_ticks(&self, _: &dyn Host, event: &mut BlockEntityTicksEvent<'_>) {
        event.ticks = true;
    }

    fn block_entity_tick(&self, host: &mut dyn ServerHost, event: &mut BlockEntityTickEvent<'_>) {
        *event.reply = BlockEntityTickReply::Unchanged;
        let pos = event.pos;
        let Some(level) = host.level(host.dimension()) else { return };
        let Some(now) = level.game_time(host).filter(|now| now % HURT_TICKS == 0) else { return };
        let gate = level
            .block_state(host, pos)
            .and_then(|state| gate_of(&host.block_states(), state, pos));
        let Some(gate) = gate else { return };
        let mut bloomery = decode(&event.entity.nbt);
        if bloomery.lit_at.is_some() {
            scorch(host, level, gate.core(), &bloomery.column());
        }
        if now % CHECK_TICKS != 0 {
            return;
        }
        let Some(levels) = gate.levels(seen(host, &self.blocks, level)) else { return };
        let before = bloomery.clone();
        if bloomery.remaining(now) == Some(0) {
            self.finish(host, level, gate.core(), &mut bloomery);
        }
        for fallen in bloomery.spill(levels * PER_LEVEL) {
            if let Some(stack) = self.stack(fallen) {
                drop_at(host, level, gate, stack);
            }
        }
        // Com lupas no miolo, uma coluna nova as apagaria.
        if bloomery.lit_at.is_none()
            && levels > 0
            && block_at(host, level, gate.core()) != Some(self.blocks.bloom)
        {
            self.draw_in(host, level, gate.core(), levels, &mut bloomery);
        }
        // Refeita a cada conferida, para voltar se algo a apagou.
        show_load(host, &self.blocks, level, gate.core(), &bloomery);
        if bloomery == before {
            return;
        }
        if before.lit_at.is_some() && bloomery.lit_at.is_none() {
            show(host, level, pos, LIT, "false");
        }
        event.entity.nbt = encode(&bloomery);
        *event.reply = BlockEntityTickReply::Changed;
    }

    /// Mesmo acesa, a carga volta inteira.
    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        let bloomery = decode(&event.entity.nbt);
        event.drops.extend(bloomery.load.into_iter().filter_map(|part| self.stack(part)));
    }
}

/// As frentes possiveis para quem olha em `yaw`, da melhor para a pior: a frente e o contrario do
/// olhar. Sul e zero, e o angulo cresce para o oeste.
fn facings(yaw: f32) -> [(&'static str, [i32; 3]); 2] {
    let (sin, cos) = yaw.to_radians().sin_cos();
    let along = if cos > 0.0 { SIDES[2] } else { SIDES[0] };
    let across = if sin > 0.0 { SIDES[3] } else { SIDES[1] };
    if cos.abs() >= sin.abs() { [along, across] } else { [across, along] }
}

/// As lupas que esperam a picareta.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Blooms {
    count: i32,
    /// Quantas nasceram.
    whole: i32,
    heat: ItemHeat,
}

impl Blooms {
    fn layers(self) -> i32 {
        bloom_layers(self.count, self.whole)
    }

    fn encode(self) -> Compound {
        let mut data = encode_heat(self.heat);
        data.insert("Count".into(), Tag::Int(self.count));
        data.insert("Whole".into(), Tag::Int(self.whole));
        data
    }

    fn decode(data: &Compound) -> Self {
        const MOST: i32 = MAX_LEVELS * PER_LEVEL;
        let count = int(data, "Count").clamp(0, MOST);
        Self { count, whole: int(data, "Whole").clamp(count, MOST), heat: decode_heat(data) }
    }
}

struct Heap {
    blocks: Blocks,
    item: ItemKey,
}

impl Heap {
    fn stack(&self, blooms: Blooms, count: i32) -> Option<ItemStack> {
        let mut stack = ItemStack::new(self.item, u32::try_from(count).ok()?)?;
        metal::set_heat(&mut stack, blooms.heat);
        Some(stack)
    }
}

#[mod_api::horizon_part]
impl BlockPart for Heap {
    /// Cada quebra tira uma lupa, que cai no portao, e o bloco fica ate a ultima.
    fn on_destroyed_by_player(
        &self,
        host: &mut dyn ServerHost,
        event: &mut OnDestroyedByPlayerEvent<'_>,
    ) -> Option<bool> {
        let pos = event.pos;
        let player = host.player(event.player)?;
        if player.has_infinite_materials(host) == Some(true) {
            return None;
        }
        let level = player.level(host)?;
        let mut blooms = Blooms::decode(&load(host, level, pos)?);
        let one = self.stack(blooms, 1).filter(|_| blooms.count > 0)?;
        blooms.count -= 1;
        if !store(host, level, pos, blooms.encode()) {
            return None;
        }
        let gate = gate_around(&host.block_states(), &self.blocks, pos, |side| {
            level.block_state(host, side)
        });
        if blooms.count == 0 {
            place(host, level, pos, self.blocks.air);
        } else {
            show(host, level, pos, LAYERS, &blooms.layers().to_string());
            // Com o bloco de pe, o jogo nao gasta a ferramenta sozinho.
            wear(host, player, Hand::Main);
        }
        match gate {
            Some(gate) => drop_at(host, level, gate, one),
            None => _ = level.pop_resource(host, pos, one),
        }
        Some(blooms.count == 0)
    }
}

#[mod_api::horizon_part]
impl BlockEntityPart for Heap {
    fn pre_remove_side_effects(
        &self,
        _: &mut dyn LevelRandomHost,
        event: &mut PreRemoveSideEffectsEvent<'_>,
    ) {
        let blooms = Blooms::decode(&event.entity.nbt);
        event.drops.extend(self.stack(blooms, blooms.count));
    }
}

const DATA_VERSION: i32 = 1;

fn encode(bloomery: &Bloomery) -> Compound {
    let load = bloomery.load.iter().map(|(input, count)| {
        Tag::Compound(Compound::from([
            ("Item".into(), Tag::String(input.item.into())),
            ("Count".into(), Tag::Int(*count)),
        ]))
    });
    let mut data = Compound::from([
        ("DataVersion".into(), Tag::Int(DATA_VERSION)),
        ("Load".into(), Tag::List(load.collect())),
    ]);
    if let Some(lit_at) = bloomery.lit_at {
        data.insert("LitAt".into(), Tag::Long(lit_at));
    }
    data
}

/// Le a carga salva. O que for desconhecido ou passar do limite fica de fora.
fn decode(data: &Compound) -> Bloomery {
    let mut bloomery = Bloomery::default();
    if let Some(Tag::List(saved)) = data.get(&"Load".into()) {
        for part in saved.iter() {
            let Tag::Compound(part) = part else { continue };
            let Some(Tag::String(item)) = part.get(&"Item".into()) else { continue };
            let Some(known) = input(&item.to_string_lossy()) else { continue };
            let room = MAX_LEVELS * PER_LEVEL - bloomery.count();
            bloomery.add(known, int(part, "Count").min(room));
        }
    }
    if let Some(Tag::Long(tick)) = data.get(&"LitAt".into())
        && !bloomery.load.is_empty()
    {
        bloomery.lit_at = Some(*tick);
    }
    bloomery
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::bloomery::CHARCOAL;

    fn loaded() -> Bloomery {
        let mut bloomery = Bloomery::default();
        for (item, count) in [("frg:small_hematite", 9), (CHARCOAL, 1), ("frg:small_hematite", 2)] {
            bloomery.add(input(item).unwrap(), count);
        }
        bloomery
    }

    #[test]
    fn a_saved_bloomery_comes_back_the_same() {
        let mut bloomery = loaded();
        assert_eq!(decode(&encode(&bloomery)), bloomery);
        assert!(bloomery.light(77));
        assert_eq!(decode(&encode(&bloomery)), bloomery);
        let blooms = Blooms {
            count: 3,
            whole: 4,
            heat: ItemHeat { temperature: 1_534 * MICRO_DEGREE, measured_at: 9 },
        };
        assert_eq!(Blooms::decode(&blooms.encode()), blooms);
    }

    #[test]
    fn damaged_data_never_makes_iron() {
        let part = |item: &str, count| {
            Tag::Compound(Compound::from([
                ("Item".into(), Tag::String(item.into())),
                ("Count".into(), Tag::Int(count)),
            ]))
        };
        let of = |parts| {
            Compound::from([("Load".into(), Tag::List(parts)), ("LitAt".into(), Tag::Long(5))])
        };
        let nothing = of(vec![Tag::Int(3), part("minecraft:dirt", 4), part(CHARCOAL, -4)]);
        assert_eq!(decode(&nothing), Bloomery::default());
        let flooded = of(vec![part("minecraft:iron_ingot", i32::MAX), part(CHARCOAL, 9)]);
        assert_eq!((decode(&flooded).count(), decode(&flooded).yields()), (48, 0));
        let broken =
            Compound::from([("Count".into(), Tag::Int(900)), ("Whole".into(), Tag::Int(-1))]);
        let blooms = Blooms::decode(&broken);
        assert_eq!((blooms.count, blooms.whole, blooms.layers()), (48, 48, 8));
        assert_eq!(Blooms::decode(&Compound::new()), Blooms::default());
    }

    #[test]
    fn the_gate_faces_whoever_places_it() {
        for (yaw, first, second) in [
            (0.0, "north", "west"),
            (30.0, "north", "east"),
            (60.0, "east", "north"),
            (90.0, "east", "south"),
            (180.0, "south", "west"),
            (-90.0, "west", "south"),
            (-30.0, "north", "west"),
            (750.0, "north", "east"),
        ] {
            let names = facings(yaw).map(|(name, _)| name);
            assert_eq!(names[0], first, "{yaw}");
            if yaw % 90.0 != 0.0 {
                assert_eq!(names[1], second, "{yaw}");
            }
        }
    }

    #[test]
    fn the_message_says_what_matters_now() {
        let key = |text: Text| format!("{text:?}");
        let mut bloomery = loaded();
        assert!(key(status(&bloomery, 1, 0, 0)).contains("frg.bloomery.load"));
        assert!(key(status(&bloomery, 0, 0, 0)).contains("frg.bloomery.not_formed"));
        assert!(key(status(&Bloomery::default(), 1, 2, 0)).contains("frg.bloomery.blooms"));
        assert!(bloomery.light(100));
        assert!(key(status(&bloomery, 1, 0, 100)).contains("12:30"));
        assert_eq!([0, 1, 20, 1_200, 1_201].map(clock), ["0:00", "0:01", "0:01", "1:00", "1:01"]);
    }
}
