use std::fmt::Write;

use crate::engine::{
    arrow_screen_angle, comic_shake, cube_world_corners, knight_fall_to_knees_progress,
    launch_velocity, project_iso, project_iso_f, wind_at, AppScreen, ArcherPose, Arrow,
    CubeBossPhase, GameState, KnightHairVariant, KnightPhase, SeagullPhase, Vec3,
    CUBE_FACE_COLORS, CUBE_FACE_INDICES,
};
use crate::levels::{available_levels, GridConfig, LevelMode, TargetSprite};

#[path = "sixel_sprites.rs"]
mod sixel_sprites;

#[path = "knight_sprites.rs"]
mod knight_sprites;

type RgbColor = (u8, u8, u8);

const TERMINAL_BACKGROUND_COLOR: RgbColor = (12, 12, 14);

struct MixedCanvas {
    width: usize,
    height: usize,
    dot_width: usize,
    dot_height: usize,
    braille_dot_luminances: Vec<u8>, // 0 = off, 1..=255 = grayscale luminance
    overlay_cells: Vec<Option<(char, RgbColor, Option<RgbColor>)>>,
}

impl MixedCanvas {
    fn new(width: usize, height: usize) -> Self {
        let dot_width = width * 2;
        let dot_height = height * 4;
        Self {
            width,
            height,
            dot_width,
            dot_height,
            braille_dot_luminances: vec![0; dot_width * dot_height],
            overlay_cells: vec![None; width * height],
        }
    }

    fn set_dot(&mut self, dot_x: i32, dot_y: i32, luminance: u8) {
        if dot_x >= 0 && dot_y >= 0 {
            let (unsigned_x, unsigned_y) = (dot_x as usize, dot_y as usize);
            if unsigned_x < self.dot_width && unsigned_y < self.dot_height {
                self.braille_dot_luminances[unsigned_y * self.dot_width + unsigned_x] = luminance;
            }
        }
    }

    fn draw_line_dot(&mut self, start_x: i32, start_y: i32, end_x: i32, end_y: i32, luminance: u8) {
        let delta_x = (end_x - start_x).abs();
        let negative_delta_y = -(end_y - start_y).abs();
        let step_x = if start_x < end_x { 1 } else { -1 };
        let step_y = if start_y < end_y { 1 } else { -1 };
        let mut line_error = delta_x + negative_delta_y;
        let (mut current_x, mut current_y) = (start_x, start_y);
        loop {
            self.set_dot(current_x, current_y, luminance);
            if current_x == end_x && current_y == end_y {
                break;
            }
            let doubled_error = 2 * line_error;
            if doubled_error >= negative_delta_y {
                line_error += negative_delta_y;
                current_x += step_x;
            }
            if doubled_error <= delta_x {
                line_error += delta_x;
                current_y += step_y;
            }
        }
    }

    fn draw_contact_shadow(
        &mut self,
        center_x: i32,
        center_y: i32,
        base_radius_x: i32,
        base_radius_y: i32,
        altitude_z: f32,
        fade_progress: f32,
    ) {
        let visibility = (1.0 - fade_progress.clamp(0.0, 1.0)).clamp(0.0, 1.0);
        if visibility <= 0.05 {
            return;
        }
        let height_ratio = (altitude_z.max(0.0) / 8.0).clamp(0.0, 1.0);
        let altitude_scale = 1.0 - height_ratio * 0.55;
        let scaled_radius_x = ((base_radius_x as f32) * altitude_scale).round().max(2.0) as i32;
        let scaled_radius_y = ((base_radius_y as f32) * altitude_scale).round().max(1.0) as i32;
        let shadow_strength = visibility * (1.0 - height_ratio * 0.45);
        let core_luminance = (48.0 * shadow_strength).round().clamp(16.0, 48.0) as u8;
        let rim_luminance = (32.0 * shadow_strength).round().clamp(14.0, 32.0) as u8;
        let inverse_radius_x = 1.0 / scaled_radius_x.max(1) as f32;
        let inverse_radius_y = 1.0 / scaled_radius_y.max(1) as f32;

        for offset_y in -scaled_radius_y..=scaled_radius_y {
            for offset_x in -scaled_radius_x..=scaled_radius_x {
                let normalized_distance_squared = (offset_x as f32 * inverse_radius_x).powi(2)
                    + (offset_y as f32 * inverse_radius_y).powi(2);
                if normalized_distance_squared > 1.0 {
                    continue;
                }
                let is_inner_core = normalized_distance_squared < 0.42;
                let passes_ordered_dither = if shadow_strength > 0.65 {
                    (offset_x + offset_y) & 1 == 0
                } else {
                    (offset_x.rem_euclid(2) == 0) && (offset_y.rem_euclid(2) == 0)
                };
                if is_inner_core && shadow_strength > 0.5 {
                    self.set_dot(center_x + offset_x, center_y + offset_y, core_luminance);
                } else if passes_ordered_dither {
                    self.set_dot(center_x + offset_x, center_y + offset_y, rim_luminance);
                }
            }
        }
    }

    fn set_char(&mut self, column: i32, row: i32, character: char, luminance: u8) {
        self.set_char_color(column, row, character, (luminance, luminance, luminance));
    }

    fn set_char_color(
        &mut self,
        column: i32,
        row: i32,
        character: char,
        foreground_color: RgbColor,
    ) {
        if column >= 0 && row >= 0 {
            let (col_index, row_index) = (column as usize, row as usize);
            if col_index < self.width && row_index < self.height {
                self.overlay_cells[row_index * self.width + col_index] =
                    Some((character, foreground_color, None));
            }
        }
    }

    fn set_halfblock_color(
        &mut self,
        column: i32,
        row: i32,
        top_pixel_color: Option<RgbColor>,
        bottom_pixel_color: Option<RgbColor>,
    ) {
        if column >= 0 && row >= 0 {
            let (col_index, row_index) = (column as usize, row as usize);
            if col_index < self.width && row_index < self.height {
                let cell_value = match (top_pixel_color, bottom_pixel_color) {
                    (Some(top_color), Some(bottom_color)) => {
                        Some(('\u{2580}', top_color, Some(bottom_color)))
                    }
                    (Some(top_color), None) => Some(('\u{2580}', top_color, None)),
                    (None, Some(bottom_color)) => Some(('\u{2584}', bottom_color, None)),
                    (None, None) => None,
                };
                if let Some(rendered_cell) = cell_value {
                    self.overlay_cells[row_index * self.width + col_index] = Some(rendered_cell);
                }
            }
        }
    }

    fn set_halfblock_pixel(&mut self, pixel_x: i32, pixel_y: i32, pixel_color: RgbColor) {
        if pixel_x < 0 || pixel_y < 0 {
            return;
        }
        let column = pixel_x as usize;
        let row = (pixel_y / 2) as usize;
        let is_bottom_half = (pixel_y % 2) == 1;
        if column >= self.width || row >= self.height {
            return;
        }
        let cell_index = row * self.width + column;
        let (existing_top, existing_bottom) = match self.overlay_cells[cell_index] {
            Some(('\u{2580}', top_color, bottom_color)) => (Some(top_color), bottom_color),
            Some(('\u{2584}', bottom_color, _)) => (None, Some(bottom_color)),
            _ => (None, None),
        };
        let (next_top, next_bottom) = if is_bottom_half {
            (existing_top, Some(pixel_color))
        } else {
            (Some(pixel_color), existing_bottom)
        };
        self.set_halfblock_color(column as i32, row as i32, next_top, next_bottom);
    }

    fn write_str(&mut self, start_column: i32, row: i32, text: &str, luminance: u8) {
        for (char_offset, character) in text.chars().enumerate() {
            self.set_char(start_column + char_offset as i32, row, character, luminance);
        }
    }
}

fn project_dot(world_position: Vec3, grid: &GridConfig) -> (i32, i32) {
    let (column_float, row_float) = project_iso_f(world_position, grid);
    (
        (column_float * 2.0).round() as i32,
        (row_float * 4.0).round() as i32,
    )
}

fn deterministic_hash_2d(coord_x: i32, coord_y: i32) -> u32 {
    let mut hash_value =
        (coord_x as u32).wrapping_mul(374761393) ^ (coord_y as u32).wrapping_mul(668265263);
    hash_value = (hash_value ^ (hash_value >> 13)).wrapping_mul(1274126177);
    hash_value ^ (hash_value >> 16)
}

fn draw_background_and_ground(canvas: &mut MixedCanvas, game_state: &GameState) {
    let dot_width = canvas.dot_width as i32;
    let dot_height = canvas.dot_height as i32;
    let horizon_dot_y = (dot_height as f32 * 0.37) as i32;

    // Wispy ASCII clouds
    canvas.write_str(12, 2, "._.-~-._.", 140);
    canvas.write_str(10, 3, "(  ~ ~ ~  )", 115);
    canvas.write_str(44, 2, "_.-~~-._", 135);
    canvas.write_str(42, 3, "(   ~~   )", 110);

    // Layered mountain ridges (Braille slopes + crest)
    for dot_x in 0..dot_width {
        let dot_x_float = dot_x as f32;
        let raw_peak_y = horizon_dot_y
            - 15
            - ((dot_x_float * 0.036).sin() * 7.5 + (dot_x_float * 0.017).cos() * 5.0) as i32;
        let ridge_peak_y = raw_peak_y.clamp(6, horizon_dot_y - 2);
        canvas.set_dot(dot_x, ridge_peak_y, 160);
        let ridge_slope = ((dot_x_float + 1.0) * 0.036).sin() - (dot_x_float * 0.036).sin();
        for dot_y in (ridge_peak_y + 1)..horizon_dot_y {
            let is_sunlit_slope = ridge_slope < 0.0;
            if (is_sunlit_slope && (dot_x + dot_y) % 3 == 0)
                || (!is_sunlit_slope && (dot_x + dot_y) % 2 == 0)
            {
                let slope_luminance = if is_sunlit_slope { 105 } else { 70 };
                canvas.set_dot(dot_x, dot_y, slope_luminance);
            }
        }
    }

    // Forest treeline (ASCII pine tips & trunks)
    let horizon_row = horizon_dot_y / 4;
    for column in 0..canvas.width as i32 {
        let tree_extra_height = (deterministic_hash_2d(column, 7) % 3) as i32;
        let tree_top_row = (horizon_row - 1 - tree_extra_height).max(2);
        let tip_character = if column % 2 == 0 { '^' } else { '*' };
        canvas.set_char(column, tree_top_row, tip_character, 125);
        for tree_row in (tree_top_row + 1)..horizon_row {
            let foliage_character = if (column + tree_row) % 2 == 0 {
                '#'
            } else {
                'A'
            };
            canvas.set_char(column, tree_row, foliage_character, 88);
        }
        let trunk_character = if column % 3 == 0 { '|' } else { '_' };
        canvas.set_char(column, horizon_row, trunk_character, 72);
    }

    // Organic hashed meadow grass & subtle pebbles (zero diagonal stripe artifact)
    for row in (horizon_row + 1)..(canvas.height as i32 - 1) {
        let ground_luminance = 56 + ((row - horizon_row) * 2).min(34) as u8;
        for column in 0..canvas.width as i32 {
            let turf_hash = deterministic_hash_2d(column, row) % 41;
            match turf_hash {
                0 => canvas.set_char(column, row, ',', ground_luminance),
                1 => canvas.set_char(column, row, '\'', ground_luminance + 8),
                2 => canvas.set_char(column, row, '`', ground_luminance),
                3 => canvas.set_char(column, row, '.', ground_luminance.saturating_sub(6)),
                _ => {
                    let dot_x = column * 2 + (turf_hash as i32 & 1);
                    let dot_y = row * 4 + ((turf_hash as i32 >> 1) & 3);
                    if turf_hash < 12 {
                        canvas.set_dot(dot_x, dot_y, ground_luminance);
                    }
                }
            }
        }
    }

    // Clean isometric range lane & distance posts (5m, 10m, 15m)
    let grid = &game_state.config.grid;
    let (left_start_x, left_start_y) = project_dot(Vec3::new(-0.5, -1.1, 0.0), grid);
    let (left_end_x, left_end_y) = project_dot(Vec3::new(17.0, -1.1, 0.0), grid);
    let (right_start_x, right_start_y) = project_dot(Vec3::new(-0.5, 1.1, 0.0), grid);
    let (right_end_x, right_end_y) = project_dot(Vec3::new(17.0, 1.1, 0.0), grid);
    canvas.draw_line_dot(left_start_x, left_start_y, left_end_x, left_end_y, 96);
    canvas.draw_line_dot(right_start_x, right_start_y, right_end_x, right_end_y, 96);

    for (marker_distance, marker_label) in [(5.0_f32, "5m"), (10.0, "10m"), (15.0, "15m")] {
        let (marker_column, marker_row) = project_iso(Vec3::new(marker_distance, 1.25, 0.0), grid);
        canvas.set_char(marker_column, marker_row, '|', 135);
        canvas.write_str(marker_column + 1, marker_row, marker_label, 115);
    }
}

