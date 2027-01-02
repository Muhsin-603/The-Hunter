use the_hunter::assets::{
    compute_terminal_viewport, level_select_button_rects, map_terminal_point_to_grid,
    pause_menu_button_rects, render_frame, render_frame_scaled, round_over_button_rects,
    settings_button_rects, start_menu_button_rects,
};
use the_hunter::engine::{
    arrow_screen_angle, comic_shake, launch_velocity, project_iso, score_seagull_hit,
    score_target_hit, target_position_at, wind_at, AppScreen, ArcherPose, Arrow, GameState,
    Knight, KnightHairVariant, KnightPhase, Seagull, SeagullPhase, Vec3,
};
use the_hunter::levels::{
    available_levels, level_by_index, GridConfig, LevelConfig, LevelMode, TargetConfig,
    TargetMotion, TargetRing, TargetSprite, WindConfig, WindPattern,
};
use the_hunter::wasm::{
    wasm_aim_delta, wasm_frame_ptr, wasm_grid_height, wasm_grid_width, wasm_init,
    wasm_is_round_over, wasm_load_level, wasm_pointer_down, wasm_pointer_move, wasm_pointer_up,
    wasm_render_frame, wasm_reset, wasm_set_power, wasm_tick,
};

#[test]
fn launch_velocity_scales_with_power_and_angles() {
    let low_power_velocity = launch_velocity(0.0, 0.0, 0.25, 40.0);
    let full_power_velocity = launch_velocity(0.0, 0.0, 1.0, 40.0);
    assert!((low_power_velocity.x - 10.0).abs() < 1e-4);
    assert!((full_power_velocity.x - 40.0).abs() < 1e-4);
    assert!(full_power_velocity.y.abs() < 1e-4);
    assert!(full_power_velocity.z.abs() < 1e-4);

    let angled_up_velocity = launch_velocity(0.0, std::f32::consts::FRAC_PI_4, 1.0, 20.0);
    assert!((angled_up_velocity.x - angled_up_velocity.z).abs() < 1e-4);
    assert!(angled_up_velocity.z > 0.0);
}

#[test]
fn shifting_wind_sine_and_gust_patterns() {
    let sine_wind_config = WindConfig {
        base_x: 0.0,
        base_y: 1.0,
        amplitude_x: 0.0,
        amplitude_y: 2.0,
        pattern: WindPattern::Sine { frequency: 1.0 },
    };
    let wind_at_start = wind_at(&sine_wind_config, 0.0);
    let wind_at_peak = wind_at(&sine_wind_config, std::f32::consts::FRAC_PI_2);
    assert!((wind_at_start.1 - 1.0).abs() < 1e-4);
    assert!((wind_at_peak.1 - 3.0).abs() < 1e-4);

    let gust_wind_config = WindConfig {
        base_x: 0.0,
        base_y: 0.5,
        amplitude_x: 0.0,
        amplitude_y: 3.0,
        pattern: WindPattern::Gust {
            period: 4.0,
            duty: 0.5,
        },
    };
    let wind_during_gust = wind_at(&gust_wind_config, 1.0);
    let wind_between_gusts = wind_at(&gust_wind_config, 3.0);
    assert!((wind_during_gust.1 - 3.5).abs() < 1e-4);
    assert!((wind_between_gusts.1 - 0.5).abs() < 1e-4);
}

#[test]
fn gravity_and_wind_deflect_arrow_in_flight() {
    let mut level_config = LevelConfig::level_1();
    level_config.wind = WindConfig {
        base_x: 0.0,
        base_y: 4.0,
        amplitude_x: 0.0,
        amplitude_y: 0.0,
        pattern: WindPattern::Sine { frequency: 1.0 },
    };
    level_config.gravity = 9.8;

    let mut game_state = GameState::new(level_config);
    game_state.yaw = 0.0;
    game_state.pitch = 0.2;
    game_state.power = 0.8;
    game_state.charging = true;
    game_state.release_fire();

    let starting_position = game_state.arrow.as_ref().unwrap().pos;
    for _ in 0..10 {
        game_state.tick(0.05);
    }
    let active_arrow = game_state.arrow.as_ref().unwrap();
    assert!(active_arrow.pos.x > starting_position.x);
    assert!(active_arrow.pos.y > starting_position.y); // pushed by +y wind
    assert!(active_arrow.vel.z < launch_velocity(0.0, 0.2, 0.8, 30.0).z); // pulled down by gravity
}

#[test]
fn isometric_projection_places_downrange_right_and_down_and_height_up() {
    let grid_config = GridConfig {
        width: 80,
        height: 24,
    };
    let origin_point = project_iso(Vec3::new(0.0, 0.0, 0.0), &grid_config);
    let downrange_point = project_iso(Vec3::new(10.0, 0.0, 0.0), &grid_config);
    let elevated_point = project_iso(Vec3::new(0.0, 0.0, 3.0), &grid_config);

    assert!(downrange_point.0 > origin_point.0);
    assert!(downrange_point.1 > origin_point.1);
    assert_eq!(elevated_point.0, origin_point.0);
    assert!(elevated_point.1 < origin_point.1);
}

#[test]
fn concentric_ring_scoring_awards_bullseye_inner_outer_and_miss() {
    let target_config = TargetConfig {
        pos: Vec3::new(16.0, 0.0, 1.5),
        rings: [
            TargetRing {
                radius: 0.4,
                points: 10,
            },
            TargetRing {
                radius: 0.9,
                points: 5,
            },
            TargetRing {
                radius: 1.4,
                points: 2,
            },
        ],
        motion: TargetMotion::Static,
        sprite: TargetSprite::Standing,
    };

    assert_eq!(
        score_target_hit(
            Vec3::new(15.0, 0.0, 1.5),
            Vec3::new(17.0, 0.0, 1.5),
            &target_config
        ),
        Some(10)
    );
    assert_eq!(
        score_target_hit(
            Vec3::new(15.0, 0.6, 1.5),
            Vec3::new(17.0, 0.6, 1.5),
            &target_config
        ),
        Some(5)
    );
    assert_eq!(
        score_target_hit(
            Vec3::new(15.0, 1.2, 1.5),
            Vec3::new(17.0, 1.2, 1.5),
            &target_config
        ),
        Some(2)
    );
    assert_eq!(
        score_target_hit(
            Vec3::new(15.0, 2.0, 1.5),
            Vec3::new(17.0, 2.0, 1.5),
            &target_config
        ),
        None
    );
}

#[test]
fn limited_arrows_decrements_and_ends_round() {
    let mut level_config = LevelConfig::level_1();
    level_config.max_arrows = 2;
    let mut game_state = GameState::new(level_config);

    assert_eq!(game_state.arrows_left, 2);
    assert!(!game_state.round_over);

    game_state.start_charge();
    game_state.tick(0.2);
    game_state.release_fire();
    assert_eq!(game_state.arrows_left, 1);

    // Let arrow finish flight
    for _ in 0..200 {
        game_state.tick(0.05);
    }
    assert!(!game_state.round_over);

    game_state.start_charge();
    game_state.tick(0.2);
    game_state.release_fire();
    assert_eq!(game_state.arrows_left, 0);

    for _ in 0..200 {
        game_state.tick(0.05);
    }
    assert!(game_state.round_over);
}

#[test]
fn archer_pose_transitions_idle_charging_and_release() {
    let mut game_state = GameState::new(LevelConfig::level_1());
    assert_eq!(game_state.archer_pose(), ArcherPose::Idle);

    game_state.start_charge();
    assert_eq!(game_state.archer_pose(), ArcherPose::Charging(0));
    game_state.tick(0.5);
    assert_eq!(game_state.archer_pose(), ArcherPose::Charging(1));
    game_state.tick(0.5);
    assert_eq!(game_state.archer_pose(), ArcherPose::Charging(2));

    game_state.release_fire();
    assert_eq!(game_state.archer_pose(), ArcherPose::Release);
    game_state.tick(0.35);
    assert_eq!(game_state.archer_pose(), ArcherPose::Idle);
}

#[test]
fn cursor_aim_at_target_center_predicts_target_hit() {
    let mut level_config = LevelConfig::level_1();
    level_config.wind = WindConfig {
        base_x: 0.0,
        base_y: 0.0,
        amplitude_x: 0.0,
        amplitude_y: 0.0,
        pattern: WindPattern::Sine { frequency: 1.0 },
    };
    let mut game_state = GameState::new(level_config);
    let (target_column, target_row) = project_iso(level_config.target.pos, &level_config.grid);
    game_state.aim_from_cursor(target_column as u16, target_row as u16);

    assert!(game_state.yaw.abs() < 0.05);
    let (_, predicted_target_hit, _) = game_state.preview_trajectory_with_hit(40);
    assert!(predicted_target_hit.is_some());
}

#[test]
fn comic_shake_is_bounded_and_triggers_occasionally() {
    let mut trigger_count = 0;
    for tick_index in 0..200 {
        let (column_offset, row_offset) = comic_shake(tick_index as f32 * 0.08);
        assert!((-1..=1).contains(&column_offset));
        assert!((-1..=1).contains(&row_offset));
        if column_offset != 0 || row_offset != 0 {
            trigger_count += 1;
        }
    }
    assert!(trigger_count > 0 && trigger_count < 100);
}

#[test]
fn rendered_frame_excludes_sixel_sequences_and_matches_grid_height() {
    let level_config = LevelConfig::level_1();
    let game_state = GameState::new(level_config);
    let mut frame_output = String::new();

    render_frame(&game_state, &mut frame_output);

    assert!(
        !frame_output.contains("\x1bP"),
        "frame output must not contain Sixel DCS escape sequences"
    );
    assert!(
        !frame_output.contains("\x1b[?2026"),
        "frame output must not contain synchronized-update escape sequences"
    );
    assert!(
        frame_output.ends_with("\x1b[0m"),
        "frame output must reset terminal attributes at the end"
    );

    let line_count = frame_output.split("\r\n").count();
    assert_eq!(line_count, level_config.grid.height);
}

#[test]
fn wasm_exports_drive_game_loop_and_render_valid_utf8() {
    wasm_init();
    assert_eq!(wasm_grid_width(), 120);
    assert_eq!(wasm_grid_height(), 30);
    assert_eq!(wasm_is_round_over(), 0);

    wasm_pointer_move(95, 18);
    wasm_aim_delta(0.02, 0.01);
    wasm_pointer_down(95, 18);
    wasm_set_power(0.75);
    wasm_tick(0.4);
    wasm_pointer_up();
    wasm_tick(0.05);

    let frame_byte_length = wasm_render_frame();
    assert!(frame_byte_length > 0);

    let frame_bytes = unsafe { std::slice::from_raw_parts(wasm_frame_ptr(), frame_byte_length) };
    let rendered_frame_text =
        std::str::from_utf8(frame_bytes).expect("WASM frame buffer must be valid UTF-8");
    assert!(!rendered_frame_text.contains("\x1bP"));
    assert_eq!(
        rendered_frame_text.split("\r\n").count(),
        wasm_grid_height() as usize
    );

    wasm_reset();
    assert_eq!(wasm_is_round_over(), 0);
}

#[test]
fn native_and_wasm_renderers_produce_identical_frames_with_arrow() {
    let level_config = LevelConfig::level_1();
    let mut native_game_state = GameState::new(level_config);
    native_game_state.aim_from_cursor(95, 18);
    native_game_state.start_charge();
    native_game_state.power = 0.75;
    native_game_state.release_fire();
    native_game_state.tick(0.05);

    let mut native_frame_output = String::new();
    render_frame(&native_game_state, &mut native_frame_output);

    wasm_init();
    wasm_load_level(0);
    wasm_pointer_move(95, 18);
    wasm_pointer_down(95, 18);
    wasm_set_power(0.75);
    wasm_pointer_up();
    wasm_tick(0.05);

    let wasm_frame_length = wasm_render_frame();
    let wasm_frame_bytes = unsafe { std::slice::from_raw_parts(wasm_frame_ptr(), wasm_frame_length) };
    let wasm_frame_output =
        std::str::from_utf8(wasm_frame_bytes).expect("WASM frame output must be valid UTF-8");

    assert_eq!(
        native_frame_output, wasm_frame_output,
        "native (.exe) and WASM (web) renderers must produce identical frames"
    );
}

#[test]
fn arrow_screen_angle_tracks_climb_apex_and_descent() {
    let grid_config = GridConfig::default();
    let climbing_arrow = Arrow {
        pos: Vec3::new(4.0, 0.0, 1.5),
        vel: Vec3::new(18.0, 0.0, 12.0),
    };
    let apex_arrow = Arrow {
        pos: Vec3::new(8.0, 0.0, 3.0),
        vel: Vec3::new(18.0, 0.0, 0.0),
    };
    let falling_arrow = Arrow {
        pos: Vec3::new(12.0, 0.0, 2.0),
        vel: Vec3::new(18.0, 0.0, -12.0),
    };

    let climbing_angle = arrow_screen_angle(&climbing_arrow, &grid_config);
    let apex_angle = arrow_screen_angle(&apex_arrow, &grid_config);
    let falling_angle = arrow_screen_angle(&falling_arrow, &grid_config);

    // On screen, y grows downward: climbing is negative angle, falling is positive angle.
    assert!(climbing_angle < apex_angle);
    assert!(falling_angle > apex_angle);
}

