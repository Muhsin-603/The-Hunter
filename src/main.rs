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

use the_hunter::assets::render_frame;
use the_hunter::engine::{GameState, LevelConfig};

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
    let mut frame_buffer = String::with_capacity(32768);
    let mut standard_output = io::stdout();

    let target_frame_duration = Duration::from_millis(33);
    let mut previous_tick_time = Instant::now();

    loop {
        while poll(Duration::ZERO)? {
            match read()? {
                Event::Mouse(mouse_event) => match mouse_event.kind {
                    MouseEventKind::Moved | MouseEventKind::Drag(MouseButton::Left) => {
                        game_state.aim_from_cursor(mouse_event.column, mouse_event.row);
                    }
                    MouseEventKind::Down(MouseButton::Left) => game_state.start_charge(),
                    MouseEventKind::Up(MouseButton::Left) => game_state.release_fire(),
                    _ => {}
                },
                Event::Key(key_event) => match (key_event.code, key_event.kind) {
                    (KeyCode::Char('q' | 'Q') | KeyCode::Esc, KeyEventKind::Press) => {
                        return Ok(())
                    }
                    (KeyCode::Char('r' | 'R'), KeyEventKind::Press) => game_state.reset(),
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
                },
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