fn draw_target(canvas: &mut MixedCanvas, game_state: &GameState) {
    let grid = &game_state.config.grid;
    let target_position = game_state.current_target_pos();
    let (target_column, target_row) = project_iso(target_position, grid);
    let (stand_base_x, stand_base_y) =
        project_dot(Vec3::new(target_position.x, target_position.y, 0.0), grid);

    match game_state.config.target.sprite {
        TargetSprite::Standing => {
            canvas.draw_contact_shadow(stand_base_x + 2, stand_base_y + 2, 14, 3, 0.0, 0.0);
            // Baked 3/4 target sprite aligned so red bullseye centroid (col 6, row 4) sits on target_pos
            draw_color_halfblock_sprite(
                canvas,
                target_column - 6,
                target_row - 4,
                &sixel_sprites::HB_TARGET,
            );
        }
        TargetSprite::Floating => {
            canvas.draw_contact_shadow(
                stand_base_x + 2,
                stand_base_y + 2,
                12,
                3,
                target_position.z,
                0.0,
            );
            // Baked floating target sprite aligned so yellow bullseye centroid (col 7, row 5) sits on target_pos
            draw_color_halfblock_sprite(
                canvas,
                target_column - 7,
                target_row - 5,
                &sixel_sprites::HB_TARGET_FLOATING,
            );
        }
    }

    // Stuck arrows embedded in target face move together with the target
    for stuck_arrow in &game_state.stuck_arrows {
        let embedded_world_position = Vec3::new(
            target_position.x + stuck_arrow.local_offset.x,
            target_position.y + stuck_arrow.local_offset.y,
            target_position.z + stuck_arrow.local_offset.z,
        );
        draw_rotated_arrow(
            canvas,
            embedded_world_position,
            grid,
            stuck_arrow.angle,
            0.0,
            true,
        );
    }
}

fn tint_gold_pixel(pixel_color: RgbColor) -> RgbColor {
    let (red, green, blue) = pixel_color;
    // Only tint grayscale armor/helmet pixels so warm skin, brown hair, and dark eye stay untouched
    if red == green && green == blue {
        let luminance = red as f32;
        if luminance < 30.0 {
            return pixel_color;
        }
        (
            (luminance * 1.18).min(255.0).round() as u8,
            (luminance * 0.92).min(255.0).round() as u8,
            (luminance * 0.24).min(255.0).round() as u8,
        )
    } else {
        pixel_color
    }
}

fn draw_color_halfblock_sprite_clipped_tinted<const WIDTH: usize>(
    canvas: &mut MixedCanvas,
    origin_column: i32,
    origin_row: i32,
    sprite_rows: &[[Option<RgbColor>; WIDTH]],
    flip_horizontal: bool,
    fade_progress: f32,
    skip_top_pixel_rows: usize,
    gold_tint: bool,
) {
    let row_count = sprite_rows.len();
    let clamped_fade = fade_progress.clamp(0.0, 1.0);
    for pixel_row in (0..row_count).step_by(2) {
        let top_pixel_row = &sprite_rows[pixel_row];
        let bottom_pixel_row = sprite_rows.get(pixel_row + 1);
        for pixel_column in 0..WIDTH {
            let source_column = if flip_horizontal {
                WIDTH - 1 - pixel_column
            } else {
                pixel_column
            };
            let fade_pixel = |color_opt: Option<RgbColor>, row_offset: usize| -> Option<RgbColor> {
                if pixel_row + row_offset < skip_top_pixel_rows {
                    return None;
                }
                let raw_color = color_opt?;
                let pixel_color = if gold_tint {
                    tint_gold_pixel(raw_color)
                } else {
                    raw_color
                };
                if clamped_fade <= 0.001 {
                    return Some(pixel_color);
                }
                let dither_threshold =
                    (((pixel_column * 3 + (pixel_row + row_offset) * 5) % 8) as f32 + 0.5) / 8.0;
                if clamped_fade > dither_threshold {
                    return None;
                }
                Some(interpolate_rgb_color(
                    pixel_color,
                    TERMINAL_BACKGROUND_COLOR,
                    clamped_fade,
                ))
            };
            let top_pixel_color = fade_pixel(top_pixel_row[source_column], 0);
            let bottom_pixel_color =
                fade_pixel(bottom_pixel_row.and_then(|next_row| next_row[source_column]), 1);
            canvas.set_halfblock_color(
                origin_column + pixel_column as i32,
                origin_row + (pixel_row / 2) as i32,
                top_pixel_color,
                bottom_pixel_color,
            );
        }
    }
}

fn draw_color_halfblock_sprite_clipped<const WIDTH: usize>(
    canvas: &mut MixedCanvas,
    origin_column: i32,
    origin_row: i32,
    sprite_rows: &[[Option<RgbColor>; WIDTH]],
    flip_horizontal: bool,
    fade_progress: f32,
    skip_top_pixel_rows: usize,
) {
    draw_color_halfblock_sprite_clipped_tinted(
        canvas,
        origin_column,
        origin_row,
        sprite_rows,
        flip_horizontal,
        fade_progress,
        skip_top_pixel_rows,
        false,
    );
}

fn draw_color_halfblock_sprite_ex<const WIDTH: usize>(
    canvas: &mut MixedCanvas,
    origin_column: i32,
    origin_row: i32,
    sprite_rows: &[[Option<RgbColor>; WIDTH]],
    flip_horizontal: bool,
    fade_progress: f32,
) {
    draw_color_halfblock_sprite_clipped(
        canvas,
        origin_column,
        origin_row,
        sprite_rows,
        flip_horizontal,
        fade_progress,
        0,
    );
}

fn draw_color_halfblock_sprite<const WIDTH: usize>(
    canvas: &mut MixedCanvas,
    origin_column: i32,
    origin_row: i32,
    sprite_rows: &[[Option<RgbColor>; WIDTH]],
) {
    draw_color_halfblock_sprite_ex(canvas, origin_column, origin_row, sprite_rows, false, 0.0);
}

fn draw_poles_and_seagulls(canvas: &mut MixedCanvas, game_state: &GameState) {
    let grid = &game_state.config.grid;

    // Draw the 2 poles first so seagulls perch cleanly on top of them
    for pole in &game_state.poles {
        let (base_dot_x, base_dot_y) = project_dot(pole.base_pos, grid);
        let (perch_col, perch_row) = project_iso(pole.perch_pos(), grid);
        canvas.draw_contact_shadow(base_dot_x + 2, base_dot_y + 2, 10, 2, 0.0, 0.0);
        let pole_sprite = if pole.sprite_variant == 0 {
            &sixel_sprites::HB_POLE_1
        } else {
            &sixel_sprites::HB_POLE_2
        };
        draw_color_halfblock_sprite(canvas, perch_col - 4, perch_row, pole_sprite);
    }

    // Draw seagulls with shadow on ground + phase sprite + ground fade vanish
    for seagull in &game_state.seagulls {
        let (ground_dot_x, ground_dot_y) =
            project_dot(Vec3::new(seagull.pos.x, seagull.pos.y, 0.0), grid);
        let (bird_col, bird_row) = project_iso(seagull.pos, grid);
        let fade_progress = match seagull.phase {
            SeagullPhase::Vanishing { fade_progress } => fade_progress,
            _ => 0.0,
        };
        canvas.draw_contact_shadow(
            ground_dot_x + 1,
            ground_dot_y + 1,
            9,
            2,
            seagull.pos.z,
            fade_progress,
        );

        match seagull.phase {
            SeagullPhase::Approaching { .. }
            | SeagullPhase::Waiting { .. }
            | SeagullPhase::FlyingAway
            | SeagullPhase::Orbiting => {
                let wing_up = ((seagull.anim_time / 0.18) as u32) % 2 == 0;
                let sprite = if wing_up {
                    &sixel_sprites::HB_SEAGULL_FLY_1
                } else {
                    &sixel_sprites::HB_SEAGULL_FLY_2
                };
                draw_color_halfblock_sprite_ex(
                    canvas,
                    bird_col - 8,
                    bird_row - 5,
                    sprite,
                    seagull.facing_right,
                    0.0,
                );
            }
            SeagullPhase::Landing { .. } | SeagullPhase::TakingOff { .. } => {
                draw_color_halfblock_sprite_ex(
                    canvas,
                    bird_col - 8,
                    bird_row - 5,
                    &sixel_sprites::HB_SEAGULL_LAND,
                    seagull.facing_right,
                    0.0,
                );
            }
            SeagullPhase::Perched { .. } | SeagullPhase::Falling | SeagullPhase::Vanishing { .. } => {
                draw_color_halfblock_sprite_ex(
                    canvas,
                    bird_col - 6,
                    bird_row - 4,
                    &sixel_sprites::HB_SEAGULL_SIT,
                    seagull.facing_right,
                    fade_progress,
                );
            }
        }
    }
}

fn knight_visual_fade_after_splatter(fade_progress: f32) -> f32 {
    const FALL_AND_SPLATTER_HOLD_RATIO: f32 = 0.72;
    if fade_progress <= FALL_AND_SPLATTER_HOLD_RATIO {
        0.0
    } else {
        ((fade_progress - FALL_AND_SPLATTER_HOLD_RATIO) / (1.0 - FALL_AND_SPLATTER_HOLD_RATIO))
            .clamp(0.0, 1.0)
    }
}

