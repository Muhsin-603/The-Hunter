use std::cell::RefCell;

use crate::assets::{
    level_select_button_rects, pause_menu_button_rects, render_frame_with_modals,
    round_over_button_rects, start_menu_button_rects,
};
use crate::engine::{AppScreen, GameState};
use crate::levels::{available_levels, LevelConfig};

fn default_start_state() -> GameState {
    let mut game_state = GameState::new(LevelConfig::level_1());
    game_state.screen = AppScreen::StartMenu;
    game_state
}

thread_local! {
    static WASM_GAME_STATE: RefCell<GameState> = RefCell::new(default_start_state());
    static WASM_FRAME_BUFFER: RefCell<String> = RefCell::new(String::with_capacity(32768));
}

fn return_to_start_menu(game_state: &mut GameState) {
    game_state.reset();
    game_state.screen = AppScreen::StartMenu;
    game_state.menu_index = 0;
}

/// Executes the currently selected menu action. Returns `1` when web should open `#settings-backdrop`.
fn activate_menu_index(game_state: &mut GameState) -> u32 {
    match game_state.screen {
        AppScreen::StartMenu => match game_state.menu_index {
            0 => {
                game_state.screen = AppScreen::LevelSelect;
                game_state.menu_index = 0;
                0
            }
            1 => 1,
            _ => 0,
        },
        AppScreen::LevelSelect => {
            if game_state.menu_index < available_levels().len() {
                game_state.load_level_index(game_state.menu_index);
            } else {
                game_state.screen = AppScreen::StartMenu;
                game_state.menu_index = 0;
            }
            0
        }
        AppScreen::Paused => {
            match game_state.menu_index {
                0 => game_state.resume(),
                1 => game_state.reset(),
                _ => return_to_start_menu(game_state),
            }
            0
        }
        AppScreen::Playing if game_state.round_over => {
            let next_level = game_state.next_level_index();
            let action_index = if next_level.is_some() {
                game_state.menu_index
            } else {
                game_state.menu_index + 1
            };
            match action_index {
                0 => {
                    if let Some(next_idx) = next_level {
                        game_state.load_level_index(next_idx);
                    }
                }
                1 => game_state.reset(),
                _ => return_to_start_menu(game_state),
            }
            0
        }
        _ => 0,
    }
}

#[no_mangle]
pub extern "C" fn wasm_init() {
    WASM_GAME_STATE.with(|state_cell| {
        *state_cell.borrow_mut() = default_start_state();
    });
}

#[no_mangle]
pub extern "C" fn wasm_screen() -> u32 {
    WASM_GAME_STATE.with(|state_cell| match state_cell.borrow().screen {
        AppScreen::StartMenu => 0,
        AppScreen::LevelSelect => 1,
        AppScreen::Settings => 2,
        AppScreen::Playing => 3,
        AppScreen::Paused => 4,
    })
}

#[no_mangle]
pub extern "C" fn wasm_menu_hover(cursor_column: u16, cursor_row: u16) {
    WASM_GAME_STATE.with(|state_cell| {
        let mut game_state = state_cell.borrow_mut();
        let grid = game_state.config.grid;
        let hit_index = match game_state.screen {
            AppScreen::StartMenu => start_menu_button_rects(&grid)
                .iter()
                .position(|rect| rect.contains(cursor_column, cursor_row)),
            AppScreen::LevelSelect => level_select_button_rects(&grid)
                .iter()
                .position(|rect| rect.contains(cursor_column, cursor_row)),
            AppScreen::Paused => pause_menu_button_rects(&grid)
                .iter()
                .position(|rect| rect.contains(cursor_column, cursor_row)),
            AppScreen::Playing if game_state.round_over => {
                round_over_button_rects(&grid, game_state.next_level_index().is_some())
                    .iter()
                    .position(|rect| rect.contains(cursor_column, cursor_row))
            }
            _ => None,
        };
        if let Some(index) = hit_index {
            game_state.menu_index = index;
        }
    });
}

#[no_mangle]
pub extern "C" fn wasm_menu_click(cursor_column: u16, cursor_row: u16) -> u32 {
    WASM_GAME_STATE.with(|state_cell| {
        let mut game_state = state_cell.borrow_mut();
        let grid = game_state.config.grid;
        let hit_index = match game_state.screen {
            AppScreen::StartMenu => start_menu_button_rects(&grid)
                .iter()
                .position(|rect| rect.contains(cursor_column, cursor_row)),
            AppScreen::LevelSelect => level_select_button_rects(&grid)
                .iter()
                .position(|rect| rect.contains(cursor_column, cursor_row)),
            AppScreen::Paused => pause_menu_button_rects(&grid)
                .iter()
                .position(|rect| rect.contains(cursor_column, cursor_row)),
            AppScreen::Playing if game_state.round_over => {
                round_over_button_rects(&grid, game_state.next_level_index().is_some())
                    .iter()
                    .position(|rect| rect.contains(cursor_column, cursor_row))
            }
            _ => None,
        };
        if let Some(index) = hit_index {
            game_state.menu_index = index;
            activate_menu_index(&mut game_state)
        } else {
            0
        }
    })
}

#[no_mangle]
pub extern "C" fn wasm_menu_prev() {
    WASM_GAME_STATE.with(|state_cell| state_cell.borrow_mut().menu_prev());
}

#[no_mangle]
pub extern "C" fn wasm_menu_next() {
    WASM_GAME_STATE.with(|state_cell| state_cell.borrow_mut().menu_next());
}

#[no_mangle]
pub extern "C" fn wasm_menu_select() -> u32 {
    WASM_GAME_STATE.with(|state_cell| activate_menu_index(&mut state_cell.borrow_mut()))
}

