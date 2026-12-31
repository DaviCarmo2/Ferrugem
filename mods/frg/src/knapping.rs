// SPDX-License-Identifier: EUPL-1.2
// Origem: TerraFirmaCraft, https://github.com/TerraFirmaCraft/TerraFirmaCraft
// Reescrito de Java para Rust e modificado em 2026. Autoria e mudancas em NOTICE.md.

//! A tela de lascamento, aberta com argila ou pedra na mao.
//!
//! Os dois lados guardam o proprio desenho e aplicam os mesmos cliques, como na referencia: um
//! menu sem bloco nao tem dados sincronizados. So o servidor decide o resultado, que aparece no
//! unico espaco do menu.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use mod_api::{
    ClientHost, Hand, HostSide, InteractionResult, ItemKey, ItemPart, ItemStack,
    MenuButtonClickEvent, MenuClickedEvent, MenuClosedEvent, MenuPart, MenuRef, MenuReplace,
    MenuScreenClickEvent, MenuScreenDrawEvent, MenuScreenEvent, PlayerRef, Registrar, Screen,
    ServerHost, Text, UseItemEvent,
};

use crate::player::spend;
use crate::sim::knapping::{Grid, MATERIALS, Material, Recipe, SIDE};

/// O menu de cada material, na ordem de `MATERIALS`, com as cores da celula: sombra, luz e meio.
const LOOKS: [(&str, [u32; 3]); MATERIALS.len()] = [
    ("frg:knapping", [0xFF6F_7587, 0xFFC3_C9D6, 0xFF9F_A5B4]),
    ("frg:rock_knapping", [0xFF4E_4E4E, 0xFFA2_A2A2, 0xFF7C_7C7C]),
    ("frg:fire_clay_knapping", [0xFF7E_6F60, 0xFFD9_CCBA, 0xFFB5_A592]),
];
/// Modos de clique do jogo base: pegar e shift-clique.
const TAKES: [i32; 2] = [0, 1];

const CELL: f32 = 16.0;
const GRID_AT: [f32; 2] = [20.0, 12.0];
const RESULT_AT: [f32; 2] = [128.0, 44.0];
const SCREEN: [f32; 2] = [176.0, 186.0];
const INVENTORY_AT: [f32; 2] = [8.0, 104.0];

struct Session {
    window: i32,
    hand: Hand,
    craft: Craft,
    grid: Grid,
}

/// O material e o item dele no jogo.
#[derive(Clone, Copy)]
struct Craft {
    item: ItemKey,
    material: &'static Material,
}

pub struct Knapping {
    results: Vec<(ItemKey, &'static Recipe)>,
    /// No servidor, por jogador.
    sessions: Mutex<HashMap<u128, Session>>,
    /// No cliente: o menu aberto e o desenho dele.
    drawn: Mutex<Option<(MenuRef, Grid)>>,
}

pub fn register(registrar: &mut dyn Registrar) -> Arc<Knapping> {
    let recipes = MATERIALS.into_iter().flat_map(|material| material.recipes);
    let knapping = Arc::new(Knapping {
        results: recipes.map(|recipe| (registrar.item_key(recipe.result), recipe)).collect(),
        sessions: Mutex::default(),
        drawn: Mutex::default(),
    });
    for (material, (menu, colors)) in MATERIALS.into_iter().zip(LOOKS) {
        let craft = Craft { item: registrar.item_key(material.item), material };
        registrar.item_part(craft.item, Raw { knapping: knapping.clone(), craft, menu });
        registrar.menu_part(menu, Table { knapping: knapping.clone(), colors });
    }
    knapping
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Knapping {
    fn stack(&self, result: &Recipe) -> Option<ItemStack> {
        let (key, recipe) = self.results.iter().find(|(_, recipe)| *recipe == result)?;
        ItemStack::new(*key, recipe.count)
    }

    /// Clique no resultado: fechar o menu e o que entrega a peca.
    pub fn clicked(&self, host: &mut dyn ServerHost, event: &MenuClickedEvent) {
        let takes = lock(&self.sessions).get(&event.uuid).is_some_and(|session| {
            session.window == event.window && session.result().is_some()
        });
        if takes && event.slot == 0 && TAKES.contains(&event.mode) {
            host.close_menu(event.uuid);
        }
    }

    /// Ao fechar com um desenho valido, entrega a peca, como na referencia.
    pub fn closed(&self, host: &mut dyn ServerHost, event: &MenuClosedEvent) {
        let session = {
            let mut sessions = lock(&self.sessions);
            match sessions.get(&event.uuid) {
                Some(session) if session.window == event.window => sessions.remove(&event.uuid),
                _ => None,
            }
        };
        let Some(session) = session else { return };
        let made = session.result().and_then(|recipe| self.stack(recipe));
        let (Some(made), Some(player)) = (made, host.player(event.uuid)) else { return };
        // A argila pode ter saido da mao com o menu aberto. Sem ela, nada de peca.
        if session.craft.material.pays_first || session.craft.pay(host, player, session.hand) {
            let _ = player.give_stack(host, made);
        }
    }

    /// O desenho do menu aberto neste cliente. Um menu novo comeca cheio.
    fn with_drawn<T>(&self, host: &dyn ClientHost, edit: impl FnOnce(&mut Grid) -> T) -> Option<T> {
        let menu = host.screen_menu()?;
        let mut drawn = lock(&self.drawn);
        if drawn.as_ref().is_none_or(|(open, _)| *open != menu) {
            *drawn = Some((menu, Grid::default()));
        }
        drawn.as_mut().map(|(_, grid)| edit(grid))
    }
}

impl Session {
    fn result(&self) -> Option<&'static Recipe> {
        self.craft.material.result(self.grid)
    }
}

impl Craft {
    /// Gasta o material de uma peca. `false` quando ele nao esta mais na mao.
    fn pay(self, host: &mut dyn ServerHost, player: PlayerRef, hand: Hand) -> bool {
        let cost = self.material.cost;
        let held = host
            .living(player.entity())
            .and_then(|living| living.hand_item(host, hand))
            .filter(|held| held.item() == self.item && held.count() >= cost);
        if let Some(held) = &held {
            spend(host, player, hand, held, cost);
        }
        held.is_some()
    }
}

/// O material na mao.
struct Raw {
    knapping: Arc<Knapping>,
    craft: Craft,
    menu: &'static str,
}

impl Raw {
    fn open(&self, host: &mut dyn ServerHost, uuid: u128, hand: Hand) -> Option<()> {
        let player = host.player(uuid)?;
        let menu = host.menu_keys().into_iter().find(|key| key.id(host) == self.menu)?;
        let title = Text::translate("frg.knapping.title", vec![]);
        let window =
            player.open_mod_menu(host, menu, title, vec![], None, MenuReplace::CloseFirst).ok()??;
        let session = Session { window, hand, craft: self.craft, grid: Grid::default() };
        lock(&self.knapping.sessions).insert(uuid, session);
        Some(())
    }
}

#[mod_api::horizon_part]
impl ItemPart for Raw {
    fn use_item(
        &self,
        host: HostSide<'_>,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.stack.count() < self.craft.material.needed {
            return None;
        }
        if let HostSide::Server(host) = host {
            self.open(host, event.player, event.hand)?;
        }
        Some(InteractionResult::Consume)
    }
}

