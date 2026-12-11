use std::fmt::Write;

use crate::engine::{project_iso, project_iso_f, wind_at, ArcherPose, GameState, GridConfig, Vec3};

struct MixedCanvas {
    width: usize,
    height: usize,
    dot_w: usize,
    dot_h: usize,
    dots: Vec<u8>, // 0 = off, 1..=255 = grayscale luminance
    ascii: Vec<Option<(char, u8)>>,
}

impl MixedCanvas {
    fn new(width: usize, height: usize) -> Self {
        let dot_w = width * 2;
        let dot_h = height * 4;
        Self {
            width,
            height,
            dot_w,
            dot_h,
            dots: vec![0; dot_w * dot_h],
            ascii: vec![None; width * height],
        }
    }

    fn set_dot(&mut self, x: i32, y: i32, lum: u8) {
        if x >= 0 && y >= 0 {
            let (ux, uy) = (x as usize, y as usize);
            if ux < self.dot_w && uy < self.dot_h {
                self.dots[uy * self.dot_w + ux] = lum;
            }
        }
    }

    fn clear_dot(&mut self, x: i32, y: i32) {
        self.set_dot(x, y, 0);
    }

    fn draw_line_dot(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, lum: u8) {
        let dx = (x1 - x0).abs();
        let dy = -(y1 - y0).abs();
        let sx = if x0 < x1 { 1 } else { -1 };
        let sy = if y0 < y1 { 1 } else { -1 };
        let mut err = dx + dy;
        let (mut x, mut y) = (x0, y0);
        loop {
            self.set_dot(x, y, lum);
            if x == x1 && y == y1 {
                break;
            }
            let e2 = 2 * err;
            if e2 >= dy {
                err += dy;
                x += sx;
            }
            if e2 <= dx {
                err += dx;
                y += sy;
            }
        }
    }

    fn draw_shadow_ellipse(&mut self, cx: i32, cy: i32, rx: i32, ry: i32) {
        for dy in -ry..=ry {
            for dx in -rx..=rx {
                let d2 = (dx as f32 / rx.max(1) as f32).powi(2)
                    + (dy as f32 / ry.max(1) as f32).powi(2);
                if d2 <= 1.0 && ((dx + dy) & 1 == 0 || d2 < 0.45) {
                    self.set_dot(cx + dx, cy + dy, 48);
                }
            }
        }
    }

    fn set_char(&mut self, col: i32, row: i32, ch: char, lum: u8) {
        if col >= 0 && row >= 0 {
            let (c, r) = (col as usize, row as usize);
            if c < self.width && r < self.height {
                self.ascii[r * self.width + c] = Some((ch, lum));
            }
        }
    }

    fn write_str(&mut self, col: i32, row: i32, text: &str, lum: u8) {
        for (i, ch) in text.chars().enumerate() {
            self.set_char(col + i as i32, row, ch, lum);
        }
    }
}

fn project_dot(pos: Vec3, grid: &GridConfig) -> (i32, i32) {
    let (cf, rf) = project_iso_f(pos, grid);
    ((cf * 2.0).round() as i32, (rf * 4.0).round() as i32)
}

fn hash2(x: i32, y: i32) -> u32 {
    let mut h = (x as u32).wrapping_mul(374761393) ^ (y as u32).wrapping_mul(668265263);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h ^ (h >> 16)
}