fn draw_head_splatters(canvas: &mut MixedCanvas, game_state: &GameState) {
    let grid = &game_state.config.grid;
    let bright_crimson: RgbColor = (235, 22, 30);
    let mid_crimson: RgbColor = (160, 12, 20);
    let dark_pool_crimson: RgbColor = (105, 8, 14);
    let squirt_pulse_windows: [(f32, f32, i32); 3] = [
        (0.0, 0.16, 6),
        (0.35, 0.50, 5),
        (0.72, 0.86, 4),
    ];

    for splatter in &game_state.head_splatters {
        let life_progress = (splatter.elapsed_seconds / splatter.duration_seconds.max(0.05))
            .clamp(0.0, 1.0);
        let (origin_col, origin_row) = project_iso(splatter.origin, grid);
        let origin_pixel_x = origin_col;
        let origin_pixel_y = origin_row * 2;

        // Aggressive vertical arterial fountain jet pulsing 3 times out of the neck stump
        for (start_time, end_time, jet_height) in squirt_pulse_windows {
            if splatter.elapsed_seconds >= start_time && splatter.elapsed_seconds <= end_time {
                for height_offset in 0..jet_height {
                    let jet_color = if height_offset >= jet_height - 2 {
                        bright_crimson
                    } else {
                        mid_crimson
                    };
                    canvas.set_halfblock_pixel(
                        origin_pixel_x,
                        origin_pixel_y - height_offset,
                        jet_color,
                    );
                    if height_offset < jet_height - 1 {
                        canvas.set_halfblock_pixel(
                            origin_pixel_x + 1,
                            origin_pixel_y - height_offset,
                            bright_crimson,
                        );
                    }
                    if height_offset <= 2 {
                        canvas.set_halfblock_pixel(
                            origin_pixel_x - 1,
                            origin_pixel_y - height_offset,
                            mid_crimson,
                        );
                    }
                }
            }
        }

        // Dynamic crimson droplets with directional velocity streaks pooling on the ground
        for (particle_index, particle) in splatter.particles.iter().enumerate() {
            if life_progress > 0.72
                && (particle_index as f32 / splatter.particles.len().max(1) as f32)
                    < (life_progress - 0.72) / 0.28
            {
                continue;
            }
            let (column_float, row_float) = project_iso_f(particle.pos, grid);
            let pixel_x = column_float.round() as i32;
            let pixel_y = (row_float * 2.0).round() as i32;
            let is_grounded = particle.pos.z <= 0.01;
            let droplet_color = if is_grounded {
                dark_pool_crimson
            } else if particle.is_core {
                bright_crimson
            } else {
                mid_crimson
            };
            canvas.set_halfblock_pixel(pixel_x, pixel_y, droplet_color);
            if !is_grounded && life_progress < 0.7 {
                let trail_offset_x = if particle.vel.x > 1.8 {
                    -1
                } else if particle.vel.x < -1.8 {
                    1
                } else {
                    0
                };
                let trail_offset_y = if particle.vel.z > 2.2 {
                    1
                } else if particle.vel.z < -2.2 {
                    -1
                } else {
                    0
                };
                canvas.set_halfblock_pixel(
                    pixel_x + trail_offset_x,
                    pixel_y + trail_offset_y,
                    mid_crimson,
                );
            }
            if is_grounded && particle.is_core {
                canvas.set_halfblock_pixel(pixel_x + 1, pixel_y, dark_pool_crimson);
            }
        }
    }
}

fn draw_knight_siege(canvas: &mut MixedCanvas, game_state: &GameState) {
    let grid = &game_state.config.grid;

    if let Some(summoner) = &game_state.praying_knight {
        let (base_dot_x, base_dot_y) = project_dot(summoner.pos, grid);
        let (summoner_col, summoner_row) = project_iso(summoner.pos, grid);
        let fade_progress = match summoner.phase {
            KnightPhase::Vanishing { fade_progress } => {
                knight_visual_fade_after_splatter(fade_progress)
            }
            _ => 0.0,
        };
        let is_striking = matches!(summoner.phase, KnightPhase::Striking { .. });
        let is_staggered = matches!(summoner.phase, KnightPhase::Staggered { .. });
        let shadow_radius_x = if is_striking { 20 } else { 16 };
        canvas.draw_contact_shadow(
            base_dot_x + 1,
            base_dot_y + 2,
            shadow_radius_x,
            3,
            0.0,
            fade_progress,
        );
        let stagger_offset = if is_staggered { 1 } else { 0 };
        let walk_frame_on = !is_staggered && (((summoner.anim_time / 0.28) as u32) % 2 == 1);
        let is_decapitated = matches!(summoner.phase, KnightPhase::Vanishing { .. });
        let fall_progress = match summoner.phase {
            KnightPhase::Vanishing { fade_progress } => {
                knight_fall_to_knees_progress(fade_progress)
            }
            _ => 0.0,
        };
        let collapse_column_offset = -(fall_progress * 2.0).round() as i32;
        let show_kneeling_pose = game_state.praying_knight_kneeling || fall_progress >= 0.35;
        if show_kneeling_pose {
            let pray_sprite = if summoner.helmet_on {
                &knight_sprites::HB_KNIGHT_HELM_PRAY
            } else {
                match summoner.hair_variant {
                    KnightHairVariant::Bald => &knight_sprites::HB_KNIGHT_BALD_PRAY,
                    KnightHairVariant::ShortHair => &knight_sprites::HB_KNIGHT_HAIR_PRAY,
                }
            };
            draw_color_halfblock_sprite_clipped_tinted(
                canvas,
                summoner_col - 14 + stagger_offset + collapse_column_offset,
                summoner_row - 16,
                pray_sprite,
                false,
                fade_progress,
                if is_decapitated { 15 } else { 0 },
                summoner.is_golden,
            );
        } else if is_striking {
            let strike_sprite = if summoner.helmet_on {
                &knight_sprites::HB_KNIGHT_HELM_STRIKE
            } else {
                match summoner.hair_variant {
                    KnightHairVariant::Bald => &knight_sprites::HB_KNIGHT_BALD_STRIKE,
                    KnightHairVariant::ShortHair => &knight_sprites::HB_KNIGHT_HAIR_STRIKE,
                }
            };
            draw_color_halfblock_sprite_clipped_tinted(
                canvas,
                summoner_col - 22 + stagger_offset,
                summoner_row - 16,
                strike_sprite,
                false,
                fade_progress,
                if is_decapitated { 6 } else { 0 },
                summoner.is_golden,
            );
        } else {
            let standing_sprite = if summoner.helmet_on {
                match (summoner.guard_active, walk_frame_on) {
                    (true, true) => &knight_sprites::HB_KNIGHT_HELM_GUARD_WALK,
                    (true, false) => &knight_sprites::HB_KNIGHT_HELM_GUARD_IDLE,
                    (false, true) => &knight_sprites::HB_KNIGHT_HELM_WALK,
                    (false, false) => &knight_sprites::HB_KNIGHT_HELM_IDLE,
                }
            } else {
                match (summoner.hair_variant, summoner.guard_active, walk_frame_on) {
                    (KnightHairVariant::Bald, true, true) => {
                        &knight_sprites::HB_KNIGHT_BALD_GUARD_WALK
                    }
                    (KnightHairVariant::Bald, true, false) => {
                        &knight_sprites::HB_KNIGHT_BALD_GUARD_IDLE
                    }
                    (KnightHairVariant::Bald, false, true) => &knight_sprites::HB_KNIGHT_BALD_WALK,
                    (KnightHairVariant::Bald, false, false) => &knight_sprites::HB_KNIGHT_BALD_IDLE,
                    (KnightHairVariant::ShortHair, true, true) => {
                        &knight_sprites::HB_KNIGHT_HAIR_GUARD_WALK
                    }
                    (KnightHairVariant::ShortHair, true, false) => {
                        &knight_sprites::HB_KNIGHT_HAIR_GUARD_IDLE
                    }
                    (KnightHairVariant::ShortHair, false, true) => {
                        &knight_sprites::HB_KNIGHT_HAIR_WALK
                    }
                    (KnightHairVariant::ShortHair, false, false) => {
                        &knight_sprites::HB_KNIGHT_HAIR_IDLE
                    }
                }
            };
            draw_color_halfblock_sprite_clipped_tinted(
                canvas,
                summoner_col - 14 + stagger_offset,
                summoner_row - 16,
                standing_sprite,
                false,
                fade_progress,
                if is_decapitated { 6 } else { 0 },
                summoner.is_golden,
            );
        }
    }

    if let Some(knight) = &game_state.knight {
        let (base_dot_x, base_dot_y) = project_dot(knight.pos, grid);
        let (knight_col, knight_row) = project_iso(knight.pos, grid);
        let fade_progress = match knight.phase {
            KnightPhase::Vanishing { fade_progress } => {
                knight_visual_fade_after_splatter(fade_progress)
            }
            _ => 0.0,
        };
        let is_striking = matches!(knight.phase, KnightPhase::Striking { .. });
        let is_staggered = matches!(knight.phase, KnightPhase::Staggered { .. });
        let shadow_radius_x = if is_striking { 20 } else { 16 };
        canvas.draw_contact_shadow(
            base_dot_x + 1,
            base_dot_y + 2,
            shadow_radius_x,
            3,
            0.0,
            fade_progress,
        );
        let stagger_offset = if is_staggered { 1 } else { 0 };
        let walk_frame_on = !is_staggered && (((knight.anim_time / 0.28) as u32) % 2 == 1);

        let is_decapitated = matches!(knight.phase, KnightPhase::Vanishing { .. });
        let fall_progress = match knight.phase {
            KnightPhase::Vanishing { fade_progress } => {
                knight_fall_to_knees_progress(fade_progress)
            }
            _ => 0.0,
        };
        let collapse_column_offset = -(fall_progress * 2.0).round() as i32;
        let head_clip_rows = if is_decapitated { 6 } else { 0 };
        if is_decapitated && fall_progress >= 0.35 {
            let kneel_sprite = match knight.hair_variant {
                KnightHairVariant::Bald => &knight_sprites::HB_KNIGHT_BALD_PRAY,
                KnightHairVariant::ShortHair => &knight_sprites::HB_KNIGHT_HAIR_PRAY,
            };
            draw_color_halfblock_sprite_clipped_tinted(
                canvas,
                knight_col - 14 + stagger_offset + collapse_column_offset,
                knight_row - 16,
                kneel_sprite,
                false,
                fade_progress,
                15,
                knight.is_golden,
            );
        } else if is_striking {
            let strike_sprite = if knight.helmet_on {
                &knight_sprites::HB_KNIGHT_HELM_STRIKE
            } else {
                match knight.hair_variant {
                    KnightHairVariant::Bald => &knight_sprites::HB_KNIGHT_BALD_STRIKE,
                    KnightHairVariant::ShortHair => &knight_sprites::HB_KNIGHT_HAIR_STRIKE,
                }
            };
            draw_color_halfblock_sprite_clipped_tinted(
                canvas,
                knight_col - 22 + stagger_offset,
                knight_row - 16,
                strike_sprite,
                false,
                fade_progress,
                head_clip_rows,
                knight.is_golden,
            );
        } else {
            let standing_sprite = if knight.helmet_on {
                match (knight.guard_active, walk_frame_on) {
                    (true, true) => &knight_sprites::HB_KNIGHT_HELM_GUARD_WALK,
                    (true, false) => &knight_sprites::HB_KNIGHT_HELM_GUARD_IDLE,
                    (false, true) => &knight_sprites::HB_KNIGHT_HELM_WALK,
                    (false, false) => &knight_sprites::HB_KNIGHT_HELM_IDLE,
                }
            } else {
                match (knight.hair_variant, knight.guard_active, walk_frame_on) {
                    (KnightHairVariant::Bald, true, true) => {
                        &knight_sprites::HB_KNIGHT_BALD_GUARD_WALK
                    }
                    (KnightHairVariant::Bald, true, false) => {
                        &knight_sprites::HB_KNIGHT_BALD_GUARD_IDLE
                    }
                    (KnightHairVariant::Bald, false, true) => &knight_sprites::HB_KNIGHT_BALD_WALK,
                    (KnightHairVariant::Bald, false, false) => &knight_sprites::HB_KNIGHT_BALD_IDLE,
                    (KnightHairVariant::ShortHair, true, true) => {
                        &knight_sprites::HB_KNIGHT_HAIR_GUARD_WALK
                    }
                    (KnightHairVariant::ShortHair, true, false) => {
                        &knight_sprites::HB_KNIGHT_HAIR_GUARD_IDLE
                    }
                    (KnightHairVariant::ShortHair, false, true) => {
                        &knight_sprites::HB_KNIGHT_HAIR_WALK
                    }
                    (KnightHairVariant::ShortHair, false, false) => {
                        &knight_sprites::HB_KNIGHT_HAIR_IDLE
                    }
                }
            };
            draw_color_halfblock_sprite_clipped_tinted(
                canvas,
                knight_col - 14 + stagger_offset,
                knight_row - 16,
                standing_sprite,
                false,
                fade_progress,
                head_clip_rows,
                knight.is_golden,
            );
        }
    }

    if let Some(helmet) = &game_state.falling_helmet {
        let (helmet_ground_x, helmet_ground_y) =
            project_dot(Vec3::new(helmet.pos.x, helmet.pos.y, 0.0), grid);
        canvas.draw_contact_shadow(
            helmet_ground_x,
            helmet_ground_y,
            7,
            2,
            helmet.pos.z,
            helmet.fade_progress,
        );
        let (helmet_col, helmet_row) = project_iso(helmet.pos, grid);
        draw_color_halfblock_sprite_clipped_tinted(
            canvas,
            helmet_col - 5,
            helmet_row - 2,
            &knight_sprites::HB_KNIGHT_HELMET,
            false,
            helmet.fade_progress,
            0,
            helmet.is_golden,
        );
    }

    draw_head_splatters(canvas, game_state);
}