struct Table {
    knapping: Arc<Knapping>,
    colors: [u32; 3],
}

fn cell_at([x, y]: [f32; 2]) -> Option<usize> {
    let [column, row] = [(x - GRID_AT[0]) / CELL, (y - GRID_AT[1]) / CELL].map(f32::floor);
    let side = SIDE as f32;
    ((0.0..side).contains(&column) && (0.0..side).contains(&row))
        .then(|| row as usize * SIDE + column as usize)
}

#[mod_api::horizon_part]
impl MenuPart for Table {
    fn menu_button_click(
        &self,
        host: &mut dyn ServerHost,
        event: &mut MenuButtonClickEvent<'_>,
    ) {
        let uuid = event.context.player;
        let Ok(cell) = usize::try_from(event.context.id) else { return };
        let first = {
            let sessions = lock(&self.knapping.sessions);
            let Some(session) = sessions.get(&uuid) else { return };
            let first = session.craft.material.pays_first && session.grid == Grid::default();
            first.then_some((session.craft, session.hand))
        };
        if let Some((craft, hand)) = first {
            let Some(player) = host.player(uuid) else { return };
            if !craft.pay(host, player, hand) {
                return;
            }
        }
        let (window, shown) = {
            let mut sessions = lock(&self.knapping.sessions);
            let Some(session) = sessions.get_mut(&uuid) else { return };
            let before = session.result();
            if !session.grid.remove(cell) || session.result() == before {
                return;
            }
            (session.window, session.result())
        };
        let shown = shown.and_then(|recipe| self.knapping.stack(recipe));
        let _ = host.menu_set_items(uuid, window, vec![shown]);
    }

    fn menu_screen(&self, _: &dyn ClientHost, _: &mut MenuScreenEvent<'_>) -> Option<Screen> {
        Some(Screen {
            width: SCREEN[0],
            height: SCREEN[1],
            slots: vec![Some(RESULT_AT)],
            inventory_x: INVENTORY_AT[0],
            inventory_y: INVENTORY_AT[1],
            own_labels: true,
            ..Screen::default()
        })
    }

    fn menu_screen_click(
        &self,
        host: &dyn ClientHost,
        event: &mut MenuScreenClickEvent<'_>,
    ) -> Option<i32> {
        let cell = cell_at(event.at).filter(|_| !event.right)?;
        self.knapping.with_drawn(host, |grid| grid.remove(cell))?.then_some(cell as i32)
    }

    fn menu_screen_draw(&self, host: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
        let Some(grid) = self.knapping.with_drawn(host, |grid| *grid) else { return };
        let [dark, light, base] = self.colors;
        let [left, top] = [event.origin[0] + GRID_AT[0], event.origin[1] + GRID_AT[1]];
        for cell in (0..SIDE * SIDE).filter(|cell| grid.is_kept(*cell)) {
            let x = left + (cell % SIDE) as f32 * CELL;
            let y = top + (cell / SIDE) as f32 * CELL;
            event.draw.fill([x, y, CELL, CELL], dark);
            event.draw.fill([x, y, CELL - 1.0, CELL - 1.0], light);
            event.draw.fill([x + 1.0, y + 1.0, CELL - 2.0, CELL - 2.0], base);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clicks_map_to_the_cell_under_them() {
        let at = |column: f32, row: f32| {
            cell_at([GRID_AT[0] + column * CELL, GRID_AT[1] + row * CELL])
        };
        assert_eq!(at(0.0, 0.0), Some(0));
        assert_eq!(at(4.99, 0.0), Some(4));
        assert_eq!(at(0.5, 4.5), Some(20));
        assert_eq!(at(4.99, 4.99), Some(24));
        for outside in [at(-0.01, 0.0), at(5.0, 0.0), at(0.0, -0.01), at(0.0, 5.0)] {
            assert_eq!(outside, None);
        }
    }
}
