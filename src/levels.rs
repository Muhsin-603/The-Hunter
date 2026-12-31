use crate::engine::Vec3;

/// Terminal grid dimensions (adjustable per level or future resize).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GridConfig {
    pub width: usize,
    pub height: usize,
}

impl Default for GridConfig {
    fn default() -> Self {
        Self {
            width: 120,
            height: 30,
        }
    }
}

/// Per-level shifting wind behavior.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WindPattern {
    Sine { frequency: f32 },
    Gust { period: f32, duty: f32 },
}

/// Configurable wind intensity and shift pattern.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WindConfig {
    pub base_x: f32,
    pub base_y: f32,
    pub amplitude_x: f32,
    pub amplitude_y: f32,
    pub pattern: WindPattern,
}

/// Concentric target ring (ordered inner-to-outer).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TargetRing {
    pub radius: f32,
    pub points: u32,
}

/// Per-level target movement behavior.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TargetMotion {
    Static,
    /// Constant-speed triangle-wave patrol around the base target position.
    FloatingPatrol {
        speed: f32,
        amplitude_y: f32,
        amplitude_z: f32,
    },
}

/// Which baked target sprite to render for a level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TargetSprite {
    Standing,
    Floating,
}

/// Round target placement, ring scoring table, movement, and sprite choice.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TargetConfig {
    pub pos: Vec3,
    pub rings: [TargetRing; 3],
    pub motion: TargetMotion,
    pub sprite: TargetSprite,
}

/// Gameplay mode for a level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LevelMode {
    TargetRange,
    SeagullPoles,
    KnightSiege,
    KnightSummonerPair,
    CubeBoss,
}

/// Data-driven Level 4 knight timing, movement, fade, and hitbox tuning.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KnightConfig {
    pub spawn_x: f32,
    pub strike_distance_x: f32,
    pub walk_speed: f32,
    pub first_spawn_delay_seconds: f32,
    pub respawn_interval_seconds: f32,
    pub stagger_duration_seconds: f32,
    pub strike_duration_seconds: f32,
    pub vanish_duration_seconds: f32,
    pub archer_death_fade_seconds: f32,
    pub hit_half_width_x: f32,
    pub foot_top_z: f32,
    pub shield_top_z: f32,
    pub head_top_z: f32,
    /// Maximum knights to spawn in `KnightSiege` (`0` = unlimited).
    pub max_knights: u32,
}

impl Default for KnightConfig {
    fn default() -> Self {
        Self {
            spawn_x: 23.5,
            strike_distance_x: 5.4,
            walk_speed: 1.65,
            first_spawn_delay_seconds: 0.4,
            respawn_interval_seconds: 2.0,
            stagger_duration_seconds: 1.0,
            strike_duration_seconds: 0.45,
            vanish_duration_seconds: 1.55,
            archer_death_fade_seconds: 1.55,
            hit_half_width_x: 0.9,
            foot_top_z: 1.1,
            shield_top_z: 4.5,
            head_top_z: 6.4,
            max_knights: 0,
        }
    }
}

/// Data-driven Level 5 knight-pair & summoned circling-seagull tuning.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KnightPairConfig {
    pub praying_stop_x: f32,
    pub praying_spawn_offset_x: f32,
    pub praying_hit_half_width_x: f32,
    pub praying_foot_top_z: f32,
    pub praying_shield_top_z: f32,
    pub praying_head_top_z: f32,
    pub pair_respawn_interval_seconds: f32,
    pub seagull_resummon_delay_seconds: f32,
    pub summon_kneel_duration_seconds: f32,
    pub seagull_orbit_radius_x: f32,
    pub seagull_orbit_radius_z: f32,
    pub seagull_orbit_center_z: f32,
    pub seagull_orbit_angular_speed: f32,
}