#[test]
fn hold_stamina_drains_faster_at_high_power_and_auto_releases_at_zero() {
    let mut level_config = LevelConfig::level_1();
    level_config.max_hold_seconds = 2.0;

    let mut game_state = GameState::new(level_config);
    assert!((game_state.hold_stamina - 1.0).abs() < 1e-4);

    game_state.start_charge();
    game_state.power = 0.2;
    game_state.tick(0.5);
    let stamina_after_low_power_hold = game_state.hold_stamina;
    assert!(stamina_after_low_power_hold < 1.0);

    game_state.reset();
    game_state.start_charge();
    game_state.power = 1.0;
    game_state.tick(0.5);
    let stamina_after_high_power_hold = game_state.hold_stamina;
    assert!(
        stamina_after_high_power_hold < stamina_after_low_power_hold,
        "higher draw power should drain hold stamina faster"
    );

    // Continue holding until stamina runs out -> bow must auto-release
    for _ in 0..40 {
        game_state.tick(0.1);
    }
    assert!(game_state.arrows_left < level_config.max_arrows);
    assert!(!game_state.charging);
}

#[test]
fn target_hit_records_stuck_arrow_position_and_impact_angle() {
    let mut level_config = LevelConfig::level_1();
    level_config.wind = WindConfig {
        base_x: 0.0,
        base_y: 0.0,
        amplitude_x: 0.0,
        amplitude_y: 0.0,
        pattern: WindPattern::Sine { frequency: 1.0 },
    };
    let mut game_state = GameState::new(level_config);
    let (target_column, target_row) = project_iso(level_config.target.pos, &level_config.grid);
    game_state.aim_from_cursor(target_column as u16, target_row as u16);
    game_state.start_charge();
    game_state.power = 0.75;
    game_state.release_fire();

    for _ in 0..80 {
        game_state.tick(0.035);
    }

    assert_eq!(game_state.stuck_arrows.len(), 1);
    let stuck_arrow = game_state.stuck_arrows[0];
    assert!((stuck_arrow.pos.x - level_config.target.pos.x).abs() < 1e-4);
    assert!(stuck_arrow.angle.is_finite());
}

#[test]
fn start_menu_blocks_charging_and_renders_title_card() {
    let mut game_state = GameState::new(LevelConfig::level_1());
    game_state.screen = AppScreen::StartMenu;

    game_state.start_charge();
    assert!(!game_state.charging);

    let mut frame_output = String::new();
    render_frame(&game_state, &mut frame_output);
    assert!(frame_output.contains('\u{2588}'), "start menu should render block-pixel title");
    assert!(frame_output.contains('\u{25b8}'), "start menu should render rust pointer");
    assert!(frame_output.contains("START"));
    assert!(frame_output.contains("SETTINGS"));
    assert!(!frame_output.contains("[ START ]"));

    game_state.menu_next();
    assert_eq!(game_state.menu_index, 1);
    game_state.menu_prev();
    assert_eq!(game_state.menu_index, 0);
    game_state.menu_prev();
    assert_eq!(game_state.menu_index, 2);

    game_state.screen = AppScreen::Settings;
    game_state.menu_index = 0;
    let mut settings_output = String::new();
    render_frame(&game_state, &mut settings_output);
    assert!(settings_output.contains("SETTINGS"));
    assert!(settings_output.contains("AIM ARC"));
}

#[test]
fn round_timer_counts_down_from_fifteen_and_ends_round_at_zero() {
    let level_config = LevelConfig::level_1();
    assert!((level_config.round_duration_seconds - 15.0).abs() < 1e-4);

    let mut game_state = GameState::new(level_config);
    assert!((game_state.round_time_remaining - 15.0).abs() < 1e-4);

    // Timer must pause on StartMenu
    game_state.screen = AppScreen::StartMenu;
    game_state.tick(5.0);
    assert!((game_state.round_time_remaining - 15.0).abs() < 1e-4);

    // Timer counts down during Playing and ends the round at 0
    game_state.screen = AppScreen::Playing;
    game_state.tick(5.0);
    assert!((game_state.round_time_remaining - 10.0).abs() < 1e-3);
    assert!(!game_state.round_over);

    game_state.tick(12.0);
    assert!(game_state.round_time_remaining.abs() < 1e-4);
    assert!(game_state.round_over);

    // Reset restores full timer
    game_state.reset();
    assert!((game_state.round_time_remaining - 15.0).abs() < 1e-4);
}

#[test]
fn level_select_lists_level_1_and_loads_config_into_playing() {
    let levels = available_levels();
    assert_eq!(levels.len(), 6);
    assert_eq!(levels[0].label, "LEVEL 1");
    assert_eq!(levels[1].label, "LEVEL 2");
    assert_eq!(levels[2].label, "LEVEL 3");
    assert_eq!(levels[3].label, "LEVEL 4");
    assert_eq!(levels[4].label, "LEVEL 5");
    assert_eq!(levels[5].label, "LEVEL 6");
    assert_eq!(level_by_index(0), Some(levels[0].config));
    assert_eq!(level_by_index(1), Some(levels[1].config));
    assert_eq!(level_by_index(2), Some(levels[2].config));
    assert_eq!(level_by_index(3), Some(levels[3].config));
    assert_eq!(level_by_index(4), Some(levels[4].config));
    assert_eq!(level_by_index(5), Some(levels[5].config));
    assert_eq!(level_by_index(99), None);

    let mut game_state = GameState::new(levels[0].config);
    game_state.screen = AppScreen::LevelSelect;
    game_state.menu_index = 0;

    // Must block charging and pause timer on LevelSelect
    game_state.start_charge();
    assert!(!game_state.charging);
    game_state.tick(3.0);
    assert!((game_state.round_time_remaining - levels[0].config.round_duration_seconds).abs() < 1e-4);

    let mut frame_output = String::new();
    render_frame(&game_state, &mut frame_output);
    assert!(frame_output.contains("SELECT LEVEL"));
    for number in 1..=6 {
        assert!(
            frame_output.contains(&format!("{number}")),
            "level select should show tile number {number}"
        );
    }
    assert!(
        !frame_output.contains("LEVEL 1"),
        "level select tiles should be number-only (no LEVEL N labels)"
    );
    assert!(frame_output.contains("BACK"));
    assert!(!frame_output.contains("[ LEVEL 1 ]"));

    // Navigation cycles between Level 1 (0)..Level 6 (5) and Back (6)
    game_state.menu_next();
    assert_eq!(game_state.menu_index, 1);
    game_state.menu_next();
    assert_eq!(game_state.menu_index, 2);
    game_state.menu_next();
    assert_eq!(game_state.menu_index, 3);
    game_state.menu_next();
    assert_eq!(game_state.menu_index, 4);
    game_state.menu_next();
    assert_eq!(game_state.menu_index, 5);
    game_state.menu_next();
    assert_eq!(game_state.menu_index, 6);
    game_state.menu_next();
    assert_eq!(game_state.menu_index, 0);

    // Loading Level 1 transitions to Playing with fresh state
    game_state.load_level(levels[0].config);
    assert_eq!(game_state.screen, AppScreen::Playing);
    assert_eq!(game_state.arrows_left, levels[0].config.max_arrows);
    assert!((game_state.round_time_remaining - 15.0).abs() < 1e-4);
    assert!((game_state.config.max_hold_seconds - 3.0).abs() < 1e-4);

    // WASM loader switches to Playing with Level 1 and Level 2
    wasm_init();
    wasm_load_level(0);
    assert_eq!(wasm_is_round_over(), 0);
    wasm_load_level(1);
    assert_eq!(wasm_is_round_over(), 0);
}

#[test]
fn desktop_menus_match_web_design_and_expose_consistent_hit_rects() {
    let grid = GridConfig::default();
    let mut game_state = GameState::new(LevelConfig::level_1());
    let web_index_html =
        std::fs::read_to_string("web/index.html").expect("web/index.html must exist");

    // Start menu renders identically in .exe and WASM (single source of truth)
    game_state.screen = AppScreen::StartMenu;
    game_state.menu_index = 0;
    let mut start_frame = String::new();
    render_frame(&game_state, &mut start_frame);
    for expected in ["2.5D ARCHERY RANGE", "START", "SETTINGS", "QUIT"] {
        assert!(start_frame.contains(expected), "start menu missing {expected}");
    }
    assert!(!web_index_html.contains("id=\"start-screen\""));
    assert!(!web_index_html.contains("id=\"level-select-screen\""));
    assert!(!web_index_html.contains("id=\"pause-backdrop\""));
    assert!(!web_index_html.contains("id=\"round-over-backdrop\""));
    assert!(!web_index_html.contains("#7da868"));
    let start_rects = start_menu_button_rects(&grid);
    assert_eq!(start_rects[0].left, start_rects[1].left);
    assert!(start_rects[0].bottom >= start_rects[0].top + 2, "start buttons should be boxed (>=3 rows)");
    assert!(start_rects[0].bottom + 1 < start_rects[1].top, "start buttons need blank gap row");
    assert!(start_rects[1].bottom + 1 < start_rects[2].top, "start buttons need blank gap row");

    // Level select renders number-only 2x3 tiles + top-left BACK button from Rust
    game_state.screen = AppScreen::LevelSelect;
    game_state.menu_index = 0;
    let mut level_frame = String::new();
    render_frame(&game_state, &mut level_frame);
    for expected in ["SELECT LEVEL", "1", "2", "3", "4", "5", "6", "BACK"] {
        assert!(level_frame.contains(expected), "level select missing {expected}");
    }
    assert!(!level_frame.contains("LEVEL 1"));
    assert!(level_frame.contains('\u{250c}'), "level select should render boxed tiles");
    let level_rects = level_select_button_rects(&grid);
    assert_eq!(level_rects.len(), available_levels().len() + 1);
    // Row 1: tiles 0, 1, 2 share top row and stay spaced horizontally
    assert_eq!(level_rects[0].top, level_rects[1].top);
    assert_eq!(level_rects[1].top, level_rects[2].top);
    assert!(level_rects[0].right + 1 < level_rects[1].left);
    assert!(level_rects[1].right + 1 < level_rects[2].left);
    // Row 2: tiles 3, 4, 5 sit cleanly below row 1
    assert_eq!(level_rects[3].top, level_rects[4].top);
    assert_eq!(level_rects[4].top, level_rects[5].top);
    assert!(level_rects[0].bottom + 1 < level_rects[3].top);
    assert!(level_rects[0].bottom >= level_rects[0].top + 4, "level tiles should be tall (>=5 rows)");
    // Back button (last index) sits at top-left away from bottom hint line
    let back_rect = level_rects[available_levels().len()];
    assert!(back_rect.left < 10 && back_rect.top < 5);

    // Settings matches web borderless panel aesthetic (header, boxed toggle, boxed DONE item)
    game_state.screen = AppScreen::Settings;
    game_state.menu_index = 0;
    let mut settings_frame = String::new();
    render_frame(&game_state, &mut settings_frame);
    for expected in ["SETTINGS", "AIM ARC", "ON", "DONE"] {
        assert!(settings_frame.contains(expected), "settings missing {expected}");
    }
    let settings_rects = settings_button_rects(&grid);
    assert!(settings_rects[0].bottom >= settings_rects[0].top + 2);
    assert!(settings_rects[0].bottom + 1 < settings_rects[1].top);
}

#[test]
fn level_2_floating_target_moves_at_constant_speed_within_bounds() {
    let level_2_config = LevelConfig::level_2();
    assert_eq!(level_2_config.target.sprite, TargetSprite::Floating);
    let (amplitude_y, amplitude_z) = match level_2_config.target.motion {
        TargetMotion::FloatingPatrol {
            amplitude_y,
            amplitude_z,
            ..
        } => (amplitude_y, amplitude_z),
        TargetMotion::Static => panic!("Level 2 target must use FloatingPatrol"),
    };

    let position_t0 = target_position_at(&level_2_config.target, 0.0);
    let position_t1 = target_position_at(&level_2_config.target, 0.25);
    let position_t2 = target_position_at(&level_2_config.target, 0.50);

    let step_1_distance_z = (position_t1.z - position_t0.z).abs();
    let step_2_distance_z = (position_t2.z - position_t1.z).abs();
    assert!(step_1_distance_z > 0.05);
    assert!(
        (step_1_distance_z - step_2_distance_z).abs() < 1e-3,
        "floating target vertical speed must be constant between reversals"
    );

    // Bounds check across multiple patrol cycles
    for step_index in 0..100 {
        let sampled_position =
            target_position_at(&level_2_config.target, step_index as f32 * 0.1);
        assert!((sampled_position.x - level_2_config.target.pos.x).abs() < 1e-4);
        assert!((sampled_position.y - level_2_config.target.pos.y).abs() <= amplitude_y + 1e-3);
        assert!((sampled_position.z - level_2_config.target.pos.z).abs() <= amplitude_z + 1e-3);
    }

    // Level 2 renders cleanly without Sixel sequences
    let game_state = GameState::new(level_2_config);
    let mut frame_output = String::new();
    render_frame(&game_state, &mut frame_output);
    assert!(!frame_output.contains("\x1bP"));
}

