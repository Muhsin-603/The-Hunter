use the_hunter::engine::{
    launch_velocity, project_iso, score_target_hit, wind_at, ArcherPose, GameState, GridConfig,
    LevelConfig, TargetConfig, TargetRing, Vec3, WindConfig, WindPattern,
};

#[test]
fn launch_velocity_scales_with_power_and_angles() {
    let v_low = launch_velocity(0.0, 0.0, 0.25, 40.0);
    let v_high = launch_velocity(0.0, 0.0, 1.0, 40.0);
    assert!((v_low.x - 10.0).abs() < 1e-4);
    assert!((v_high.x - 40.0).abs() < 1e-4);
    assert!(v_high.y.abs() < 1e-4);
    assert!(v_high.z.abs() < 1e-4);

    let v_up = launch_velocity(0.0, std::f32::consts::FRAC_PI_4, 1.0, 20.0);
    assert!((v_up.x - v_up.z).abs() < 1e-4);
    assert!(v_up.z > 0.0);
}

#[test]
fn shifting_wind_sine_and_gust_patterns() {
    let sine_cfg = WindConfig {
        base_x: 0.0,
        base_y: 1.0,
        amplitude_x: 0.0,
        amplitude_y: 2.0,
        pattern: WindPattern::Sine { frequency: 1.0 },
    };
    let w0 = wind_at(&sine_cfg, 0.0);
    let w_peak = wind_at(&sine_cfg, std::f32::consts::FRAC_PI_2);
    assert!((w0.1 - 1.0).abs() < 1e-4);
    assert!((w_peak.1 - 3.0).abs() < 1e-4);

    let gust_cfg = WindConfig {
        base_x: 0.0,
        base_y: 0.5,
        amplitude_x: 0.0,
        amplitude_y: 3.0,
        pattern: WindPattern::Gust {
            period: 4.0,
            duty: 0.5,
        },
    };
    let w_on = wind_at(&gust_cfg, 1.0);
    let w_off = wind_at(&gust_cfg, 3.0);
    assert!((w_on.1 - 3.5).abs() < 1e-4);
    assert!((w_off.1 - 0.5).abs() < 1e-4);
}

#[test]
fn gravity_and_wind_deflect_arrow_in_flight() {
    let mut cfg = LevelConfig::level_1();
    cfg.wind = WindConfig {
        base_x: 0.0,
        base_y: 4.0,
        amplitude_x: 0.0,
        amplitude_y: 0.0,
        pattern: WindPattern::Sine { frequency: 1.0 },
    };
    cfg.gravity = 9.8;

    let mut game = GameState::new(cfg);
    game.yaw = 0.0;
    game.pitch = 0.2;
    game.power = 0.8;
    game.charging = true;
    game.release_fire();

    let start_pos = game.arrow.as_ref().unwrap().pos;
    for _ in 0..10 {
        game.tick(0.05);
    }
    let arrow = game.arrow.as_ref().unwrap();
    assert!(arrow.pos.x > start_pos.x);
    assert!(arrow.pos.y > start_pos.y); // pushed by +y wind
    assert!(arrow.vel.z < launch_velocity(0.0, 0.2, 0.8, 30.0).z); // pulled down by gravity
}

#[test]
fn isometric_projection_places_downrange_right_and_down_and_height_up() {
    let grid = GridConfig {
        width: 80,
        height: 24,
    };
    let origin = project_iso(Vec3::new(0.0, 0.0, 0.0), &grid);
    let downrange = project_iso(Vec3::new(10.0, 0.0, 0.0), &grid);
    let high = project_iso(Vec3::new(0.0, 0.0, 3.0), &grid);

    assert!(downrange.0 > origin.0);
    assert!(downrange.1 > origin.1);
    assert_eq!(high.0, origin.0);
    assert!(high.1 < origin.1);
}

#[test]
fn concentric_ring_scoring_awards_bullseye_inner_outer_and_miss() {
    let target = TargetConfig {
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
    };

    assert_eq!(
        score_target_hit(
            Vec3::new(15.0, 0.0, 1.5),
            Vec3::new(17.0, 0.0, 1.5),
            &target
        ),
        Some(10)
    );
    assert_eq!(
        score_target_hit(
            Vec3::new(15.0, 0.6, 1.5),
            Vec3::new(17.0, 0.6, 1.5),
            &target
        ),
        Some(5)
    );
    assert_eq!(
        score_target_hit(
            Vec3::new(15.0, 1.2, 1.5),
            Vec3::new(17.0, 1.2, 1.5),
            &target
        ),
        Some(2)
    );
    assert_eq!(
        score_target_hit(
            Vec3::new(15.0, 2.0, 1.5),
            Vec3::new(17.0, 2.0, 1.5),
            &target
        ),
        None
    );
}

#[test]
fn limited_arrows_decrements_and_ends_round() {
    let mut cfg = LevelConfig::level_1();
    cfg.max_arrows = 2;
    let mut game = GameState::new(cfg);

    assert_eq!(game.arrows_left, 2);
    assert!(!game.round_over);

    game.start_charge();
    game.tick(0.2);
    game.release_fire();
    assert_eq!(game.arrows_left, 1);

    // Let arrow finish flight
    for _ in 0..200 {
        game.tick(0.05);
    }
    assert!(!game.round_over);

    game.start_charge();
    game.tick(0.2);
    game.release_fire();
    assert_eq!(game.arrows_left, 0);

    for _ in 0..200 {
        game.tick(0.05);
    }
    assert!(game.round_over);
}

#[test]
fn archer_pose_transitions_idle_charging_and_release() {
    let mut game = GameState::new(LevelConfig::level_1());
    assert_eq!(game.archer_pose(), ArcherPose::Idle);

    game.start_charge();
    assert_eq!(game.archer_pose(), ArcherPose::Charging(0));
    game.tick(0.5);
    assert_eq!(game.archer_pose(), ArcherPose::Charging(1));
    game.tick(0.5);
    assert_eq!(game.archer_pose(), ArcherPose::Charging(2));

    game.release_fire();
    assert_eq!(game.archer_pose(), ArcherPose::Release);
    game.tick(0.35);
    assert_eq!(game.archer_pose(), ArcherPose::Idle);
}

#[test]
fn cursor_aim_at_target_center_predicts_target_hit() {
    let mut cfg = LevelConfig::level_1();
    cfg.wind = WindConfig {
        base_x: 0.0,
        base_y: 0.0,
        amplitude_x: 0.0,
        amplitude_y: 0.0,
        pattern: WindPattern::Sine { frequency: 1.0 },
    };
    let mut game = GameState::new(cfg);
    let (tc, tr) = project_iso(cfg.target.pos, &cfg.grid);
    game.aim_from_cursor(tc as u16, tr as u16);

    assert!(game.yaw.abs() < 0.05);
    let (_, hit, _) = game.preview_trajectory_with_hit(40);
    assert!(hit.is_some());
}
