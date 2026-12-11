use std::fmt::Write;

use crate::engine::{launch_velocity, project_iso, wind_at, GameState, Vec3};

struct Canvas {
    width: usize,
    height: usize,
    cells: Vec<char>,
}

impl Canvas {
    fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            cells: vec![' '; width * height],
        }
    }

    fn set(&mut self, col: i32, row: i32, ch: char) {
        if col >= 0 && row >= 0 {
            let (c, r) = (col as usize, row as usize);
            if c < self.width && r < self.height {
                self.cells[r * self.width + c] = ch;
            }
        }
    }

    fn write_str(&mut self, col: i32, row: i32, text: &str) {
        for (i, ch) in text.chars().enumerate() {
            self.set(col + i as i32, row, ch);
        }
    }
}

/// Renders the entire 2.5D isometric frame + HUD into `out` in one pass.
pub fn render_frame(state: &GameState, out: &mut String) {
    out.clear();
    let grid = &state.config.grid;
    let mut canvas = Canvas::new(grid.width, grid.height);

    // Subtle isometric range floor markers (z = 0)
    for gx in (0..=18).step_by(3) {
        for gy in (-4..=4).step_by(2) {
            let (c, r) = project_iso(Vec3::new(gx as f32, gy as f32, 0.0), grid);
            if r >= 2 && r < grid.height as i32 - 2 {
                canvas.set(c, r, '.');
            }
        }
    }

    // Target stand & 2:1 aspect-compensated concentric round target
    let tpos = state.config.target.pos;
    let (tc, tr) = project_iso(tpos, grid);
    let (_, base_r) = project_iso(Vec3::new(tpos.x, tpos.y, 0.0), grid);
    for r in (tr + 2)..=base_r {
        canvas.set(tc, r, '|');
    }
    canvas.set(tc - 1, base_r, '/');
    canvas.set(tc + 1, base_r, '\\');

    for dr in -2..=2_i32 {
        for dc in -4..=4_i32 {
            // 2:1 terminal cell aspect ratio compensation
            let norm = ((dc as f32 / 2.0).powi(2) + (dr as f32).powi(2)).sqrt();
            let ch = if norm <= 0.7 {
                Some('@')
            } else if norm <= 1.5 {
                Some('o')
            } else if norm <= 2.3 {
                Some('O')
            } else {
                None
            };
            if let Some(ch) = ch {
                canvas.set(tc + dc, tr + dr, ch);
            }
        }
    }

    // Archer & bow frame
    let (ac, ar) = project_iso(state.config.archer_pos, grid);
    let (_, a_ground) = project_iso(
        Vec3::new(state.config.archer_pos.x, state.config.archer_pos.y, 0.0),
        grid,
    );
    canvas.set(ac, ar - 1, 'O');
    canvas.set(ac, ar, '|');
    canvas.set(ac + 1, ar, if state.charging { ')' } else { '>' });
    canvas.set(ac, a_ground, '^');

    // Aim reticle preview along current yaw/pitch
    let preview_dir = launch_velocity(state.yaw, state.pitch, 1.0, 1.0);
    let aim_pt = Vec3::new(
        state.config.archer_pos.x + preview_dir.x * 3.5,
        state.config.archer_pos.y + preview_dir.y * 3.5,
        (state.config.archer_pos.z + preview_dir.z * 3.5).max(0.0),
    );
    let (rc, rr) = project_iso(aim_pt, grid);
    canvas.set(rc, rr, '+');

    // Arrow trail & active arrow
    for pt in &state.trail {
        let (pc, pr) = project_iso(*pt, grid);
        canvas.set(pc, pr, '-');
    }
    if let Some(arrow) = state.arrow {
        let (xc, xr) = project_iso(arrow.pos, grid);
        canvas.set(xc, xr, '*');
    }

    // Top HUD
    let wind = wind_at(&state.config.wind, state.time);
    let wind_glyph = if wind.1 > 0.3 {
        "<="
    } else if wind.1 < -0.3 {
        "=>"
    } else {
        "=="
    };
    let hit_tag = match state.last_hit {
        Some(0) => "MISS!".to_string(),
        Some(pts) => format!("HIT +{pts}!"),
        None => String::new(),
    };
    let top_hud = format!(
        "SCORE:{:>3}  ARROWS:{}/{}  WIND:{} ({:+.1},{:+.1})  {}",
        state.score,
        state.arrows_left,
        state.config.max_arrows,
        wind_glyph,
        wind.0,
        wind.1,
        hit_tag
    );
    canvas.write_str(1, 0, &top_hud);

    // Bottom HUD (power bar + controls)
    let filled = (state.power * 10.0).round() as usize;
    let bar: String = (0..10)
        .map(|i| if i < filled { '#' } else { '-' })
        .collect();
    let bot_hud = format!(
        "PWR:[{}] {:>3}% | AIM({:+.2},{:+.2}) | LClick/Space:Charge WASD:Aim R:Reset Q:Quit",
        bar,
        (state.power * 100.0).round() as u32,
        state.yaw,
        state.pitch
    );
    canvas.write_str(1, grid.height as i32 - 1, &bot_hud);

    if state.round_over {
        let banner = format!(
            " ROUND OVER | SCORE: {} | R:Retry Q:Quit ",
            state.score
        );
        let bx = (grid.width as i32 - banner.len() as i32).max(0) / 2;
        canvas.write_str(bx, grid.height as i32 / 2, &banner);
    }

    for r in 0..grid.height {
        let start = r * grid.width;
        let line: String = canvas.cells[start..start + grid.width].iter().collect();
        let _ = write!(out, "{line}\r\n");
    }
}