#[test]
fn native_and_wasm_match_one_to_one_on_both_levels_and_clock() {
    for (level_index, level_entry) in available_levels().iter().enumerate() {
        let mut native_state = GameState::new(level_entry.config);
        native_state.screen = AppScreen::Playing;
        for _ in 0..35 {
            native_state.tick(0.1);
        }

        let mut native_frame = String::new();
        render_frame(&native_state, &mut native_frame);

        wasm_init();
        wasm_load_level(level_index as u32);
        wasm_tick(0.1);
        for _ in 0..34 {
            wasm_tick(0.1);
        }

        let wasm_len = wasm_render_frame();
        let wasm_bytes = unsafe { std::slice::from_raw_parts(wasm_frame_ptr(), wasm_len) };
        let wasm_frame =
            std::str::from_utf8(wasm_bytes).expect("WASM frame output must be valid UTF-8");

        assert_eq!(
            native_frame, wasm_frame,
            "native and WASM frames diverged on {}",
            level_entry.label
        );
    }
}

#[test]
fn web_bundle_matches_levels_and_avoids_stale_cache_first_sw() {
    let service_worker_source =
        std::fs::read_to_string("web/sw.js").expect("web/sw.js must exist");
    let fetch_handler = service_worker_source
        .split("addEventListener(\"fetch\"")
        .nth(1)
        .expect("web/sw.js must define a fetch listener");
    let fetch_pos = fetch_handler
        .find("fetch(")
        .expect("web/sw.js fetch handler must call fetch()");
    let cache_match_pos = fetch_handler
        .find("caches.match(")
        .expect("web/sw.js fetch handler must fall back to caches.match() offline");
    assert!(
        fetch_pos < cache_match_pos,
        "web/sw.js must be network-first so web updates reach users immediately"
    );

    let web_index_html =
        std::fs::read_to_string("web/index.html").expect("web/index.html must exist");
    for expected in [
        "exports.wasm_menu_click",
        "exports.wasm_menu_hover",
        "exports.wasm_menu_select",
        "exports.wasm_screen",
    ] {
        assert!(
            web_index_html.contains(expected),
            "web/index.html missing WASM menu bridge {expected}"
        );
    }

    let wasm_bytes =
        std::fs::read("web/the_hunter.wasm").expect("web/the_hunter.wasm must exist");
    assert!(
        wasm_bytes.starts_with(b"\0asm"),
        "web/the_hunter.wasm must be a valid WebAssembly binary"
    );
    let wasm_load_level_export = b"wasm_load_level";
    assert!(
        wasm_bytes
            .windows(wasm_load_level_export.len())
            .any(|window| window == wasm_load_level_export),
        "web/the_hunter.wasm must export wasm_load_level"
    );
}

#[test]
fn pause_and_round_over_menus_support_next_level_restart_main_menu_and_quit() {
    let grid = GridConfig::default();
    let mut game_state = GameState::new(LevelConfig::level_1());
    assert!(game_state.load_level_index(0));
    assert_eq!(game_state.next_level_index(), Some(1));

    // Pause freezes round timer and blocks charging
    let time_before_pause = game_state.round_time_remaining;
    game_state.pause();
    assert_eq!(game_state.screen, AppScreen::Paused);
    game_state.start_charge();
    assert!(!game_state.charging);
    game_state.tick(3.0);
    assert!((game_state.round_time_remaining - time_before_pause).abs() < 1e-4);

    let mut pause_frame = String::new();
    render_frame(&game_state, &mut pause_frame);
    for expected in ["PAUSED", "RESUME", "RESTART", "MAIN MENU", "QUIT"] {
        assert!(pause_frame.contains(expected), "pause menu missing {expected}");
    }
    assert!(!pause_frame.contains("[ RESUME ]"));
    let pause_rects = pause_menu_button_rects(&grid);
    assert!(pause_rects[0].bottom >= pause_rects[0].top + 2);
    assert!(pause_rects[0].bottom + 1 < pause_rects[1].top);
    assert!(pause_rects[1].bottom + 1 < pause_rects[2].top);
    assert!(pause_rects[2].bottom + 1 < pause_rects[3].top);

    game_state.resume();
    assert_eq!(game_state.screen, AppScreen::Playing);

    // Round Over on Level 1 shows NEXT LEVEL
    game_state.round_over = true;
    game_state.menu_index = 0;
    let mut level_1_over_frame = String::new();
    render_frame(&game_state, &mut level_1_over_frame);
    for expected in ["ROUND OVER", "NEXT LEVEL", "RESTART", "MAIN MENU", "QUIT"] {
        assert!(
            level_1_over_frame.contains(expected),
            "level 1 round-over missing {expected}"
        );
    }
    assert_eq!(round_over_button_rects(&grid, true).len(), 4);

    // Round Over on Level 6 (last level) omits NEXT LEVEL
    assert!(game_state.load_level_index(5));
    assert_eq!(game_state.next_level_index(), None);
    game_state.round_over = true;
    game_state.menu_index = 0;
    let mut level_4_over_frame = String::new();
    render_frame(&game_state, &mut level_4_over_frame);
    assert!(!level_4_over_frame.contains("NEXT LEVEL"));
    for expected in ["ROUND OVER", "RESTART", "MAIN MENU", "QUIT"] {
        assert!(
            level_4_over_frame.contains(expected),
            "level 4 round-over missing {expected}"
        );
    }
    assert_eq!(round_over_button_rects(&grid, false).len(), 3);

    // Web UI delegates StartMenu, LevelSelect, Pause & Round Over straight to Rust WASM (1:1 parity)
    let web_index_html =
        std::fs::read_to_string("web/index.html").expect("web/index.html must exist");
    assert!(!web_index_html.contains("class=\"modal-btn primary\""));
    assert!(!web_index_html.contains("id=\"pause-backdrop\""));
    assert!(!web_index_html.contains("id=\"round-over-backdrop\""));

    // WASM renderer must match .exe StartMenu, LevelSelect & Round Over byte-for-byte
    wasm_init();
    let wasm_start_len = wasm_render_frame();
    let wasm_start_bytes = unsafe { std::slice::from_raw_parts(wasm_frame_ptr(), wasm_start_len) };
    let wasm_start_frame =
        std::str::from_utf8(wasm_start_bytes).expect("WASM start frame must be valid UTF-8");
    let mut native_start = GameState::new(LevelConfig::level_1());
    native_start.screen = AppScreen::StartMenu;
    let mut native_start_frame = String::new();
    render_frame(&native_start, &mut native_start_frame);
    assert_eq!(wasm_start_frame, native_start_frame, "StartMenu must be 1:1 between .exe and WASM");

    wasm_load_level(0);
    for _ in 0..160 {
        wasm_tick(0.1);
    }
    assert_eq!(wasm_is_round_over(), 1);
    let wasm_len = wasm_render_frame();
    let wasm_bytes = unsafe { std::slice::from_raw_parts(wasm_frame_ptr(), wasm_len) };
    let wasm_frame =
        std::str::from_utf8(wasm_bytes).expect("WASM frame output must be valid UTF-8");
    assert!(
        wasm_frame.contains("ROUND OVER"),
        "WASM canvas frame must render the exact .exe ROUND OVER menu"
    );
}

#[test]
fn level_3_uses_two_poles_eight_arrows_twenty_five_seconds_and_spawns_every_3s() {
    let level_3 = LevelConfig::level_3();
    assert_eq!(level_3.mode, LevelMode::SeagullPoles);
    assert_eq!(level_3.max_arrows, 8);
    assert!((level_3.round_duration_seconds - 25.0).abs() < 1e-4);

    let mut game_state = GameState::new(level_3);
    game_state.load_level_index(2);
    assert_eq!(game_state.poles.len(), 2);
    assert!(game_state.poles[0].is_empty);
    assert!(game_state.poles[1].is_empty);

    // First spawn triggers promptly; second spawns 3s later
    for _ in 0..10 {
        game_state.tick(0.1);
    }
    assert_eq!(game_state.seagulls.len(), 1);
    for _ in 0..30 {
        game_state.tick(0.1);
    }
    assert!(game_state.seagulls.len() >= 2);
    // Both poles should now be reserved/occupied (no double-booking)
    assert!(!game_state.poles[0].is_empty);
    assert!(!game_state.poles[1].is_empty);

    // Third seagull spawns while both poles are occupied -> enters Waiting phase
    for _ in 0..30 {
        game_state.tick(0.1);
    }
    assert!(game_state
        .seagulls
        .iter()
        .any(|seagull| matches!(seagull.phase, SeagullPhase::Waiting { .. } | SeagullPhase::FlyingAway)));
}

#[test]
fn seagull_hit_scoring_and_ground_vanish_free_pole_immediately() {
    // Flying head = 15, flying body = 10
    let flying_seagull = Seagull {
        pos: Vec3::new(10.0, 0.0, 3.0),
        vel: Vec3::new(2.0, 0.0, 0.0),
        facing_right: true,
        travel_direction: 1.0,
        anim_time: 0.0,
        phase: SeagullPhase::FlyingAway,
    };
    assert_eq!(
        score_seagull_hit(
            Vec3::new(9.0, 0.0, 3.25),
            Vec3::new(11.0, 0.0, 3.25),
            &flying_seagull
        ),
        Some(15)
    );
    assert_eq!(
        score_seagull_hit(
            Vec3::new(9.0, 0.0, 2.95),
            Vec3::new(11.0, 0.0, 2.95),
            &flying_seagull
        ),
        Some(10)
    );

    // Sitting head = 10, sitting body = 5
    let perched_seagull = Seagull {
        pos: Vec3::new(12.5, -0.6, 2.6),
        vel: Vec3::new(0.0, 0.0, 0.0),
        facing_right: true,
        travel_direction: 1.0,
        anim_time: 0.0,
        phase: SeagullPhase::Perched {
            pole_index: 0,
            timer: 0.5,
        },
    };
    assert_eq!(
        score_seagull_hit(
            Vec3::new(11.5, -0.6, 3.0),
            Vec3::new(13.5, -0.6, 3.0),
            &perched_seagull
        ),
        Some(10)
    );
    assert_eq!(
        score_seagull_hit(
            Vec3::new(11.5, -0.6, 2.6),
            Vec3::new(13.5, -0.6, 2.6),
            &perched_seagull
        ),
        Some(5)
    );

    // Shooting perched seagull frees pole immediately, falls to ground, then vanishes
    let mut game_state = GameState::new(LevelConfig::level_3());
    game_state.load_level_index(2);
    game_state.poles[0].is_empty = false;
    game_state.seagulls.push(perched_seagull);
    game_state.arrow = Some(Arrow {
        pos: Vec3::new(12.0, -0.6, 2.6),
        vel: Vec3::new(20.0, 0.0, 0.0),
    });
    game_state.tick(0.05);
    assert!(game_state.poles[0].is_empty, "pole must free immediately when hit");
    assert_eq!(game_state.score, 5);
    assert!(matches!(game_state.seagulls[0].phase, SeagullPhase::Falling));

    // Must not vanish before hitting ground
    for _ in 0..3 {
        game_state.tick(0.05);
    }
    assert!(matches!(game_state.seagulls[0].phase, SeagullPhase::Falling));

    // After hitting ground, enters Vanishing then gets removed
    for _ in 0..25 {
        game_state.tick(0.05);
    }
    assert!(
        game_state.seagulls.is_empty()
            || matches!(game_state.seagulls[0].phase, SeagullPhase::Vanishing { .. })
    );
    for _ in 0..30 {
        game_state.tick(0.05);
    }
    assert!(
        !game_state
            .seagulls
            .iter()
            .any(|seagull| matches!(seagull.phase, SeagullPhase::Falling | SeagullPhase::Vanishing { .. })),
        "shot seagull must finish vanishing after hitting ground"
    );
}

#[test]
fn level_3_cursor_aim_stays_on_seagull_plane_and_arc_renders_in_front() {
    let mut game_state = GameState::new(LevelConfig::level_3());
    game_state.load_level_index(2);

    // Both poles sit on the same y=0.0 plane as the archer and flying seagulls
    for pole in &game_state.poles {
        assert!(pole.base_pos.y.abs() < 1e-4, "pole must lie on y=0.0 aim plane");
    }

    // Aiming at Pole 0 keeps yaw=0.0 so arrow never misses sideways in depth
    let pole_0_perch = game_state.poles[0].perch_pos();
    let (pole_col, pole_row) = project_iso(pole_0_perch, &game_state.config.grid);
    game_state.aim_from_cursor(pole_col as u16, pole_row as u16);
    assert!(
        game_state.yaw.abs() < 1e-4,
        "Level 3 cursor aim must stay on the y=0.0 plane"
    );

    let mut frame_output = String::new();
    render_frame(&game_state, &mut frame_output);
    assert!(
        frame_output.contains('\u{00b7}'),
        "Level 3 aim arc must draw on the overlay layer so poles never hide it"
    );
}

#[test]
fn level_3_seagulls_alternate_both_directions_and_pick_nearest_pole() {
    let mut game_state = GameState::new(LevelConfig::level_3());
    game_state.load_level_index(2);

    let mut saw_left_to_right = false;
    let mut saw_right_to_left = false;
    for _ in 0..8 {
        game_state.poles[0].is_empty = true;
        game_state.poles[1].is_empty = true;
        game_state.seagulls.clear();
        game_state.time += 1.37;
        game_state.seagull_spawn_timer = 0.0;
        game_state.tick(0.05);

        let spawned = game_state.seagulls.last().expect("seagull should spawn");
        if spawned.travel_direction > 0.0 {
            saw_left_to_right = true;
            assert!(spawned.facing_right);
            assert!(spawned.pos.x < 0.0, "left->right spawns off-screen left");
            assert_eq!(
                spawned.reserved_pole(),
                Some(0),
                "left->right should pick nearest pole (pole 0)"
            );
        } else {
            saw_right_to_left = true;
            assert!(!spawned.facing_right);
            assert!(spawned.pos.x > 18.0, "right->left spawns off-screen right");
            assert_eq!(
                spawned.reserved_pole(),
                Some(1),
                "right->left should pick nearest pole (pole 1)"
            );
        }
    }

    assert!(saw_left_to_right && saw_right_to_left, "spawns must mix both directions");
}