fn draw_background_and_ground(canvas: &mut MixedCanvas, state: &GameState) {
    let w = canvas.dot_w as i32;
    let h = canvas.dot_h as i32;
    let horizon = (h as f32 * 0.37) as i32; // ~44 dots (row 11), keeps archer cleanly on grass

    // Sun halo (Braille) + crisp ASCII core/rays
    let (sun_x, sun_y) = (w * 80 / 100, 12);
    for dy in -8..=8_i32 {
        for dx in -8..=8_i32 {
            let d2 = dx * dx + dy * dy;
            if d2 <= 56 && d2 >= 18 && (dx + dy) & 1 == 0 {
                canvas.set_dot(sun_x + dx, sun_y + dy, 150);
            }
        }
    }
    let (sc, sr) = (sun_x / 2, sun_y / 4);
    canvas.write_str(sc - 2, sr - 1, "\\ | /", 185);
    canvas.write_str(sc - 3, sr, "--(@)--", 245);
    canvas.write_str(sc - 2, sr + 1, "/ | \\", 185);

    // Wispy ASCII + Braille clouds
    canvas.write_str(12, 2, "._.-~-._.", 140);
    canvas.write_str(10, 3, "(  ~ ~ ~  )", 115);
    canvas.write_str(44, 2, "_.-~~-._", 135);
    canvas.write_str(42, 3, "(   ~~   )", 110);

    // Layered mountain ridges (Braille slopes + ASCII crest)
    for x in 0..w {
        let fx = x as f32;
        let peak = horizon - 15 - ((fx * 0.036).sin() * 7.5 + (fx * 0.017).cos() * 5.0) as i32;
        let p = peak.clamp(6, horizon - 2);
        canvas.set_dot(x, p, 160);
        let slope = ((fx + 1.0) * 0.036).sin() - (fx * 0.036).sin();
        for y in (p + 1)..horizon {
            let lit = slope < 0.0;
            if (lit && (x + y) % 3 == 0) || (!lit && (x + y) % 2 == 0) {
                canvas.set_dot(x, y, if lit { 105 } else { 70 });
            }
        }
    }

    // Forest treeline (Braille foliage + ASCII pine tips & trunks)
    let horizon_row = horizon / 4;
    for c in 0..canvas.width as i32 {
        let h_tree = (hash2(c, 7) % 3) as i32;
        let top = (horizon_row - 1 - h_tree).max(2);
        canvas.set_char(c, top, if c % 2 == 0 { '^' } else { '*' }, 125);
        for r in (top + 1)..horizon_row {
            canvas.set_char(c, r, if (c + r) % 2 == 0 { '#' } else { 'A' }, 88);
        }
        canvas.set_char(c, horizon_row, if c % 3 == 0 { '|' } else { '_' }, 72);
    }

    // Organic hashed meadow grass & subtle pebbles (zero diagonal stripe artifact)
    for r in (horizon_row + 1)..(canvas.height as i32 - 1) {
        let depth_lum = 56 + ((r - horizon_row) * 2).min(34) as u8;
        for c in 0..canvas.width as i32 {
            let v = hash2(c, r) % 41;
            match v {
                0 => canvas.set_char(c, r, ',', depth_lum),
                1 => canvas.set_char(c, r, '\'', depth_lum + 8),
                2 => canvas.set_char(c, r, '`', depth_lum),
                3 => canvas.set_char(c, r, '.', depth_lum.saturating_sub(6)),
                _ => {
                    // Subtle Braille ground micro-texture
                    let bx = c * 2 + (v as i32 & 1);
                    let by = r * 4 + ((v as i32 >> 1) & 3);
                    if v < 12 {
                        canvas.set_dot(bx, by, depth_lum);
                    }
                }
            }
        }
    }

    // Clean isometric range lane & distance posts (5m, 10m, 15m)
    let grid = &state.config.grid;
    let (l0x, l0y) = project_dot(Vec3::new(-0.5, -1.1, 0.0), grid);
    let (l1x, l1y) = project_dot(Vec3::new(17.0, -1.1, 0.0), grid);
    let (r0x, r0y) = project_dot(Vec3::new(-0.5, 1.1, 0.0), grid);
    let (r1x, r1y) = project_dot(Vec3::new(17.0, 1.1, 0.0), grid);
    canvas.draw_line_dot(l0x, l0y, l1x, l1y, 96);
    canvas.draw_line_dot(r0x, r0y, r1x, r1y, 96);

    for (dist, label) in [(5.0_f32, "5m"), (10.0, "10m"), (15.0, "15m")] {
        let (mc, mr) = project_iso(Vec3::new(dist, 1.25, 0.0), grid);
        canvas.set_char(mc, mr, '|', 135);
        canvas.write_str(mc + 1, mr, label, 115);
    }
}

