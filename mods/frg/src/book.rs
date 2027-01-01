// SPDX-License-Identifier: LGPL-3.0-only

//! O livro de receitas: cada coisa do mod, como se faz e para que serve. A lista vem de `ways.rs`,
//! que le as mesmas tabelas que as maquinas, e das receitas de bancada que o jogo carregou.
//!
//! Abre com a tecla do livro no mundo, ou sobre um item em qualquer inventario. So existe na tela
//! do jogador: nao manda nada ao servidor.

use std::collections::{BTreeSet, HashMap};
use std::sync::{Mutex, MutexGuard, PoisonError};

use mod_api::{
    ClientHost, DrawContext, Flow, ItemKey, KeyConflictContext, KeyRegistration, Recipe, Registrar,
    ScreenWidget, Text,
};

use crate::panel::line;
use crate::ways::{self, Note, Part, Way};

const MOD: &str = "frg";
/// O botao do livro no inventario.
pub const BUTTON: &str = "book";
const HOW: &str = "recipes";
const USES: &str = "uses";
/// Telas com um campo de texto sempre pronto: nelas R e so a letra.
const WRITTEN: [&str; 2] = ["creative", "minecraft:anvil"];
/// Quem ja mostra receitas com as mesmas teclas em cima de um item.
const VIEWERS: [&str; 2] = ["jei_horizon", "jei_hzn"];
const BENCH: &str = "minecraft:crafting_table";

const SLOT: f32 = 18.0;
const COLUMNS: usize = 7;
const PAD: f32 = 7.0;
const LINE: f32 = 10.0;
const SEARCH: f32 = 14.0;
const HEAD: f32 = 34.0;
const GAP: f32 = 4.0;
/// Largura da seta entre o que entra e o que sai.
const ARROW: f32 = 20.0;
/// O que o livro ocupa quando a janela deixa.
const FULL: [f32; 2] = [392.0, 230.0];

const PAPER: u32 = 0xFFC6_C6C6;
const LIGHT: u32 = 0xFFFF_FFFF;
const DARK: u32 = 0xFF55_5555;
const EDGE: u32 = 0xFF10_1010;
const INK: u32 = 0xFF3A_3A3A;
const FAINT: u32 = 0xFF6A_6A6A;
const WHITE: u32 = 0xFFFF_FFFF;
const CARD: u32 = 0xFFB4_B4B4;
const HOLE: u32 = 0xFF8B_8B8B;
/// Embaixo do que a receita pede e nao gasta.
const TOOL: u32 = 0xFF9F_AE94;
const HOVER: u32 = 0x60FF_FFFF;
const SHADE: u32 = 0x9010_1010;

/// O que so este mod chama por um nome proprio: o icone dele. O nome e a explicacao ficam nos
/// textos, em `frg.book.<nome>` e `frg.book.<nome>.text`.
const PLACES: [(&str, &str); 21] = [
    ("any:fire", "frg:firestarter"),
    ("any:knapping", "frg:loose_rock"),
    ("any:by_hand", "minecraft:stripped_oak_log"),
    ("any:log_pile", "minecraft:charcoal"),
    ("any:pit_kiln", "frg:straw"),
    ("any:melter", "frg:ceramic_vessel"),
    ("any:alloy", "frg:crucible"),
    ("any:mold", "frg:ceramic_ingot_mold"),
    ("any:forge", "minecraft:charcoal"),
    ("any:blown_forge", "frg:bellows"),
    ("any:press", "frg:vacuum_chamber"),
    ("any:arm", "frg:deployer"),
    ("any:water", "minecraft:water_bucket"),
    ("any:steam", "frg:steam_boiler"),
    ("any:electricity", "frg:steam_turbine"),
    ("any:medium_voltage", "frg:lv_transformer"),
    ("any:vein", "frg:native_copper_ore"),
    ("any:ground", "minecraft:grass_block"),
    ("any:pickaxe", "frg:copper_pickaxe"),
    ("any:tuyere", "frg:copper_tuyere"),
    ("any:tier", "frg:copper_anvil"),
];
/// A bigorna mais simples de cada nivel.
const ANVILS: [&str; 7] = [
    "frg:stone_hammer",
    "frg:copper_anvil",
    "frg:bronze_anvil",
    "frg:wrought_iron_anvil",
    "frg:steel_anvil",
    "frg:black_steel_anvil",
    "frg:red_steel_anvil",
];

pub fn register(registrar: &mut dyn Registrar) {
    for (id, key, context) in [
        (HOW, "key.keyboard.r", KeyConflictContext::Universal),
        (USES, "key.keyboard.u", KeyConflictContext::Gui),
    ] {
        let label = format!("key.frg.{id}");
        registrar
            .register_key_mapping(KeyRegistration::new(id, key).label(&label).context(context));
    }
}

/// O desenho de uma entrada.
#[derive(Clone, Debug)]
enum Face {
    Item(ItemKey),
    Fluid(String),
    /// Metal derretido: o lingote dele, tingido de quente.
    Metal(Option<ItemKey>),
}

#[derive(Debug)]
struct Entry {
    id: String,
    name: String,
    /// O nome sem acento nem maiuscula, para a busca.
    plain: String,
    face: Face,
    /// Aparece na lista: o que uma receita chama pelo nome. O que so cabe em uma etiqueta, nao.
    listed: bool,
}