impl Default for KnightPairConfig {
    fn default() -> Self {
        Self {
            praying_stop_x: 18.0,
            praying_spawn_offset_x: 2.2,
            praying_hit_half_width_x: 0.9,
            praying_foot_top_z: 0.9,
            praying_shield_top_z: 3.2,
            praying_head_top_z: 4.8,
            pair_respawn_interval_seconds: 2.5,
            seagull_resummon_delay_seconds: 5.0,
            summon_kneel_duration_seconds: 1.0,
            seagull_orbit_radius_x: 2.6,
            seagull_orbit_radius_z: 2.4,
            seagull_orbit_center_z: 3.6,
            seagull_orbit_angular_speed: 2.1,
        }
    }
}

/// Data-driven Level 6 rotating 6-face cube boss tuning.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CubeBossConfig {
    pub entry_spawn_x: f32,
    pub hover_x: f32,
    pub hover_z: f32,
    pub half_size: f32,
    pub entry_duration_seconds: f32,
    pub slow_spin_speed_y: f32,
    pub slow_spin_speed_x: f32,
    pub hit_spin_boost: f32,
    pub hit_spin_decay: f32,
    pub death_spin_speed: f32,
    pub patrol_amplitude_x: f32,
    pub patrol_amplitude_z: f32,
    pub patrol_speed_x: f32,
    pub patrol_speed_z: f32,
    pub regen_interval_seconds: f32,
    pub boss_duration_seconds: f32,
    pub kill_rush_speed: f32,
    pub kill_exit_x: f32,
    pub shard_lifetime_seconds: f32,
    pub points_per_face: u32,
    pub defeat_bonus_points: u32,
}

impl Default for CubeBossConfig {
    fn default() -> Self {
        Self {
            entry_spawn_x: 24.5,
            hover_x: 16.5,
            hover_z: 3.2,
            half_size: 1.65,
            entry_duration_seconds: 2.2,
            slow_spin_speed_y: 0.45,
            slow_spin_speed_x: 0.22,
            hit_spin_boost: 3.2,
            hit_spin_decay: 2.4,
            death_spin_speed: 22.0,
            patrol_amplitude_x: 2.2,
            patrol_amplitude_z: 1.05,
            patrol_speed_x: 1.15,
            patrol_speed_z: 1.75,
            regen_interval_seconds: 3.0,
            boss_duration_seconds: 45.0,
            kill_rush_speed: 28.0,
            kill_exit_x: -8.0,
            shard_lifetime_seconds: 0.9,
            points_per_face: 50,
            defeat_bonus_points: 200,
        }
    }
}

/// Complete data-driven level configuration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LevelConfig {
    pub grid: GridConfig,
    pub mode: LevelMode,
    pub max_arrows: u32,
    pub archer_pos: Vec3,
    pub target: TargetConfig,
    pub wind: WindConfig,
    pub knight: KnightConfig,
    pub pair: KnightPairConfig,
    pub cube: CubeBossConfig,
    pub gravity: f32,
    pub max_speed: f32,
    pub charge_rate: f32,
    pub max_hold_seconds: f32,
    pub round_duration_seconds: f32,
}

/// Metadata entry for level selection menus.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LevelEntry {
    pub number: u32,
    pub label: &'static str,
    pub config: LevelConfig,
}

impl LevelConfig {
    /// Default Level 1 setup (120x30 grid, 5 arrows, gentle sine-shifting crosswind).
    pub fn level_1() -> Self {
        Self {
            grid: GridConfig::default(),
            mode: LevelMode::TargetRange,
            max_arrows: 5,
            archer_pos: Vec3::new(0.0, 0.0, 0.8),
            target: TargetConfig {
                pos: Vec3::new(16.0, 0.0, 1.5),
                rings: [
                    TargetRing {
                        radius: 0.45,
                        points: 10,
                    },
                    TargetRing {
                        radius: 0.95,
                        points: 5,
                    },
                    TargetRing {
                        radius: 1.45,
                        points: 2,
                    },
                ],
                motion: TargetMotion::Static,
                sprite: TargetSprite::Standing,
            },
            wind: WindConfig {
                base_x: 0.0,
                base_y: 0.3,
                amplitude_x: 0.4,
                amplitude_y: 1.6,
                pattern: WindPattern::Sine { frequency: 0.7 },
            },
            knight: KnightConfig::default(),
            pair: KnightPairConfig::default(),
            cube: CubeBossConfig::default(),
            gravity: 9.8,
            max_speed: 30.0,
            charge_rate: 0.85,
            max_hold_seconds: 3.0,
            round_duration_seconds: 15.0,
        }
    }