fn draw_target(canvas: &mut MixedCanvas, state: &GameState) {
    let grid = &state.config.grid;
    let tpos = state.config.target.pos;
    let (tc, tr) = project_dot(tpos, grid);
    let (bc, br) = project_dot(Vec3::new(tpos.x, tpos.y, 0.0), grid);

    // Ground shadow
    canvas.draw_shadow_ellipse(bc + 2, br + 2, 12, 3);

    // 3-legged tripod stand (Braille + crisp ASCII feet)
    canvas.draw_line_dot(tc - 3, tr + 8, bc - 8, br + 1, 155);
    canvas.draw_line_dot(tc, tr + 8, bc + 1, br + 3, 175);
    canvas.draw_line_dot(tc + 4, tr + 8, bc + 10, br + 1, 155);
    canvas.set_char((bc - 8) / 2, (br + 1) / 4, '/', 165);
    canvas.set_char((bc + 1) / 2, (br + 3) / 4, '|', 175);
    canvas.set_char((bc + 10) / 2, (br + 1) / 4, '\\', 165);

    // 3D cylindrical side thickness
    let rx = 10.0_f32;
    let ry = 13.5_f32;
    for dy in -14..=14_i32 {
        for dx in -10..=14_i32 {
            let norm = ((dx as f32 - 3.5) / rx).powi(2) + (dy as f32 / ry).powi(2);
            if norm <= 1.0 {
                canvas.set_dot(tc + dx, tr + dy, if dy > 4 { 115 } else { 150 });
            }
        }
    }

    // Concentric 3/4 angled target rings in Braille + crisp ASCII bullseye center
    for dy in -14..=14_i32 {
        for dx in -10..=10_i32 {
            let norm = ((dx as f32 / rx).powi(2) + (dy as f32 / ry).powi(2)).sqrt();
            if norm <= 1.0 {
                if norm <= 0.22 {
                    canvas.set_dot(tc + dx, tr + dy, 255);
                } else if norm <= 0.42 {
                    canvas.set_dot(tc + dx, tr + dy, 200);
                } else if norm <= 0.63 {
                    if (dx + dy) & 1 == 0 || norm < 0.56 {
                        canvas.set_dot(tc + dx, tr + dy, 155);
                    } else {
                        canvas.clear_dot(tc + dx, tr + dy);
                    }
                } else if norm <= 0.84 {
                    if (dx + dy) & 1 == 0 {
                        canvas.set_dot(tc + dx, tr + dy, 95);
                    } else {
                        canvas.clear_dot(tc + dx, tr + dy);
                    }
                } else {
                    canvas.set_dot(tc + dx, tr + dy, 240);
                }
            }
        }
    }
    let (tcc, tcr) = project_iso(tpos, grid);
    canvas.set_char(tcc, tcr, '@', 255);

    // Stuck arrows
    for hit in &state.stuck_arrows {
        let (hc, hr) = project_iso(*hit, grid);
        canvas.write_str(hc - 2, hr, "}->", 245);
    }
}