#[test]
fn memory_index_links_resolve_to_existing_files() {
    let readme = std::fs::read_to_string("architecture/memory/README.md")
        .expect("architecture/memory/README.md must exist");
    let mut checked_count = 0usize;
    for line in readme.lines() {
        if let Some(start) = line.find("](") {
            if let Some(end) = line[start + 2..].find(')') {
                let target = &line[start + 2..start + 2 + end];
                if target.ends_with(".md") {
                    let full_path = format!("architecture/memory/{target}");
                    assert!(
                        std::path::Path::new(&full_path).is_file(),
                        "broken memory index link: {full_path}"
                    );
                    checked_count += 1;
                }
            }
        }
    }
    assert!(checked_count >= 5, "memory index should link topic files");
}

#[test]
fn release_fire_blocks_when_paused_menu_or_round_over() {
    let mut game_state = GameState::new(LevelConfig::level_1());
    game_state.charging = true;
    game_state.power = 0.7;

    game_state.screen = AppScreen::Paused;
    game_state.release_fire();
    assert!(game_state.arrow.is_none());
    assert_eq!(game_state.arrows_left, 5);

    game_state.screen = AppScreen::StartMenu;
    game_state.release_fire();
    assert!(game_state.arrow.is_none());
    assert_eq!(game_state.arrows_left, 5);

    game_state.screen = AppScreen::Playing;
    game_state.round_over = true;
    game_state.release_fire();
    assert!(game_state.arrow.is_none());
    assert_eq!(game_state.arrows_left, 5);
}

#[test]
fn level_3_preview_trajectory_reaches_seagulls_past_18m() {
    let mut game_state = GameState::new(LevelConfig::level_3());
    game_state.load_level_index(2);
    game_state.yaw = 0.0;
    game_state.pitch = 0.25;
    game_state.power = 0.9;
    game_state.charging = true;
    game_state.seagulls.push(Seagull {
        pos: Vec3::new(20.0, 0.0, 3.0),
        vel: Vec3::new(-5.4, 0.0, 0.0),
        facing_right: false,
        travel_direction: -1.0,
        anim_time: 0.0,
        phase: SeagullPhase::Approaching { pole_index: 1 },
    });
    let (arc_points, _, _) = game_state.preview_trajectory_with_hit(60);
    let max_x = arc_points
        .iter()
        .map(|point| point.x)
        .fold(0.0_f32, f32::max);
    assert!(
        max_x > 18.5,
        "Level 3 preview arc should extend past 18m (got {max_x})"
    );
}

#[test]
fn tiny_grid_modals_render_without_underflow_panic() {
    let mut config = LevelConfig::level_1();
    config.grid.width = 40;
    config.grid.height = 10;
    let mut game_state = GameState::new(config);
    let mut frame_output = String::new();

    game_state.screen = AppScreen::StartMenu;
    render_frame(&game_state, &mut frame_output);
    game_state.screen = AppScreen::LevelSelect;
    render_frame(&game_state, &mut frame_output);
    game_state.screen = AppScreen::Paused;
    render_frame(&game_state, &mut frame_output);
    game_state.screen = AppScreen::Settings;
    render_frame(&game_state, &mut frame_output);
    game_state.screen = AppScreen::Playing;
    game_state.round_over = true;
    render_frame(&game_state, &mut frame_output);
    assert!(!frame_output.is_empty());
}

#[test]
fn web_spacebar_and_settings_modal_guards_are_wired() {
    let html = std::fs::read_to_string("web/index.html").expect("web/index.html must exist");
    assert!(
        html.contains("exports.wasm_start_charge()"),
        "web Spacebar should call wasm_start_charge() without overwriting aim"
    );
    assert!(
        html.contains("if (wasPlaying)"),
        "web animation loop must freeze ticks while menu, Settings, or Move Mode is open"
    );
    assert!(
        html.contains("if (isSettingsOpen || isMoveModeActive)"),
        "web keydown must guard Settings/Move Mode so Esc/WASD do not leak to gameplay"
    );
}

#[test]
fn level_4_knight_spawns_up_to_five_with_twelve_arrows_and_forty_seconds() {
    let level_4 = LevelConfig::level_4();
    assert_eq!(level_4.max_arrows, 12);
    assert_eq!(level_4.knight.max_knights, 5);
    assert!((level_4.round_duration_seconds - 40.0).abs() < 1e-4);
    assert!((level_4.knight.respawn_interval_seconds - 2.0).abs() < 1e-4);
    assert!((level_4.knight.spawn_x - 23.5).abs() < 1e-4);
    assert!((level_4.knight.strike_distance_x - 5.4).abs() < 1e-4);

    let mut game_state = GameState::new(level_4);
    game_state.load_level_index(3);
    assert_eq!(game_state.config.mode, LevelMode::KnightSiege);
    assert_eq!(game_state.arrows_left, 12);
    assert!(!game_state.has_unlimited_arrows());
    assert!((game_state.config.round_duration_seconds - 40.0).abs() < 1e-4);

    let mut initial_frame = String::new();
    render_frame(&game_state, &mut initial_frame);
    assert!(
        initial_frame.contains("ARROWS:12/12"),
        "expected Level 4 HUD to display ARROWS:12/12"
    );

    // Firing decrements arrow count
    game_state.start_charge();
    assert!(game_state.charging);
    game_state.power = 0.8;
    game_state.release_fire();
    assert!(game_state.arrow.is_some());
    assert_eq!(game_state.arrows_left, 11);
    assert!(!game_state.round_over);

    // Spawns exactly one knight from the right
    game_state.arrow = None;
    for _ in 0..10 {
        game_state.tick(0.1);
    }
    let knight = game_state.knight.expect("first knight should spawn");
    assert!(knight.helmet_on);
    assert!(knight.pos.x > 22.0, "knight must walk in from off-screen right (got {})", knight.pos.x);

    // When all 5 knights have spawned and been cleared, the round ends
    game_state.knight = None;
    game_state.knight_spawn_count = 5;
    game_state.knight_spawn_timer = 0.0;
    game_state.tick(0.1);
    assert!(game_state.knight.is_none());
    assert!(game_state.round_over);

    // When the final arrow misses and lands, the round ends and further charging is blocked
    game_state.load_level_index(3);
    game_state.arrows_left = 1;
    game_state.pitch = -0.15;
    game_state.start_charge();
    game_state.power = 0.3;
    game_state.release_fire();
    assert_eq!(game_state.arrows_left, 0);
    for _ in 0..40 {
        if game_state.arrow.is_none() {
            break;
        }
        game_state.tick(0.05);
    }
    assert!(game_state.arrow.is_none());
    assert!(game_state.round_over);
    assert!(!game_state.has_arrow_available());
    game_state.start_charge();
    assert!(!game_state.charging);
}

#[test]
fn level_4_knight_shield_and_foot_bounce_and_stagger() {
    let level_4 = LevelConfig::level_4();
    assert!((level_4.knight.respawn_interval_seconds - 2.0).abs() < 1e-4);
    assert!((level_4.knight.spawn_x - 23.5).abs() < 1e-4);
    assert!((level_4.knight.strike_distance_x - 5.4).abs() < 1e-4);

    let mut game_state = GameState::new(level_4);
    game_state.load_level_index(3);
    game_state.knight = Some(Knight {
        pos: Vec3::new(12.0, 0.0, 0.0),
        helmet_on: true,
        hair_variant: KnightHairVariant::Bald,
        guard_active: false,
        guard_timer: 0.0,
        anim_time: 0.0,
        phase: KnightPhase::Walking,
        is_golden: false,
    });

    // Shield/body hit bounces arrow & staggers for 1.0s without removing helmet
    game_state.arrow = Some(Arrow {
        pos: Vec3::new(11.0, 0.0, 3.0),
        vel: Vec3::new(25.0, 0.0, 0.0),
    });
    game_state.tick(0.05);
    let knight = game_state.knight.expect("knight must survive shield hit");
    assert!(knight.helmet_on);
    assert!(matches!(knight.phase, KnightPhase::Staggered { .. }));
    assert!(game_state.arrow_bouncing);
    assert!(game_state.arrow.expect("bouncing arrow stays visible").vel.x < 0.0);

    // Foot hit also bounces arrow & staggers without killing
    game_state.arrow_bouncing = false;
    game_state.arrow = Some(Arrow {
        pos: Vec3::new(11.0, 0.0, 0.5),
        vel: Vec3::new(25.0, 0.0, 0.0),
    });
    game_state.tick(0.05);
    let knight = game_state.knight.expect("knight must survive foot hit");
    assert!(knight.helmet_on);
    assert!(matches!(knight.phase, KnightPhase::Staggered { .. }));
    assert!(game_state.arrow_bouncing);
}

#[test]
fn level_4_headshots_pop_helmet_then_kill_and_respawn_after_delay() {
    let level_4 = LevelConfig::level_4();
    assert!((level_4.knight.respawn_interval_seconds - 2.0).abs() < 1e-4);
    assert!((level_4.knight.spawn_x - 23.5).abs() < 1e-4);
    assert!((level_4.knight.strike_distance_x - 5.4).abs() < 1e-4);

    let mut game_state = GameState::new(level_4);
    game_state.load_level_index(3);
    game_state.knight = Some(Knight {
        pos: Vec3::new(12.0, 0.0, 0.0),
        helmet_on: true,
        hair_variant: KnightHairVariant::ShortHair,
        guard_active: false,
        guard_timer: 0.0,
        anim_time: 0.0,
        phase: KnightPhase::Walking,
        is_golden: false,
    });

    // First headshot (max power) pops helmet & spawns falling helmet animation, knight staggers
    game_state.arrow = Some(Arrow {
        pos: Vec3::new(11.0, 0.0, 5.4),
        vel: Vec3::new(25.0, 0.0, 0.0),
    });
    game_state.arrow_launched_at_max_power = true;
    game_state.tick(0.05);
    let knight = game_state.knight.expect("knight survives first headshot");
    assert!(!knight.helmet_on);
    assert!(game_state.falling_helmet.is_some());
    assert!(matches!(knight.phase, KnightPhase::Staggered { .. }));
    assert_eq!(game_state.score, 10);

    // Second headshot (any power) kills bare-headed knight (enters Vanishing) and sets 2.0s respawn timer
    game_state.arrow = Some(Arrow {
        pos: Vec3::new(11.0, 0.0, 5.4),
        vel: Vec3::new(25.0, 0.0, 0.0),
    });
    game_state.arrow_launched_at_max_power = false;
    game_state.tick(0.05);
    let knight = game_state.knight.expect("knight should briefly vanish");
    assert!(matches!(knight.phase, KnightPhase::Vanishing { .. }));
    assert_eq!(game_state.score, 35);
    assert!((game_state.knight_spawn_timer - 2.0).abs() < 0.05);

    // Finish vanish (~1.55s); new knight should still be waiting briefly
    for _ in 0..32 {
        game_state.tick(0.05);
    }
    assert!(game_state.knight.is_none(), "knight should wait 2.0s after vanish");

    // After the 2.0s delay, the next knight spawns
    for _ in 0..45 {
        game_state.tick(0.05);
    }
    let next_knight = game_state.knight.expect("next knight must spawn after 2.0s delay");
    assert!(next_knight.helmet_on);
}

#[test]
fn level_4_knight_strikes_archer_and_ends_game() {
    let level_4 = LevelConfig::level_4();
    assert!((level_4.knight.respawn_interval_seconds - 2.0).abs() < 1e-4);
    assert!((level_4.knight.spawn_x - 23.5).abs() < 1e-4);
    assert!((level_4.knight.strike_distance_x - 5.4).abs() < 1e-4);

    let mut game_state = GameState::new(level_4);
    game_state.load_level_index(3);
    game_state.knight = Some(Knight {
        pos: Vec3::new(5.6, 0.0, 0.0),
        helmet_on: true,
        hair_variant: KnightHairVariant::Bald,
        guard_active: false,
        guard_timer: 0.0,
        anim_time: 0.0,
        phase: KnightPhase::Walking,
        is_golden: false,
    });
    // Walks into sword reach (~5.4m) and immediately enters Striking phase before overlapping archer
    for _ in 0..3 {
        game_state.tick(0.1);
    }
    let knight = game_state.knight.expect("knight should be striking at sword reach");
    assert!(
        matches!(knight.phase, KnightPhase::Striking { .. }),
        "knight must strike at sword reach instead of walking onto archer"
    );
    assert!(knight.pos.x >= 5.0, "knight must stay clear of archer during strike");

    for _ in 0..24 {
        game_state.tick(0.1);
    }
    assert!(game_state.archer_dead);
    assert!(game_state.round_over);
}