fn draw_archer(canvas: &mut MixedCanvas, game_state: &GameState) {
    let grid = &game_state.config.grid;
    let (archer_column, archer_row) = project_iso(game_state.config.archer_pos, grid);
    let (ground_dot_x, ground_dot_y) = project_dot(
        Vec3::new(
            game_state.config.archer_pos.x,
            game_state.config.archer_pos.y,
            0.0,
        ),
        grid,
    );

    let archer_visual_fade = knight_visual_fade_after_splatter(game_state.archer_fade_progress);

    // Ground shadow under kneeling ranger
    canvas.draw_contact_shadow(
        ground_dot_x + 2,
        ground_dot_y + 6,
        18,
        4,
        0.0,
        archer_visual_fade,
    );

    // Draw nocked arrow behind the bow sprite only at full draw so early draw frames stay clean
    if game_state.screen == AppScreen::Playing
        && game_state.archer_pose() == ArcherPose::Charging(2)
        && game_state.arrow.is_none()
        && !game_state.round_over
        && !game_state.archer_dead
    {
        let preview_velocity = launch_velocity(
            game_state.yaw,
            game_state.pitch,
            game_state.power,
            game_state.config.max_speed,
        );
        let speed = (preview_velocity.x.powi(2)
            + preview_velocity.y.powi(2)
            + preview_velocity.z.powi(2))
        .sqrt()
        .max(1e-4);
        let tip_advance = 0.65;
        let spawn_position = game_state.arrow_spawn_pos();
        let nocked_position = Vec3::new(
            spawn_position.x + (preview_velocity.x / speed) * tip_advance,
            spawn_position.y + (preview_velocity.y / speed) * tip_advance,
            spawn_position.z + 0.2 + (preview_velocity.z / speed) * tip_advance,
        );
        let nocked_arrow = Arrow {
            pos: nocked_position,
            vel: preview_velocity,
        };
        let nocked_angle = arrow_screen_angle(&nocked_arrow, grid);
        draw_rotated_arrow(canvas, nocked_position, grid, nocked_angle, 0.0, false);
    }

    // Half-block ranger sprite with olive-green hood color revealed and rest grayscale
    let (shake_column_offset, shake_row_offset) = comic_shake(game_state.time);
    let selected_player_frame = match game_state.archer_pose() {
        ArcherPose::Idle => &sixel_sprites::HB_P_DRAW_0,
        ArcherPose::Charging(0) => &sixel_sprites::HB_P_DRAW_1,
        ArcherPose::Charging(_) => &sixel_sprites::HB_P_DRAW_2,
        ArcherPose::Release => &sixel_sprites::HB_P_DRAW_3,
    };
    draw_color_halfblock_sprite_clipped(
        canvas,
        archer_column - 11 + shake_column_offset,
        archer_row - 8 + shake_row_offset,
        selected_player_frame,
        false,
        archer_visual_fade,
        if game_state.archer_dead { 7 } else { 0 },
    );

    // 3D Ballistic Trajectory Arc + Ground Shadow + Target-Lock Feedback
    if game_state.screen == AppScreen::Playing
        && game_state.show_aim_arc
        && game_state.arrow.is_none()
        && !game_state.round_over
        && !game_state.archer_dead
    {
        let (arc_points, target_hit, ground_landing) = game_state.preview_trajectory_with_hit(42);
        for (point_index, world_point) in arc_points.iter().enumerate() {
            let (flight_dot_x, flight_dot_y) = project_dot(*world_point, grid);
            let (shadow_dot_x, shadow_dot_y) =
                project_dot(Vec3::new(world_point.x, world_point.y, 0.0), grid);

            if point_index % 2 == 0 {
                canvas.set_dot(shadow_dot_x, shadow_dot_y, 85);
            }
            if matches!(
                game_state.config.mode,
                LevelMode::SeagullPoles
                    | LevelMode::KnightSiege
                    | LevelMode::KnightSummonerPair
                    | LevelMode::CubeBoss
            ) {
                // Draw on the overlay layer so poles and seagulls never hide the aim arc
                if point_index % 2 == 0 {
                    let (arc_column, arc_row) = project_iso(*world_point, grid);
                    canvas.set_char_color(arc_column, arc_row, '\u{00b7}', (245, 250, 255));
                }
            } else {
                canvas.set_dot(flight_dot_x, flight_dot_y, 250);
                if point_index % 2 == 0 {
                    canvas.set_dot(flight_dot_x + 1, flight_dot_y, 210);
                }
            }
        }

        if let Some((hit_points, hit_position)) = target_hit {
            let (hit_column, hit_row) = project_iso(hit_position, grid);
            canvas.write_str(hit_column - 1, hit_row, "[+]", 255);
            canvas.write_str(hit_column + 3, hit_row - 1, &format!("+{hit_points}"), 255);
        } else if let Some(landing_position) = ground_landing {
            let (landing_column, landing_row) = project_iso(landing_position, grid);
            canvas.write_str(landing_column - 1, landing_row, "(o)", 215);
        }
    }
}

fn draw_rotated_arrow(
    canvas: &mut MixedCanvas,
    world_position: Vec3,
    grid: &GridConfig,
    flight_angle: f32,
    flex_wave: f32,
    is_embedded: bool,
) {
    let (center_column, center_row) = project_iso_f(world_position, grid);
    let tangent_x = flight_angle.cos();
    let tangent_y = flight_angle.sin();
    let normal_x = -tangent_y;
    let normal_y = tangent_x;

    // When embedded in the target, shift anchor backward so the broadhead sits inside the hit point
    let embed_shift = if is_embedded { -2.5 } else { 0.0 };
    let anchor_pixel_x = center_column + tangent_x * embed_shift;
    let anchor_pixel_y = center_row * 2.0 + tangent_y * embed_shift;
    let tip_step = if is_embedded { 1 } else { 3 };

    for step_index in -6..=tip_step {
        let shaft_offset = step_index as f32;
        let arch_factor = (1.0 - (shaft_offset / 5.0).powi(2)).max(0.0);
        let bend_offset = flex_wave * arch_factor;

        let pixel_x =
            (anchor_pixel_x + tangent_x * shaft_offset + normal_x * bend_offset).round() as i32;
        let pixel_y =
            (anchor_pixel_y + tangent_y * shaft_offset + normal_y * bend_offset).round() as i32;

        let segment_color: RgbColor = match step_index {
            -6 => (168, 140, 104), // Tail nock
            -5 => (124, 94, 64),   // Fletching wrap
            -4 => (158, 118, 82),  // Wood shaft highlight
            -3..=-1 => (138, 98, 64),
            0 => (128, 90, 56),
            1 => (182, 190, 198), // Steel collar
            2 => (234, 240, 245), // Broadhead blade
            _ => (255, 255, 255), // Sharp tip
        };
        canvas.set_halfblock_pixel(pixel_x, pixel_y, segment_color);

        // Thin angled feather fletching wings at the tail
        if step_index == -5 {
            for wing_side in [-1.0_f32, 1.0_f32] {
                let wing_x = (anchor_pixel_x
                    + tangent_x * shaft_offset
                    + normal_x * (bend_offset + wing_side))
                    .round() as i32;
                let wing_y = (anchor_pixel_y
                    + tangent_y * shaft_offset
                    + normal_y * (bend_offset + wing_side))
                    .round() as i32;
                canvas.set_halfblock_pixel(wing_x, wing_y, (146, 118, 86));
            }
        }
    }
}

fn draw_flying_arrow(canvas: &mut MixedCanvas, game_state: &GameState) {
    let grid = &game_state.config.grid;
    let trail_length = game_state.trail.len();
    for (trail_index, trail_point) in game_state.trail.iter().enumerate() {
        let (flight_dot_x, flight_dot_y) = project_dot(*trail_point, grid);
        let (shadow_dot_x, shadow_dot_y) =
            project_dot(Vec3::new(trail_point.x, trail_point.y, 0.0), grid);
        let trail_luminance = (120 + (trail_index * 125 / trail_length.max(1))) as u8;
        canvas.set_dot(flight_dot_x, flight_dot_y, trail_luminance);
        canvas.set_dot(shadow_dot_x, shadow_dot_y, 75);
    }
    if let Some(active_arrow) = game_state.arrow {
        let flight_angle = arrow_screen_angle(&active_arrow, grid);
        let current_speed = (active_arrow.vel.x.powi(2)
            + active_arrow.vel.y.powi(2)
            + active_arrow.vel.z.powi(2))
        .sqrt();
        let speed_ratio = (current_speed / game_state.config.max_speed.max(1.0)).clamp(0.0, 1.0);
        let flex_wave = (game_state.time * 28.0).sin() * speed_ratio * 0.9;
        draw_rotated_arrow(
            canvas,
            active_arrow.pos,
            grid,
            flight_angle,
            flex_wave,
            false,
        );
    }
}

fn white_gradient_color(segment_index: usize, total_segments: usize, minimum_shade: u8) -> RgbColor {
    let progress = if total_segments <= 1 {
        1.0
    } else {
        segment_index as f32 / (total_segments - 1) as f32
    };
    let start_color: RgbColor = (minimum_shade, minimum_shade, minimum_shade);
    let bright_white: RgbColor = (255, 255, 255);
    interpolate_rgb_color(start_color, bright_white, progress)
}

fn draw_meter_blocks(
    canvas: &mut MixedCanvas,
    start_column: i32,
    row: i32,
    segment_count: usize,
    filled_segments: usize,
    minimum_shade: u8,
) {
    for segment_index in 0..segment_count {
        let segment_column = start_column + segment_index as i32;
        if segment_index < filled_segments {
            let segment_color =
                white_gradient_color(segment_index, segment_count, minimum_shade);
            canvas.set_char_color(segment_column, row, '\u{2588}', segment_color);
        } else {
            canvas.set_char_color(segment_column, row, '\u{2591}', (68, 70, 74));
        }
    }
}

