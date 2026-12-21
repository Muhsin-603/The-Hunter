use std::io::{self, Write};
use std::time::{Duration, Instant};

use crossterm::cursor::{Hide, MoveTo, Show};
use crossterm::event::{
    poll, read, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEventKind,
    MouseButton, MouseEventKind,
};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};

use the_hunter::assets::{
    level_select_button_rects, pause_menu_button_rects, render_frame, round_over_button_rects,
    settings_button_rects, start_menu_button_rects,
};
use the_hunter::engine::{AppScreen, GameState};
use the_hunter::levels::{available_levels, LevelConfig};

struct TerminalGuard;

impl TerminalGuard {
    fn enter() -> io::Result<Self> {
        enable_raw_mode()?;
        execute!(io::stdout(), EnterAlternateScreen, EnableMouseCapture, Hide)?;
        Ok(Self)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        let _ = execute!(io::stdout(), Show, DisableMouseCapture, LeaveAlternateScreen);
        let _ = disable_raw_mode();
    }
}

fn main() -> io::Result<()> {
    let _terminal_guard = TerminalGuard::enter()?;
    let level_config = LevelConfig::level_1();
    let mut game_state = GameState::new(level_config);
    game_state.screen = AppScreen::StartMenu;
    let mut frame_buffer = String::with_capacity(32768);
    let mut standard_output = io::stdout();

    let target_frame_duration = Duration::from_millis(33);
    let mut previous_tick_time = Instant::now();

    loop {
        while poll(Duration::ZERO)? {
            match read()? {
                Event::Mouse(mouse_event) => {
                    let grid = &game_state.config.grid;
                    if game_state.screen == AppScreen::StartMenu {
                        let rects = start_menu_button_rects(grid);
                        if matches!(mouse_event.kind, MouseEventKind::Down(MouseButton::Left)) {
                            if rects[0].contains(mouse_event.column, mouse_event.row) {
                                game_state.screen = AppScreen::LevelSelect;
                                game_state.menu_index = 0;
                            } else if rects[1].contains(mouse_event.column, mouse_event.row) {
                                game_state.screen = AppScreen::Settings;
                                game_state.menu_index = 0;
                            } else if rects[2].contains(mouse_event.column, mouse_event.row) {
                                return Ok(());
                            }
                        } else if matches!(mouse_event.kind, MouseEventKind::Moved) {
                            for (index, rect) in rects.iter().enumerate() {
                                if rect.contains(mouse_event.column, mouse_event.row) {
                                    game_state.menu_index = index;
                                }
                            }
                        }
                        continue;
                    }
                    if game_state.screen == AppScreen::LevelSelect {
                        let levels = available_levels();
                        let rects = level_select_button_rects(grid);
                        if matches!(mouse_event.kind, MouseEventKind::Down(MouseButton::Left)) {
                            for (index, rect) in rects.iter().enumerate() {
                                if rect.contains(mouse_event.column, mouse_event.row) {
                                    if index < levels.len() {
                                        game_state.load_level_index(index);
                                    } else {
                                        game_state.screen = AppScreen::StartMenu;
                                        game_state.menu_index = 0;
                                    }
                                    break;
                                }
                            }
                        } else if matches!(mouse_event.kind, MouseEventKind::Moved) {
                            for (index, rect) in rects.iter().enumerate() {
                                if rect.contains(mouse_event.column, mouse_event.row) {
                                    game_state.menu_index = index;
                                }
                            }
                        }
                        continue;
                    }
                    if game_state.screen == AppScreen::Paused {
                        let rects = pause_menu_button_rects(grid);
                        if matches!(mouse_event.kind, MouseEventKind::Down(MouseButton::Left)) {
                            if rects[0].contains(mouse_event.column, mouse_event.row) {
                                game_state.resume();
                            } else if rects[1].contains(mouse_event.column, mouse_event.row) {
                                game_state.reset();
                            } else if rects[2].contains(mouse_event.column, mouse_event.row) {
                                game_state.reset();
                                game_state.screen = AppScreen::StartMenu;
                                game_state.menu_index = 0;
                            } else if rects[3].contains(mouse_event.column, mouse_event.row) {
                                return Ok(());
                            }
                        } else if matches!(mouse_event.kind, MouseEventKind::Moved) {
                            for (index, rect) in rects.iter().enumerate() {
                                if rect.contains(mouse_event.column, mouse_event.row) {
                                    game_state.menu_index = index;
                                }
                            }
                        }
                        continue;
                    }
                    if game_state.screen == AppScreen::Playing && game_state.round_over {
                        let next_level = game_state.next_level_index();
                        let rects = round_over_button_rects(grid, next_level.is_some());
                        if matches!(mouse_event.kind, MouseEventKind::Down(MouseButton::Left)) {
                            for (index, rect) in rects.iter().enumerate() {
                                if rect.contains(mouse_event.column, mouse_event.row) {
                                    let action_index = if next_level.is_some() { index } else { index + 1 };
                                    match action_index {
                                        0 => {
                                            if let Some(next_idx) = next_level {
                                                game_state.load_level_index(next_idx);
                                            }
                                        }
                                        1 => game_state.reset(),
                                        2 => {
                                            game_state.reset();
                                            game_state.screen = AppScreen::StartMenu;
                                            game_state.menu_index = 0;
                                        }
                                        _ => return Ok(()),
                                    }
                                    break;
                                }
                            }
                        } else if matches!(mouse_event.kind, MouseEventKind::Moved) {
                            for (index, rect) in rects.iter().enumerate() {
                                if rect.contains(mouse_event.column, mouse_event.row) {
                                    game_state.menu_index = index;
                                }
                            }
                        }
                        continue;
                    }
                    if game_state.screen == AppScreen::Settings {
                        let rects = settings_button_rects(grid);
                        if matches!(mouse_event.kind, MouseEventKind::Down(MouseButton::Left)) {
                            if rects[0].contains(mouse_event.column, mouse_event.row) {
                                game_state.show_aim_arc = !game_state.show_aim_arc;
                            } else if rects[1].contains(mouse_event.column, mouse_event.row) {
                                game_state.screen = AppScreen::StartMenu;
                                game_state.menu_index = 1;
                            }
                        } else if matches!(mouse_event.kind, MouseEventKind::Moved) {
                            for (index, rect) in rects.iter().enumerate() {
                                if rect.contains(mouse_event.column, mouse_event.row) {
                                    game_state.menu_index = index;
                                }
                            }
                        }
                        continue;
                    }
                    match mouse_event.kind {
                        MouseEventKind::Moved | MouseEventKind::Drag(MouseButton::Left) => {
                            game_state.aim_from_cursor(mouse_event.column, mouse_event.row);
                        }
                        MouseEventKind::Down(MouseButton::Left) => game_state.start_charge(),
                        MouseEventKind::Up(MouseButton::Left) => game_state.release_fire(),
                        _ => {}
                    }
                }
                Event::Key(key_event) => {
                    if game_state.screen == AppScreen::StartMenu {
                        if key_event.kind == KeyEventKind::Press {
                            match key_event.code {
                                KeyCode::Char('q' | 'Q') | KeyCode::Esc => return Ok(()),
                                KeyCode::Up
                                | KeyCode::Left
                                | KeyCode::Char('w' | 'W' | 'a' | 'A') => game_state.menu_prev(),
                                KeyCode::Down
                                | KeyCode::Right
                                | KeyCode::Char('s' | 'S' | 'd' | 'D') => game_state.menu_next(),
                                KeyCode::Enter | KeyCode::Char(' ') => {
                                    match game_state.menu_index {
                                        0 => {
                                            game_state.screen = AppScreen::LevelSelect;
                                            game_state.menu_index = 0;
                                        }
                                        1 => {
                                            game_state.screen = AppScreen::Settings;
                                            game_state.menu_index = 0;
                                        }
                                        _ => return Ok(()),
                                    }
                                }
                                _ => {}
                            }
                        }
                        continue;
                    }
                    if game_state.screen == AppScreen::LevelSelect {
                        if key_event.kind == KeyEventKind::Press {
                            match key_event.code {
                                KeyCode::Esc | KeyCode::Char('q' | 'Q') => {
                                    game_state.screen = AppScreen::StartMenu;
                                    game_state.menu_index = 0;
                                }
                                KeyCode::Up
                                | KeyCode::Left
                                | KeyCode::Char('w' | 'W' | 'a' | 'A') => game_state.menu_prev(),
                                KeyCode::Down
                                | KeyCode::Right
                                | KeyCode::Char('s' | 'S' | 'd' | 'D') => game_state.menu_next(),
                                KeyCode::Enter | KeyCode::Char(' ') => {
                                    let levels = available_levels();
                                    if game_state.menu_index < levels.len() {
                                        game_state.load_level_index(game_state.menu_index);
                                    } else {
                                        game_state.screen = AppScreen::StartMenu;
                                        game_state.menu_index = 0;
                                    }
                                }
                                _ => {}
                            }
                        }
                        continue;
                    }
                    if game_state.screen == AppScreen::Paused {
                        if key_event.kind == KeyEventKind::Press {
                            match key_event.code {
                                KeyCode::Esc | KeyCode::Char('p' | 'P') => game_state.resume(),
                                KeyCode::Up
                                | KeyCode::Left
                                | KeyCode::Char('w' | 'W' | 'a' | 'A') => game_state.menu_prev(),
                                KeyCode::Down
                                | KeyCode::Right
                                | KeyCode::Char('s' | 'S' | 'd' | 'D') => game_state.menu_next(),
                                KeyCode::Enter | KeyCode::Char(' ') => match game_state.menu_index {
                                    0 => game_state.resume(),
                                    1 => game_state.reset(),
                                    2 => {
                                        game_state.reset();
                                        game_state.screen = AppScreen::StartMenu;
                                        game_state.menu_index = 0;
                                    }
                                    _ => return Ok(()),
                                },
                                _ => {}
                            }
                        }
                        continue;
                    }
                    if game_state.screen == AppScreen::Playing && game_state.round_over {
                        if key_event.kind == KeyEventKind::Press {
                            match key_event.code {
                                KeyCode::Up
                                | KeyCode::Left
                                | KeyCode::Char('w' | 'W' | 'a' | 'A') => game_state.menu_prev(),
                                KeyCode::Down
                                | KeyCode::Right
                                | KeyCode::Char('s' | 'S' | 'd' | 'D') => game_state.menu_next(),
                                KeyCode::Enter | KeyCode::Char(' ') => {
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
                                        2 => {
                                            game_state.reset();
                                            game_state.screen = AppScreen::StartMenu;
                                            game_state.menu_index = 0;
                                        }
                                        _ => return Ok(()),
                                    }
                                }
                                _ => {}
                            }
                        }
                        continue;
                    }
                    if game_state.screen == AppScreen::Settings {
                        if key_event.kind == KeyEventKind::Press {
                            match key_event.code {
                                KeyCode::Esc | KeyCode::Char('q' | 'Q') => {
                                    game_state.screen = AppScreen::StartMenu;
                                    game_state.menu_index = 1;
                                }
                                KeyCode::Up
                                | KeyCode::Left
                                | KeyCode::Char('w' | 'W' | 'a' | 'A') => game_state.menu_prev(),
                                KeyCode::Down
                                | KeyCode::Right
                                | KeyCode::Char('s' | 'S' | 'd' | 'D') => game_state.menu_next(),
                                KeyCode::Enter | KeyCode::Char(' ') => {
                                    if game_state.menu_index == 0 {
                                        game_state.show_aim_arc = !game_state.show_aim_arc;
                                    } else {
                                        game_state.screen = AppScreen::StartMenu;
                                        game_state.menu_index = 1;
                                    }
                                }
                                _ => {}
                            }
                        }
                        continue;
                    }
                    match (key_event.code, key_event.kind) {
                        (
                            KeyCode::Char('q' | 'Q' | 'p' | 'P') | KeyCode::Esc,
                            KeyEventKind::Press,
                        ) => game_state.pause(),
                        (KeyCode::Char(' '), KeyEventKind::Press) => game_state.start_charge(),
                        (KeyCode::Char(' '), KeyEventKind::Release) => game_state.release_fire(),
                        (KeyCode::Char('w' | 'W'), KeyEventKind::Press | KeyEventKind::Repeat) => {
                            game_state.aim_delta(0.0, 0.04)
                        }
                        (KeyCode::Char('s' | 'S'), KeyEventKind::Press | KeyEventKind::Repeat) => {
                            game_state.aim_delta(0.0, -0.04)
                        }
                        (KeyCode::Char('a' | 'A'), KeyEventKind::Press | KeyEventKind::Repeat) => {
                            game_state.aim_delta(0.05, 0.0)
                        }
                        (KeyCode::Char('d' | 'D'), KeyEventKind::Press | KeyEventKind::Repeat) => {
                            game_state.aim_delta(-0.05, 0.0)
                        }
                        _ => {}
                    }
                }
                _ => {}
            }
        }

        let current_time = Instant::now();
        let delta_seconds = (current_time - previous_tick_time).as_secs_f32().min(0.1);
        previous_tick_time = current_time;
        game_state.tick(delta_seconds);

        render_frame(&game_state, &mut frame_buffer);
        execute!(standard_output, MoveTo(0, 0))?;
        standard_output.write_all(frame_buffer.as_bytes())?;
        standard_output.flush()?;

        let frame_elapsed_duration = previous_tick_time.elapsed();
        if frame_elapsed_duration < target_frame_duration {
            std::thread::sleep(target_frame_duration - frame_elapsed_duration);
        }
    }
}