fn draw_archer(canvas: &mut MixedCanvas, state: &GameState) {
    let grid = &state.config.grid;
    let (ac, ar) = project_dot(state.config.archer_pos, grid);
    let (gc, gr) = project_dot(
        Vec3::new(state.config.archer_pos.x, state.config.archer_pos.y, 0.0),
        grid,
    );

    // Ground shadow
    canvas.draw_shadow_ellipse(gc, gr + 2, 13, 3);

    // Braille body shading (armor + tunic + greaves)
    #[rustfmt::skip]
    const ARCHER_BODY: [&str; 20] = [
        "....#.#.#.......................",
        "....#.#.#....@@@@@..............",
        ".....###....@@@@@@@.............",
        "....#####...@@##@@S.............",
        "...######..@@@@@@@@.............",
        "....#####.@@@@@@@@@.............",
        "....####.@@@@@TTTTT.............",
        "....###..@@@@TTTTTT.............",
        "....##..@@@@@TTtTTT.............",
        ".......@@@@@@TTTTTt.............",
        "......TTTt@@@@TTTTT@............",
        ".....TTTTTTt@@@@@@HH............",
        ".....TTTTTTTT@@@@@HHH...........",
        "....TTTTTtTTTT@...HHHH..........",
        "....tTTTT..TTT....HHH...........",
        "...HHHtt..........HHH...........",
        "...HHH............HHHH..........",
        "..HHHH............HHHH..........",
        "..HHHHH...........HHHHH.........",
        "................................",
    ];

    let ox = ac - 12;
    let oy = ar - 11;
    for (sy, row) in ARCHER_BODY.iter().enumerate() {
        for (sx, ch) in row.chars().enumerate() {
            let lum = match ch {
                '@' => Some(215),
                'H' => Some(235),
                '#' => Some(185),
                'S' => Some(245),
                'T' => Some(155),
                't' => {
                    if (sx + sy) & 1 == 0 {
                        Some(105)
                    } else {
                        None
                    }
                }
                _ => None,
            };
            if let Some(l) = lum {
                canvas.set_dot(ox + sx as i32, oy + sy as i32, l);
            }
        }
    }

    // Crisp ASCII detail accents (quiver fletchings, helmet crest)
    let (acc, acr) = project_iso(state.config.archer_pos, grid);
    canvas.write_str(acc - 5, acr - 3, "\\|/", 220);
    canvas.write_str(acc - 1, acr - 3, "_===_", 235);

    // Animated bow, string, and draw hand
    let pose = state.archer_pose();
    let (pull, bow_x, bow_y) = match pose {
        ArcherPose::Idle => (0, ox + 26, oy + 6),
        ArcherPose::Charging(0) => (2, ox + 26, oy + 6),
        ArcherPose::Charging(1) => (4, ox + 26, oy + 6),
        ArcherPose::Charging(_) => (6, ox + 26, oy + 6),
        ArcherPose::Release => (0, ox + 27, oy + 5),
    };

    canvas.draw_line_dot(ox + 18, oy + 6, bow_x - 1, bow_y, 200);
    canvas.draw_line_dot(bow_x - 2, bow_y - 6, bow_x + 1, bow_y - 3, 235);
    canvas.draw_line_dot(bow_x + 1, bow_y - 3, bow_x + 1, bow_y + 3, 245);
    canvas.draw_line_dot(bow_x + 1, bow_y + 3, bow_x - 2, bow_y + 6, 235);

    let draw_x = bow_x - 2 - pull;
    canvas.draw_line_dot(bow_x - 2, bow_y - 6, draw_x, bow_y, 210);
    canvas.draw_line_dot(draw_x, bow_y, bow_x - 2, bow_y + 6, 210);
    if pose != ArcherPose::Release && state.arrow.is_none() && state.arrows_left > 0 {
        canvas.draw_line_dot(draw_x, bow_y, bow_x + 5 - pull / 2, bow_y, 255);
        canvas.set_dot(bow_x + 6 - pull / 2, bow_y, 255);
    }

    // 3D Ballistic Trajectory Arc + Ground Shadow + Target-Lock Feedback
    if state.arrow.is_none() && !state.round_over {
        let (arc, hit, ground_land) = state.preview_trajectory_with_hit(42);
        for (i, pt) in arc.iter().enumerate() {
            let (fx, fy) = project_dot(*pt, grid);
            let (sx, sy) = project_dot(Vec3::new(pt.x, pt.y, 0.0), grid);

            // Ground shadow arc on z = 0
            if i % 2 == 0 {
                canvas.set_dot(sx, sy, 85);
            }
            // Elevated flight arc
            canvas.set_dot(fx, fy, 250);
            if i % 2 == 0 {
                canvas.set_dot(fx + 1, fy, 210);
            }
        }

        if let Some((pts, hit_pos)) = hit {
            let (hc, hr) = project_iso(hit_pos, grid);
            canvas.write_str(hc - 1, hr, "[+]", 255);
            canvas.write_str(hc + 3, hr - 1, &format!("+{pts}"), 255);
        } else if let Some(gpos) = ground_land {
            let (gc_land, gr_land) = project_iso(gpos, grid);
            canvas.write_str(gc_land - 1, gr_land, "(o)", 215);
        }
    }
}