fn interpolate_rgb_color(start_color: RgbColor, end_color: RgbColor, factor: f32) -> RgbColor {
    let clamped_factor = factor.clamp(0.0, 1.0);
    (
        (start_color.0 as f32 + (end_color.0 as f32 - start_color.0 as f32) * clamped_factor)
            .round() as u8,
        (start_color.1 as f32 + (end_color.1 as f32 - start_color.1 as f32) * clamped_factor)
            .round() as u8,
        (start_color.2 as f32 + (end_color.2 as f32 - start_color.2 as f32) * clamped_factor)
            .round() as u8,
    )
}

fn draw_round_clock(canvas: &mut MixedCanvas, game_state: &GameState) {
    let clock_center_x = canvas.dot_width as i32 / 2;
    let clock_center_y = 20; // Top center, slightly down below row 0 HUD
    let clock_radius = 9.0_f32;
    let duration_seconds = game_state.config.round_duration_seconds.max(0.1);
    let remaining_fraction = (game_state.round_time_remaining / duration_seconds).clamp(0.0, 1.0);
    let elapsed_angle = (1.0 - remaining_fraction) * std::f32::consts::TAU;

    // Combined sun-clock halo and dial face
    for offset_y in -15..=15_i32 {
        for offset_x in -15..=15_i32 {
            let dot_x = clock_center_x + offset_x;
            let dot_y = clock_center_y + offset_y;
            let distance = ((offset_x * offset_x + offset_y * offset_y) as f32).sqrt();

            // Outer dithered sun halo around the clock bezel
            if (clock_radius + 1.5..=clock_radius + 4.8).contains(&distance)
                && (offset_x + offset_y) & 1 == 0
            {
                canvas.set_dot(dot_x, dot_y, 132);
            } else if (distance - clock_radius).abs() <= 0.75 {
                // Crisp clock bezel ring
                canvas.set_dot(dot_x, dot_y, 230);
            } else if distance < clock_radius - 1.0 {
                // Angle clockwise from 12 o'clock in [0, TAU)
                let raw_angle =
                    (offset_y as f32).atan2(offset_x as f32) + std::f32::consts::FRAC_PI_2;
                let clockwise_angle = if raw_angle < 0.0 {
                    raw_angle + std::f32::consts::TAU
                } else {
                    raw_angle
                };

                // Filled sector starts full and shrinks clockwise as time runs down
                if clockwise_angle >= elapsed_angle {
                    if (offset_x + offset_y) & 1 == 0 {
                        canvas.set_dot(dot_x, dot_y, 118);
                    } else {
                        canvas.set_dot(dot_x, dot_y, 78);
                    }
                }
            }
        }
    }

    // 8 radiating sun rays around the clock bezel
    for ray_index in 0..8 {
        let ray_angle = ray_index as f32 * std::f32::consts::FRAC_PI_4;
        let is_cardinal = ray_index % 2 == 0;
        let ray_start = clock_radius + 2.0;
        let ray_end = if is_cardinal {
            clock_radius + 6.5
        } else {
            clock_radius + 5.0
        };
        let ray_luminance = if is_cardinal { 195 } else { 160 };
        let start_x = clock_center_x + (ray_angle.cos() * ray_start).round() as i32;
        let start_y = clock_center_y + (ray_angle.sin() * ray_start).round() as i32;
        let end_x = clock_center_x + (ray_angle.cos() * ray_end).round() as i32;
        let end_y = clock_center_y + (ray_angle.sin() * ray_end).round() as i32;
        canvas.draw_line_dot(start_x, start_y, end_x, end_y, ray_luminance);
    }

    // Cardinal 12, 3, 6, 9 dial ticks
    canvas.set_dot(clock_center_x, clock_center_y - 8, 255);
    canvas.set_dot(clock_center_x + 8, clock_center_y, 255);
    canvas.set_dot(clock_center_x, clock_center_y + 8, 255);
    canvas.set_dot(clock_center_x - 8, clock_center_y, 255);

    // Sweeping hand pointing at the current countdown angle from 12 o'clock
    let hand_angle = -std::f32::consts::FRAC_PI_2 + elapsed_angle;
    let hand_end_x = clock_center_x + (hand_angle.cos() * (clock_radius - 2.0)).round() as i32;
    let hand_end_y = clock_center_y + (hand_angle.sin() * (clock_radius - 2.0)).round() as i32;
    canvas.draw_line_dot(clock_center_x, clock_center_y, hand_end_x, hand_end_y, 255);
    canvas.set_dot(clock_center_x, clock_center_y, 255);

    // Seconds label directly underneath the sun-clock
    let seconds_label = format!("{:>2}s", game_state.round_time_remaining.ceil() as u32);
    let label_column = (canvas.width as i32 - seconds_label.len() as i32) / 2;
    let label_row = (clock_center_y + clock_radius as i32 + 6) / 4;
    let label_color = if game_state.round_time_remaining <= 5.0 {
        (248, 224, 176)
    } else {
        (225, 232, 238)
    };
    for (char_offset, character) in seconds_label.chars().enumerate() {
        canvas.set_char_color(label_column + char_offset as i32, label_row, character, label_color);
    }
}

fn draw_hud(canvas: &mut MixedCanvas, game_state: &GameState) {
    let current_wind = wind_at(&game_state.config.wind, game_state.time);
    let wind_direction_glyph = if current_wind.1 > 0.3 {
        "<="
    } else if current_wind.1 < -0.3 {
        "=>"
    } else {
        "=="
    };
    let arrows_label = if game_state.has_unlimited_arrows() {
        "INF".to_string()
    } else {
        format!("{}/{}", game_state.arrows_left, game_state.config.max_arrows)
    };
    let hit_status_label = match game_state.last_hit {
        Some(0)
            if matches!(
                game_state.config.mode,
                LevelMode::KnightSiege | LevelMode::KnightSummonerPair | LevelMode::CubeBoss
            ) =>
        {
            "BLOCKED!".to_string()
        }
        Some(0) => "MISS!".to_string(),
        Some(hit_points) => format!("HIT +{hit_points}!"),
        None => String::new(),
    };
    let top_hud_text = format!(
        " SCORE:{:>3} | ARROWS:{} | WIND:{} ({:+.1},{:+.1}) | {}",
        game_state.score,
        arrows_label,
        wind_direction_glyph,
        current_wind.0,
        current_wind.1,
        hit_status_label
    );
    canvas.write_str(0, 0, &top_hud_text, 245);

    let meter_segment_count = 10usize;
    let filled_power_segments = (game_state.power * meter_segment_count as f32).round() as usize;
    let filled_stamina_segments =
        (game_state.hold_stamina * meter_segment_count as f32).round() as usize;
    let meters_hud_text = format!(
        "PWR:[          ] {:>3}% | HLD:[          ] {:>3}%",
        (game_state.power * 100.0).round() as u32,
        (game_state.hold_stamina * 100.0).round() as u32,
    );
    let meters_start_column = (canvas.width as i32 - meters_hud_text.len() as i32 - 1).max(0);
    canvas.write_str(meters_start_column, 0, &meters_hud_text, 240);

    draw_meter_blocks(
        canvas,
        meters_start_column + 5,
        0,
        meter_segment_count,
        filled_power_segments,
        122,
    );
    draw_meter_blocks(
        canvas,
        meters_start_column + 29,
        0,
        meter_segment_count,
        filled_stamina_segments,
        104,
    );

    let hud_bottom_row = canvas.height as i32 - 1;
    let bottom_hud_text = format!(
        " AIM({:+.2},{:+.2}) | LClick/Space:Draw  Mouse/WASD:Aim  Esc/P:Pause",
        game_state.yaw, game_state.pitch
    );
    canvas.write_str(0, hud_bottom_row, &bottom_hud_text, 200);
}

/// Crisp 1:1 centered viewport rectangle inside a native terminal window.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TerminalViewport {
    pub offset_col: u16,
    pub offset_row: u16,
    pub width: u16,
    pub height: u16,
}

/// Centers `grid` (`120x30` default) at exact 1:1 inside `(term_cols, term_rows)`.
/// Returns `width = 0, height = 0` when the terminal is smaller than `grid`.
pub fn compute_terminal_viewport(
    grid: &GridConfig,
    term_cols: u16,
    term_rows: u16,
) -> TerminalViewport {
    if term_cols < grid.width as u16 || term_rows < grid.height as u16 {
        return TerminalViewport {
            offset_col: 0,
            offset_row: 0,
            width: 0,
            height: 0,
        };
    }
    TerminalViewport {
        offset_col: (term_cols - grid.width as u16) / 2,
        offset_row: (term_rows - grid.height as u16) / 2,
        width: grid.width as u16,
        height: grid.height as u16,
    }
}

/// Maps a terminal mouse cell `(term_col, term_row)` back into the logical `grid` coordinates.
pub fn map_terminal_point_to_grid(
    term_col: u16,
    term_row: u16,
    grid: &GridConfig,
    viewport: TerminalViewport,
) -> (u16, u16) {
    if viewport.width == 0 || viewport.height == 0 || grid.width == 0 || grid.height == 0 {
        return (0, 0);
    }
    let grid_col = term_col
        .saturating_sub(viewport.offset_col)
        .min(grid.width.saturating_sub(1) as u16);
    let grid_row = term_row
        .saturating_sub(viewport.offset_row)
        .min(grid.height.saturating_sub(1) as u16);
    (grid_col, grid_row)
}

fn resolve_canvas_cell(canvas: &MixedCanvas, column: usize, row: usize) -> (char, RgbColor, RgbColor) {
    const BRAILLE_DOT_BITS: [(usize, usize, u8); 8] = [
        (0, 0, 0x01),
        (0, 1, 0x02),
        (0, 2, 0x04),
        (1, 0, 0x08),
        (1, 1, 0x10),
        (1, 2, 0x20),
        (0, 3, 0x40),
        (1, 3, 0x80),
    ];

    if let Some((overlay_char, overlay_fg, overlay_bg)) =
        canvas.overlay_cells[row * canvas.width + column]
    {
        (
            overlay_char,
            overlay_fg,
            overlay_bg.unwrap_or(TERMINAL_BACKGROUND_COLOR),
        )
    } else {
        let mut braille_mask = 0u8;
        let mut brightest_dot_luminance = 0u8;
        let base_dot_x = column * 2;
        let base_dot_y = row * 4;
        for &(dot_offset_x, dot_offset_y, bit_flag) in &BRAILLE_DOT_BITS {
            let dot_luminance = canvas.braille_dot_luminances
                [(base_dot_y + dot_offset_y) * canvas.dot_width + (base_dot_x + dot_offset_x)];
            if dot_luminance > 0 {
                braille_mask |= bit_flag;
                if dot_luminance > brightest_dot_luminance {
                    brightest_dot_luminance = dot_luminance;
                }
            }
        }
        if braille_mask == 0 {
            (' ', (0, 0, 0), TERMINAL_BACKGROUND_COLOR)
        } else {
            (
                char::from_u32(0x2800 + braille_mask as u32).unwrap_or(' '),
                (
                    brightest_dot_luminance,
                    brightest_dot_luminance,
                    brightest_dot_luminance,
                ),
                TERMINAL_BACKGROUND_COLOR,
            )
        }
    }
}

