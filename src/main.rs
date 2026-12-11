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
    let _guard = TerminalGuard::enter()?;
    let config = LevelConfig::level_1();
    let mut state = GameState::new(config);
    let mut frame_buf = String::with_capacity(config.grid.width * config.grid.height * 24);
    let mut stdout = io::stdout();

    let tick_dur = Duration::from_millis(33);
    let mut last_tick = Instant::now();

    loop {
        while poll(Duration::ZERO)? {
            match read()? {
                Event::Mouse(m) => match m.kind {
                    MouseEventKind::Moved | MouseEventKind::Drag(MouseButton::Left) => {
                        state.aim_from_cursor(m.column, m.row);
                    }
                    MouseEventKind::Down(MouseButton::Left) => state.start_charge(),
                    MouseEventKind::Up(MouseButton::Left) => state.release_fire(),
                    _ => {}
                },
                Event::Key(k) => match (k.code, k.kind) {
                    (KeyCode::Char('q' | 'Q') | KeyCode::Esc, KeyEventKind::Press) => {
                        return Ok(())
                    }
                    (KeyCode::Char('r' | 'R'), KeyEventKind::Press) => state.reset(),
                    (KeyCode::Char(' '), KeyEventKind::Press) => state.start_charge(),
                    (KeyCode::Char(' '), KeyEventKind::Release) => state.release_fire(),
                    (KeyCode::Char('w' | 'W'), KeyEventKind::Press | KeyEventKind::Repeat) => {
                        state.aim_delta(0.0, 0.04)
                    }
                    (KeyCode::Char('s' | 'S'), KeyEventKind::Press | KeyEventKind::Repeat) => {
                        state.aim_delta(0.0, -0.04)
                    }
                    (KeyCode::Char('a' | 'A'), KeyEventKind::Press | KeyEventKind::Repeat) => {
                        state.aim_delta(0.05, 0.0)
                    }
                    (KeyCode::Char('d' | 'D'), KeyEventKind::Press | KeyEventKind::Repeat) => {
                        state.aim_delta(-0.05, 0.0)
                    }
                    _ => {}
                },
                _ => {}
            }
        }

        let now = Instant::now();
        let dt = (now - last_tick).as_secs_f32().min(0.1);
        last_tick = now;
        state.tick(dt);

        render_frame(&state, &mut frame_buf);
        execute!(stdout, MoveTo(0, 0))?;
        stdout.write_all(frame_buf.as_bytes())?;
        stdout.flush()?;

        let elapsed = last_tick.elapsed();
        if elapsed < tick_dur {
            std::thread::sleep(tick_dur - elapsed);
        }
    }
}