/// Um nome que so este mod usa, e nao um item, um liquido ou um metal.
fn is_place(id: &str) -> bool {
    id.starts_with("any:") || id.starts_with("anvil:")
}

/// Uma receita pronta para desenhar: cada parte ja aponta a entrada dela.
#[derive(Debug)]
struct Page {
    place: usize,
    needs: Vec<(usize, Part)>,
    gives: (usize, Part),
    notes: Vec<Note>,
    /// Na bancada, com forma: a largura da grade e a parte de cada celula.
    grid: Option<(usize, Vec<Option<usize>>)>,
    /// Quem mais serve em cada parte, quando ela e uma etiqueta.
    others: Vec<Vec<usize>>,
}

#[derive(Default, Debug)]
struct Index {
    entries: Vec<Entry>,
    by_id: HashMap<String, usize>,
    pages: Vec<Page>,
}

/// Tira acento e maiuscula: quem busca "aco" acha "Aço".
fn plain(text: &str) -> String {
    let bare = |letter: char| match letter {
        'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'í' | 'ì' | 'î' | 'ï' => 'i',
        'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
        'ú' | 'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        'ñ' => 'n',
        other => other,
    };
    text.chars().flat_map(char::to_lowercase).map(bare).collect()
}

/// A primeira letra maiuscula: o nome dos metais vem em minuscula, para o meio das frases.
fn capital(text: &str) -> String {
    let mut letters = text.chars();
    letters.next().map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
}

fn icon_of(place: &str) -> Option<&'static str> {
    if let Some(tier) = place.strip_prefix("anvil:") {
        return ANVILS.get(tier.parse::<usize>().ok()?).copied();
    }
    PLACES.iter().find(|(name, _)| *name == place).map(|(_, icon)| *icon)
}

/// O texto de um lugar: `any:forge` e `frg.book.forge`.
fn place_key(place: &str) -> String {
    format!("frg.book.{}", place.trim_start_matches("any:"))
}

impl Index {
    fn build(host: &dyn ClientHost) -> Self {
        let keys: HashMap<String, ItemKey> = host
            .item_ids()
            .into_iter()
            .filter_map(|id| Some((id.to_string(), host.item_key(&id)?)))
            .collect();
        let mut index = Self::default();
        let mut lists: HashMap<String, Vec<String>> = HashMap::new();
        for way in ways::made().into_iter().chain(ways::found()) {
            for need in way.needs.iter().filter(|need| need.item.starts_with('#')) {
                lists.entry(need.item.clone()).or_insert_with(|| {
                    let asked = host.recipe_ingredient(&format!("\"{}\"", need.item));
                    asked.ok().flatten().map_or_else(Vec::new, |found| found.order)
                });
            }
            index.add(host, &keys, way, None, &lists);
        }
        let names: HashMap<ItemKey, &String> = keys.iter().map(|(id, key)| (*key, id)).collect();
        let recipes = host.recipes_of_type("minecraft:crafting");
        let mut left: Vec<_> = Vec::new();
        for recipe in recipes.iter() {
            let Some(result) = recipe.results.first() else { continue };
            let Some(made) = names.get(&result.item()) else { continue };
            let way = Way::of(BENCH, &[], &ways::some(result.count(), made));
            if recipe.id.starts_with("frg:") {
                index.bench(host, &keys, recipe, way, &mut lists);
            } else {
                left.push((recipe, way));
            }
        }
        // Do jogo base, so as que fazem algo que o mod pede, e o que elas mesmas pedem.
        while !left.is_empty() {
            let (now, later): (Vec<_>, Vec<_>) = left.into_iter().partition(|(_, way)| {
                index.by_id.get(&way.gives.item).is_some_and(|at| index.entries[*at].listed)
            });
            if now.is_empty() {
                break;
            }
            for (recipe, way) in now {
                index.bench(host, &keys, recipe, way, &mut lists);
            }
            left = later;
        }
        index
    }

    /// Uma receita de bancada: junta os ingredientes iguais e guarda a forma.
    fn bench(
        &mut self,
        host: &dyn ClientHost,
        keys: &HashMap<String, ItemKey>,
        recipe: &Recipe,
        mut way: Way,
        lists: &mut HashMap<String, Vec<String>>,
    ) {
        let mut needs: Vec<(Vec<String>, u32)> = Vec::new();
        let mut cells = Vec::new();
        for asked in &recipe.ingredients {
            let known = needs.iter().position(|(order, _)| *order == asked.order);
            let at = known.unwrap_or_else(|| {
                needs.push((asked.order.clone(), 0));
                needs.len() - 1
            });
            needs[at].1 += 1;
            cells.push(at);
        }
        let rows: Vec<String> = recipe.json["pattern"]
            .as_array()
            .map(|rows| rows.iter().filter_map(|row| Some(row.as_str()?.to_owned())).collect())
            .unwrap_or_default();
        for (order, count) in needs {
            // Um ingrediente sem nenhum item: a receita nao se faz.
            let Some(first) = order.first().cloned() else { return };
            let list = format!("#{}", order.join("|"));
            let item = if order.len() > 1 { list.clone() } else { first };
            lists.entry(list).or_insert(order);
            way.needs.push(Part { item, count: count.into(), stays: false, share: None });
        }
        self.add(host, keys, way, grid_of(&rows, &cells), lists);
    }