fn push_ansi_cell(
    frame_output: &mut String,
    character: char,
    foreground_color: RgbColor,
    background_color: RgbColor,
    last_foreground_color: &mut Option<RgbColor>,
    last_background_color: &mut RgbColor,
) {
    if *last_background_color != background_color {
        let _ = write!(
            frame_output,
            "\x1b[48;2;{};{};{}m",
            background_color.0, background_color.1, background_color.2
        );
        *last_background_color = background_color;
    }
    if character != ' ' && *last_foreground_color != Some(foreground_color) {
        let _ = write!(
            frame_output,
            "\x1b[38;2;{};{};{}m",
            foreground_color.0, foreground_color.1, foreground_color.2
        );
        *last_foreground_color = Some(foreground_color);
    }
    frame_output.push(character);
}

fn encode_mixed_ansi(canvas: &MixedCanvas, frame_output: &mut String) {
    let mut last_foreground_color: Option<RgbColor> = None;
    let mut last_background_color: RgbColor = TERMINAL_BACKGROUND_COLOR;
    let _ = write!(
        frame_output,
        "\x1b[48;2;{};{};{}m",
        TERMINAL_BACKGROUND_COLOR.0, TERMINAL_BACKGROUND_COLOR.1, TERMINAL_BACKGROUND_COLOR.2
    );

    for row in 0..canvas.height {
        for column in 0..canvas.width {
            let (character, foreground_color, background_color) =
                resolve_canvas_cell(canvas, column, row);
            push_ansi_cell(
                frame_output,
                character,
                foreground_color,
                background_color,
                &mut last_foreground_color,
                &mut last_background_color,
            );
        }
        if row + 1 < canvas.height {
            frame_output.push_str("\r\n");
        }
    }
    frame_output.push_str("\x1b[0m");
}

fn encode_mixed_ansi_centered(
    canvas: &MixedCanvas,
    viewport: TerminalViewport,
    term_cols: u16,
    term_rows: u16,
    frame_output: &mut String,
) {
    let mut last_foreground_color: Option<RgbColor> = None;
    let mut last_background_color: RgbColor = TERMINAL_BACKGROUND_COLOR;
    let _ = write!(
        frame_output,
        "\x1b[48;2;{};{};{}m",
        TERMINAL_BACKGROUND_COLOR.0, TERMINAL_BACKGROUND_COLOR.1, TERMINAL_BACKGROUND_COLOR.2
    );

    let viewport_end_col = viewport.offset_col.saturating_add(viewport.width);
    let viewport_end_row = viewport.offset_row.saturating_add(viewport.height);

    for term_row in 0..term_rows {
        let in_row_band = term_row >= viewport.offset_row && term_row < viewport_end_row;
        let source_row = if in_row_band {
            (term_row - viewport.offset_row) as usize
        } else {
            0
        };
        for term_col in 0..term_cols {
            let (character, foreground_color, background_color) = if in_row_band
                && term_col >= viewport.offset_col
                && term_col < viewport_end_col
            {
                let source_col = (term_col - viewport.offset_col) as usize;
                resolve_canvas_cell(canvas, source_col, source_row)
            } else {
                (' ', (0, 0, 0), TERMINAL_BACKGROUND_COLOR)
            };
            push_ansi_cell(
                frame_output,
                character,
                foreground_color,
                background_color,
                &mut last_foreground_color,
                &mut last_background_color,
            );
        }
        if term_row + 1 < term_rows {
            frame_output.push_str("\r\n");
        }
    }
    frame_output.push_str("\x1b[0m");
}

fn encode_resize_prompt(
    grid: &GridConfig,
    term_cols: u16,
    term_rows: u16,
    frame_output: &mut String,
) {
    if term_cols == 0 || term_rows == 0 {
        return;
    }
    let message = format!(
        "Resize terminal to at least {}x{} (current: {}x{})",
        grid.width, grid.height, term_cols, term_rows
    );
    let target_row = term_rows / 2;
    let visible_len = message.len().min(term_cols as usize);
    let start_col = (term_cols as usize - visible_len) / 2;
    let _ = write!(
        frame_output,
        "\x1b[48;2;{};{};{}m\x1b[38;2;{};{};{}m",
        TERMINAL_BACKGROUND_COLOR.0,
        TERMINAL_BACKGROUND_COLOR.1,
        TERMINAL_BACKGROUND_COLOR.2,
        UI_TEXT_MAIN.0,
        UI_TEXT_MAIN.1,
        UI_TEXT_MAIN.2
    );
    for row in 0..term_rows {
        if row == target_row {
            for _ in 0..start_col {
                frame_output.push(' ');
            }
            for ch in message.chars().take(visible_len) {
                frame_output.push(ch);
            }
            for _ in (start_col + visible_len)..(term_cols as usize) {
                frame_output.push(' ');
            }
        } else {
            for _ in 0..(term_cols as usize) {
                frame_output.push(' ');
            }
        }
        if row + 1 < term_rows {
            frame_output.push_str("\r\n");
        }
    }
    frame_output.push_str("\x1b[0m");
}

/// Rectangular terminal cell region `(left..=right, top..=bottom)` for menu hit-testing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UiRect {
    pub left: u16,
    pub right: u16,
    pub top: u16,
    pub bottom: u16,
}

impl UiRect {
    pub fn contains(self, column: u16, row: u16) -> bool {
        column >= self.left && column <= self.right && row >= self.top && row <= self.bottom
    }
}

const UI_PANEL_BG: RgbColor = (12, 12, 14);
const UI_BORDER_DIM: RgbColor = (78, 84, 92);
const UI_ACCENT_RUST: RgbColor = (224, 107, 72);
const UI_TITLE_CREAM: RgbColor = (242, 237, 228);
const UI_TITLE_SHADOW: RgbColor = (140, 59, 46);
const UI_TEXT_MAIN: RgbColor = (232, 238, 244);
const UI_TEXT_MUTED: RgbColor = (138, 146, 154);

fn set_cell_fg_bg(
    canvas: &mut MixedCanvas,
    column: i32,
    row: i32,
    character: char,
    foreground_color: RgbColor,
    background_color: RgbColor,
) {
    if column >= 0 && row >= 0 {
        let (col_index, row_index) = (column as usize, row as usize);
        if col_index < canvas.width && row_index < canvas.height {
            canvas.overlay_cells[row_index * canvas.width + col_index] =
                Some((character, foreground_color, Some(background_color)));
        }
    }
}

fn draw_boxed_button(canvas: &mut MixedCanvas, rect: UiRect, label: &str, is_selected: bool) {
    let left = rect.left as i32;
    let right = rect.right as i32;
    let top = rect.top as i32;
    let bottom = rect.bottom as i32;
    if right < left || bottom < top {
        return;
    }

    let border_color = if is_selected {
        UI_ACCENT_RUST
    } else {
        UI_BORDER_DIM
    };
    let text_color = if is_selected {
        UI_ACCENT_RUST
    } else {
        UI_TEXT_MAIN
    };

    // Fill interior with solid panel bg so meadow dots never bleed through buttons.
    for row in top..=bottom {
        for col in left..=right {
            set_cell_fg_bg(canvas, col, row, ' ', text_color, UI_PANEL_BG);
        }
    }

    // Single-line Unicode border when box is at least 3x3 cells.
    if right >= left + 2 && bottom >= top + 2 {
        set_cell_fg_bg(canvas, left, top, '\u{250c}', border_color, UI_PANEL_BG);
        set_cell_fg_bg(canvas, right, top, '\u{2510}', border_color, UI_PANEL_BG);
        set_cell_fg_bg(canvas, left, bottom, '\u{2514}', border_color, UI_PANEL_BG);
        set_cell_fg_bg(canvas, right, bottom, '\u{2518}', border_color, UI_PANEL_BG);
        for col in (left + 1)..right {
            set_cell_fg_bg(canvas, col, top, '\u{2500}', border_color, UI_PANEL_BG);
            set_cell_fg_bg(canvas, col, bottom, '\u{2500}', border_color, UI_PANEL_BG);
        }
        for row in (top + 1)..bottom {
            set_cell_fg_bg(canvas, left, row, '\u{2502}', border_color, UI_PANEL_BG);
            set_cell_fg_bg(canvas, right, row, '\u{2502}', border_color, UI_PANEL_BG);
        }
    }

    let label_row = top + (bottom - top) / 2;
    let display_text = if is_selected {
        format!("\u{25b8} {label}")
    } else {
        label.to_string()
    };
    let text_width = display_text.chars().count() as i32;
    let box_width = right - left + 1;
    let text_start_col = left + (box_width - text_width).max(0) / 2;
    for (offset, character) in display_text.chars().enumerate() {
        let target_col = text_start_col + offset as i32;
        if target_col <= right {
            set_cell_fg_bg(canvas, target_col, label_row, character, text_color, UI_PANEL_BG);
        }
    }
}

fn vertical_boxed_menu_rects(
    grid: &GridConfig,
    top_row: u16,
    count: usize,
    width: u16,
    button_height: u16,
    row_gap: u16,
) -> Vec<UiRect> {
    let clamped_width = width.min(grid.width as u16).max(1);
    let left = (grid.width as u16).saturating_sub(clamped_width) / 2;
    let right = left + clamped_width - 1;
    let step = button_height + row_gap;
    let max_row = grid.height.saturating_sub(1) as u16;
    (0..count)
        .map(|index| {
            let top = top_row.saturating_add(index as u16 * step).min(max_row);
            let bottom = top
                .saturating_add(button_height.saturating_sub(1))
                .min(max_row);
            UiRect {
                left,
                right,
                top,
                bottom,
            }
        })
        .collect()
}

/// Shared hit-test rectangles for Start Menu items: `[START, SETTINGS, QUIT]`.
pub fn start_menu_button_rects(grid: &GridConfig) -> [UiRect; 3] {
    let center_row = grid.height as u16 / 2;
    let rects = vertical_boxed_menu_rects(grid, center_row, 3, 22, 3, 1);
    [rects[0], rects[1], rects[2]]
}

/// Shared hit-test rectangles for Level Select: number-only 3-column tile grid + top-left `BACK`.
pub fn level_select_button_rects(grid: &GridConfig) -> Vec<UiRect> {
    let level_count = available_levels().len();
    let columns = 3usize;
    let tile_width = 16u16;
    let tile_height = 5u16;
    let column_gap = 6u16;
    let row_gap = 2u16;
    let grid_width = (columns as u16 * tile_width) + ((columns as u16 - 1) * column_gap);
    let start_left = (grid.width as u16).saturating_sub(grid_width) / 2;
    let center_row = grid.height as u16 / 2;
    let start_top = center_row.saturating_sub(2);
    let max_col = grid.width.saturating_sub(1) as u16;
    let max_row = grid.height.saturating_sub(1) as u16;

    let mut rects = Vec::with_capacity(level_count + 1);
    for index in 0..level_count {
        let grid_col = (index % columns) as u16;
        let grid_row = (index / columns) as u16;
        let left = start_left
            .saturating_add(grid_col * (tile_width + column_gap))
            .min(max_col);
        let right = left.saturating_add(tile_width - 1).min(max_col);
        let top = start_top
            .saturating_add(grid_row * (tile_height + row_gap))
            .min(max_row);
        let bottom = top.saturating_add(tile_height - 1).min(max_row);
        rects.push(UiRect {
            left,
            right,
            top,
            bottom,
        });
    }

    // Top-left BACK button clear of bottom hint line and level tiles.
    let back_left = 3u16.min(max_col);
    let back_right = back_left.saturating_add(11).min(max_col);
    let back_top = 1u16.min(max_row);
    let back_bottom = back_top.saturating_add(2).min(max_row);
    rects.push(UiRect {
        left: back_left,
        right: back_right,
        top: back_top,
        bottom: back_bottom,
    });
    rects
}