#[no_mangle]
pub extern "C" fn wasm_menu_back() {
    WASM_GAME_STATE.with(|state_cell| {
        let mut game_state = state_cell.borrow_mut();
        match game_state.screen {
            AppScreen::LevelSelect => {
                game_state.screen = AppScreen::StartMenu;
                game_state.menu_index = 0;
            }
            AppScreen::Paused => game_state.resume(),
            _ => {}
        }
    });
}

#[no_mangle]
pub extern "C" fn wasm_load_level(level_index: u32) {
    WASM_GAME_STATE.with(|state_cell| {
        state_cell.borrow_mut().load_level_index(level_index as usize);
    });
}

#[no_mangle]
pub extern "C" fn wasm_pause() {
    WASM_GAME_STATE.with(|state_cell| {
        state_cell.borrow_mut().pause();
    });
}

#[no_mangle]
pub extern "C" fn wasm_resume() {
    WASM_GAME_STATE.with(|state_cell| {
        state_cell.borrow_mut().resume();
    });
}

#[no_mangle]
pub extern "C" fn wasm_is_paused() -> u32 {
    WASM_GAME_STATE.with(|state_cell| u32::from(state_cell.borrow().screen == AppScreen::Paused))
}

#[no_mangle]
pub extern "C" fn wasm_has_next_level() -> u32 {
    WASM_GAME_STATE.with(|state_cell| u32::from(state_cell.borrow().next_level_index().is_some()))
}

#[no_mangle]
pub extern "C" fn wasm_next_level() {
    WASM_GAME_STATE.with(|state_cell| {
        let mut game_state = state_cell.borrow_mut();
        if let Some(next_index) = game_state.next_level_index() {
            game_state.load_level_index(next_index);
        }
    });
}

#[no_mangle]
pub extern "C" fn wasm_score() -> u32 {
    WASM_GAME_STATE.with(|state_cell| state_cell.borrow().score)
}

#[no_mangle]
pub extern "C" fn wasm_current_level_index() -> u32 {
    WASM_GAME_STATE.with(|state_cell| state_cell.borrow().current_level_index as u32)
}

#[no_mangle]
pub extern "C" fn wasm_tick(delta_seconds: f32) {
    let clamped_delta_seconds = delta_seconds.clamp(0.0, 0.1);
    WASM_GAME_STATE.with(|state_cell| {
        state_cell.borrow_mut().tick(clamped_delta_seconds);
    });
}

#[no_mangle]
pub extern "C" fn wasm_pointer_move(cursor_column: u16, cursor_row: u16) {
    WASM_GAME_STATE.with(|state_cell| {
        state_cell
            .borrow_mut()
            .aim_from_cursor(cursor_column, cursor_row);
    });
}

#[no_mangle]
pub extern "C" fn wasm_pointer_down(cursor_column: u16, cursor_row: u16) {
    WASM_GAME_STATE.with(|state_cell| {
        let mut game_state = state_cell.borrow_mut();
        game_state.aim_from_cursor(cursor_column, cursor_row);
        game_state.start_charge();
    });
}

#[no_mangle]
pub extern "C" fn wasm_start_charge() {
    WASM_GAME_STATE.with(|state_cell| {
        state_cell.borrow_mut().start_charge();
    });
}

#[no_mangle]
pub extern "C" fn wasm_pointer_up() {
    WASM_GAME_STATE.with(|state_cell| {
        state_cell.borrow_mut().release_fire();
    });
}

#[no_mangle]
pub extern "C" fn wasm_set_power(draw_power: f32) {
    WASM_GAME_STATE.with(|state_cell| {
        let mut game_state = state_cell.borrow_mut();
        if game_state.screen == AppScreen::Playing
            && game_state.arrow.is_none()
            && !game_state.round_over
            && !game_state.archer_dead
            && game_state.has_arrow_available()
        {
            game_state.charging = true;
            game_state.power = draw_power.clamp(0.1, 1.0);
        }
    });
}

#[no_mangle]
pub extern "C" fn wasm_aim_delta(yaw_delta: f32, pitch_delta: f32) {
    WASM_GAME_STATE.with(|state_cell| {
        state_cell.borrow_mut().aim_delta(yaw_delta, pitch_delta);
    });
}

#[no_mangle]
pub extern "C" fn wasm_reset() {
    WASM_GAME_STATE.with(|state_cell| {
        state_cell.borrow_mut().reset();
    });
}

#[no_mangle]
pub extern "C" fn wasm_grid_width() -> u32 {
    WASM_GAME_STATE.with(|state_cell| state_cell.borrow().config.grid.width as u32)
}

#[no_mangle]
pub extern "C" fn wasm_grid_height() -> u32 {
    WASM_GAME_STATE.with(|state_cell| state_cell.borrow().config.grid.height as u32)
}

#[no_mangle]
pub extern "C" fn wasm_is_round_over() -> u32 {
    WASM_GAME_STATE.with(|state_cell| u32::from(state_cell.borrow().round_over))
}

#[no_mangle]
pub extern "C" fn wasm_render_frame() -> usize {
    WASM_GAME_STATE.with(|state_cell| {
        WASM_FRAME_BUFFER.with(|buffer_cell| {
            let game_state = state_cell.borrow();
            let mut frame_buffer = buffer_cell.borrow_mut();
            // Render exact .exe menus & modals directly on the canvas for 1:1 native/web parity
            render_frame_with_modals(&game_state, &mut frame_buffer, true);
            frame_buffer.len()
        })
    })
}

#[no_mangle]
pub extern "C" fn wasm_frame_ptr() -> *const u8 {
    WASM_FRAME_BUFFER.with(|buffer_cell| buffer_cell.borrow().as_ptr())
}