    fn entry(&mut self, host: &dyn ClientHost, keys: &HashMap<String, ItemKey>, id: &str) -> usize {
        if let Some(at) = self.by_id.get(id) {
            return *at;
        }
        let named = |kinds: [&str; 2]| {
            let name = id.replace(':', ".");
            let known = kinds.map(|kind| host.translate(&format!("{kind}.{name}")));
            known.into_iter().flatten().next()
        };
        let placed = || {
            let icon = icon_of(id).and_then(|icon| keys.get(icon)).copied();
            icon.map_or(Face::Metal(None), Face::Item)
        };
        let metal = id.strip_prefix("metal:");
        let (name, face) = if let Some(metal) = metal {
            let name = line(host, &format!("frg.metal.name.{metal}"), &[]);
            let ingots = [format!("frg:{metal}_ingot"), format!("minecraft:{metal}_ingot")];
            let ingot = ingots.iter().find_map(|ingot| keys.get(ingot)).copied();
            let text = host.translate("frg.book.molten").unwrap_or_default();
            (capital(&text.replacen("%s", &name, 1)), Face::Metal(ingot))
        } else if let Some(tier) = id.strip_prefix("anvil:") {
            let tier = tier.parse().unwrap_or_default();
            (line(host, "frg.book.anvil", &[tier]), placed())
        } else if id.starts_with("any:") {
            (line(host, &place_key(id), &[]), placed())
        } else if let Some(key) = keys.get(id) {
            (named(["item", "block"]).unwrap_or_else(|| id.to_owned()), Face::Item(*key))
        } else {
            let name = named(["block", "item"]);
            (name.unwrap_or_else(|| id.to_owned()), Face::Fluid(id.to_owned()))
        };
        let plain = plain(&name);
        self.entries.push(Entry { id: id.to_owned(), name, plain, face, listed: false });
        self.by_id.insert(id.to_owned(), self.entries.len() - 1);
        self.entries.len() - 1
    }

    /// Uma entrada que uma receita chama pelo nome, e que por isso entra na lista.
    fn named(&mut self, host: &dyn ClientHost, keys: &HashMap<String, ItemKey>, id: &str) -> usize {
        let at = self.entry(host, keys, id);
        self.entries[at].listed = !is_place(id);
        at
    }

    fn add(
        &mut self,
        host: &dyn ClientHost,
        keys: &HashMap<String, ItemKey>,
        way: Way,
        grid: Option<(usize, Vec<Option<usize>>)>,
        lists: &HashMap<String, Vec<String>>,
    ) {
        let place = self.entry(host, keys, &way.place);
        let mut others = Vec::new();
        let mut needs = Vec::new();
        for need in way.needs {
            let list = lists.get(&need.item);
            let all: Vec<_> =
                list.into_iter().flatten().map(|item| self.entry(host, keys, item)).collect();
            // O lugar ja aparece no titulo.
            if need.item == way.place {
                continue;
            }
            let at = match all.first() {
                Some(first) => *first,
                None => self.named(host, keys, &need.item),
            };
            others.push(all);
            needs.push((at, need));
        }
        let gives = (self.named(host, keys, &way.gives.item), Part { stays: false, ..way.gives });
        self.pages.push(Page { place, needs, gives, notes: way.notes, grid, others });
    }

    /// As receitas que fazem `entry`, ou as que a pedem.
    fn pages_of(&self, entry: usize, uses: bool) -> Vec<usize> {
        let asks = |page: &Page| {
            page.place == entry
                || page.needs.iter().any(|(at, _)| *at == entry)
                || page.others.iter().any(|others| others.contains(&entry))
        };
        let mut found: Vec<usize> = (0..self.pages.len())
            .filter(|at| {
                let page = &self.pages[*at];
                if uses { asks(page) } else { page.gives.0 == entry }
            })
            .collect();
        // O que gasta a coisa vem antes do que so a usa de ferramenta.
        if uses {
            found.sort_by_key(|at| {
                let page = &self.pages[*at];
                !page.needs.iter().zip(&page.others).any(|((need, part), others)| {
                    !part.stays && (*need == entry || others.contains(&entry))
                })
            });
        }
        found
    }

    /// O que a lista da esquerda mostra, em ordem alfabetica.
    fn listed(&self, search: &str) -> Vec<usize> {
        let words: Vec<_> = plain(search).split_whitespace().map(str::to_owned).collect();
        let found: BTreeSet<_> = self
            .entries
            .iter()
            .enumerate()
            .filter(|(_, entry)| {
                entry.listed && words.iter().all(|word| entry.plain.contains(word))
            })
            .map(|(at, entry)| (&entry.plain, at))
            .collect();
        found.into_iter().map(|(_, at)| at).collect()
    }
}

/// A grade de uma receita com forma: a largura e que ingrediente vai em cada celula. `cells` vem
/// linha por linha, sem as vazias.
fn grid_of(rows: &[String], cells: &[usize]) -> Option<(usize, Vec<Option<usize>>)> {
    let width = rows.iter().map(|row| row.chars().count()).max()?;
    let mut left = cells.iter().copied();
    let grid = rows
        .iter()
        .flat_map(|row| {
            let row: Vec<char> = row.chars().collect();
            (0..width).map(move |at| row.get(at).is_some_and(|cell| *cell != ' '))
        })
        .map(|filled| if filled { left.next() } else { None })
        .collect();
    Some((width, grid))
}