/// Shared hit-test rectangles for Settings modal: `[AIM ARC toggle, DONE item]`.
pub fn settings_button_rects(grid: &GridConfig) -> [UiRect; 2] {
    let center_row = grid.height as u16 / 2;
    let rects = vertical_boxed_menu_rects(grid, center_row.saturating_sub(3), 2, 26, 3, 1);
    [rects[0], rects[1]]
}

/// Shared hit-test rectangles for Pause menu: `[RESUME, RESTART, MAIN MENU, QUIT]`.
pub fn pause_menu_button_rects(grid: &GridConfig) -> [UiRect; 4] {
    let center_row = grid.height as u16 / 2;
    let rects = vertical_boxed_menu_rects(grid, center_row.saturating_sub(6), 4, 24, 3, 1);
    [rects[0], rects[1], rects[2], rects[3]]
}

/// Shared hit-test rectangles for Round Over menu: `[NEXT LEVEL?, RESTART, MAIN MENU, QUIT]`.
pub fn round_over_button_rects(grid: &GridConfig, has_next_level: bool) -> Vec<UiRect> {
    let center_row = grid.height as u16 / 2;
    let count = if has_next_level { 4 } else { 3 };
    let top_row = if has_next_level {
        center_row.saturating_sub(6)
    } else {
        center_row.saturating_sub(4)
    };
    vertical_boxed_menu_rects(grid, top_row, count, 24, 3, 1)
}

fn fill_modal_scrim(canvas: &mut MixedCanvas, grid: &GridConfig, top: u16, bottom: u16) {
    let width = 34u16;
    let left = (grid.width as u16).saturating_sub(width) / 2;
    let right = left + width - 1;
    for row in top..=bottom {
        for column in left..=right {
            set_cell_fg_bg(canvas, column as i32, row as i32, ' ', UI_PANEL_BG, UI_PANEL_BG);
        }
    }
}

fn draw_modal_header(
    canvas: &mut MixedCanvas,
    grid: &GridConfig,
    top: u16,
    title: &str,
    subtitle: &str,
) {
    let header_row = top as i32;
    draw_centered_text(canvas, header_row, title, UI_TITLE_CREAM);
    draw_centered_text(canvas, header_row + 1, subtitle, UI_ACCENT_RUST);
    let _ = grid;
}

fn draw_pause_menu(canvas: &mut MixedCanvas, game_state: &GameState) {
    let grid = &game_state.config.grid;
    let center_row = grid.height as u16 / 2;
    let level_tag = format!("LEVEL {}", game_state.current_level_index + 1);
    let max_row = grid.height.saturating_sub(1) as u16;
    fill_modal_scrim(
        canvas,
        grid,
        center_row.saturating_sub(11),
        center_row.saturating_add(10).min(max_row),
    );
    draw_modal_header(canvas, grid, center_row.saturating_sub(9), "PAUSED", &level_tag);
    let rects = pause_menu_button_rects(grid);
    let labels = ["RESUME", "RESTART", "MAIN MENU", "QUIT"];
    for (index, (rect, label)) in rects.iter().zip(labels.iter()).enumerate() {
        draw_boxed_button(
            canvas,
            *rect,
            label,
            game_state.show_menu_highlight && index == game_state.menu_index,
        );
    }
}

fn draw_round_over_menu(canvas: &mut MixedCanvas, game_state: &GameState) {
    let grid = &game_state.config.grid;
    let center_row = grid.height as u16 / 2;
    let max_row = grid.height.saturating_sub(1) as u16;
    let has_next_level = game_state.next_level_index().is_some();
    let score_label = format!("SCORE: {}", game_state.score);
    let header_top = if has_next_level {
        center_row.saturating_sub(9)
    } else {
        center_row.saturating_sub(7)
    };
    fill_modal_scrim(
        canvas,
        grid,
        header_top.saturating_sub(2),
        center_row.saturating_add(10).min(max_row),
    );
    draw_modal_header(canvas, grid, header_top, "ROUND OVER", &score_label);
    let rects = round_over_button_rects(grid, has_next_level);
    let labels: Vec<&str> = if has_next_level {
        vec!["NEXT LEVEL", "RESTART", "MAIN MENU", "QUIT"]
    } else {
        vec!["RESTART", "MAIN MENU", "QUIT"]
    };
    for (index, (rect, label)) in rects.iter().zip(labels.iter()).enumerate() {
        draw_boxed_button(
            canvas,
            *rect,
            label,
            game_state.show_menu_highlight && index == game_state.menu_index,
        );
    }
}

fn draw_centered_text(canvas: &mut MixedCanvas, row: i32, text: &str, color: RgbColor) {
    let start_column = (canvas.width as i32 - text.len() as i32).max(0) / 2;
    for (index, character) in text.chars().enumerate() {
        set_cell_fg_bg(
            canvas,
            start_column + index as i32,
            row,
            character,
            color,
            UI_PANEL_BG,
        );
    }
}

fn draw_menu_backdrop(canvas: &mut MixedCanvas) {
    let dot_width = canvas.dot_width as i32;
    let dot_height = canvas.dot_height as i32;
    let horizon_dot_y = (dot_height as f32 * 0.37) as i32;

    // Centered retro banded dithered sun-dial on the horizon
    let sun_x = dot_width / 2;
    let sun_y = horizon_dot_y - 14;
    let sun_r = 12.0_f32;
    for oy in -18..=18_i32 {
        for ox in -18..=18_i32 {
            let d = ((ox * ox + oy * oy) as f32).sqrt();
            if d <= sun_r {
                // Horizontal retro bands cut cleanly through the sun disc
                if (oy + 12) % 5 == 0 && oy > -6 {
                    continue;
                }
                if (ox + oy) & 1 == 0 || d < sun_r - 2.0 {
                    canvas.set_dot(sun_x + ox, sun_y + oy, if oy < 0 { 225 } else { 185 });
                }
            } else if d <= sun_r + 6.5 && (ox + oy) % 2 == 0 && ((ox * 3 + oy * 5).abs() % 4 == 0) {
                canvas.set_dot(sun_x + ox, sun_y + oy, 92);
            }
        }
    }

    // Layered Braille mountain ridges
    for dot_x in 0..dot_width {
        let fx = dot_x as f32;
        let raw_peak_y = horizon_dot_y
            - 13
            - ((fx * 0.032).sin() * 6.5 + (fx * 0.015).cos() * 4.5) as i32;
        let ridge_y = raw_peak_y.clamp(8, horizon_dot_y - 2);
        canvas.set_dot(dot_x, ridge_y, 148);
        for dot_y in (ridge_y + 1)..horizon_dot_y {
            if (dot_x + dot_y) % 3 == 0 {
                canvas.set_dot(dot_x, dot_y, 68);
            }
        }
    }

    // ASCII pine treeline silhouette
    let horizon_row = horizon_dot_y / 4;
    for column in 0..canvas.width as i32 {
        let extra_h = (deterministic_hash_2d(column, 11) % 3) as i32;
        let top_row = (horizon_row - 1 - extra_h).max(2);
        let tip = if column % 2 == 0 { '^' } else { '*' };
        canvas.set_char(column, top_row, tip, 112);
        for tree_row in (top_row + 1)..horizon_row {
            let ch = if (column + tree_row) % 2 == 0 { '#' } else { 'A' };
            canvas.set_char(column, tree_row, ch, 76);
        }
        canvas.set_char(column, horizon_row, if column % 3 == 0 { '|' } else { '_' }, 60);
    }

    // Sparse meadow dust/grass specks across lower dark field
    for row in (horizon_row + 1)..canvas.height as i32 {
        let lum = 52 + ((row - horizon_row) * 2).min(30) as u8;
        for column in 0..canvas.width as i32 {
            let h = deterministic_hash_2d(column, row) % 53;
            match h {
                0 => canvas.set_char(column, row, '.', lum),
                1 => canvas.set_char(column, row, '\'', lum.saturating_sub(4)),
                2..=8 => canvas.set_dot(column * 2 + (h as i32 & 1), row * 4 + ((h as i32 >> 1) & 3), lum),
                _ => {}
            }
        }
    }
}

fn draw_pixel_title(canvas: &mut MixedCanvas, top_row: i32) {
    // Bold 3-row block-pixel "THE HUNTER" matching the reference layout
    const TITLE_ROWS: [&str; 3] = [
        "### # # ###   # # # # # # ### ### ###",
        " #  ### ##    ### # # ###  #  ##  ## ",
        " #  # # ###   # # ### # #  #  ### # #",
    ];
    let title_width = TITLE_ROWS[0].len() as i32;
    let start_col = (canvas.width as i32 - title_width).max(0) / 2;
    // Rust drop-shadow first (+1 col, +0/lower-offset look)
    for (row_offset, line) in TITLE_ROWS.iter().enumerate() {
        for (col_offset, ch) in line.chars().enumerate() {
            if ch == '#' {
                canvas.set_char_color(
                    start_col + col_offset as i32 + 1,
                    top_row + row_offset as i32,
                    '\u{2588}',
                    UI_TITLE_SHADOW,
                );
            }
        }
    }
    // Crisp cream foreground blocks
    for (row_offset, line) in TITLE_ROWS.iter().enumerate() {
        for (col_offset, ch) in line.chars().enumerate() {
            if ch == '#' {
                canvas.set_char_color(
                    start_col + col_offset as i32,
                    top_row + row_offset as i32,
                    '\u{2588}',
                    UI_TITLE_CREAM,
                );
            }
        }
    }
}

fn draw_start_screen(
    canvas: &mut MixedCanvas,
    grid: &GridConfig,
    menu_index: usize,
    show_menu_highlight: bool,
) {
    draw_menu_backdrop(canvas);
    let height = canvas.height as i32;
    let center_row = height / 2;

    draw_pixel_title(canvas, (center_row - 6).max(1));
    draw_centered_text(canvas, (center_row - 2).max(4), "2.5D ARCHERY RANGE", UI_TEXT_MUTED);

    let button_rects = start_menu_button_rects(grid);
    let button_labels = ["START", "SETTINGS", "QUIT"];
    for (index, (rect, label)) in button_rects.iter().zip(button_labels.iter()).enumerate() {
        draw_boxed_button(canvas, *rect, label, show_menu_highlight && index == menu_index);
    }

    draw_centered_text(
        canvas,
        height - 2,
        "AIM  *  HOLD TO DRAW  *  RELEASE TO FIRE",
        UI_TEXT_MUTED,
    );
}

fn draw_level_select_screen(
    canvas: &mut MixedCanvas,
    grid: &GridConfig,
    menu_index: usize,
    show_menu_highlight: bool,
) {
    draw_menu_backdrop(canvas);
    let height = canvas.height as i32;
    let center_row = height / 2;

    draw_centered_text(canvas, (center_row - 5).max(1), "SELECT LEVEL", UI_TITLE_CREAM);

    let levels = available_levels();
    let button_rects = level_select_button_rects(grid);
    for (index, rect) in button_rects.iter().enumerate() {
        let is_selected = show_menu_highlight && index == menu_index;
        if let Some(level_entry) = levels.get(index) {
            let number_label = level_entry.number.to_string();
            draw_boxed_button(canvas, *rect, &number_label, is_selected);
        } else {
            draw_boxed_button(canvas, *rect, "\u{25c2} BACK", is_selected);
        }
    }

    draw_centered_text(
        canvas,
        height - 2,
        "ARROWS / WASD: NAVIGATE  *  ENTER / CLICK: SELECT  *  ESC: BACK",
        UI_TEXT_MUTED,
    );
}