#[test]
fn level_4_unhelmeted_knight_renders_crisp_head_hair_and_dark_eye() {
    let level_4 = LevelConfig::level_4();
    assert!((level_4.knight.respawn_interval_seconds - 2.0).abs() < 1e-4);
    assert!((level_4.knight.spawn_x - 23.5).abs() < 1e-4);
    assert!((level_4.knight.strike_distance_x - 5.4).abs() < 1e-4);

    let mut game_state = GameState::new(level_4);
    game_state.load_level_index(3);
    game_state.knight = Some(Knight {
        pos: Vec3::new(12.0, 0.0, 0.0),
        helmet_on: false,
        hair_variant: KnightHairVariant::ShortHair,
        guard_active: false,
        guard_timer: 0.0,
        anim_time: 0.0,
        phase: KnightPhase::Walking,
        is_golden: false,
    });
    let mut frame_output = String::new();
    render_frame(&game_state, &mut frame_output);
    assert!(frame_output.contains("156;94;48"), "short-hair knight should show warm brown hair");
    assert!(frame_output.contains("232;190;152"), "unhelmeted knight should show warm skin tone");
    assert!(frame_output.contains("22;22;26"), "unhelmeted knight should show dark pixel eye");
}

#[test]
fn level_5_spawns_pair_and_praying_knight_summons_then_advances() {
    let level_5 = LevelConfig::level_5();
    assert_eq!(level_5.mode, LevelMode::KnightSummonerPair);
    assert_eq!(level_5.max_arrows, 0);
    assert!((level_5.round_duration_seconds - 60.0).abs() < 1e-4);
    assert!((level_5.pair.seagull_resummon_delay_seconds - 5.0).abs() < 1e-4);
    assert!((level_5.pair.pair_respawn_interval_seconds - 2.5).abs() < 1e-4);

    let mut game_state = GameState::new(level_5);
    game_state.load_level_index(4);
    assert!(game_state.has_arrow_available());

    // Advance past initial spawn delay
    for _ in 0..10 {
        game_state.tick(0.05);
    }
    assert!(game_state.knight.is_some(), "front knight should spawn");
    assert!(game_state.praying_knight.is_some(), "praying knight should spawn");

    // Advance until praying knight reaches praying_stop_x, kneels, and summons seagull
    let mut saw_kneel = false;
    for _ in 0..120 {
        game_state.tick(0.05);
        if game_state.praying_knight_kneeling {
            saw_kneel = true;
            break;
        }
    }
    assert!(saw_kneel, "praying knight should kneel to summon");
    assert!(
        game_state
            .seagulls
            .iter()
            .any(|bird| matches!(bird.phase, SeagullPhase::Orbiting)),
        "praying knight should summon an orbiting seagull"
    );

    // After the brief summon kneel, praying knight stands up and advances like a normal knight
    for _ in 0..40 {
        game_state.tick(0.05);
    }
    assert!(
        !game_state.praying_knight_kneeling,
        "praying knight should stand up and advance after summoning"
    );
    let praying = game_state.praying_knight.expect("praying knight should remain alive");
    assert!(
        praying.pos.x < level_5.pair.praying_stop_x,
        "praying knight should walk left toward the archer like a normal knight"
    );
    assert!(
        game_state
            .seagulls
            .iter()
            .any(|bird| matches!(bird.phase, SeagullPhase::Orbiting)),
        "seagull should stay orbiting after praying knight stands up"
    );
}

#[test]
fn level_5_orbiting_seagull_blocks_arrow_and_resummons_after_5s() {
    let level_5 = LevelConfig::level_5();
    let mut game_state = GameState::new(level_5);
    game_state.load_level_index(4);
    game_state.knight = Some(Knight {
        pos: Vec3::new(14.0, 0.0, 0.0),
        helmet_on: true,
        hair_variant: KnightHairVariant::Bald,
        guard_active: false,
        guard_timer: 0.0,
        anim_time: 0.0,
        phase: KnightPhase::Walking,
        is_golden: false,
    });
    game_state.praying_knight = Some(Knight {
        pos: Vec3::new(16.0, 0.0, 0.0),
        helmet_on: true,
        hair_variant: KnightHairVariant::ShortHair,
        guard_active: false,
        guard_timer: 0.0,
        anim_time: 0.0,
        phase: KnightPhase::Walking,
        is_golden: false,
    });
    game_state.praying_knight_kneeling = false;
    game_state.seagulls.push(Seagull {
        pos: Vec3::new(16.6, 0.0, 3.6),
        vel: Vec3::new(0.0, 0.0, 0.0),
        facing_right: false,
        travel_direction: -1.0,
        anim_time: 0.0,
        phase: SeagullPhase::Orbiting,
    });
    // Step once to sync orbital position, then fire straight through it
    game_state.tick(0.05);
    let bird_pos = game_state.seagulls[0].pos;
    game_state.arrow = Some(Arrow {
        pos: Vec3::new(bird_pos.x - 0.8, 0.0, bird_pos.z),
        vel: Vec3::new(25.0, 0.0, 0.0),
    });
    game_state.tick(0.05);

    assert!(game_state.arrow.is_none(), "arrow should stop on hitting seagull");
    assert_eq!(game_state.score, 10, "hitting summoned seagull awards +10");
    assert!(matches!(game_state.seagulls[0].phase, SeagullPhase::Falling));
    assert!(
        (game_state.summoned_seagull_respawn_timer - 5.0).abs() < 0.06,
        "resummon timer should start at 5.0s"
    );

    // After 4.0s, no new orbiting seagull yet
    for _ in 0..80 {
        game_state.tick(0.05);
    }
    assert!(
        !game_state
            .seagulls
            .iter()
            .any(|bird| matches!(bird.phase, SeagullPhase::Orbiting)),
        "seagull must not respawn before 5.0s"
    );

    // After another ~1.2s (total ~5.2s), praying knight summons a new orbiting seagull
    for _ in 0..24 {
        game_state.tick(0.05);
    }
    assert!(
        game_state
            .seagulls
            .iter()
            .any(|bird| matches!(bird.phase, SeagullPhase::Orbiting)),
        "praying knight should summon a new seagull after 5.0s"
    );
}

#[test]
fn level_5_killing_normal_knight_keeps_seagull_orbiting_and_praying_knight_attacks() {
    let level_5 = LevelConfig::level_5();
    let mut game_state = GameState::new(level_5);
    game_state.load_level_index(4);
    game_state.knight = Some(Knight {
        pos: Vec3::new(12.0, 0.0, 0.0),
        helmet_on: false,
        hair_variant: KnightHairVariant::Bald,
        guard_active: false,
        guard_timer: 0.0,
        anim_time: 0.0,
        phase: KnightPhase::Walking,
        is_golden: false,
    });
    game_state.praying_knight = Some(Knight {
        pos: Vec3::new(17.0, 0.0, 0.0),
        helmet_on: true,
        hair_variant: KnightHairVariant::ShortHair,
        guard_active: false,
        guard_timer: 0.0,
        anim_time: 0.0,
        phase: KnightPhase::Walking,
        is_golden: false,
    });
    game_state.praying_knight_kneeling = false;
    game_state.praying_has_summoned_initial = true;
    game_state.seagulls.push(Seagull {
        pos: Vec3::new(13.0, 0.0, 4.0),
        vel: Vec3::new(0.0, 0.0, 0.0),
        facing_right: false,
        travel_direction: -1.0,
        anim_time: 0.0,
        phase: SeagullPhase::Orbiting,
    });

    // Kill the unhelmeted front knight
    game_state.arrow = Some(Arrow {
        pos: Vec3::new(11.0, 0.0, 5.4),
        vel: Vec3::new(25.0, 0.0, 0.0),
    });
    game_state.tick(0.05);

    assert_eq!(game_state.score, 25);
    assert!(
        game_state
            .seagulls
            .iter()
            .any(|bird| matches!(bird.phase, SeagullPhase::Orbiting)),
        "orbiting seagull must stay when only the front normal knight dies"
    );

    // Wait for front knight vanish (~1.55s) to complete; praying knight keeps advancing with seagull still orbiting
    for _ in 0..32 {
        game_state.tick(0.05);
    }
    assert!(game_state.knight.is_none());
    let praying = game_state
        .praying_knight
        .expect("praying knight stays in its summoner slot while attacking");
    assert_eq!(praying.hair_variant, KnightHairVariant::ShortHair);
    assert!(praying.pos.x < 17.0, "praying knight should keep walking left to attack");
    assert!(
        game_state
            .seagulls
            .iter()
            .any(|bird| matches!(bird.phase, SeagullPhase::Orbiting)),
        "orbiting seagull must stay around praying knight until praying knight dies"
    );
}

#[test]
fn level_5_killing_praying_knight_stops_summoning_and_releases_seagull() {
    let level_5 = LevelConfig::level_5();
    let mut game_state = GameState::new(level_5);
    game_state.load_level_index(4);
    game_state.knight = Some(Knight {
        pos: Vec3::new(10.0, 0.0, 0.0),
        helmet_on: true,
        hair_variant: KnightHairVariant::Bald,
        guard_active: false,
        guard_timer: 0.0,
        anim_time: 0.0,
        phase: KnightPhase::Walking,
        is_golden: false,
    });
    game_state.praying_knight = Some(Knight {
        pos: Vec3::new(18.0, 0.0, 0.0),
        helmet_on: true,
        hair_variant: KnightHairVariant::ShortHair,
        guard_active: false,
        guard_timer: 0.0,
        anim_time: 0.0,
        phase: KnightPhase::Walking,
        is_golden: false,
    });
    game_state.praying_knight_kneeling = true;
    game_state.seagulls.push(Seagull {
        pos: Vec3::new(11.0, 0.0, 4.0),
        vel: Vec3::new(0.0, 0.0, 0.0),
        facing_right: false,
        travel_direction: -1.0,
        anim_time: 0.0,
        phase: SeagullPhase::Orbiting,
    });

    // Kneeling headshot #1 (max power) pops helmet (uses lower kneeling head hitbox)
    let kneeling_head_z = (level_5.pair.praying_shield_top_z + level_5.pair.praying_head_top_z) * 0.5;
    game_state.arrow = Some(Arrow {
        pos: Vec3::new(17.0, 0.0, kneeling_head_z),
        vel: Vec3::new(25.0, 0.0, 0.0),
    });
    game_state.arrow_launched_at_max_power = true;
    game_state.tick(0.05);
    assert!(!game_state.praying_knight.unwrap().helmet_on);
    assert_eq!(game_state.score, 10);

    // Kneeling headshot #2 (any power) kills praying knight & releases active seagull
    game_state.arrow = Some(Arrow {
        pos: Vec3::new(17.0, 0.0, kneeling_head_z),
        vel: Vec3::new(25.0, 0.0, 0.0),
    });
    game_state.arrow_launched_at_max_power = false;
    game_state.tick(0.05);
    assert_eq!(game_state.score, 35);
    assert!(
        game_state
            .seagulls
            .iter()
            .all(|bird| !matches!(bird.phase, SeagullPhase::Orbiting)),
        "orbiting seagull should fly away when praying knight dies"
    );

    // Even after 3s, no new seagull should be summoned
    for _ in 0..60 {
        game_state.tick(0.05);
    }
    assert!(game_state.praying_knight.is_none());
    assert!(
        !game_state
            .seagulls
            .iter()
            .any(|bird| matches!(bird.phase, SeagullPhase::Orbiting))
    );
}

#[test]
fn level_5_pair_respawns_after_2_5s_and_renders_praying_sprite() {
    let level_5 = LevelConfig::level_5();
    let mut game_state = GameState::new(level_5);
    game_state.load_level_index(4);
    game_state.knight = Some(Knight {
        pos: Vec3::new(12.0, 0.0, 0.0),
        helmet_on: false,
        hair_variant: KnightHairVariant::Bald,
        guard_active: false,
        guard_timer: 0.0,
        anim_time: 0.0,
        phase: KnightPhase::Walking,
        is_golden: false,
    });
    game_state.praying_knight = Some(Knight {
        pos: Vec3::new(18.0, 0.0, 0.0),
        helmet_on: false,
        hair_variant: KnightHairVariant::ShortHair,
        guard_active: false,
        guard_timer: 0.0,
        anim_time: 0.0,
        phase: KnightPhase::Walking,
        is_golden: false,
    });
    game_state.praying_knight_kneeling = true;

    let mut frame_output = String::new();
    render_frame(&game_state, &mut frame_output);
    assert!(frame_output.contains("156;94;48"), "praying short-hair knight should render warm hair");

    // Kill praying knight first
    let kneeling_head_z = (level_5.pair.praying_shield_top_z + level_5.pair.praying_head_top_z) * 0.5;
    game_state.arrow = Some(Arrow {
        pos: Vec3::new(17.0, 0.0, kneeling_head_z),
        vel: Vec3::new(25.0, 0.0, 0.0),
    });
    game_state.tick(0.05);

    // Kill front knight -> pair cleared, respawn timer set to 2.5s
    game_state.arrow = Some(Arrow {
        pos: Vec3::new(11.0, 0.0, 5.4),
        vel: Vec3::new(25.0, 0.0, 0.0),
    });
    game_state.tick(0.05);
    assert!(
        (game_state.knight_spawn_timer - 2.5).abs() < 0.06,
        "pair respawn timer should default to 2.5s"
    );

    // Finish vanish (~1.55s) and wait 2.5s for next pair
    for _ in 0..88 {
        game_state.tick(0.05);
    }
    assert!(game_state.knight.is_some(), "next front knight should spawn after 2.5s");
    assert!(game_state.praying_knight.is_some(), "next praying knight should spawn after 2.5s");
}