/// Onde fica cada parte da tela, em pixels da interface.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Frame {
    panel: [f32; 4],
    search: [f32; 4],
    list: [f32; 4],
    head: [f32; 4],
    tabs: [[f32; 4]; 2],
    cards: [f32; 4],
}

impl Frame {
    fn of([width, height]: [f32; 2]) -> Self {
        let size = [FULL[0].min(width - 8.0), FULL[1].min(height - 8.0)];
        let [left, top] = [((width - size[0]) / 2.0).floor(), ((height - size[1]) / 2.0).floor()];
        let narrow = COLUMNS as f32 * SLOT;
        let rows = ((size[1] - 2.0 * PAD - SEARCH - GAP) / SLOT).floor();
        let list = [left + PAD, top + PAD + SEARCH + GAP, narrow, rows * SLOT];
        let right = left + PAD + narrow + PAD;
        let wide = left + size[0] - PAD - right;
        let half = ((wide - GAP) / 2.0).floor();
        let tab = |at: f32| [right + at * (half + GAP), top + PAD + 19.0, half, 13.0];
        let under = top + PAD + HEAD + GAP;
        Self {
            panel: [left, top, size[0], size[1]],
            search: [left + PAD, top + PAD, narrow, SEARCH],
            list,
            head: [right, top + PAD, wide, 16.0],
            tabs: [tab(0.0), tab(1.0)],
            cards: [right, under, wide, top + size[1] - PAD - under],
        }
    }

    fn rows(&self) -> usize {
        (self.list[3] / SLOT) as usize
    }
}

fn holds([left, top, width, height]: [f32; 4], [x, y]: [f32; 2]) -> bool {
    (left..left + width).contains(&x) && (top..top + height).contains(&y)
}

/// O tamanho de um grupo de `count` espacos em ate `wide` pixels, em colunas e linhas.
fn block(count: usize, wide: f32) -> [usize; 2] {
    let columns = ((wide / SLOT) as usize).clamp(1, count.max(1));
    [columns, count.div_ceil(columns)]
}

/// Quantos espacos vazios sobram para o que entra, em uma receita de largura `wide`.
fn room(wide: f32) -> f32 {
    wide - 2.0 * GAP - ARROW - SLOT
}

impl Page {
    fn size(&self, wide: f32) -> [usize; 2] {
        match &self.grid {
            Some((columns, cells)) => [*columns, cells.len().div_ceil((*columns).max(1))],
            None => block(self.needs.len(), room(wide)),
        }
    }

    /// Onde comecam os espacos: embaixo do titulo e da linha de notas, se houver.
    fn top(&self) -> f32 {
        GAP + LINE + if self.notes.is_empty() { 0.0 } else { LINE }
    }

    fn height(&self, wide: f32) -> f32 {
        let rows = self.size(wide)[1].max(1) as f32;
        self.top() + rows * SLOT + GAP
    }
}

/// O que o jogador esta vendo.
#[derive(Default)]
struct State {
    index: Index,
    /// Pedido de abrir, atendido no proximo tick, quando a API deixa trocar de tela.
    asked: Option<(Option<ItemKey>, bool)>,
    search: String,
    row: usize,
    seen: Option<usize>,
    uses: bool,
    scroll: f32,
    past: Vec<(usize, bool)>,
    /// O que se pode clicar, do ultimo quadro desenhado.
    spots: Vec<([f32; 4], Spot)>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Spot {
    /// O que e, e em uma receita quanto dela, se fica, e a parte na liga.
    Entry {
        at: usize,
        part: Option<(f64, bool, Option<[i32; 2]>)>,
    },
    Tab(bool),
}

#[derive(Default)]
pub struct Book(Mutex<State>);

impl Book {
    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn is_open(host: &dyn ClientHost) -> bool {
        host.mod_screen() == Some(MOD)
    }

    /// O botao em cima do inventario do jogador.
    pub fn button(&self, id: &str, menu: Option<&str>, rect: [f32; 4]) -> Option<ScreenWidget> {
        let is_own = id == "inventory" && menu.is_none();
        let [left, top, width, _] = rect;
        let at = [left + width - 64.0, (top - 16.0).max(0.0), 64.0, 15.0];
        is_own.then(|| ScreenWidget::button(BUTTON, Text::translate("frg.book", vec![]), at))
    }

    pub fn ask(&self) {
        self.state().asked = Some((None, false));
    }

