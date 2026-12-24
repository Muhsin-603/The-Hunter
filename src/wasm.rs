use std::cell::RefCell;

use crate::assets::render_frame_with_modals;
use crate::engine::{AppScreen, GameState};
use crate::levels::LevelConfig;

thread_local! {
    static WASM_GAME_STATE: RefCell<GameState> =
        RefCell::new(GameState::new(LevelConfig::level_1()));
    static WASM_FRAME_BUFFER: RefCell<String> =
        RefCell::new(String::with_capacity(32768));
}

#[no_mangle]
pub extern "C" fn wasm_init() {
    WASM_GAME_STATE.with(|state_cell| {
        *state_cell.borrow_mut() = GameState::new(LevelConfig::level_1());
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
            render_frame_with_modals(&game_state, &mut frame_buffer, false);
            frame_buffer.len()
        })
    })
}

#[no_mangle]
pub extern "C" fn wasm_frame_ptr() -> *const u8 {
    WASM_FRAME_BUFFER.with(|buffer_cell| buffer_cell.borrow().as_ptr())
}