#[test]
fn contact_shadows_render_under_falling_helmet_and_fade_with_altitude() {
    let mut game_state = GameState::new(LevelConfig::level_4());
    game_state.load_level_index(3);
    game_state.knight = None;
    game_state.show_aim_arc = false;

    let (_, ground_row) = project_iso(Vec3::new(12.0, 0.0, 0.0), &game_state.config.grid);
    let ground_row_index = ground_row as usize;

    let mut baseline_frame = String::new();
    render_frame(&game_state, &mut baseline_frame);
    let baseline_row = baseline_frame
        .lines()
        .nth(ground_row_index)
        .expect("ground row should exist")
        .to_string();

    // High helmet (z = 6.0): sprite is far above ground_row, so any ground_row diff is the shadow
    game_state.falling_helmet = Some(the_hunter::engine::FallingHelmet {
        pos: Vec3::new(12.0, 0.0, 6.0),
        vel: Vec3::new(0.0, 0.0, 0.0),
        fade_progress: 0.0,
        is_golden: false,
    });
    let mut high_helmet_frame = String::new();
    render_frame(&game_state, &mut high_helmet_frame);
    let high_helmet_row = high_helmet_frame
        .lines()
        .nth(ground_row_index)
        .expect("ground row should exist")
        .to_string();
    assert_ne!(
        baseline_row, high_helmet_row,
        "falling helmet should cast a contact shadow onto the ground row"
    );

    // Fully faded helmet should cast no contact shadow
    game_state.falling_helmet = Some(the_hunter::engine::FallingHelmet {
        pos: Vec3::new(12.0, 0.0, 6.0),
        vel: Vec3::new(0.0, 0.0, 0.0),
        fade_progress: 1.0,
        is_golden: false,
    });
    let mut faded_helmet_frame = String::new();
    render_frame(&game_state, &mut faded_helmet_frame);
    let faded_helmet_row = faded_helmet_frame
        .lines()
        .nth(ground_row_index)
        .expect("ground row should exist")
        .to_string();
    assert_eq!(
        baseline_row, faded_helmet_row,
        "completely faded helmet should not cast a contact shadow"
    );
}

#[test]
fn level_4_second_headshot_removes_head_and_triggers_three_squirt_fountain() {
    let mut game_state = GameState::new(LevelConfig::level_4());
    game_state.load_level_index(3);
    game_state.knight = Some(Knight {
        pos: Vec3::new(12.0, 0.0, 0.0),
        helmet_on: true,
        hair_variant: KnightHairVariant::ShortHair,
        guard_active: false,
        guard_timer: 0.0,
        anim_time: 0.0,
        phase: KnightPhase::Walking,
        is_golden: false,
    });

    // First headshot (max power) only pops the helmet — no blood fountain yet, head is visible
    game_state.arrow = Some(Arrow {
        pos: Vec3::new(11.0, 0.0, 5.4),
        vel: Vec3::new(25.0, 0.0, 0.0),
    });
    game_state.arrow_launched_at_max_power = true;
    game_state.tick(0.05);
    assert!(
        game_state.head_splatters.is_empty(),
        "helmet pop should not trigger blood fountain"
    );
    let mut unhelmeted_frame = String::new();
    render_frame(&game_state, &mut unhelmeted_frame);
    assert!(
        unhelmeted_frame.contains("156;94;48"),
        "unhelmeted knight should still show head before lethal shot"
    );

    // Second lethal headshot immediately removes the head and launches squirt #1
    game_state.arrow = Some(Arrow {
        pos: Vec3::new(11.0, 0.0, 5.4),
        vel: Vec3::new(25.0, 0.0, 0.0),
    });
    game_state.tick(0.05);
    assert_eq!(game_state.head_splatters.len(), 1);
    assert_eq!(game_state.head_splatters[0].squirts_spawned, 1);
    let first_squirt_particles = game_state.head_splatters[0].particles.len();
    assert!(first_squirt_particles >= 12);

    let mut impact_frame = String::new();
    render_frame(&game_state, &mut impact_frame);
    assert!(
        !impact_frame.contains("156;94;48") && !impact_frame.contains("232;190;152"),
        "knight head should disappear immediately on lethal 2nd headshot"
    );
    assert!(
        impact_frame.contains("235;22;30"),
        "expected aggressive bright-crimson fountain jet pixels"
    );

    // Advance past squirt #2 (0.35s) -> particle count grows
    for _ in 0..8 {
        game_state.tick(0.05);
    }
    assert_eq!(game_state.head_splatters[0].squirts_spawned, 2);
    assert!(game_state.head_splatters[0].particles.len() > first_squirt_particles);
    let second_squirt_particles = game_state.head_splatters[0].particles.len();

    // Advance past squirt #3 (0.72s) -> all 3 squirts fired
    for _ in 0..8 {
        game_state.tick(0.05);
    }
    assert_eq!(game_state.head_splatters[0].squirts_spawned, 3);
    assert!(game_state.head_splatters[0].particles.len() > second_squirt_particles);

    // After fountain duration finishes (1.65s), splatter clears cleanly
    for _ in 0..24 {
        game_state.tick(0.05);
    }
    assert!(
        game_state.head_splatters.is_empty(),
        "blood fountain should expire after its animation duration"
    );
}

#[test]
fn level_4_killed_knight_falls_to_knees_and_splatter_follows_neck() {
    let mut game_state = GameState::new(LevelConfig::level_4());
    game_state.load_level_index(3);
    game_state.knight = Some(Knight {
        pos: Vec3::new(12.0, 0.0, 0.0),
        helmet_on: false,
        hair_variant: KnightHairVariant::Bald,
        guard_active: false,
        guard_timer: 0.0,
        anim_time: 0.0,
        phase: KnightPhase::Walking,
        is_golden: false,
    });

    // Lethal 2nd headshot
    game_state.arrow = Some(Arrow {
        pos: Vec3::new(11.0, 0.0, 5.4),
        vel: Vec3::new(25.0, 0.0, 0.0),
    });
    game_state.tick(0.05);
    let initial_origin = game_state.head_splatters[0].origin;

    // Advance into the slow double-knee defeat collapse (~0.80s)
    for _ in 0..16 {
        game_state.tick(0.05);
    }
    let falling_splatter = &game_state.head_splatters[0];
    assert!(
        falling_splatter.origin.z < initial_origin.z - 0.8,
        "blood fountain origin should drop down as knight falls to knees (was {}, now {})",
        initial_origin.z,
        falling_splatter.origin.z
    );
    assert!(
        falling_splatter.origin.x < initial_origin.x,
        "blood fountain origin should shift forward toward archer as knight falls (was {}, now {})",
        initial_origin.x,
        falling_splatter.origin.x
    );
    assert_eq!(falling_splatter.squirts_spawned, 3);
}

#[test]
fn level_4_knight_kill_triggers_fixed_archer_head_splatter() {
    let mut game_state = GameState::new(LevelConfig::level_4());
    game_state.load_level_index(3);
    game_state.knight = Some(Knight {
        pos: Vec3::new(5.4, 0.0, 0.0),
        helmet_on: true,
        hair_variant: KnightHairVariant::Bald,
        guard_active: false,
        guard_timer: 0.0,
        anim_time: 0.0,
        phase: KnightPhase::Striking { timer: 0.05 },
        is_golden: false,
    });

    // Strike completes and kills archer
    game_state.tick(0.1);
    assert!(game_state.archer_dead);
    assert_eq!(
        game_state.head_splatters.len(),
        1,
        "archer death should trigger the same 3-squirt blood fountain"
    );
    let initial_origin = game_state.head_splatters[0].origin;
    assert_eq!(
        game_state.head_splatters[0].anchor_motion,
        the_hunter::engine::SplatterAnchorMotion::FixedPosition
    );

    let mut death_frame = String::new();
    render_frame(&game_state, &mut death_frame);
    assert!(
        death_frame.contains("235;22;30"),
        "expected bright-crimson blood fountain pixels on archer death"
    );

    // Origin must remain completely fixed (no falling animation for crouched archer)
    for _ in 0..8 {
        game_state.tick(0.05);
    }
    let after_origin = game_state.head_splatters[0].origin;
    assert!(
        (after_origin.x - initial_origin.x).abs() < 1e-4
            && (after_origin.z - initial_origin.z).abs() < 1e-4,
        "archer blood fountain origin must stay fixed (initial {:?}, after {:?})",
        initial_origin,
        after_origin
    );
    assert_eq!(game_state.head_splatters[0].squirts_spawned, 2);
}

#[test]
fn deploy_pages_workflow_separates_upload_and_deploy_jobs() {
    let workflows_dir = std::path::Path::new(".github/workflows");
    let mut upload_workflow_count = 0usize;
    for entry in std::fs::read_dir(workflows_dir).expect(".github/workflows must exist") {
        let path = entry.expect("workflow entry must be readable").path();
        if path.extension().and_then(|ext| ext.to_str()) == Some("yml")
            || path.extension().and_then(|ext| ext.to_str()) == Some("yaml")
        {
            let content = std::fs::read_to_string(&path).expect("workflow file must be UTF-8");
            if content.contains("actions/upload-pages-artifact@") {
                upload_workflow_count += 1;
            }
        }
    }
    assert_eq!(
        upload_workflow_count, 1,
        "only one workflow file may upload a github-pages artifact"
    );

    let workflow = std::fs::read_to_string(".github/workflows/deploy-pages.yml")
        .expect(".github/workflows/deploy-pages.yml must exist");

    assert_eq!(
        workflow.matches("actions/upload-pages-artifact@").count(),
        1,
        "workflow must upload exactly one github-pages artifact"
    );
    assert!(
        workflow.contains("pages: write") && workflow.contains("id-token: write"),
        "workflow permissions must include pages: write and id-token: write"
    );
    assert!(
        workflow.contains("path: web"),
        "upload-pages-artifact must publish the web folder"
    );

    let build_section = workflow
        .split("\n  build:")
        .nth(1)
        .and_then(|rest| rest.split("\n  deploy:").next())
        .expect("workflow must define a separate build job");
    assert!(
        !build_section.contains("\n          name:"),
        "upload-pages-artifact must keep default artifact name \"github-pages\""
    );

    let deploy_section = workflow
        .split("\n  deploy:")
        .nth(1)
        .expect("workflow must define a separate deploy job");
    assert!(
        deploy_section.contains("needs: build"),
        "deploy job must wait for the build job"
    );
    assert!(
        deploy_section.contains("name: github-pages"),
        "deploy job must target the github-pages environment"
    );
    assert!(
        !deploy_section.contains("actions/upload-pages-artifact@"),
        "deploy job must not upload the artifact so re-running deploy cannot create duplicates"
    );
    assert!(
        deploy_section.contains("actions/deploy-pages@"),
        "deploy job must run actions/deploy-pages"
    );

    // Every cached PWA file in web/sw.js must exist under web/ before deploy
    let sw_source = std::fs::read_to_string("web/sw.js").expect("web/sw.js must exist");
    let assets_block = sw_source
        .split("OFFLINE_ASSETS = [")
        .nth(1)
        .and_then(|rest| rest.split(']').next())
        .expect("web/sw.js must define OFFLINE_ASSETS");
    for line in assets_block.lines() {
        let trimmed = line.trim().trim_end_matches(',').trim_matches('"');
        if trimmed.starts_with("./") && trimmed != "./" {
            let asset_path = format!("web/{}", &trimmed[2..]);
            assert!(
                std::path::Path::new(&asset_path).is_file(),
                "missing PWA asset referenced by web/sw.js: {asset_path}"
            );
        }
    }
}

#[test]
fn nocked_arrow_only_renders_at_full_draw() {
    let mut game_state = GameState::new(LevelConfig::level_1());
    game_state.screen = AppScreen::Playing;
    game_state.show_aim_arc = false;
    game_state.charging = true;

    let mut frame_early = String::new();
    game_state.power = 0.25; // Charging(0)
    render_frame(&game_state, &mut frame_early);
    assert!(
        !frame_early.contains("234;240;245") && !frame_early.contains("182;190;198"),
        "nocked arrow must not render during early draw Charging(0)"
    );

    let mut frame_mid = String::new();
    game_state.power = 0.6; // Charging(1)
    render_frame(&game_state, &mut frame_mid);
    assert!(
        !frame_mid.contains("234;240;245") && !frame_mid.contains("182;190;198"),
        "nocked arrow must not render during mid draw Charging(1)"
    );

    let mut frame_full = String::new();
    game_state.power = 0.85; // Charging(2)
    render_frame(&game_state, &mut frame_full);
    assert!(
        frame_full.contains("234;240;245") || frame_full.contains("182;190;198"),
        "nocked arrow must render once draw reaches full draw Charging(2)"
    );
    // Broadhead aligns cleanly with the bow hand row (archer_row - 4..=-3)
    let (_, archer_row) = project_iso(game_state.config.archer_pos, &game_state.config.grid);
    let broadhead_row = frame_full
        .split("\r\n")
        .position(|line| line.contains("234;240;245") || line.contains("182;190;198"))
        .expect("full-draw frame must contain nocked broadhead row") as i32;
    assert!(
        broadhead_row >= archer_row - 4,
        "nocked arrow should align with archer hand row (got row {broadhead_row}, archer_row {archer_row})"
    );
}