    pub fn tick(&self, host: &mut dyn ClientHost) {
        let clicked = host.consume_click(MOD, HOW) && host.playing();
        let asked = self.state().asked.take().or(clicked.then_some((None, false)));
        let Some((item, uses)) = asked else { return };
        let index = Index::build(host);
        let found = index.entries.iter().position(|entry| {
            !is_place(&entry.id) && matches!(entry.face, Face::Item(key) if Some(key) == item)
        });
        // Um item que o mod nao faz nem usa: nao ha o que mostrar.
        if item.is_some() && found.is_none() {
            return;
        }
        let opened = host.mod_screen_open_over_menu(MOD) || {
            host.close_screen();
            host.mod_screen_open(MOD)
        };
        if !opened {
            return;
        }
        let mut state = self.state();
        let state = &mut *state;
        if item.is_some() {
            state.seen = found;
            state.uses = uses;
            state.scroll = 0.0;
            state.past.clear();
        } else {
            // A lista foi refeita: o que estava aberto e achado de novo pelo nome.
            let old = &state.index.entries;
            let again = |at: usize| index.by_id.get(&old.get(at)?.id).copied();
            state.seen = state.seen.and_then(again);
            let kept = state.past.iter().filter_map(|(at, uses)| Some((again(*at)?, *uses)));
            state.past = kept.collect();
        }
        state.index = index;
    }

    /// Uma tecla em qualquer tela. No livro ele fica com todas, menos a que fecha.
    pub fn key(&self, host: &dyn ClientHost, key: &str, modifiers: u32) -> Flow {
        if Self::is_open(host) {
            if key == "key.keyboard.escape" {
                return Flow::Continue;
            }
            let mut state = self.state();
            if key == "key.keyboard.backspace" {
                if state.search.pop().is_some() {
                    state.row = 0;
                } else {
                    state.back();
                }
            }
            return Flow::Cancel;
        }
        let is_written = host.current_screen().is_some_and(|screen| {
            WRITTEN.iter().any(|name| screen.id == *name || screen.menu.as_deref() == Some(*name))
        });
        if is_written || VIEWERS.iter().any(|viewer| host.is_loaded(viewer)) {
            return Flow::Continue;
        }
        let uses = host.key_mapping_matches(MOD, USES, key, modifiers);
        if !uses && !host.key_mapping_matches(MOD, HOW, key, modifiers) {
            return Flow::Continue;
        }
        let Some(item) = host.screen_hovered_item() else { return Flow::Continue };
        self.state().asked = Some((Some(item), uses));
        Flow::Cancel
    }

    pub fn typed(&self, host: &dyn ClientHost, letter: char) -> Flow {
        if !Self::is_open(host) {
            return Flow::Continue;
        }
        let mut state = self.state();
        if state.search.chars().count() < 24 {
            state.search.push(letter);
            state.row = 0;
        }
        Flow::Cancel
    }

    pub fn press(&self, host: &dyn ClientHost, mouse: [f32; 2], button: i32) -> Flow {
        if !Self::is_open(host) {
            return Flow::Continue;
        }
        let mut state = self.state();
        let spot = state.spots.iter().rev().find(|(rect, _)| holds(*rect, mouse));
        match (spot.map(|(_, spot)| *spot), button) {
            (Some(Spot::Tab(uses)), _) => {
                state.uses = uses;
                state.scroll = 0.0;
            }
            (Some(Spot::Entry { at, .. }), 0 | 1) => state.go(at, button == 1),
            _ => {}
        }
        Flow::Cancel
    }

    pub fn wheel(&self, host: &dyn ClientHost, mouse: [f32; 2], size: [f32; 2], by: f32) -> Flow {
        if !Self::is_open(host) {
            return Flow::Continue;
        }
        let frame = Frame::of(size);
        let mut state = self.state();
        if mouse[0] < frame.cards[0] {
            let rows = state.index.listed(&state.search).len().div_ceil(COLUMNS);
            let last = rows.saturating_sub(frame.rows());
            let row = state.row as f32 - by.signum();
            state.row = (row.max(0.0) as usize).min(last);
        } else {
            let last = (state.tall(frame.cards[2]) - frame.cards[3]).max(0.0);
            state.scroll = (state.scroll - by.signum() * 24.0).clamp(0.0, last);
        }
        Flow::Cancel
    }

    pub fn draw(&self, host: &dyn ClientHost, draw: &mut dyn DrawContext, mouse: [f32; 2]) {
        if Self::is_open(host) {
            self.state().draw(host, draw, mouse);
        }
    }
}

impl State {
    fn go(&mut self, at: usize, uses: bool) {
        if let Some(seen) = self.seen.filter(|seen| *seen != at || self.uses != uses) {
            self.past.push((seen, self.uses));
        }
        self.seen = Some(at);
        self.uses = uses;
        self.scroll = 0.0;
    }

    fn back(&mut self) {
        if let Some((at, uses)) = self.past.pop() {
            self.seen = Some(at);
            self.uses = uses;
            self.scroll = 0.0;
        }
    }

    fn pages(&self) -> Vec<usize> {
        self.seen.map_or_else(Vec::new, |at| self.index.pages_of(at, self.uses))
    }

    fn tall(&self, wide: f32) -> f32 {
        self.pages().iter().map(|at| self.index.pages[*at].height(wide) + GAP).sum()
    }