fn draw_flying_arrow(canvas: &mut MixedCanvas, state: &GameState) {
    let grid = &state.config.grid;
    let len = state.trail.len();
    for (i, pt) in state.trail.iter().enumerate() {
        let (fx, fy) = project_dot(*pt, grid);
        let (sx, sy) = project_dot(Vec3::new(pt.x, pt.y, 0.0), grid);
        let lum = (120 + (i * 125 / len.max(1))) as u8;
        canvas.set_dot(fx, fy, lum);
        canvas.set_dot(sx, sy, 75);
    }
    if let Some(arrow) = state.arrow {
        let (ac, ar) = project_iso(arrow.pos, grid);
        canvas.write_str(ac - 1, ar, "->", 255);
    }
}

fn draw_hud(canvas: &mut MixedCanvas, state: &GameState) {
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
        " SCORE:{:>3}  |  ARROWS:{}/{}  |  WIND:{} ({:+.1},{:+.1})  |  {}",
        state.score,
        state.arrows_left,
        state.config.max_arrows,
        wind_glyph,
        wind.0,
        wind.1,
        hit_tag
    );
    canvas.write_str(0, 0, &top_hud, 245);

    let filled = (state.power * 12.0).round() as usize;
    let bar: String = (0..12)
        .map(|i| if i < filled { '#' } else { '-' })
        .collect();
    let bot_hud = format!(
        " PWR:[{}] {:>3}% | AIM({:+.2},{:+.2}) | LClick/Space:Charge  Mouse/WASD:Aim  R:Reset  Q:Quit",
        bar,
        (state.power * 100.0).round() as u32,
        state.yaw,
        state.pitch
    );
    canvas.write_str(0, canvas.height as i32 - 1, &bot_hud, 240);

    if state.round_over {
        let banner = format!(
            " [ ROUND OVER | FINAL SCORE: {} | R:Retry  Q:Quit ] ",
            state.score
        );
        let bx = (canvas.width as i32 - banner.len() as i32).max(0) / 2;
        canvas.write_str(bx, canvas.height as i32 / 2, &banner, 255);
    }
}

fn encode_mixed_ansi(canvas: &MixedCanvas, out: &mut String) {
    const BIT_MAP: [(usize, usize, u8); 8] = [
        (0, 0, 0x01),
        (0, 1, 0x02),
        (0, 2, 0x04),
        (1, 0, 0x08),
        (1, 1, 0x10),
        (1, 2, 0x20),
        (0, 3, 0x40),
        (1, 3, 0x80),
    ];

    out.push_str("\x1b[48;2;12;12;14m");
    let mut last_lum: Option<u8> = None;

    for r in 0..canvas.height {
        for c in 0..canvas.width {
            let (ch, lum) = if let Some(ov) = canvas.ascii[r * canvas.width + c] {
                ov
            } else {
                let mut mask = 0u8;
                let mut max_lum = 0u8;
                let base_x = c * 2;
                let base_y = r * 4;
                for &(dx, dy, bit) in &BIT_MAP {
                    let l = canvas.dots[(base_y + dy) * canvas.dot_w + (base_x + dx)];
                    if l > 0 {
                        mask |= bit;
                        if l > max_lum {
                            max_lum = l;
                        }
                    }
                }
                if mask == 0 {
                    (' ', 0)
                } else {
                    (char::from_u32(0x2800 + mask as u32).unwrap_or(' '), max_lum)
                }
            };

            if ch != ' ' && last_lum != Some(lum) {
                let _ = write!(out, "\x1b[38;2;{lum};{lum};{lum}m");
                last_lum = Some(lum);
            }
            out.push(ch);
        }
        if r + 1 < canvas.height {
            out.push_str("\r\n");
        }
    }
    out.push_str("\x1b[0m");
}

/// Renders the entire 2.5D mixed ASCII + Braille grayscale frame + HUD into `out` in one pass.
pub fn render_frame(state: &GameState, out: &mut String) {
    out.clear();
    let grid = &state.config.grid;
    let mut canvas = MixedCanvas::new(grid.width, grid.height);

    draw_background_and_ground(&mut canvas, state);
    draw_target(&mut canvas, state);
    draw_archer(&mut canvas, state);
    draw_flying_arrow(&mut canvas, state);
    draw_hud(&mut canvas, state);
    encode_mixed_ansi(&canvas, out);
}