#[test]
fn terminal_viewport_scales_centers_and_maps_mouse_coordinates() {
    let grid = GridConfig::default();

    // Exact 120x30 keeps 1:1 viewport and byte-for-byte identical output
    let exact = compute_terminal_viewport(&grid, 120, 30);
    assert_eq!((exact.offset_col, exact.offset_row, exact.width, exact.height), (0, 0, 120, 30));

    let game_state = GameState::new(LevelConfig::level_1());
    let mut base_frame = String::new();
    let mut scaled_exact = String::new();
    render_frame(&game_state, &mut base_frame);
    render_frame_scaled(&game_state, &mut scaled_exact, 120, 30);
    assert_eq!(base_frame, scaled_exact);

    // Ultrawide 240x30 pillarboxes with centered 120x30 viewport
    let wide = compute_terminal_viewport(&grid, 240, 30);
    assert_eq!((wide.offset_col, wide.offset_row, wide.width, wide.height), (60, 0, 120, 30));
    assert_eq!(map_terminal_point_to_grid(60, 0, &grid, wide), (0, 0));
    assert_eq!(map_terminal_point_to_grid(179, 29, &grid, wide), (119, 29));

    // Tall 120x60 letterboxes with centered 120x30 viewport
    let tall = compute_terminal_viewport(&grid, 120, 60);
    assert_eq!((tall.offset_col, tall.offset_row, tall.width, tall.height), (0, 15, 120, 30));
    assert_eq!(map_terminal_point_to_grid(0, 15, &grid, tall), (0, 0));

    // Small 80x20 shows clean resize prompt instead of wrapping or doubling characters
    let small = compute_terminal_viewport(&grid, 80, 20);
    assert_eq!((small.width, small.height), (0, 0));
    let mut small_frame = String::new();
    render_frame_scaled(&game_state, &mut small_frame, 80, 20);
    assert_eq!(small_frame.split("\r\n").count(), 20);
    assert!(small_frame.contains("Resize terminal to at least 120x30"));

    // Larger 200x50 keeps crisp 1:1 120x30 frame with zero duplicated HUD characters
    let mut large_frame = String::new();
    render_frame_scaled(&game_state, &mut large_frame, 200, 50);
    assert_eq!(large_frame.split("\r\n").count(), 50);
    assert!(large_frame.contains("SCORE:  0"));
    assert!(!large_frame.contains("SCOORE"));

    // Zero-size terminal resize never panics or divides by zero
    let zero = compute_terminal_viewport(&grid, 0, 0);
    assert_eq!((zero.width, zero.height), (0, 0));
    assert_eq!(map_terminal_point_to_grid(10, 10, &grid, zero), (0, 0));
    let mut zero_frame = String::new();
    render_frame_scaled(&game_state, &mut zero_frame, 0, 0);
    assert!(zero_frame.is_empty());
}

#[test]
fn golden_knight_requires_max_power_for_helmet_awards_bonus_and_renders_gold() {
    let level_4 = LevelConfig::level_4();
    let mut game_state = GameState::new(level_4);
    game_state.load_level_index(3);

    // 1. Normal knight helmet pops at ANY power (+10), bare head dies at ANY power (+25)
    game_state.knight = Some(Knight {
        pos: Vec3::new(12.0, 0.0, 0.0),
        helmet_on: true,
        hair_variant: KnightHairVariant::Bald,
        guard_active: false,
        guard_timer: 0.0,
        anim_time: 0.0,
        phase: KnightPhase::Walking,
        is_golden: false,
    });
    game_state.charging = true;
    game_state.power = 0.5;
    game_state.release_fire();
    assert!(!game_state.arrow_launched_at_max_power);
    game_state.arrow = Some(Arrow {
        pos: Vec3::new(11.0, 0.0, 5.4),
        vel: Vec3::new(20.0, 0.0, 0.0),
    });
    game_state.tick(0.05);
    assert!(!game_state.knight.unwrap().helmet_on, "normal knight helmet pops below max power");
    assert_eq!(game_state.score, 10);
    assert_eq!(game_state.last_hit, Some(10));
    assert!(!game_state.falling_helmet.unwrap().is_golden);

    // Normal knight bare head dies at low power (+25)
    game_state.charging = true;
    game_state.power = 0.25;
    game_state.release_fire();
    game_state.arrow = Some(Arrow {
        pos: Vec3::new(11.0, 0.0, 5.4),
        vel: Vec3::new(10.0, 0.0, 0.0),
    });
    game_state.tick(0.05);
    assert!(matches!(game_state.knight.unwrap().phase, KnightPhase::Vanishing { .. }));
    assert_eq!(game_state.score, 35);

    // 2. Golden knight helmet bounces below max power (BLOCKED!/+0), pops at max power (+20), bare head dies at any power (+50)
    game_state.load_level_index(3);
    game_state.knight = Some(Knight {
        pos: Vec3::new(12.0, 0.0, 0.0),
        helmet_on: true,
        hair_variant: KnightHairVariant::ShortHair,
        guard_active: false,
        guard_timer: 0.0,
        anim_time: 0.0,
        phase: KnightPhase::Walking,
        is_golden: true,
    });

    let mut golden_frame = String::new();
    render_frame(&game_state, &mut golden_frame);
    // Gold-tinted armor pixels have R > G > B (e.g. R around 190..255, B much lower)
    assert!(
        golden_frame.contains("236;184;48") || golden_frame.contains(";48m") || golden_frame.contains(";48;"),
        "golden knight should render gold-tinted armor"
    );

    // Sub-max power bounces off golden helmet
    game_state.charging = true;
    game_state.power = 0.75;
    game_state.release_fire();
    game_state.arrow = Some(Arrow {
        pos: Vec3::new(11.0, 0.0, 5.4),
        vel: Vec3::new(22.5, 0.0, 0.0),
    });
    game_state.tick(0.05);
    assert!(game_state.knight.unwrap().helmet_on, "golden helmet must stay on below max power");
    assert!(game_state.arrow_bouncing);
    assert_eq!(game_state.last_hit, Some(0));
    assert_eq!(game_state.score, 0);
    assert!(matches!(game_state.knight.unwrap().phase, KnightPhase::Staggered { .. }));

    // Max power pops golden helmet (+20) and spawns golden FallingHelmet
    game_state.arrow = None;
    game_state.arrow_bouncing = false;
    game_state.charging = true;
    game_state.power = 1.0;
    game_state.release_fire();
    game_state.arrow = Some(Arrow {
        pos: Vec3::new(11.0, 0.0, 5.4),
        vel: Vec3::new(30.0, 0.0, 0.0),
    });
    game_state.tick(0.05);
    assert!(!game_state.knight.unwrap().helmet_on, "golden helmet pops at max power");
    assert!(game_state.falling_helmet.unwrap().is_golden);
    assert_eq!(game_state.score, 20);
    assert_eq!(game_state.last_hit, Some(20));

    // Bare head on unhelmeted golden knight dies at low power (+50)
    game_state.charging = true;
    game_state.power = 0.3;
    game_state.release_fire();
    game_state.arrow = Some(Arrow {
        pos: Vec3::new(11.0, 0.0, 5.4),
        vel: Vec3::new(10.0, 0.0, 0.0),
    });
    game_state.tick(0.05);
    assert!(matches!(game_state.knight.unwrap().phase, KnightPhase::Vanishing { .. }));
    assert_eq!(game_state.score, 70);
    assert_eq!(game_state.last_hit, Some(50));
}

#[test]
fn level_4_spawns_five_knights_with_exactly_one_golden() {
    let mut game_state = GameState::new(LevelConfig::level_4());
    game_state.load_level_index(3);
    assert_eq!(game_state.config.knight.max_knights, 5);

    let mut total_spawned = 0u32;
    let mut golden_spawned = 0u32;
    for _ in 0..5 {
        // Advance until a knight spawns
        for _ in 0..80 {
            game_state.tick(0.05);
            if game_state.knight.is_some() {
                break;
            }
        }
        let knight = game_state.knight.expect("expected knight to spawn");
        total_spawned += 1;
        if knight.is_golden {
            golden_spawned += 1;
        }
        // Clear knight directly so next slot spawns cleanly
        game_state.knight = None;
        game_state.knight_spawn_timer = 0.0;
    }

    assert_eq!(total_spawned, 5, "Level 4 must spawn exactly 5 knights total");
    assert_eq!(golden_spawned, 1, "Level 4 must include exactly 1 golden knight");
}

#[test]
fn arrow_spawns_at_bow_hand_and_renders_nocked_arrow_behind_bow() {
    let level_1 = LevelConfig::level_1();
    let mut game_state = GameState::new(level_1);
    let spawn_pos = game_state.arrow_spawn_pos();
    assert!((spawn_pos.x - (level_1.archer_pos.x + 2.4)).abs() < 1e-4);
    assert!((spawn_pos.y - level_1.archer_pos.y).abs() < 1e-4);
    assert!((spawn_pos.z - (level_1.archer_pos.z + 1.5)).abs() < 1e-4);

    // Trajectory preview starts from bow hand, higher than archer_pos
    let arc_points = game_state.preview_trajectory(10);
    assert!(!arc_points.is_empty());
    assert!(
        arc_points[0].x > level_1.archer_pos.x + 2.0,
        "preview arc should start at the bow hand downrange"
    );
    assert!(
        arc_points[0].z > level_1.archer_pos.z + 1.2,
        "preview arc should start raised at the bow hand height"
    );

    // Charging renders a nocked arrow behind the bow (broadhead/shaft colors appear even with arrow.is_none())
    game_state.show_aim_arc = false;
    let mut idle_frame = String::new();
    render_frame(&game_state, &mut idle_frame);

    game_state.charging = true;
    game_state.power = 0.85;
    let mut charging_frame = String::new();
    render_frame(&game_state, &mut charging_frame);
    assert_ne!(
        idle_frame, charging_frame,
        "charging should render the nocked arrow behind the bow"
    );
    assert!(
        charging_frame.contains("234;240;245") || charging_frame.contains("182;190;198"),
        "nocked arrow broadhead/collar colors should be visible past the bow"
    );

    // Firing spawns the arrow directly at the bow hand position
    game_state.release_fire();
    let launched_arrow = game_state.arrow.expect("arrow should be in flight after release");
    assert!((launched_arrow.pos.x - spawn_pos.x).abs() < 1e-4);
    assert!((launched_arrow.pos.z - spawn_pos.z).abs() < 1e-4);
}

#[test]
fn level_6_starts_with_intro_knight_and_holds_120s_timer_until_cube_enters() {
    let mut game_state = GameState::new(LevelConfig::level_6());
    game_state.load_level_index(5);
    assert_eq!(game_state.config.mode, the_hunter::levels::LevelMode::CubeBoss);
    assert!(game_state.has_unlimited_arrows());
    assert!((game_state.round_time_remaining - 45.0).abs() < 1e-4);
    assert_eq!(
        game_state.cube_boss.as_ref().unwrap().phase,
        the_hunter::engine::CubeBossPhase::WaitingForKnight
    );

    // Advance past knight spawn delay — timer must stay held at 45.0s while knight is alive
    for _ in 0..20 {
        game_state.tick(0.05);
    }
    assert!(game_state.knight.is_some());
    assert!(
        (game_state.round_time_remaining - 45.0).abs() < 1e-4,
        "45s boss timer must stay paused while intro knight is still alive"
    );

    // Kill intro knight and wait for vanish completion
    game_state.knight = None;
    game_state.knight_spawn_count = game_state.config.knight.max_knights;
    game_state.tick(0.05);
    assert_eq!(
        game_state.cube_boss.as_ref().unwrap().phase,
        the_hunter::engine::CubeBossPhase::Entering
    );
    assert!(game_state.cube_boss.as_ref().unwrap().pos.x > 20.0);

    // Advance past entry duration — timer now ticks down and cube becomes Active
    for _ in 0..50 {
        game_state.tick(0.05);
    }
    let cube = game_state.cube_boss.as_ref().unwrap();
    assert_eq!(cube.phase, the_hunter::engine::CubeBossPhase::Active);
    assert!(
        (cube.pos.x - game_state.config.cube.hover_x).abs()
            <= game_state.config.cube.patrol_amplitude_x + 0.05
    );
    assert!(game_state.round_time_remaining < 45.0);
}

#[test]
fn level_6_cube_face_hit_shatters_and_passes_through_broken_face() {
    let mut game_state = GameState::new(LevelConfig::level_6());
    game_state.load_level_index(5);
    game_state.config.cube.patrol_amplitude_x = 0.0;
    game_state.config.cube.patrol_amplitude_z = 0.0;
    let mut cube = game_state.cube_boss.clone().unwrap();
    cube.phase = the_hunter::engine::CubeBossPhase::Active;
    cube.pos = Vec3::new(16.0, 0.0, 3.2);
    cube.rot_x = 0.0;
    cube.rot_y = 0.0;
    cube.rot_z = 0.0;
    game_state.cube_boss = Some(cube.clone());

    // First shot along -X->+X center ray hits -X face (index 4)
    let first_hit = the_hunter::engine::score_cube_face_hit(
        Vec3::new(10.0, 0.0, 3.2),
        Vec3::new(22.0, 0.0, 3.2),
        &cube,
        game_state.config.cube.half_size,
    )
    .expect("ray through cube center should hit front face");
    assert_eq!(first_hit.0, 4);

    // Break face 4 and verify the exact same ray passes straight through to hit +X face (index 0)
    cube.faces_intact[4] = false;
    let second_hit = the_hunter::engine::score_cube_face_hit(
        Vec3::new(10.0, 0.0, 3.2),
        Vec3::new(22.0, 0.0, 3.2),
        &cube,
        game_state.config.cube.half_size,
    )
    .expect("ray through broken front face should pass through to back face");
    assert_eq!(second_hit.0, 0);

    // Breaking a face via simulation spawns glass shards, awards score, and boosts spin
    cube.faces_intact = [true; 6];
    game_state.cube_boss = Some(cube);
    game_state.arrow = Some(Arrow {
        pos: Vec3::new(13.5, 0.0, 3.2),
        vel: Vec3::new(25.0, 0.0, 0.0),
    });
    game_state.tick(0.05);
    let updated_cube = game_state.cube_boss.as_ref().unwrap();
    assert_eq!(updated_cube.intact_face_count(), 5);
    assert!(!game_state.glass_shards.is_empty());
    assert_eq!(game_state.score, game_state.config.cube.points_per_face);
    assert!(updated_cube.spin_boost > 0.0);
}