    fn draw(&mut self, host: &dyn ClientHost, draw: &mut dyn DrawContext, mouse: [f32; 2]) {
        let size = draw.size();
        let frame = Frame::of(size);
        self.spots.clear();
        draw.fill([0.0, 0.0, size[0], size[1]], SHADE);
        raised(draw, frame.panel);
        self.draw_list(host, draw, &frame);
        match self.seen {
            Some(at) if at < self.index.entries.len() => self.draw_pages(host, draw, &frame, at),
            _ => {
                let [left, top, wide, _] = frame.head;
                wrap(host, draw, "frg.book.help", [left, top], wide);
            }
        }
        let over = self.spots.iter().rev().find(|(rect, _)| holds(*rect, mouse)).copied();
        if let Some((rect, Spot::Entry { at, part })) = over {
            draw.fill([rect[0] + 1.0, rect[1] + 1.0, rect[2] - 2.0, rect[3] - 2.0], HOVER);
            let entry = &self.index.entries[at];
            let mut lines = vec![Text::literal(entry.name.clone())];
            let is_item = matches!(entry.face, Face::Item(_));
            match part {
                Some((_, true, _)) => lines.push(Text::translate("frg.book.stays", vec![])),
                Some((_, _, Some(share))) => {
                    lines.push(Text::literal(line(host, "frg.book.share", &share)));
                }
                Some((count, ..)) if !is_item && count > 1.0 => {
                    lines.push(Text::literal(format!("{} mB", short(count))));
                }
                _ => {}
            }
            let _ = draw.gui_tooltip(&lines, mouse);
        }
    }

    fn draw_list(&mut self, host: &dyn ClientHost, draw: &mut dyn DrawContext, frame: &Frame) {
        sunk(draw, frame.search, 0xFF00_0000);
        let [left, top, wide, _] = frame.search;
        let (text, color) = if self.search.is_empty() {
            (line(host, "frg.book.search", &[]), FAINT)
        } else {
            (format!("{}_", self.search), WHITE)
        };
        let shown = fitted(draw, &text, wide - 6.0);
        draw.text(&shown, [left + 3.0, top + 3.0], color, false);
        let found = self.index.listed(&self.search);
        sunk(draw, frame.list, HOLE);
        let first = self.row * COLUMNS;
        for (place, at) in found.iter().skip(first).take(frame.rows() * COLUMNS).enumerate() {
            let [column, row] = [place % COLUMNS, place / COLUMNS];
            let spot = [
                frame.list[0] + column as f32 * SLOT,
                frame.list[1] + row as f32 * SLOT,
                SLOT,
                SLOT,
            ];
            if self.seen == Some(*at) {
                draw.fill(spot, HOVER);
            }
            face(draw, &self.index.entries[*at].face, [spot[0] + 1.0, spot[1] + 1.0]);
            self.spots.push((spot, Spot::Entry { at: *at, part: None }));
        }
    }

