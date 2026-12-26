//! A tela de lascamento, aberta com a argila na mao.
//!
//! Os dois lados guardam o proprio desenho e aplicam os mesmos cliques, como na referencia: um
//! menu sem bloco nao tem dados sincronizados. So o servidor decide o resultado, que aparece no
//! unico espaco do menu.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, PoisonError};

use mod_api::{
    ClientHost, Hand, HostSide, InteractionResult, ItemKey, ItemPart, ItemStack,
    MenuButtonClickEvent, MenuClickedEvent, MenuClosedEvent, MenuPart, MenuRef, MenuReplace,
    MenuScreenClickEvent, MenuScreenDrawEvent, MenuScreenEvent, Registrar, Screen, ServerHost,
    Text, UseItemEvent,
};

use crate::player::spend;
use crate::sim::knapping::{CLAY, CLAY_COST, Grid, Recipe, SIDE};

const MENU: &str = "tfg:knapping";
const CLAY_ITEM: &str = "minecraft:clay_ball";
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
    grid: Grid,
}

pub struct Knapping {
    clay: ItemKey,
    results: [(ItemKey, &'static Recipe); CLAY.len()],
    /// No servidor, por jogador.
    sessions: Mutex<HashMap<u128, Session>>,
    /// No cliente: o menu aberto e o desenho dele.
    drawn: Mutex<Option<(MenuRef, Grid)>>,
}

pub fn register(registrar: &mut dyn Registrar) -> Arc<Knapping> {
    let clay = registrar.item_key(CLAY_ITEM);
    let [vessel, mold] = &CLAY;
    let knapping = Arc::new(Knapping {
        clay,
        results: [vessel, mold].map(|recipe| (registrar.item_key(recipe.result), recipe)),
        sessions: Mutex::default(),
        drawn: Mutex::default(),
    });
    registrar.item_part(clay, Clay(knapping.clone()));
    registrar.menu_part(MENU, Table(knapping.clone()));
    knapping
}

fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Knapping {
    fn stack(&self, grid: Grid) -> Option<ItemStack> {
        let result = grid.result()?;
        let (key, recipe) = self.results.iter().find(|(_, recipe)| *recipe == result)?;
        ItemStack::new(*key, recipe.count)
    }

    fn open(&self, host: &mut dyn ServerHost, uuid: u128, hand: Hand) -> Option<()> {
        let player = host.player(uuid)?;
        let menu = host.menu_keys().into_iter().find(|key| key.id(host) == MENU)?;
        let title = Text::translate("tfg.knapping.title", vec![]);
        let window =
            player.open_mod_menu(host, menu, title, vec![], None, MenuReplace::CloseFirst).ok()??;
        lock(&self.sessions).insert(uuid, Session { window, hand, grid: Grid::default() });
        Some(())
    }

    /// Clique no resultado: fechar o menu e o que entrega a peca.
    pub fn clicked(&self, host: &mut dyn ServerHost, event: &MenuClickedEvent) {
        let takes = lock(&self.sessions).get(&event.uuid).is_some_and(|session| {
            session.window == event.window && session.grid.result().is_some()
        });
        if takes && event.slot == 0 && TAKES.contains(&event.mode) {
            host.close_menu(event.uuid);
        }
    }

    /// Ao fechar com um desenho valido, troca a argila pela peca, como na referencia.
    pub fn closed(&self, host: &mut dyn ServerHost, event: &MenuClosedEvent) {
        let session = {
            let mut sessions = lock(&self.sessions);
            match sessions.get(&event.uuid) {
                Some(session) if session.window == event.window => sessions.remove(&event.uuid),
                _ => None,
            }
        };
        let Some(session) = session else { return };
        let (Some(result), Some(player)) = (self.stack(session.grid), host.player(event.uuid))
        else {
            return;
        };
        let clay = host
            .living(player.entity())
            .and_then(|living| living.hand_item(host, session.hand))
            .filter(|held| held.item() == self.clay && held.count() >= CLAY_COST);
        // A argila pode ter saido da mao com o menu aberto. Sem ela, nada de peca.
        if let Some(clay) = clay {
            spend(host, player, session.hand, &clay, CLAY_COST);
            let _ = player.give_stack(host, result);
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

struct Clay(Arc<Knapping>);

#[mod_api::horizon_part]
impl ItemPart for Clay {
    fn use_item(
        &self,
        host: HostSide<'_>,
        event: &mut UseItemEvent<'_>,
    ) -> Option<InteractionResult> {
        if event.stack.count() < CLAY_COST {
            return None;
        }
        if let HostSide::Server(host) = host {
            self.0.open(host, event.player, event.hand)?;
        }
        Some(InteractionResult::Consume)
    }
}

struct Table(Arc<Knapping>);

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
        let shown = {
            let mut sessions = lock(&self.0.sessions);
            let Some(session) = sessions.get_mut(&uuid) else { return };
            let Ok(cell) = usize::try_from(event.context.id) else { return };
            let before = session.grid.result();
            if !session.grid.remove(cell) || session.grid.result() == before {
                return;
            }
            (session.window, self.0.stack(session.grid))
        };
        let _ = host.menu_set_items(uuid, shown.0, vec![shown.1]);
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
        self.0.with_drawn(host, |grid| grid.remove(cell))?.then(|| cell as i32)
    }

    fn menu_screen_draw(&self, host: &dyn ClientHost, event: &mut MenuScreenDrawEvent<'_>) {
        let Some(grid) = self.0.with_drawn(host, |grid| *grid) else { return };
        let [left, top] = [event.origin[0] + GRID_AT[0], event.origin[1] + GRID_AT[1]];
        for cell in (0..SIDE * SIDE).filter(|cell| grid.is_kept(*cell)) {
            let x = left + (cell % SIDE) as f32 * CELL;
            let y = top + (cell / SIDE) as f32 * CELL;
            event.draw.fill([x, y, CELL, CELL], 0xFF6F_7587);
            event.draw.fill([x, y, CELL - 1.0, CELL - 1.0], 0xFFC3_C9D6);
            event.draw.fill([x + 1.0, y + 1.0, CELL - 2.0, CELL - 2.0], 0xFF9F_A5B4);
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