#[test]
fn level_6_cube_regenerates_broken_faces_ascending_every_3s_and_moves() {
    let mut game_state = GameState::new(LevelConfig::level_6());
    game_state.load_level_index(5);
    let mut cube = game_state.cube_boss.clone().unwrap();
    cube.phase = the_hunter::engine::CubeBossPhase::Active;
    cube.pos = Vec3::new(16.5, 0.0, 3.2);
    cube.faces_intact = [true, false, true, false, false, true];
    cube.regen_idle_timer = 0.0;
    game_state.cube_boss = Some(cube);

    let initial_pos = game_state.cube_boss.as_ref().unwrap().pos;

    // Advance 2.9s — no face should regenerate yet, and cube should visibly drift in X and Z
    let mut max_dx = 0.0_f32;
    let mut max_dz = 0.0_f32;
    for _ in 0..58 {
        game_state.tick(0.05);
        let pos = game_state.cube_boss.as_ref().unwrap().pos;
        max_dx = max_dx.max((pos.x - initial_pos.x).abs());
        max_dz = max_dz.max((pos.z - initial_pos.z).abs());
    }
    assert!(max_dx > 1.0, "expected cube to patrol horizontally (max_dx={max_dx})");
    assert!(max_dz > 0.5, "expected cube to patrol vertically (max_dz={max_dz})");
    assert_eq!(game_state.cube_boss.as_ref().unwrap().intact_face_count(), 3);

    // Cross 3.0s — lowest broken index (1) regenerates first
    game_state.tick(0.15);
    assert_eq!(
        game_state.cube_boss.as_ref().unwrap().faces_intact,
        [true, true, true, false, false, true]
    );

    // Cross another 3.0s — next lowest broken index (3) regenerates
    for _ in 0..61 {
        game_state.tick(0.05);
    }
    assert_eq!(
        game_state.cube_boss.as_ref().unwrap().faces_intact,
        [true, true, true, true, false, true]
    );
}

#[test]
fn level_6_destroying_all_six_faces_wins_round() {
    let mut game_state = GameState::new(LevelConfig::level_6());
    game_state.load_level_index(5);
    game_state.config.cube.patrol_amplitude_x = 0.0;
    game_state.config.cube.patrol_amplitude_z = 0.0;
    let mut cube = game_state.cube_boss.clone().unwrap();
    cube.phase = the_hunter::engine::CubeBossPhase::Active;
    cube.pos = Vec3::new(16.0, 0.0, 3.2);
    cube.rot_x = 0.0;
    cube.rot_y = 0.0;
    cube.rot_z = 0.0;
    cube.faces_intact = [true, false, false, false, false, false];
    game_state.cube_boss = Some(cube);

    game_state.arrow = Some(Arrow {
        pos: Vec3::new(17.2, 0.0, 3.2),
        vel: Vec3::new(25.0, 0.0, 0.0),
    });
    game_state.tick(0.05);
    assert_eq!(
        game_state.cube_boss.as_ref().unwrap().phase,
        the_hunter::engine::CubeBossPhase::Defeated
    );
    assert!(game_state.round_over);
    assert!(!game_state.archer_dead);
    assert_eq!(
        game_state.score,
        game_state.config.cube.points_per_face + game_state.config.cube.defeat_bonus_points
    );
}

#[test]
fn level_6_timeout_spins_fast_rushes_archer_head_and_ends_game() {
    let mut game_state = GameState::new(LevelConfig::level_6());
    game_state.load_level_index(5);
    game_state.config.cube.patrol_amplitude_x = 0.0;
    game_state.config.cube.patrol_amplitude_z = 0.0;
    let mut cube = game_state.cube_boss.clone().unwrap();
    cube.phase = the_hunter::engine::CubeBossPhase::Active;
    cube.pos = Vec3::new(16.5, 0.0, 3.2);
    game_state.cube_boss = Some(cube);
    game_state.round_time_remaining = 0.05;

    game_state.tick(0.1);
    let cube = game_state.cube_boss.as_ref().unwrap();
    assert_eq!(cube.phase, the_hunter::engine::CubeBossPhase::TimeoutAttack);
    assert!(cube.spin_boost >= game_state.config.cube.death_spin_speed - 0.1);
    assert!(!game_state.round_over);

    // Let cube rush straight to archer head, fly straight left off-screen, trigger head splatter, and fade archer out
    for _ in 0..60 {
        game_state.tick(0.05);
    }
    assert!(game_state.archer_dead);
    assert!(game_state.archer_fade_progress >= 1.0);
    assert!(game_state.cube_boss.as_ref().unwrap().pos.x <= game_state.config.cube.kill_exit_x);
    assert!(game_state.round_over);
    assert!(!game_state.head_splatters.is_empty());
}

#[test]
fn level_6_renders_exact_cube_face_colors_without_health_bar() {
    let mut game_state = GameState::new(LevelConfig::level_6());
    game_state.load_level_index(5);
    game_state.config.cube.patrol_amplitude_x = 0.0;
    game_state.config.cube.patrol_amplitude_z = 0.0;
    let mut cube = game_state.cube_boss.clone().unwrap();
    cube.phase = the_hunter::engine::CubeBossPhase::Active;
    cube.pos = Vec3::new(16.5, 0.0, 3.2);
    game_state.cube_boss = Some(cube);

    let mut frame = String::new();
    render_frame(&game_state, &mut frame);
    // At least two of the exact assets/cube RGB colors must appear on screen
    let visible_face_colors = the_hunter::engine::CUBE_FACE_COLORS
        .iter()
        .filter(|(r, g, b)| frame.contains(&format!("{r};{g};{b}")))
        .count();
    assert!(
        visible_face_colors >= 2,
        "expected exact cube face colors in Level 6 frame, got {visible_face_colors}"
    );
    // Must not reveal a boss label or health bar
    assert!(!frame.contains("BOSS"));
    assert!(!frame.contains("HP:"));
    assert!(!frame.contains("HEALTH"));
}

#[test]
fn readme_matches_level_count_and_avoids_stale_counts() {
    let readme = std::fs::read_to_string("README.md").expect("README.md must exist");
    let level_count = available_levels().len();
    assert!(
        readme.contains(&format!("{level_count} data-driven levels")),
        "README.md must match available_levels().len() ({level_count})"
    );
    assert!(
        readme.contains(&format!("Levels 1–{level_count}")),
        "README.md directory comment must reference Levels 1–{level_count}"
    );
    assert!(
        !readme.contains("42 unit,"),
        "README.md must not hardcode stale test count"
    );
    assert!(
        readme.contains("mailto:muhsinpootheri@gmail.com"),
        "README.md email must use mailto link (MD034)"
    );
    if std::path::Path::new("android/app/src/main/AndroidManifest.xml").exists() {
        assert!(
            readme.contains("android/"),
            "README.md must list android/ in Project Structure"
        );
        assert!(
            readme.contains("the-hunter.apk"),
            "README.md must document the-hunter.apk output"
        );
        assert!(
            !readme.contains("- [ ] Android"),
            "README.md roadmap must mark Android APK wrapper as done (- [x])"
        );
        assert!(
            !readme.contains("<!-- | **Android APK**"),
            "README.md must not leave Android APK Play Now row commented out"
        );
    }
    if std::path::Path::new("web/shell-version.json").exists() {
        assert!(
            readme.contains("shell-version.json"),
            "README.md must list web/shell-version.json in Project Structure"
        );
    }
}

#[test]
fn menu_highlight_hidden_when_show_menu_highlight_is_false() {
    let mut game_state = GameState::new(LevelConfig::level_1());
    assert!(game_state.show_menu_highlight);

    let mut frame = String::new();
    for screen in [AppScreen::StartMenu, AppScreen::LevelSelect, AppScreen::Paused] {
        game_state.screen = screen;
        game_state.round_over = false;
        game_state.show_menu_highlight = true;
        frame.clear();
        render_frame(&game_state, &mut frame);
        assert!(
            frame.contains('\u{25b8}'),
            "expected selection indicator when show_menu_highlight is true on {screen:?}"
        );

        game_state.show_menu_highlight = false;
        frame.clear();
        render_frame(&game_state, &mut frame);
        assert!(
            !frame.contains('\u{25b8}'),
            "expected no selection indicator when show_menu_highlight is false on {screen:?}"
        );
    }

    // Round Over screen
    game_state.screen = AppScreen::Playing;
    game_state.round_over = true;
    game_state.show_menu_highlight = false;
    frame.clear();
    render_frame(&game_state, &mut frame);
    assert!(
        !frame.contains('\u{25b8}'),
        "expected no selection indicator on Round Over when show_menu_highlight is false"
    );

    // Keyboard navigation re-enables the highlight
    game_state.screen = AppScreen::StartMenu;
    game_state.round_over = false;
    game_state.show_menu_highlight = false;
    game_state.menu_next();
    assert!(game_state.show_menu_highlight);
    game_state.show_menu_highlight = false;
    game_state.menu_prev();
    assert!(game_state.show_menu_highlight);
}

#[test]
fn android_apk_wrapper_is_configured_for_auto_update_and_offline_fallback() {
    let manifest = std::fs::read_to_string("android/app/src/main/AndroidManifest.xml")
        .expect("AndroidManifest.xml must exist");
    let app_gradle = std::fs::read_to_string("android/app/build.gradle.kts")
        .expect("android/app/build.gradle.kts must exist");
    let main_activity = std::fs::read_to_string(
        "android/app/src/main/java/com/muhsin603/thehunter/MainActivity.kt",
    )
    .expect("MainActivity.kt must exist");
    let android_readme =
        std::fs::read_to_string("android/README.md").expect("android/README.md must exist");
    let icon_fg = std::fs::read_to_string(
        "android/app/src/main/res/drawable/ic_launcher_foreground.xml",
    )
    .expect("ic_launcher_foreground.xml must exist");

    assert!(manifest.contains("android:screenOrientation=\"sensorLandscape\""));
    assert!(manifest.contains("android.permission.INTERNET"));
    assert!(manifest.contains("android.permission.ACCESS_NETWORK_STATE"));

    assert!(app_gradle.contains("applicationId = \"com.muhsin603.thehunter\""));
    assert!(app_gradle.contains("SHELL_VERSION"));
    assert!(app_gradle.contains("androidx.webkit:webkit"));

    assert!(main_activity.contains("https://muhsin-603.github.io/The-Hunter/"));
    assert!(main_activity.contains("shell-version.json"));
    assert!(main_activity.contains("WebViewAssetLoader"));
    assert!(main_activity.contains("TheHunterAndroid"));
    assert!(main_activity.contains("BuildConfig.SHELL_VERSION"));
    assert!(main_activity.contains("minShellVersion"));

    assert!(android_readme.contains("build-all.bat"));
    assert!(android_readme.contains("gradlew.bat assembleDebug"));
    assert!(android_readme.contains("standalone\\the-hunter.apk"));
    assert!(icon_fg.contains("#d8dce0") && icon_fg.contains("#2c3238"));

    let root_gradle = std::fs::read_to_string("android/build.gradle.kts")
        .expect("android/build.gradle.kts must exist");
    assert!(root_gradle.contains("8.6.1"));

    let standalone_apk = std::path::Path::new("standalone/the-hunter.apk");
    if standalone_apk.exists() {
        let apk_bytes = std::fs::read(standalone_apk).expect("read standalone/the-hunter.apk");
        assert!(apk_bytes.len() > 1024, "standalone/the-hunter.apk must be non-empty");
        assert!(
            apk_bytes.starts_with(b"PK\x03\x04"),
            "standalone/the-hunter.apk must be a valid APK/ZIP archive"
        );
    }
}

#[test]
fn web_shell_version_json_and_apk_ua_fullscreen_guard_are_wired() {
    let shell_version = std::fs::read_to_string("web/shell-version.json")
        .expect("web/shell-version.json must exist");
    assert!(shell_version.contains("\"minShellVersion\": 1"));
    assert!(shell_version.contains("https://github.com/Muhsin-603/The-Hunter/releases/latest"));

    let index_html = std::fs::read_to_string("web/index.html").expect("web/index.html must exist");
    assert!(index_html.contains("TheHunterAndroid"));
    assert!(index_html.contains("isFullscreenSupported"));

    let sw_js = std::fs::read_to_string("web/sw.js").expect("web/sw.js must exist");
    assert!(sw_js.contains("the-hunter-offline-v43"));
}