    fn draw_pages(
        &mut self,
        host: &dyn ClientHost,
        draw: &mut dyn DrawContext,
        frame: &Frame,
        at: usize,
    ) {
        let entry = &self.index.entries[at];
        let [left, top, wide, _] = frame.head;
        face(draw, &entry.face, [left, top]);
        let name = fitted(draw, &entry.name, wide - 20.0);
        draw.text(&name, [left + 20.0, top + 4.0], INK, false);
        for (tab, uses) in frame.tabs.into_iter().zip([false, true]) {
            let is_open = self.uses == uses;
            if is_open {
                sunk(draw, tab, DARK)
            } else {
                raised(draw, tab)
            }
            let text = line(host, if uses { "frg.book.uses" } else { "frg.book.how" }, &[]);
            let text = fitted(draw, &text, tab[2] - 4.0);
            let at = [tab[0] + ((tab[2] - draw.text_width(&text)) / 2.0).floor(), tab[1] + 3.0];
            draw.text(&text, at, if is_open { WHITE } else { INK }, false);
            self.spots.push((tab, Spot::Tab(uses)));
        }
        let pages = self.pages();
        let [left, top, wide, tall] = frame.cards;
        if pages.is_empty() {
            let about = format!("{}.text", place_key(&entry.id));
            let has_text = entry.id.starts_with("any:");
            let key = if has_text { &about } else { "frg.book.nothing" };
            wrap(host, draw, key, [left, top], wide);
            return;
        }
        if draw.push_clip(frame.cards).is_err() {
            return;
        }
        let mut y = top - self.scroll;
        for page in pages {
            let page = &self.index.pages[page];
            let height = page.height(wide);
            if y + height > top && y < top + tall {
                let card = [left, y, wide, height];
                let spots = draw_page(host, draw, &self.index, page, card);
                let seen = |(rect, _): &([f32; 4], Spot)| {
                    rect[1] >= top - SLOT / 2.0 && rect[1] + SLOT / 2.0 <= top + tall
                };
                self.spots.extend(spots.into_iter().filter(seen));
            }
            y += height + GAP;
        }
        let _ = draw.pop_clip();
        // A barra de rolagem, quando ha mais do que cabe.
        let whole = self.tall(wide);
        if whole > tall {
            let long = (tall * tall / whole).max(8.0);
            let down = (tall - long) * self.scroll / (whole - tall);
            draw.fill([left + wide + 1.0, top + down, 3.0, long], DARK);
        }
    }
}

/// Uma receita: o lugar e as notas em cima, o que entra, a seta e o que sai.
fn draw_page(
    host: &dyn ClientHost,
    draw: &mut dyn DrawContext,
    index: &Index,
    page: &Page,
    card: [f32; 4],
) -> Vec<([f32; 4], Spot)> {
    let [left, top, wide, height] = card;
    draw.fill(card, CARD);
    let title = fitted(draw, &index.entries[page.place].name, wide - 2.0 * GAP);
    draw.text(&title, [left + GAP, top + 3.0], INK, false);
    let notes: Vec<_> = page.notes.iter().map(|(key, values)| line(host, key, values)).collect();
    let notes = fitted(draw, &notes.join(" · "), wide - 2.0 * GAP);
    draw.text(&notes, [left + GAP, top + 3.0 + LINE], FAINT, false);
    let [columns, rows] = page.size(wide);
    let origin = [left + GAP, top + page.top()];
    let name = [left + GAP, top + 2.0, draw.text_width(&title), LINE];
    let mut spots = vec![(name, Spot::Entry { at: page.place, part: None })];
    let mut slot = |draw: &mut dyn DrawContext, at: [f32; 2], entry: usize, part: Option<&Part>| {
        let stays = part.is_some_and(|part| part.stays);
        let rect = [at[0], at[1], SLOT, SLOT];
        let part_of = |part: &Part| (part.count, part.stays, part.share);
        let spot = Spot::Entry { at: entry, part: part.map(part_of) };
        sunk(draw, rect, if stays { TOOL } else { HOLE });
        face(draw, &index.entries[entry].face, [at[0] + 1.0, at[1] + 1.0]);
        if let Some(part) = part {
            amount(draw, &index.entries[entry].face, part, at);
        }
        spots.push((rect, spot));
    };
    let cell = |at: usize| {
        let [column, row] = [at % columns.max(1), at / columns.max(1)];
        [origin[0] + column as f32 * SLOT, origin[1] + row as f32 * SLOT]
    };
    match &page.grid {
        Some((_, cells)) => {
            for (at, need) in cells.iter().enumerate() {
                match need.and_then(|need| page.needs.get(need)) {
                    Some((entry, _)) => slot(draw, cell(at), *entry, None),
                    None => {
                        let [x, y] = cell(at);
                        sunk(draw, [x, y, SLOT, SLOT], HOLE);
                    }
                }
            }
        }
        None => {
            for (at, (entry, part)) in page.needs.iter().enumerate() {
                slot(draw, cell(at), *entry, Some(part));
            }
        }
    }
    let middle = origin[1] + (rows.max(1) as f32 * SLOT - SLOT) / 2.0;
    let entered = if page.needs.is_empty() { 0.0 } else { columns as f32 * SLOT };
    let arrow = [origin[0] + entered + 4.0, middle + 8.0];
    if !page.needs.is_empty() {
        draw.fill([arrow[0], arrow[1], 9.0, 2.0], DARK);
        for step in 0..4 {
            let step = step as f32;
            draw.fill([arrow[0] + 8.0 + step, arrow[1] - 3.0 + step, 1.0, 8.0 - 2.0 * step], DARK);
        }
    }
    let out = [origin[0] + entered + if entered > 0.0 { ARROW } else { 0.0 }, middle];
    slot(draw, out, page.gives.0, Some(&page.gives.1));
    debug_assert!(out[1] + SLOT <= top + height);
    spots
}

fn face(draw: &mut dyn DrawContext, face: &Face, at: [f32; 2]) {
    match face {
        Face::Item(key) => {
            draw.item(*key, at, 16.0);
        }
        Face::Fluid(fluid) => draw.fluid(fluid, at, 16.0),
        Face::Metal(ingot) => {
            draw.fill([at[0], at[1], 16.0, 16.0], 0xFFE0_6A1C);
            if let Some(ingot) = ingot {
                draw.item(*ingot, [at[0] + 2.0, at[1] + 2.0], 12.0);
            }
        }
    }
}

/// O numero no canto do espaco: itens, a chance de um so, mB de um liquido, ou porcentagem na liga.
/// A unidade fica na dica, porque no espaco nao cabe.
fn amount(draw: &mut dyn DrawContext, face: &Face, part: &Part, at: [f32; 2]) {
    let is_item = matches!(face, Face::Item(_));
    let (text, scale) = match part.share {
        Some([least, most]) => (format!("{least}-{most}"), 0.5),
        None if part.stays && part.count <= 1.0 => return,
        None if is_item && part.count == 1.0 => return,
        None if !is_item && part.count <= 1.0 => return,
        None if is_item && part.count < 1.0 => (chance(part.count), 1.0),
        None if is_item => (short(part.count), 1.0),
        None => (short(part.count), 0.5),
    };
    let wide = draw.text_width(&text) * scale;
    let place = [at[0] + SLOT - wide, at[1] + SLOT - 8.0 * scale - 1.0];
    draw.text_scaled(&text, place, WHITE, true, scale);
}

/// Um item que so sai em parte das vezes.
fn chance(share: f64) -> String {
    format!("{:.0}%", 100.0 * share)
}

fn short(count: f64) -> String {
    if count.fract() == 0.0 { format!("{count:.0}") } else { format!("{count:.1}") }
}

/// O comeco de `text` que cabe em `wide` pixels.
fn fitted(draw: &dyn DrawContext, text: &str, wide: f32) -> String {
    if draw.text_width(text) <= wide {
        return text.to_owned();
    }
    let mut short = text.to_owned();
    while !short.is_empty() && draw.text_width(&format!("{short}...")) > wide {
        short.pop();
    }
    format!("{short}...")
}

/// Escreve um texto comprido em varias linhas de ate `wide` pixels.
fn wrap(host: &dyn ClientHost, draw: &mut dyn DrawContext, key: &str, at: [f32; 2], wide: f32) {
    let text = line(host, key, &[]);
    let mut lines: Vec<String> = vec![String::new()];
    for word in text.split(' ') {
        let last = lines.last_mut().expect("comeca com uma");
        let longer = if last.is_empty() { word.to_owned() } else { format!("{last} {word}") };
        if draw.text_width(&longer) <= wide || last.is_empty() {
            *last = longer;
        } else {
            lines.push(word.to_owned());
        }
    }
    for (row, text) in lines.iter().enumerate() {
        draw.text(text, [at[0], at[1] + row as f32 * LINE], INK, false);
    }
}

/// Uma placa em relevo, como as telas do jogo.
fn raised(draw: &mut dyn DrawContext, [x, y, wide, tall]: [f32; 4]) {
    draw.fill([x, y, wide, tall], EDGE);
    draw.fill([x + 1.0, y + 1.0, wide - 2.0, tall - 2.0], LIGHT);
    draw.fill([x + 2.0, y + 2.0, wide - 3.0, tall - 3.0], DARK);
    draw.fill([x + 2.0, y + 2.0, wide - 4.0, tall - 4.0], PAPER);
}

/// Um buraco, como um espaco de item.
fn sunk(draw: &mut dyn DrawContext, [x, y, wide, tall]: [f32; 4], color: u32) {
    draw.fill([x, y, wide, tall], LIGHT);
    draw.fill([x, y, wide - 1.0, tall - 1.0], DARK);
    draw.fill([x + 1.0, y + 1.0, wide - 2.0, tall - 2.0], color);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_search_ignores_accents_and_case() {
        assert_eq!(plain("Lingote de Aço Rápido"), "lingote de aco rapido");
        assert_eq!(capital("aço"), "Aço");
    }

    #[test]
    fn a_shaped_recipe_keeps_its_holes() {
        let rows = ["A B", " A "].map(str::to_owned);
        let grid = vec![Some(0), None, Some(1), None, Some(0), None];
        assert_eq!(grid_of(&rows, &[0, 1, 0]), Some((3, grid)));
        assert_eq!(grid_of(&[], &[0, 1]), None);
    }

    #[test]
    fn the_book_fits_every_window_the_game_allows() {
        for size in [[320.0, 240.0], [427.0, 240.0], [480.0, 270.0], [960.0, 540.0]] {
            let frame = Frame::of(size);
            let [left, top, wide, tall] = frame.panel;
            let inside = |[x, y, width, height]: [f32; 4]| {
                x >= left && y >= top && x + width <= left + wide && y + height <= top + tall
            };
            let parts = [frame.search, frame.list, frame.head, frame.cards];
            assert!(parts.into_iter().chain(frame.tabs).all(inside), "{size:?} {frame:?}");
            assert!(frame.rows() >= 9 && frame.cards[2] >= 150.0, "{size:?} {frame:?}");
            assert!(left >= 0.0 && top >= 0.0);
        }
    }

    /// O tempo, a energia, o circuito, o bioma e a altura dividem uma linha so.
    #[test]
    fn every_note_fits_its_line_in_both_languages() {
        let wide = Frame::of([427.0, 240.0]).cards[2] - 2.0 * GAP;
        for language in ["pt_br", "en_us"] {
            let path = format!("{}/assets/frg/lang/{language}.json", env!("CARGO_MANIFEST_DIR"));
            let texts = std::fs::read_to_string(path).unwrap();
            for way in ways::made().iter().chain(&ways::found()) {
                let told = way.notes.iter().map(|(key, values)| {
                    let (_, rest) = texts.split_once(&format!("\"{key}\": \"")).expect(key);
                    let text = rest.split_once('"').unwrap().0.to_owned();
                    let fill =
                        |text: String, value: &i32| text.replacen("%s", &value.to_string(), 1);
                    values.iter().fold(text, fill)
                });
                let line = told.collect::<Vec<_>>().join(" · ");
                let width = crate::panel::width(&line);
                assert!(width as f32 <= wide, "{language}: {line} tem {width} de {wide}");
            }
        }
    }

    #[test]
    fn every_place_has_an_icon_and_a_text() {
        let texts = ["pt_br", "en_us"].map(|language| {
            let root = env!("CARGO_MANIFEST_DIR");
            std::fs::read_to_string(format!("{root}/assets/frg/lang/{language}.json")).unwrap()
        });
        let has = |key: &str| texts.iter().all(|text| text.contains(&format!("\"{key}\"")));
        for way in ways::made().iter().chain(&ways::found()) {
            for (key, _) in &way.notes {
                assert!(has(key), "{key}");
            }
            let names = way.needs.iter().map(|need| &need.item);
            for name in names.chain([&way.place, &way.gives.item]) {
                let is_place = name.starts_with("any:");
                let has_icon = icon_of(name).is_some();
                assert_eq!(has_icon, is_place || name.starts_with("anvil:"), "{name}");
                let key = place_key(name);
                assert!(!is_place || has(&key) && has(&format!("{key}.text")), "{name}");
            }
        }
    }
}
