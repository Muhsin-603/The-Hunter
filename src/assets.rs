use std::fmt::Write;

use crate::engine::{project_iso_f, wind_at, ArcherPose, GameState, GridConfig, Vec3};

struct BrailleCanvas {
    width: usize,
    height: usize,
    dot_w: usize,
    dot_h: usize,
    dots: Vec<u8>, // 0 = off, 1..=255 = grayscale luminance
    overlay: Vec<Option<(char, u8)>>,
}

impl BrailleCanvas {
    fn new(width: usize, height: usize) -> Self {
        let dot_w = width * 2;
        let dot_h = height * 4;
        Self {
            width,
            height,
            dot_w,
            dot_h,
            dots: vec![0; dot_w * dot_h],
            overlay: vec![None; width * height],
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

    fn draw_line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, lum: u8) {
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

    fn write_overlay(&mut self, col: i32, row: i32, text: &str, lum: u8) {
        if row < 0 || row as usize >= self.height {
            return;
        }
        let r = row as usize;
        for (i, ch) in text.chars().enumerate() {
            let c = col + i as i32;
            if c >= 0 && (c as usize) < self.width {
                self.overlay[r * self.width + c as usize] = Some((ch, lum));
            }
        }
    }
}

fn project_dot(pos: Vec3, grid: &GridConfig) -> (i32, i32) {
    let (cf, rf) = project_iso_f(pos, grid);
    ((cf * 2.0).round() as i32, (rf * 4.0).round() as i32)
}

fn draw_background_and_ground(canvas: &mut BrailleCanvas, state: &GameState) {
    let w = canvas.dot_w as i32;
    let h = canvas.dot_h as i32;
    let horizon = (h as f32 * 0.45) as i32;

    // Sun & soft halo
    let (sun_x, sun_y) = (w * 78 / 100, 14);
    for dy in -9..=9_i32 {
        for dx in -9..=9_i32 {
            let d2 = dx * dx + dy * dy;
            if d2 <= 25 {
                canvas.set_dot(sun_x + dx, sun_y + dy, 245);
            } else if d2 <= 64 && (dx + dy) & 1 == 0 {
                canvas.set_dot(sun_x + dx, sun_y + dy, 165);
            }
        }
    }

    // Wispy sky clouds (dithered)
    for (cx, cy, rx, ry) in [(34, 12, 16, 4), (104, 9, 20, 4)] {
        for dy in -ry..=ry {
            for dx in -rx..=rx {
                let d2 = (dx as f32 / rx as f32).powi(2) + (dy as f32 / ry as f32).powi(2);
                if d2 <= 1.0 && ((dx * 3 + dy) % 3 == 0 || d2 < 0.4) {
                    canvas.set_dot(cx + dx, cy + dy, 130);
                }
            }
        }
    }

    // Distant layered mountain ridges with lit/shaded slopes
    for x in 0..w {
        let fx = x as f32;
        let peak = horizon - 18 - ((fx * 0.036).sin() * 8.5 + (fx * 0.017).cos() * 6.0) as i32;
        let p = peak.clamp(6, horizon - 2);
        canvas.set_dot(x, p, 160);
        canvas.set_dot(x, p + 1, 135);
        let slope = ((fx + 1.0) * 0.036).sin() - (fx * 0.036).sin();
        for y in (p + 2)..horizon {
            let lit = slope < 0.0;
            if (lit && (x + y) % 3 == 0) || (!lit && (x + y) % 2 == 0) {
                canvas.set_dot(x, y, if lit { 105 } else { 72 });
            }
        }
    }

    // Dense pine/forest treeline silhouette
    for x in 0..w {
        let fx = x as f32;
        let tree_h = 6 + ((fx * 0.28).sin().abs() * 5.0 + (fx * 0.11).cos().abs() * 4.0) as i32;
        let top = (horizon - tree_h).max(0);
        for y in top..=horizon {
            let edge = y == top || y == top + 1;
            if edge || (x + y * 2) % 3 != 0 {
                canvas.set_dot(x, y, if edge { 125 } else { 82 });
            }
        }
    }

    // Horizon line
    canvas.draw_line(0, horizon, w - 1, horizon, 105);

    // Steady isometric meadow texture (zero time-varying flicker)
    for y in (horizon + 2)..(h - 4) {
        let depth = (y - horizon) as f32 / (h - horizon).max(1) as f32;
        let lum = (54.0 + depth * 36.0) as u8;
        for x in 0..w {
            if (x * 19 + y * 37) % 23 == 0 {
                canvas.set_dot(x, y, lum);
                canvas.set_dot(x, y - 1, lum.saturating_add(14));
            }
        }
    }

    // Clean isometric firing-lane borders & distance markers
    let grid = &state.config.grid;
    let (l0x, l0y) = project_dot(Vec3::new(-0.5, -1.1, 0.0), grid);
    let (l1x, l1y) = project_dot(Vec3::new(17.0, -1.1, 0.0), grid);
    let (r0x, r0y) = project_dot(Vec3::new(-0.5, 1.1, 0.0), grid);
    let (r1x, r1y) = project_dot(Vec3::new(17.0, 1.1, 0.0), grid);
    canvas.draw_line(l0x, l0y, l1x, l1y, 92);
    canvas.draw_line(r0x, r0y, r1x, r1y, 92);

    for d in [4.0_f32, 8.0, 12.0, 16.0] {
        let (mx, my) = project_dot(Vec3::new(d, 0.0, 0.0), grid);
        canvas.draw_line(mx - 2, my, mx + 2, my, 115);
        canvas.draw_line(mx, my - 2, mx, my + 2, 115);
    }
}

fn draw_target(canvas: &mut BrailleCanvas, state: &GameState) {
    let grid = &state.config.grid;
    let tpos = state.config.target.pos;
    let (tc, tr) = project_dot(tpos, grid);
    let (bc, br) = project_dot(Vec3::new(tpos.x, tpos.y, 0.0), grid);

    // Ground shadow
    canvas.draw_shadow_ellipse(bc + 2, br + 2, 12, 3);

    // 3-legged tripod stand (ref/target.jpg)
    canvas.draw_line(tc - 3, tr + 8, bc - 8, br + 1, 155);
    canvas.draw_line(tc - 2, tr + 8, bc - 7, br + 1, 130);
    canvas.draw_line(tc, tr + 8, bc + 1, br + 3, 175);
    canvas.draw_line(tc + 4, tr + 8, bc + 10, br + 1, 155);

    // 3D cylindrical side thickness
    let rx = 10.0_f32;
    let ry = 13.5_f32;
    for dy in -14..=14_i32 {
        for dx in -10..=14_i32 {
            let norm = ((dx as f32 - 3.5) / rx).powi(2) + (dy as f32 / ry).powi(2);
            if norm <= 1.0 {
                let shade = if dy > 4 { 115 } else { 150 };
                canvas.set_dot(tc + dx, tr + dy, shade);
            }
        }
    }

    // Concentric 3/4 angled target rings (grayscale shades of white)
    for dy in -14..=14_i32 {
        for dx in -10..=10_i32 {
            let norm = ((dx as f32 / rx).powi(2) + (dy as f32 / ry).powi(2)).sqrt();
            if norm <= 1.0 {
                if norm <= 0.22 {
                    canvas.set_dot(tc + dx, tr + dy, 255); // Bullseye bright white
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
                    canvas.set_dot(tc + dx, tr + dy, 240); // Outer white rim
                }
            }
        }
    }

    // Stuck arrows embedded in target face
    for hit in &state.stuck_arrows {
        let (hx, hy) = project_dot(*hit, grid);
        canvas.draw_line(hx, hy, hx - 7, hy - 2, 245);
        canvas.set_dot(hx - 7, hy - 3, 255);
        canvas.set_dot(hx - 7, hy - 1, 255);
    }
}

fn draw_archer(canvas: &mut BrailleCanvas, state: &GameState) {
    let grid = &state.config.grid;
    let (ac, ar) = project_dot(state.config.archer_pos, grid);
    let (gc, gr) = project_dot(
        Vec3::new(state.config.archer_pos.x, state.config.archer_pos.y, 0.0),
        grid,
    );

    // Ground shadow
    canvas.draw_shadow_ellipse(gc, gr + 2, 13, 3);

    // High-detail kneeling armored hunter in Braille (from ref/archer.jpg)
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
                '@' => Some(215), // Steel armor
                'H' => Some(235), // Helmet / greaves highlight
                '#' => Some(185), // Quiver / armor mid
                'S' => Some(245), // Face
                'T' => Some(155), // Tunic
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

    // Animated bow, string, and draw hand
    let pose = state.archer_pose();
    let (pull, bow_x, bow_y) = match pose {
        ArcherPose::Idle => (0, ox + 26, oy + 6),
        ArcherPose::Charging(0) => (2, ox + 26, oy + 6),
        ArcherPose::Charging(1) => (4, ox + 26, oy + 6),
        ArcherPose::Charging(_) => (6, ox + 26, oy + 6),
        ArcherPose::Release => (0, ox + 27, oy + 5),
    };

    // Extended bow arm
    canvas.draw_line(ox + 18, oy + 6, bow_x - 1, bow_y, 200);
    canvas.draw_line(ox + 18, oy + 7, bow_x - 1, bow_y + 1, 170);

    // Curved recurve bow limbs
    canvas.draw_line(bow_x - 2, bow_y - 6, bow_x + 1, bow_y - 3, 235);
    canvas.draw_line(bow_x + 1, bow_y - 3, bow_x + 1, bow_y + 3, 245);
    canvas.draw_line(bow_x + 1, bow_y + 3, bow_x - 2, bow_y + 6, 235);

    // Bowstring & nocked arrow
    let draw_x = bow_x - 2 - pull;
    canvas.draw_line(bow_x - 2, bow_y - 6, draw_x, bow_y, 210);
    canvas.draw_line(draw_x, bow_y, bow_x - 2, bow_y + 6, 210);
    if pose != ArcherPose::Release && state.arrow.is_none() && state.arrows_left > 0 {
        canvas.draw_line(draw_x, bow_y, bow_x + 5 - pull / 2, bow_y, 255);
        canvas.set_dot(bow_x + 6 - pull / 2, bow_y, 255);
    }

    // 3D Ballistic Trajectory Arc: elevated bright flight arc + ground shadow arc + [+] impact
    if state.arrow.is_none() && !state.round_over {
        let arc = state.preview_trajectory(30);
        let len = arc.len();
        for (i, pt) in arc.iter().enumerate() {
            let (fx, fy) = project_dot(*pt, grid);
            let (sx, sy) = project_dot(Vec3::new(pt.x, pt.y, 0.0), grid);

            // Ground shadow arc directly under flight path
            if i % 2 == 0 {
                canvas.set_dot(sx, sy, 85);
            }

            // Elevated bright-white flight arc
            let is_end = i + 1 == len;
            if is_end {
                canvas.draw_line(fx, fy, sx, sy, 90); // Vertical height drop-line at end
                canvas.draw_line(fx - 2, fy, fx + 2, fy, 255);
                canvas.draw_line(fx, fy - 2, fx, fy + 2, 255);
            } else {
                canvas.set_dot(fx, fy, 250);
                if i % 2 == 0 {
                    canvas.set_dot(fx + 1, fy, 215);
                }
            }
        }
    }
}

fn draw_flying_arrow(canvas: &mut BrailleCanvas, state: &GameState) {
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
        let (ax, ay) = project_dot(arrow.pos, grid);
        canvas.draw_line(ax - 3, ay, ax + 1, ay, 255);
        canvas.set_dot(ax + 1, ay - 1, 255);
        canvas.set_dot(ax + 1, ay + 1, 255);
    }
}

fn draw_hud(canvas: &mut BrailleCanvas, state: &GameState) {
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
    canvas.write_overlay(0, 0, &top_hud, 245);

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
    canvas.write_overlay(0, canvas.height as i32 - 1, &bot_hud, 240);

    if state.round_over {
        let banner = format!(
            " [ ROUND OVER | FINAL SCORE: {} | R:Retry  Q:Quit ] ",
            state.score
        );
        let bx = (canvas.width as i32 - banner.len() as i32).max(0) / 2;
        canvas.write_overlay(bx, canvas.height as i32 / 2, &banner, 255);
    }
}

fn encode_braille_ansi(canvas: &BrailleCanvas, out: &mut String) {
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
            let (ch, lum) = if let Some(ov) = canvas.overlay[r * canvas.width + c] {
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

/// Renders the entire 2.5D high-res Braille grayscale frame + HUD into `out` in one pass.
pub fn render_frame(state: &GameState, out: &mut String) {
    out.clear();
    let grid = &state.config.grid;
    let mut canvas = BrailleCanvas::new(grid.width, grid.height);

    draw_background_and_ground(&mut canvas, state);
    draw_target(&mut canvas, state);
    draw_archer(&mut canvas, state);
    draw_flying_arrow(&mut canvas, state);
    draw_hud(&mut canvas, state);
    encode_braille_ansi(&canvas, out);
}