    /// Level 2 setup: identical to Level 1 except the target floats and patrols at constant speed.
    pub fn level_2() -> Self {
        let mut config = Self::level_1();
        config.target.pos = Vec3::new(16.0, 0.0, 2.2);
        config.target.motion = TargetMotion::FloatingPatrol {
            speed: 0.9,
            amplitude_y: 0.65,
            amplitude_z: 1.05,
        };
        config.target.sprite = TargetSprite::Floating;
        config
    }

    /// Level 3 setup: 2 poles on right, seagulls spawn left every 3s, 8 arrows, 25s timer.
    pub fn level_3() -> Self {
        let mut config = Self::level_1();
        config.mode = LevelMode::SeagullPoles;
        config.max_arrows = 8;
        config.round_duration_seconds = 25.0;
        config
    }
    /// Level 4 setup: armored knights march right-to-left, 2 headshots to kill, 12 arrows, 5 knights, 40s timer.
    pub fn level_4() -> Self {
        let mut config = Self::level_1();
        config.mode = LevelMode::KnightSiege;
        config.max_arrows = 12;
        config.round_duration_seconds = 40.0;
        config.knight = KnightConfig {
            spawn_x: 23.5,
            strike_distance_x: 5.4,
            walk_speed: 1.65,
            first_spawn_delay_seconds: 0.4,
            respawn_interval_seconds: 2.0,
            stagger_duration_seconds: 1.0,
            strike_duration_seconds: 0.45,
            vanish_duration_seconds: 1.55,
            archer_death_fade_seconds: 1.55,
            hit_half_width_x: 0.9,
            foot_top_z: 1.1,
            shield_top_z: 4.5,
            head_top_z: 6.4,
            max_knights: 5,
        };
        config
    }

    /// Level 5 setup: paired normal knight + kneeling praying knight summoning a circling seagull.
    pub fn level_5() -> Self {
        let mut config = Self::level_4();
        config.mode = LevelMode::KnightSummonerPair;
        config.max_arrows = 0; // Unlimited arrows
        config.round_duration_seconds = 60.0;
        config.knight.max_knights = 0;
        config.pair = KnightPairConfig::default();
        config
    }

    /// Level 6 setup: intro knight followed by rotating 6-face glass cube boss (120s timer, unlimited arrows).
    pub fn level_6() -> Self {
        let mut config = Self::level_4();
        config.mode = LevelMode::CubeBoss;
        config.max_arrows = 0; // Unlimited arrows
        config.cube = CubeBossConfig::default();
        config.round_duration_seconds = config.cube.boss_duration_seconds;
        config.knight.max_knights = 1;
        config
    }
}

/// Returns all selectable levels in menu order.
pub fn available_levels() -> [LevelEntry; 6] {
    [
        LevelEntry {
            number: 1,
            label: "LEVEL 1",
            config: LevelConfig::level_1(),
        },
        LevelEntry {
            number: 2,
            label: "LEVEL 2",
            config: LevelConfig::level_2(),
        },
        LevelEntry {
            number: 3,
            label: "LEVEL 3",
            config: LevelConfig::level_3(),
        },
        LevelEntry {
            number: 4,
            label: "LEVEL 4",
            config: LevelConfig::level_4(),
        },
        LevelEntry {
            number: 5,
            label: "LEVEL 5",
            config: LevelConfig::level_5(),
        },
        LevelEntry {
            number: 6,
            label: "LEVEL 6",
            config: LevelConfig::level_6(),
        },
    ]
}

/// Looks up a level configuration by 0-based menu index.
pub fn level_by_index(level_index: usize) -> Option<LevelConfig> {
    available_levels()
        .get(level_index)
        .map(|entry| entry.config)
}