fn draw_settings_screen(canvas: &mut MixedCanvas, game_state: &GameState) {
    draw_menu_backdrop(canvas);
    let grid = &game_state.config.grid;
    let height = canvas.height as i32;
    let center_row = height / 2;
    let max_row = grid.height.saturating_sub(1) as u16;

    fill_modal_scrim(
        canvas,
        grid,
        (center_row - 7).max(0) as u16,
        (center_row + 5).max(0).min(max_row as i32) as u16,
    );
    draw_modal_header(canvas, grid, (center_row - 6).max(0) as u16, "SETTINGS", "OPTIONS");

    let rects = settings_button_rects(grid);
    let aim_label = if game_state.show_aim_arc {
        "AIM ARC    ON"
    } else {
        "AIM ARC   OFF"
    };
    draw_boxed_button(
        canvas,
        rects[0],
        aim_label,
        game_state.show_menu_highlight && game_state.menu_index == 0,
    );
    draw_boxed_button(
        canvas,
        rects[1],
        "DONE",
        game_state.show_menu_highlight && game_state.menu_index == 1,
    );

    draw_centered_text(
        canvas,
        height - 2,
        "ARROWS / WASD: NAVIGATE  *  ENTER / CLICK: TOGGLE  *  ESC: BACK",
        UI_TEXT_MUTED,
    );
}

/// Renders the entire 2.5D world + selective-color half-block PNG sprites + HUD in one atomic frame,
/// optionally drawing terminal pause/round-over modals (suppressed on web where HTML overlays render them).
fn build_game_canvas(game_state: &GameState, draw_modals: bool) -> MixedCanvas {
    let grid = &game_state.config.grid;
    let mut canvas = MixedCanvas::new(grid.width, grid.height);

    match game_state.screen {
        AppScreen::StartMenu => draw_start_screen(
            &mut canvas,
            grid,
            game_state.menu_index,
            game_state.show_menu_highlight,
        ),
        AppScreen::LevelSelect => draw_level_select_screen(
            &mut canvas,
            grid,
            game_state.menu_index,
            game_state.show_menu_highlight,
        ),
        AppScreen::Settings => draw_settings_screen(&mut canvas, game_state),
        AppScreen::Playing | AppScreen::Paused => {
            draw_background_and_ground(&mut canvas, game_state);
            draw_round_clock(&mut canvas, game_state);
            match game_state.config.mode {
                LevelMode::TargetRange => draw_target(&mut canvas, game_state),
                LevelMode::SeagullPoles => draw_poles_and_seagulls(&mut canvas, game_state),
                LevelMode::KnightSiege => draw_knight_siege(&mut canvas, game_state),
                LevelMode::KnightSummonerPair => {
                    draw_knight_siege(&mut canvas, game_state);
                    draw_poles_and_seagulls(&mut canvas, game_state);
                }
                LevelMode::CubeBoss => {
                    draw_knight_siege(&mut canvas, game_state);
                    draw_cube_boss(&mut canvas, game_state);
                }
            }
            draw_flying_arrow(&mut canvas, game_state);
            draw_archer(&mut canvas, game_state);
            draw_hud(&mut canvas, game_state);
            if draw_modals {
                if game_state.screen == AppScreen::Paused {
                    draw_pause_menu(&mut canvas, game_state);
                } else if game_state.round_over {
                    draw_round_over_menu(&mut canvas, game_state);
                }
            }
        }
    }
    canvas
}

/// Renders the entire 2.5D world + selective-color half-block PNG sprites + HUD in one atomic frame,
/// optionally drawing terminal pause/round-over modals (suppressed on web where HTML overlays render them).
fn draw_halfblock_line(
    canvas: &mut MixedCanvas,
    x0: f32,
    y0: f32,
    x1: f32,
    y1: f32,
    color: RgbColor,
    dashed: bool,
) {
    let steps = (x1 - x0).abs().max((y1 - y0).abs()).ceil() as i32;
    if steps <= 0 {
        canvas.set_halfblock_pixel(x0.round() as i32, y0.round() as i32, color);
        return;
    }
    for step in 0..=steps {
        if dashed && (step % 4 >= 2) {
            continue;
        }
        let t = step as f32 / steps as f32;
        let px = (x0 + (x1 - x0) * t).round() as i32;
        let py = (y0 + (y1 - y0) * t).round() as i32;
        canvas.set_halfblock_pixel(px, py, color);
    }
}

fn fill_halfblock_triangle(
    canvas: &mut MixedCanvas,
    p0: (f32, f32),
    p1: (f32, f32),
    p2: (f32, f32),
    color: RgbColor,
) {
    let min_x = p0.0.min(p1.0).min(p2.0).floor().max(0.0) as i32;
    let max_x = p0.0.max(p1.0).max(p2.0).ceil().min(canvas.width as f32 - 1.0) as i32;
    let min_y = p0.1.min(p1.1).min(p2.1).floor().max(0.0) as i32;
    let max_y = p0
        .1
        .max(p1.1)
        .max(p2.1)
        .ceil()
        .min((canvas.height * 2) as f32 - 1.0) as i32;

    let area = (p1.0 - p0.0) * (p2.1 - p0.1) - (p2.0 - p0.0) * (p1.1 - p0.1);
    if area.abs() < 1e-4 {
        return;
    }
    let sign = if area > 0.0 { 1.0 } else { -1.0 };

    for py in min_y..=max_y {
        for px in min_x..=max_x {
            let sx = px as f32 + 0.5;
            let sy = py as f32 + 0.5;
            let w0 = ((p1.0 - sx) * (p2.1 - sy) - (p2.0 - sx) * (p1.1 - sy)) * sign;
            let w1 = ((p2.0 - sx) * (p0.1 - sy) - (p0.0 - sx) * (p2.1 - sy)) * sign;
            let w2 = ((p0.0 - sx) * (p1.1 - sy) - (p1.0 - sx) * (p0.1 - sy)) * sign;
            if w0 >= 0.0 && w1 >= 0.0 && w2 >= 0.0 {
                canvas.set_halfblock_pixel(px, py, color);
            }
        }
    }
}

fn draw_cube_boss(canvas: &mut MixedCanvas, game_state: &GameState) {
    let cube = match &game_state.cube_boss {
        Some(cube) if cube.phase != CubeBossPhase::WaitingForKnight => cube,
        _ => return,
    };
    let grid = &game_state.config.grid;

    // Ground contact shadow beneath the hovering cube
    let (shadow_x, shadow_y) = project_dot(Vec3::new(cube.pos.x, cube.pos.y, 0.0), grid);
    canvas.draw_contact_shadow(shadow_x, shadow_y, 20, 4, cube.pos.z, 0.0);

    let corners_3d = cube_world_corners(cube, game_state.config.cube.half_size);
    let mut corners_2d = [(0.0_f32, 0.0_f32); 8];
    for (idx, corner) in corners_3d.iter().enumerate() {
        let (col, row) = project_iso_f(*corner, grid);
        corners_2d[idx] = (col, row * 2.0);
    }

    // Back-to-front painter's sort along isometric depth (x + y increases toward viewer).
    let mut face_order: [(f32, usize); 6] = [0, 1, 2, 3, 4, 5].map(|face_index| {
        let idxs = CUBE_FACE_INDICES[face_index];
        let avg_depth = idxs
            .iter()
            .map(|&ci| corners_3d[ci].x + corners_3d[ci].y)
            .sum::<f32>()
            * 0.25;
        (avg_depth, face_index)
    });
    face_order.sort_by(|a, b| a.0.total_cmp(&b.0));

    // Pass 1: broken face back-wireframe hints so hollow gaps read clearly
    for &(_, face_index) in &face_order {
        if cube.faces_intact[face_index] {
            continue;
        }
        let idxs = CUBE_FACE_INDICES[face_index];
        let base = CUBE_FACE_COLORS[face_index];
        let dim = (base.0 / 3, base.1 / 3, base.2 / 3);
        for edge in 0..4 {
            let p0 = corners_2d[idxs[edge]];
            let p1 = corners_2d[idxs[(edge + 1) % 4]];
            draw_halfblock_line(canvas, p0.0, p0.1, p1.0, p1.1, dim, true);
        }
    }

    // Pass 2: intact solid faces painted back-to-front with exact assets/cube RGB colors
    for &(_, face_index) in &face_order {
        if !cube.faces_intact[face_index] {
            continue;
        }
        let idxs = CUBE_FACE_INDICES[face_index];
        let color = CUBE_FACE_COLORS[face_index];
        let p0 = corners_2d[idxs[0]];
        let p1 = corners_2d[idxs[1]];
        let p2 = corners_2d[idxs[2]];
        let p3 = corners_2d[idxs[3]];
        fill_halfblock_triangle(canvas, p0, p1, p2, color);
        fill_halfblock_triangle(canvas, p0, p2, p3, color);
        let edge_color = (
            color.0.saturating_sub(42),
            color.1.saturating_sub(42),
            color.2.saturating_sub(42),
        );
        for edge in 0..4 {
            let a = corners_2d[idxs[edge]];
            let b = corners_2d[idxs[(edge + 1) % 4]];
            draw_halfblock_line(canvas, a.0, a.1, b.0, b.1, edge_color, false);
        }
    }

    // Draw flying glass shards
    for shard in &game_state.glass_shards {
        let fade = (shard.life / shard.max_life.max(0.01)).clamp(0.0, 1.0);
        let col = (
            (shard.color.0 as f32 * fade).round() as u8,
            (shard.color.1 as f32 * fade).round() as u8,
            (shard.color.2 as f32 * fade).round() as u8,
        );
        let (sx, sy) = project_iso_f(shard.pos, grid);
        canvas.set_halfblock_pixel(sx.round() as i32, (sy * 2.0).round() as i32, col);
    }
}

pub fn render_frame_with_modals(
    game_state: &GameState,
    frame_output: &mut String,
    draw_modals: bool,
) {
    frame_output.clear();
    let canvas = build_game_canvas(game_state, draw_modals);
    encode_mixed_ansi(&canvas, frame_output);
}

/// Renders the entire 2.5D world + selective-color half-block PNG sprites + HUD + modals in one atomic frame.
pub fn render_frame(game_state: &GameState, frame_output: &mut String) {
    render_frame_with_modals(game_state, frame_output, true);
}

/// Renders the logical `120x30` frame centered at crisp 1:1 inside `(term_cols, term_rows)`,
/// or shows a clean resize prompt when the terminal is smaller than `120x30`.
pub fn render_frame_scaled(
    game_state: &GameState,
    frame_output: &mut String,
    term_cols: u16,
    term_rows: u16,
) {
    frame_output.clear();
    let grid = &game_state.config.grid;
    let viewport = compute_terminal_viewport(grid, term_cols, term_rows);
    if viewport.width == 0 || viewport.height == 0 {
        encode_resize_prompt(grid, term_cols, term_rows, frame_output);
        return;
    }
    let canvas = build_game_canvas(game_state, true);
    if viewport.offset_col == 0
        && viewport.offset_row == 0
        && viewport.width as usize == canvas.width
        && viewport.height as usize == canvas.height
    {
        encode_mixed_ansi(&canvas, frame_output);
    } else {
        encode_mixed_ansi_centered(&canvas, viewport, term_cols, term_rows, frame_output);
    }
}
