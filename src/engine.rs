use crate::levels::{
    available_levels, level_by_index, GridConfig, KnightConfig, LevelConfig, LevelMode,
    TargetConfig, TargetMotion, WindConfig, WindPattern,
};

/// 3D world vector (`x`: downrange, `y`: lateral, `z`: vertical height).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vec3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vec3 {
    pub const fn new(x: f32, y: f32, z: f32) -> Self {
        Self { x, y, z }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppScreen {
    StartMenu,
    LevelSelect,
    Settings,
    Playing,
    Paused,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArcherPose {
    Idle,
    Charging(u8),
    Release,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Arrow {
    pub pos: Vec3,
    pub vel: Vec3,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StuckArrow {
    pub pos: Vec3,
    pub local_offset: Vec3,
    pub angle: f32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PoleState {
    pub base_pos: Vec3,
    pub perch_height: f32,
    pub sprite_variant: u8,
    pub is_empty: bool,
}

impl PoleState {
    pub fn perch_pos(&self) -> Vec3 {
        Vec3::new(self.base_pos.x, self.base_pos.y, self.perch_height)
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SeagullPhase {
    Approaching { pole_index: usize },
    Waiting { wait_timer: f32 },
    Landing { pole_index: usize, timer: f32 },
    Perched { pole_index: usize, timer: f32 },
    TakingOff { pole_index: usize, timer: f32 },
    FlyingAway,
    Orbiting,
    Falling,
    Vanishing { fade_progress: f32 },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Seagull {
    pub pos: Vec3,
    pub vel: Vec3,
    pub facing_right: bool,
    pub travel_direction: f32,
    pub anim_time: f32,
    pub phase: SeagullPhase,
}

impl Seagull {
    pub fn reserved_pole(&self) -> Option<usize> {
        match self.phase {
            SeagullPhase::Approaching { pole_index }
            | SeagullPhase::Landing { pole_index, .. }
            | SeagullPhase::Perched { pole_index, .. }
            | SeagullPhase::TakingOff { pole_index, .. } => Some(pole_index),
            _ => None,
        }
    }

    pub fn is_perched_state(&self) -> bool {
        matches!(
            self.phase,
            SeagullPhase::Landing { .. }
                | SeagullPhase::Perched { .. }
                | SeagullPhase::TakingOff { .. }
        )
    }
}

fn default_level_3_poles() -> Vec<PoleState> {
    vec![
        PoleState {
            base_pos: Vec3::new(12.0, 0.0, 0.0),
            perch_height: 2.6,
            sprite_variant: 0,
            is_empty: true,
        },
        PoleState {
            base_pos: Vec3::new(16.0, 0.0, 0.0),
            perch_height: 2.3,
            sprite_variant: 1,
            is_empty: true,
        },
    ]
}

const SEAGULL_SPAWN_INTERVAL_SECONDS: f32 = 3.0;
const SEAGULL_PERCH_DURATION_SECONDS: f32 = 1.5;
const SEAGULL_WAIT_DURATION_SECONDS: f32 = 1.0;
const SEAGULL_TRANSITION_SECONDS: f32 = 0.35;
const SEAGULL_FLIGHT_SPEED: f32 = 5.4;
const SEAGULL_VANISH_DURATION_SECONDS: f32 = 0.9;
const HELMET_POP_MIN_POWER: f32 = 0.99;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnightHairVariant {
    Bald,
    ShortHair,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KnightHitZone {
    Head,
    Shield,
    Foot,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum KnightPhase {
    Walking,
    Staggered { timer: f32 },
    Striking { timer: f32 },
    Vanishing { fade_progress: f32 },
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Knight {
    pub pos: Vec3,
    pub helmet_on: bool,
    pub hair_variant: KnightHairVariant,
    pub guard_active: bool,
    pub guard_timer: f32,
    pub anim_time: f32,
    pub phase: KnightPhase,
    pub is_golden: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FallingHelmet {
    pub pos: Vec3,
    pub vel: Vec3,
    pub fade_progress: f32,
    pub is_golden: bool,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SplatterParticle {
    pub pos: Vec3,
    pub vel: Vec3,
    pub is_core: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SplatterAnchorMotion {
    StandingFallToKnees,
    KneelingCollapse,
    FixedPosition,
}

#[derive(Debug, Clone, PartialEq)]
pub struct HeadSplatter {
    pub start_origin: Vec3,
    pub origin: Vec3,
    pub elapsed_seconds: f32,
    pub duration_seconds: f32,
    pub vanish_duration_seconds: f32,
    pub anchor_motion: SplatterAnchorMotion,
    pub squirts_spawned: u32,
    pub seed: u32,
    pub particles: Vec<SplatterParticle>,
}

/// Normalized forward fall-to-knees collapse progress (`0.0..=1.0`) during knight `Vanishing`.
pub fn knight_fall_to_knees_progress(vanish_fade_progress: f32) -> f32 {
    const FALL_START_PROGRESS: f32 = 0.18;
    const FALL_END_PROGRESS: f32 = 0.56;
    ((vanish_fade_progress - FALL_START_PROGRESS) / (FALL_END_PROGRESS - FALL_START_PROGRESS))
        .clamp(0.0, 1.0)
}

/// Exact 6 RGB face colors sampled from `assets/cube/*.png`.
pub const CUBE_FACE_COLORS: [(u8, u8, u8); 6] = [
    (255, 72, 72),   // 0: Red (+X)
    (18, 155, 255),  // 1: Blue (-Z)
    (183, 173, 242), // 2: Lavender (+Y)
    (185, 42, 255),  // 3: Magenta (+Z)
    (159, 228, 47),  // 4: Lime (-X)
    (66, 54, 143),   // 5: Indigo (-Y)
];

/// Local-space vertices of each cube face in counter-clockwise outward winding order.
pub const CUBE_FACE_INDICES: [[usize; 4]; 6] = [
    [1, 5, 6, 2], // 0: +X (Red)
    [0, 3, 2, 1], // 1: -Z (Blue)
    [3, 7, 6, 2], // 2: +Y (Lavender)
    [4, 5, 6, 7], // 3: +Z (Magenta)
    [0, 4, 7, 3], // 4: -X (Lime)
    [0, 1, 5, 4], // 5: -Y (Indigo)
];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CubeBossPhase {
    WaitingForKnight,
    Entering,
    Active,
    TimeoutAttack,
    Defeated,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CubeBoss {
    pub pos: Vec3,
    pub rot_x: f32,
    pub rot_y: f32,
    pub rot_z: f32,
    pub spin_boost: f32,
    pub faces_intact: [bool; 6],
    pub regen_idle_timer: f32,
    pub phase: CubeBossPhase,
    pub entry_progress: f32,
    pub death_timer: f32,
}

impl CubeBoss {
    pub fn new(config: &crate::levels::CubeBossConfig) -> Self {
        Self {
            pos: Vec3::new(config.entry_spawn_x, 0.0, config.hover_z),
            rot_x: 0.42,
            rot_y: 0.58,
            rot_z: 0.12,
            spin_boost: 0.0,
            faces_intact: [true; 6],
            regen_idle_timer: 0.0,
            phase: CubeBossPhase::WaitingForKnight,
            entry_progress: 0.0,
            death_timer: 0.0,
        }
    }

    pub fn intact_face_count(&self) -> usize {
        self.faces_intact.iter().filter(|&&intact| intact).count()
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GlassShard {
    pub pos: Vec3,
    pub vel: Vec3,
    pub color: (u8, u8, u8),
    pub life: f32,
    pub max_life: f32,
}

/// Rotates a local vector by `(rot_x, rot_y, rot_z)` Euler angles.
pub fn rotate_cube_point(point: Vec3, rot_x: f32, rot_y: f32, rot_z: f32) -> Vec3 {
    let (sin_x, cos_x) = rot_x.sin_cos();
    let (sin_y, cos_y) = rot_y.sin_cos();
    let (sin_z, cos_z) = rot_z.sin_cos();

    // Rotate around X
    let y1 = point.y * cos_x - point.z * sin_x;
    let z1 = point.y * sin_x + point.z * cos_x;
    let x1 = point.x;

    // Rotate around Y
    let x2 = x1 * cos_y + z1 * sin_y;
    let z2 = -x1 * sin_y + z1 * cos_y;
    let y2 = y1;

    // Rotate around Z
    let x3 = x2 * cos_z - y2 * sin_z;
    let y3 = x2 * sin_z + y2 * cos_z;
    Vec3::new(x3, y3, z2)
}

/// Returns the 8 world-space corner vertices of the rotating cube boss.
pub fn cube_world_corners(cube: &CubeBoss, half_size: f32) -> [Vec3; 8] {
    let local_corners = [
        Vec3::new(-half_size, -half_size, -half_size), // 0
        Vec3::new(half_size, -half_size, -half_size),  // 1
        Vec3::new(half_size, half_size, -half_size),   // 2
        Vec3::new(-half_size, half_size, -half_size),  // 3
        Vec3::new(-half_size, -half_size, half_size),  // 4
        Vec3::new(half_size, -half_size, half_size),   // 5
        Vec3::new(half_size, half_size, half_size),    // 6
        Vec3::new(-half_size, half_size, half_size),   // 7
    ];
    let mut world = [Vec3::new(0.0, 0.0, 0.0); 8];
    for (idx, local) in local_corners.iter().enumerate() {
        let rotated = rotate_cube_point(*local, cube.rot_x, cube.rot_y, cube.rot_z);
        world[idx] = Vec3::new(
            cube.pos.x + rotated.x,
            cube.pos.y + rotated.y,
            cube.pos.z + rotated.z,
        );
    }
    world
}

fn dot_vec3(a: Vec3, b: Vec3) -> f32 {
    a.x * b.x + a.y * b.y + a.z * b.z
}

fn cross_vec3(a: Vec3, b: Vec3) -> Vec3 {
    Vec3::new(
        a.y * b.z - a.z * b.y,
        a.z * b.x - a.x * b.z,
        a.x * b.y - a.y * b.x,
    )
}

fn sub_vec3(a: Vec3, b: Vec3) -> Vec3 {
    Vec3::new(a.x - b.x, a.y - b.y, a.z - b.z)
}

/// Ray-triangle intersection (Möller–Trumbore) returning segment parameter `t` in `[0.0, 1.0]`.
fn segment_triangle_hit_t(
    seg_start: Vec3,
    seg_end: Vec3,
    v0: Vec3,
    v1: Vec3,
    v2: Vec3,
) -> Option<f32> {
    let dir = sub_vec3(seg_end, seg_start);
    let edge1 = sub_vec3(v1, v0);
    let edge2 = sub_vec3(v2, v0);
    let h = cross_vec3(dir, edge2);
    let det = dot_vec3(edge1, h);
    if det.abs() < 1e-6 {
        return None;
    }
    let inv_det = 1.0 / det;
    let s = sub_vec3(seg_start, v0);
    let u = inv_det * dot_vec3(s, h);
    if !(0.0..=1.0).contains(&u) {
        return None;
    }
    let q = cross_vec3(s, edge1);
    let v = inv_det * dot_vec3(dir, q);
    if v < 0.0 || u + v > 1.0 {
        return None;
    }
    let t = inv_det * dot_vec3(edge2, q);
    if (0.0..=1.0).contains(&t) {
        Some(t)
    } else {
        None
    }
}

/// Tests an arrow segment against all 6 rotating cube faces sorted front-to-back.
/// Broken faces are skipped so arrows pass straight through hollow gaps to hit intact faces behind them.
pub fn score_cube_face_hit(
    previous_position: Vec3,
    current_position: Vec3,
    cube: &CubeBoss,
    half_size: f32,
) -> Option<(usize, Vec3)> {
    // Expand hit radius slightly for comfortable 2.5D terminal playability while keeping 6-face mapping exact.
    let corners = cube_world_corners(cube, half_size * 1.15);
    let mut best_hit: Option<(f32, usize, Vec3)> = None;
    let seg_dir = sub_vec3(current_position, previous_position);

    for (face_index, indices) in CUBE_FACE_INDICES.iter().enumerate() {
        if !cube.faces_intact[face_index] {
            continue;
        }
        let v0 = corners[indices[0]];
        let v1 = corners[indices[1]];
        let v2 = corners[indices[2]];
        let v3 = corners[indices[3]];
        let hit_t = segment_triangle_hit_t(previous_position, current_position, v0, v1, v2)
            .or_else(|| segment_triangle_hit_t(previous_position, current_position, v0, v2, v3));
        if let Some(t) = hit_t {
            if best_hit.is_none_or(|(best_t, _, _)| t < best_t) {
                let hit_pos = Vec3::new(
                    previous_position.x + seg_dir.x * t,
                    previous_position.y + seg_dir.y * t,
                    previous_position.z + seg_dir.z * t,
                );
                best_hit = Some((t, face_index, hit_pos));
            }
        }
    }

    best_hit.map(|(_, face_index, hit_pos)| (face_index, hit_pos))
}

#[derive(Debug, Clone)]
pub struct GameState {
    pub config: LevelConfig,
    pub yaw: f32,
    pub pitch: f32,
    pub power: f32,
    pub hold_stamina: f32,
    pub charging: bool,
    pub recoil_timer: f32,
    pub arrows_left: u32,
    pub score: u32,
    pub last_hit: Option<u32>,
    pub arrow: Option<Arrow>,
    pub trail: Vec<Vec3>,
    pub stuck_arrows: Vec<StuckArrow>,
    pub poles: Vec<PoleState>,
    pub seagulls: Vec<Seagull>,
    pub seagull_spawn_timer: f32,
    pub seagull_spawn_count: u32,
    pub knight: Option<Knight>,
    pub praying_knight: Option<Knight>,
    pub praying_knight_kneeling: bool,
    pub praying_has_summoned_initial: bool,
    pub praying_summon_kneel_timer: f32,
    pub summoned_seagull_respawn_timer: f32,
    pub summoned_seagull_angle: f32,
    pub knight_spawn_timer: f32,
    pub knight_spawn_count: u32,
    pub golden_knight_spawn_index: u32,
    pub knight_round_seed: u32,
    pub cube_boss: Option<CubeBoss>,
    pub glass_shards: Vec<GlassShard>,
    pub falling_helmet: Option<FallingHelmet>,
    pub head_splatters: Vec<HeadSplatter>,
    pub arrow_bouncing: bool,
    pub arrow_launched_at_max_power: bool,
    pub archer_dead: bool,
    pub archer_fade_progress: f32,
    pub time: f32,
    pub round_time_remaining: f32,
    pub round_over: bool,
    pub screen: AppScreen,
    pub menu_index: usize,
    pub show_menu_highlight: bool,
    pub show_aim_arc: bool,
    pub current_level_index: usize,
}

impl GameState {
    fn pick_golden_knight_slot(round_seed: u32, max_knights: u32) -> u32 {
        if max_knights == 0 {
            return u32::MAX;
        }
        let mut seed = round_seed
            .wrapping_mul(747796405)
            .wrapping_add(2891336453);
        seed = ((seed >> ((seed >> 28).wrapping_add(4))) ^ seed).wrapping_mul(277803737);
        seed ^= seed >> 22;
        seed % max_knights
    }

    pub fn new(config: LevelConfig) -> Self {
        let (poles, seagull_spawn_timer) = if config.mode == LevelMode::SeagullPoles {
            (default_level_3_poles(), 0.4)
        } else {
            (Vec::new(), 0.0)
        };
        let knight_spawn_timer = if matches!(
            config.mode,
            LevelMode::KnightSiege | LevelMode::KnightSummonerPair | LevelMode::CubeBoss
        ) {
            config.knight.first_spawn_delay_seconds
        } else {
            0.0
        };
        let cube_boss = if config.mode == LevelMode::CubeBoss {
            Some(CubeBoss::new(&config.cube))
        } else {
            None
        };
        let golden_knight_spawn_index = Self::pick_golden_knight_slot(0, config.knight.max_knights);
        Self {
            arrows_left: config.max_arrows,
            config,
            yaw: 0.0,
            pitch: 0.22,
            power: 0.0,
            hold_stamina: 1.0,
            charging: false,
            recoil_timer: 0.0,
            score: 0,
            last_hit: None,
            arrow: None,
            trail: Vec::with_capacity(24),
            stuck_arrows: Vec::with_capacity(config.max_arrows as usize),
            poles,
            seagulls: Vec::with_capacity(6),
            seagull_spawn_timer,
            seagull_spawn_count: 0,
            knight: None,
            praying_knight: None,
            praying_knight_kneeling: false,
            praying_has_summoned_initial: false,
            praying_summon_kneel_timer: 0.0,
            summoned_seagull_respawn_timer: 0.0,
            summoned_seagull_angle: 0.0,
            knight_spawn_timer,
            knight_spawn_count: 0,
            golden_knight_spawn_index,
            knight_round_seed: 0,
            cube_boss,
            glass_shards: Vec::new(),
            falling_helmet: None,
            head_splatters: Vec::new(),
            arrow_bouncing: false,
            arrow_launched_at_max_power: false,
            archer_dead: false,
            archer_fade_progress: 0.0,
            time: 0.0,
            round_time_remaining: config.round_duration_seconds,
            round_over: false,
            screen: AppScreen::Playing,
            menu_index: 0,
            show_menu_highlight: true,
            show_aim_arc: true,
            current_level_index: 0,
        }
    }

    fn current_menu_item_count(&self) -> usize {
        match self.screen {
            AppScreen::LevelSelect => available_levels().len() + 1,
            AppScreen::Settings => 2,
            AppScreen::Paused => 4,
            AppScreen::Playing if self.round_over => {
                if self.next_level_index().is_some() {
                    4
                } else {
                    3
                }
            }
            _ => 3,
        }
    }

    pub fn menu_prev(&mut self) {
        let item_count = self.current_menu_item_count();
        self.menu_index = (self.menu_index + item_count - 1) % item_count;
        self.show_menu_highlight = true;
    }

    pub fn menu_next(&mut self) {
        let item_count = self.current_menu_item_count();
        self.menu_index = (self.menu_index + 1) % item_count;
        self.show_menu_highlight = true;
    }

    pub fn load_level(&mut self, level_config: LevelConfig) {
        let show_aim_arc = self.show_aim_arc;
        let show_menu_highlight = self.show_menu_highlight;
        let current_level_index = self.current_level_index;
        *self = Self::new(level_config);
        self.show_aim_arc = show_aim_arc;
        self.show_menu_highlight = show_menu_highlight;
        self.current_level_index = current_level_index;
        self.screen = AppScreen::Playing;
    }

    pub fn load_level_index(&mut self, level_index: usize) -> bool {
        if let Some(level_config) = level_by_index(level_index) {
            let show_aim_arc = self.show_aim_arc;
            *self = Self::new(level_config);
            self.show_aim_arc = show_aim_arc;
            self.current_level_index = level_index;
            self.screen = AppScreen::Playing;
            true
        } else {
            false
        }
    }

    pub fn next_level_index(&self) -> Option<usize> {
        let next_index = self.current_level_index + 1;
        if next_index < available_levels().len() {
            Some(next_index)
        } else {
            None
        }
    }

    pub fn pause(&mut self) {
        if self.screen == AppScreen::Playing && !self.round_over {
            self.screen = AppScreen::Paused;
            self.menu_index = 0;
            self.charging = false;
        }
    }

    pub fn resume(&mut self) {
        if self.screen == AppScreen::Paused {
            self.screen = AppScreen::Playing;
            self.menu_index = 0;
        }
    }

    pub fn archer_pose(&self) -> ArcherPose {
        if self.recoil_timer > 0.0 {
            ArcherPose::Release
        } else if self.charging {
            let draw_stage = if self.power < 0.4 {
                0
            } else if self.power < 0.75 {
                1
            } else {
                2
            };
            ArcherPose::Charging(draw_stage)
        } else {
            ArcherPose::Idle
        }
    }

    pub fn aim_delta(&mut self, yaw_delta: f32, pitch_delta: f32) {
        self.yaw = (self.yaw + yaw_delta).clamp(-0.65, 0.65);
        self.pitch = (self.pitch + pitch_delta).clamp(-0.2, 0.75);
    }

    pub fn current_target_pos(&self) -> Vec3 {
        target_position_at(&self.config.target, self.time)
    }

    /// World position at the archer's drawn bow hand where arrows nock, launch, and preview arcs start.
    pub fn arrow_spawn_pos(&self) -> Vec3 {
        Vec3::new(
            self.config.archer_pos.x + 2.4,
            self.config.archer_pos.y,
            self.config.archer_pos.z + 1.5,
        )
    }

    /// Maps mouse cursor `(cursor_column, cursor_row)` directly onto the target plane.
    /// In `SeagullPoles` mode, solves directly on the `y = 0.0` range plane where seagulls fly and perch.
    pub fn aim_from_cursor(&mut self, cursor_column: u16, cursor_row: u16) {
        let width_scale = self.config.grid.width as f32 / 120.0;
        let height_scale = self.config.grid.height as f32 / 30.0;
        let projection_scale = width_scale.min(height_scale).max(0.01);
        let origin_column = self.config.grid.width as f32 * 0.16;
        let origin_row = self.config.grid.height as f32 * 0.56;
        let spawn_position = self.arrow_spawn_pos();

        if matches!(
            self.config.mode,
            LevelMode::SeagullPoles
                | LevelMode::KnightSiege
                | LevelMode::KnightSummonerPair
                | LevelMode::CubeBoss
        ) {
            let aim_downrange_x =
                ((cursor_column as f32 - origin_column) / (5.0 * projection_scale)).max(0.5);
            let aim_height_z =
                (origin_row + aim_downrange_x * 0.45 * projection_scale - cursor_row as f32)
                    / (2.5 * projection_scale);
            let downrange_distance = (aim_downrange_x - spawn_position.x).max(0.5);
            let vertical_distance = aim_height_z - spawn_position.z;
            self.yaw = 0.0;
            self.pitch = (vertical_distance.atan2(downrange_distance) + 0.09).clamp(-0.2, 0.75);
            return;
        }

        let target_downrange_x = self.current_target_pos().x;
        let aim_lateral_y =
            target_downrange_x - (cursor_column as f32 - origin_column) / (5.0 * projection_scale);
        let aim_height_z = (origin_row
            + (target_downrange_x + aim_lateral_y) * 0.45 * projection_scale
            - cursor_row as f32)
            / (2.5 * projection_scale);

        let downrange_distance = (target_downrange_x - spawn_position.x).max(0.1);
        let lateral_distance = aim_lateral_y - spawn_position.y;
        let vertical_distance = aim_height_z - spawn_position.z;
        let ground_distance = (downrange_distance * downrange_distance
            + lateral_distance * lateral_distance)
            .sqrt();

        self.yaw = lateral_distance.atan2(downrange_distance).clamp(-0.65, 0.65);
        // Add slight gravity lead (+0.11 rad) so ~75% power arcs naturally onto the cursor
        self.pitch = (vertical_distance.atan2(ground_distance) + 0.11).clamp(-0.2, 0.75);
    }

    pub fn has_unlimited_arrows(&self) -> bool {
        self.config.max_arrows == 0
    }

    pub fn has_arrow_available(&self) -> bool {
        self.has_unlimited_arrows() || self.arrows_left > 0
    }

    pub fn start_charge(&mut self) {
        if self.screen == AppScreen::Playing
            && self.arrow.is_none()
            && !self.round_over
            && !self.archer_dead
            && self.has_arrow_available()
            && !self.charging
        {
            self.charging = true;
            self.power = 0.1;
            self.hold_stamina = 1.0;
        }
    }

    pub fn release_fire(&mut self) {
        if self.screen == AppScreen::Playing
            && !self.round_over
            && !self.archer_dead
            && self.charging
            && self.arrow.is_none()
            && self.has_arrow_available()
        {
            self.charging = false;
            self.recoil_timer = 0.28;
            if !self.has_unlimited_arrows() {
                self.arrows_left -= 1;
            }
            self.arrow_bouncing = false;
            self.arrow_launched_at_max_power = self.power >= HELMET_POP_MIN_POWER;
            self.last_hit = None;
            self.trail.clear();
            let initial_velocity =
                launch_velocity(self.yaw, self.pitch, self.power, self.config.max_speed);
            self.arrow = Some(Arrow {
                pos: self.arrow_spawn_pos(),
                vel: initial_velocity,
            });
            self.power = 0.0;
            self.hold_stamina = 1.0;
        }
    }

    pub fn tick(&mut self, delta_seconds: f32) {
        if self.screen == AppScreen::Paused {
            return;
        }
        self.time += delta_seconds;
        if self.recoil_timer > 0.0 {
            self.recoil_timer = (self.recoil_timer - delta_seconds).max(0.0);
        }
        if self.screen == AppScreen::Playing && !self.round_over {
            let hold_cube_timer = self.config.mode == LevelMode::CubeBoss
                && matches!(
                    self.cube_boss.as_ref().map(|cube| cube.phase),
                    Some(CubeBossPhase::WaitingForKnight | CubeBossPhase::TimeoutAttack)
                );
            if !hold_cube_timer {
                self.round_time_remaining = (self.round_time_remaining - delta_seconds).max(0.0);
                if self.round_time_remaining <= 0.0 {
                    if self.config.mode == LevelMode::CubeBoss {
                        if let Some(cube) = &mut self.cube_boss {
                            if matches!(
                                cube.phase,
                                CubeBossPhase::Entering | CubeBossPhase::Active
                            ) {
                                cube.phase = CubeBossPhase::TimeoutAttack;
                                cube.spin_boost = self.config.cube.death_spin_speed;
                                self.charging = false;
                                self.power = 0.0;
                            }
                        }
                    } else {
                        self.round_over = true;
                        self.menu_index = 0;
                        self.charging = false;
                        self.power = 0.0;
                        return;
                    }
                }
            }
            if self.config.mode == LevelMode::SeagullPoles {
                self.update_seagulls(delta_seconds);
            } else if self.config.mode == LevelMode::KnightSiege {
                self.update_knight_siege(delta_seconds);
            } else if self.config.mode == LevelMode::KnightSummonerPair {
                self.update_knight_summoner_pair(delta_seconds);
            } else if self.config.mode == LevelMode::CubeBoss {
                self.update_cube_boss(delta_seconds);
            }
            self.update_head_splatters(delta_seconds);
            self.update_glass_shards(delta_seconds);
        }
        if self.charging {
            let drain_multiplier = 0.6 + 0.8 * self.power;
            let hold_duration = self.config.max_hold_seconds.max(0.1);
            self.hold_stamina =
                (self.hold_stamina - (delta_seconds * drain_multiplier) / hold_duration).max(0.0);
            self.power = (self.power + self.config.charge_rate * delta_seconds).min(1.0);

            if self.hold_stamina <= 0.0 {
                // Tired auto-release with slight deterministic fatigue wobble
                let fatigue_wobble = (self.time * 19.0).sin() * 0.06;
                self.aim_delta(fatigue_wobble * 0.6, fatigue_wobble);
                self.release_fire();
            }
        } else if self.hold_stamina < 1.0 {
            self.hold_stamina = (self.hold_stamina + delta_seconds * 0.8).min(1.0);
        }
        if let Some(mut active_arrow) = self.arrow {
            let previous_position = active_arrow.pos;
            let current_wind = wind_at(&self.config.wind, self.time);
            step_arrow(&mut active_arrow, current_wind, self.config.gravity, delta_seconds);
            if self.trail.len() >= 24 {
                self.trail.remove(0);
            }
            self.trail.push(active_arrow.pos);

            if self.config.mode == LevelMode::SeagullPoles {
                let mut hit_points_result = None;
                for seagull in &mut self.seagulls {
                    if let Some(points) =
                        score_seagull_hit(previous_position, active_arrow.pos, seagull)
                    {
                        if let Some(pole_index) = seagull.reserved_pole() {
                            if let Some(pole) = self.poles.get_mut(pole_index) {
                                pole.is_empty = true;
                            }
                        }
                        seagull.phase = SeagullPhase::Falling;
                        seagull.vel = Vec3::new(1.2, 0.0, -1.5);
                        hit_points_result = Some(points);
                        break;
                    }
                }
                if let Some(hit_points) = hit_points_result {
                    self.score += hit_points;
                    self.last_hit = Some(hit_points);
                    self.arrow = None;
                    if self.arrows_left == 0 {
                        self.round_over = true;
                        self.menu_index = 0;
                    }
                } else if active_arrow.pos.z <= 0.0 || active_arrow.pos.x > 22.0 {
                    self.last_hit = Some(0);
                    self.arrow = None;
                    if self.arrows_left == 0 {
                        self.round_over = true;
                        self.menu_index = 0;
                    }
                } else {
                    self.arrow = Some(active_arrow);
                }
                return;
            }

            if self.config.mode == LevelMode::KnightSiege
                || (self.config.mode == LevelMode::CubeBoss
                    && matches!(
                        self.cube_boss.as_ref().map(|cube| cube.phase),
                        Some(CubeBossPhase::WaitingForKnight)
                    ))
            {
                if !self.arrow_bouncing {
                    if let Some(mut knight) = self.knight {
                        let knight_config = self.config.knight;
                        if let Some(hit_zone) = score_knight_hit(
                            previous_position,
                            active_arrow.pos,
                            &knight,
                            &knight_config,
                        ) {
                            let (arrow_consumed, killed) = self.apply_knight_arrow_hit(
                                &mut knight,
                                hit_zone,
                                &mut active_arrow,
                                knight_config.head_top_z - 1.0,
                            );
                            if killed {
                                self.knight_spawn_timer =
                                    self.config.knight.respawn_interval_seconds;
                            }
                            self.knight = Some(knight);
                            if arrow_consumed {
                                self.arrow_launched_at_max_power = false;
                                self.arrow = None;
                                if !self.has_unlimited_arrows() && self.arrows_left == 0 {
                                    self.round_over = true;
                                    self.menu_index = 0;
                                }
                                return;
                            }
                        }
                    }
                }
                if active_arrow.pos.z <= 0.0
                    || active_arrow.pos.x > 22.0
                    || active_arrow.pos.x < -3.0
                {
                    if !self.arrow_bouncing {
                        self.last_hit = Some(0);
                    }
                    self.arrow_bouncing = false;
                    self.arrow_launched_at_max_power = false;
                    self.arrow = None;
                    if !self.has_unlimited_arrows() && self.arrows_left == 0 {
                        self.round_over = true;
                        self.menu_index = 0;
                    }
                } else {
                    self.arrow = Some(active_arrow);
                }
                return;
            }

            if self.config.mode == LevelMode::CubeBoss {
                if let Some(mut cube) = self.cube_boss.clone() {
                    if cube.phase == CubeBossPhase::Active {
                        if let Some((face_index, hit_position)) = score_cube_face_hit(
                            previous_position,
                            active_arrow.pos,
                            &cube,
                            self.config.cube.half_size,
                        ) {
                            cube.faces_intact[face_index] = false;
                            cube.regen_idle_timer = 0.0;
                            cube.spin_boost = self.config.cube.hit_spin_boost;
                            self.spawn_glass_shards(
                                hit_position,
                                CUBE_FACE_COLORS[face_index],
                                12,
                            );
                            if cube.intact_face_count() == 0 {
                                cube.phase = CubeBossPhase::Defeated;
                                self.score += self.config.cube.points_per_face
                                    + self.config.cube.defeat_bonus_points;
                                self.last_hit = Some(
                                    self.config.cube.points_per_face
                                        + self.config.cube.defeat_bonus_points,
                                );
                                self.spawn_glass_shards(
                                    cube.pos,
                                    CUBE_FACE_COLORS[face_index],
                                    24,
                                );
                                self.round_over = true;
                                self.menu_index = 0;
                            } else {
                                self.score += self.config.cube.points_per_face;
                                self.last_hit = Some(self.config.cube.points_per_face);
                            }
                            self.cube_boss = Some(cube);
                            self.arrow_launched_at_max_power = false;
                            self.arrow = None;
                            return;
                        }
                    }
                }
                if active_arrow.pos.z <= 0.0
                    || active_arrow.pos.x > 24.0
                    || active_arrow.pos.x < -3.0
                {
                    if !self.arrow_bouncing {
                        self.last_hit = Some(0);
                    }
                    self.arrow_bouncing = false;
                    self.arrow_launched_at_max_power = false;
                    self.arrow = None;
                } else {
                    self.arrow = Some(active_arrow);
                }
                return;
            }

            if self.config.mode == LevelMode::KnightSummonerPair {
                if !self.arrow_bouncing {
                    // 1. Check circling protective seagull first
                    let mut hit_seagull = false;
                    for seagull in &mut self.seagulls {
                        if matches!(seagull.phase, SeagullPhase::Orbiting)
                            && score_seagull_hit(previous_position, active_arrow.pos, seagull)
                                .is_some()
                        {
                            seagull.phase = SeagullPhase::Falling;
                            seagull.vel = Vec3::new(1.2, 0.0, -1.5);
                            hit_seagull = true;
                            break;
                        }
                    }
                    if hit_seagull {
                        self.score += 10;
                        self.last_hit = Some(10);
                        self.praying_has_summoned_initial = true;
                        self.summoned_seagull_respawn_timer =
                            self.config.pair.seagull_resummon_delay_seconds;
                        self.arrow = None;
                        return;
                    }

                    // 2. Check front normal knight
                    if let Some(mut front_knight) = self.knight {
                        let knight_config = self.config.knight;
                        if let Some(hit_zone) = score_knight_hit(
                            previous_position,
                            active_arrow.pos,
                            &front_knight,
                            &knight_config,
                        ) {
                            let (arrow_consumed, killed) = self.apply_knight_arrow_hit(
                                &mut front_knight,
                                hit_zone,
                                &mut active_arrow,
                                knight_config.head_top_z - 1.0,
                            );
                            self.knight = Some(front_knight);
                            if killed {
                                // Front knight death does NOT release the seagull; it stays with the praying knight
                                self.schedule_pair_respawn_if_cleared();
                            }
                            if arrow_consumed {
                                self.arrow = None;
                                return;
                            }
                        }
                    }

                    // 3. Check praying knight (lower kneeling hitboxes while kneeling)
                    if !self.arrow_bouncing {
                        if let Some(mut summoner) = self.praying_knight {
                            let summoner_config = self.praying_knight_hit_config();
                            if let Some(hit_zone) = score_knight_hit(
                                previous_position,
                                active_arrow.pos,
                                &summoner,
                                &summoner_config,
                            ) {
                                let (arrow_consumed, killed) = self.apply_knight_arrow_hit(
                                    &mut summoner,
                                    hit_zone,
                                    &mut active_arrow,
                                    summoner_config.head_top_z - 0.8,
                                );
                                self.praying_knight = Some(summoner);
                                if killed {
                                    self.release_orbiting_seagulls();
                                    self.schedule_pair_respawn_if_cleared();
                                }
                                if arrow_consumed {
                                    self.arrow = None;
                                    return;
                                }
                            }
                        }
                    }
                }
                if active_arrow.pos.z <= 0.0
                    || active_arrow.pos.x > 24.0
                    || active_arrow.pos.x < -3.0
                {
                    if !self.arrow_bouncing {
                        self.last_hit = Some(0);
                    }
                    self.arrow_bouncing = false;
                    self.arrow = None;
                } else {
                    self.arrow = Some(active_arrow);
                }
                return;
            }

            let mut active_target = self.config.target;
            active_target.pos = self.current_target_pos();
            if let Some((hit_points, hit_position)) =
                score_target_hit_pos(previous_position, active_arrow.pos, &active_target)
            {
                let impact_angle = arrow_screen_angle(&active_arrow, &self.config.grid);
                self.score += hit_points;
                self.last_hit = Some(hit_points);
                self.stuck_arrows.push(StuckArrow {
                    pos: hit_position,
                    local_offset: Vec3::new(
                        hit_position.x - active_target.pos.x,
                        hit_position.y - active_target.pos.y,
                        hit_position.z - active_target.pos.z,
                    ),
                    angle: impact_angle,
                });
                self.arrow = None;
                if self.arrows_left == 0 {
                    self.round_over = true;
                    self.menu_index = 0;
                }
            } else if active_arrow.pos.z <= 0.0
                || active_arrow.pos.x > active_target.pos.x + 4.0
            {
                self.last_hit = Some(0);
                self.arrow = None;
                if self.arrows_left == 0 {
                    self.round_over = true;
                    self.menu_index = 0;
                }
            } else {
                self.arrow = Some(active_arrow);
            }
        }
    }

    /// Generates predicted ballistic arc, optional target-ring hit `(points, pos)`, and ground landing `pos`.
    pub fn preview_trajectory_with_hit(
        &self,
        step_count: usize,
    ) -> (Vec<Vec3>, Option<(u32, Vec3)>, Option<Vec3>) {
        let preview_power = if self.charging { self.power } else { 0.75 };
        let mut simulated_arrow = Arrow {
            pos: self.arrow_spawn_pos(),
            vel: launch_velocity(self.yaw, self.pitch, preview_power, self.config.max_speed),
        };
        let current_wind = wind_at(&self.config.wind, self.time);
        let simulation_step_seconds = 0.035;
        let mut arc_points = Vec::with_capacity(step_count);
        let mut active_target = self.config.target;
        active_target.pos = self.current_target_pos();
        for _ in 0..step_count {
            let previous_position = simulated_arrow.pos;
            step_arrow(
                &mut simulated_arrow,
                current_wind,
                self.config.gravity,
                simulation_step_seconds,
            );
            if self.config.mode == LevelMode::SeagullPoles {
                for seagull in &self.seagulls {
                    if let Some(hit_points) =
                        score_seagull_hit(previous_position, simulated_arrow.pos, seagull)
                    {
                        arc_points.push(simulated_arrow.pos);
                        return (arc_points, Some((hit_points, simulated_arrow.pos)), None);
                    }
                }
            } else if self.config.mode == LevelMode::KnightSiege {
                if let Some(knight) = &self.knight {
                    if let Some(hit_zone) = score_knight_hit(
                        previous_position,
                        simulated_arrow.pos,
                        knight,
                        &self.config.knight,
                    ) {
                        let preview_points = match hit_zone {
                            KnightHitZone::Head => {
                                knight_head_preview_points(knight, preview_power)
                            }
                            KnightHitZone::Shield | KnightHitZone::Foot => 0,
                        };
                        arc_points.push(simulated_arrow.pos);
                        return (
                            arc_points,
                            Some((preview_points, simulated_arrow.pos)),
                            None,
                        );
                    }
                }
            } else if self.config.mode == LevelMode::KnightSummonerPair {
                for seagull in &self.seagulls {
                    if matches!(seagull.phase, SeagullPhase::Orbiting)
                        && score_seagull_hit(previous_position, simulated_arrow.pos, seagull)
                            .is_some()
                    {
                        arc_points.push(simulated_arrow.pos);
                        return (arc_points, Some((10, simulated_arrow.pos)), None);
                    }
                }
                if let Some(knight) = &self.knight {
                    if let Some(hit_zone) = score_knight_hit(
                        previous_position,
                        simulated_arrow.pos,
                        knight,
                        &self.config.knight,
                    ) {
                        let preview_points = match hit_zone {
                            KnightHitZone::Head => {
                                knight_head_preview_points(knight, preview_power)
                            }
                            KnightHitZone::Shield | KnightHitZone::Foot => 0,
                        };
                        arc_points.push(simulated_arrow.pos);
                        return (
                            arc_points,
                            Some((preview_points, simulated_arrow.pos)),
                            None,
                        );
                    }
                }
                if let Some(summoner) = &self.praying_knight {
                    let summoner_config = self.praying_knight_hit_config();
                    if let Some(hit_zone) = score_knight_hit(
                        previous_position,
                        simulated_arrow.pos,
                        summoner,
                        &summoner_config,
                    ) {
                        let preview_points = match hit_zone {
                            KnightHitZone::Head => {
                                knight_head_preview_points(summoner, preview_power)
                            }
                            KnightHitZone::Shield | KnightHitZone::Foot => 0,
                        };
                        arc_points.push(simulated_arrow.pos);
                        return (
                            arc_points,
                            Some((preview_points, simulated_arrow.pos)),
                            None,
                        );
                    }
                }
            } else if self.config.mode == LevelMode::CubeBoss {
                if matches!(
                    self.cube_boss.as_ref().map(|cube| cube.phase),
                    Some(CubeBossPhase::WaitingForKnight)
                ) {
                    if let Some(knight) = &self.knight {
                        if let Some(hit_zone) = score_knight_hit(
                            previous_position,
                            simulated_arrow.pos,
                            knight,
                            &self.config.knight,
                        ) {
                            let preview_points = match hit_zone {
                                KnightHitZone::Head => {
                                    knight_head_preview_points(knight, preview_power)
                                }
                                KnightHitZone::Shield | KnightHitZone::Foot => 0,
                            };
                            arc_points.push(simulated_arrow.pos);
                            return (
                                arc_points,
                                Some((preview_points, simulated_arrow.pos)),
                                None,
                            );
                        }
                    }
                } else if let Some(cube) = &self.cube_boss {
                    if cube.phase == CubeBossPhase::Active {
                        if let Some((_, hit_position)) = score_cube_face_hit(
                            previous_position,
                            simulated_arrow.pos,
                            cube,
                            self.config.cube.half_size,
                        ) {
                            arc_points.push(hit_position);
                            return (
                                arc_points,
                                Some((self.config.cube.points_per_face, hit_position)),
                                None,
                            );
                        }
                    }
                }
            } else if let Some((hit_points, hit_position)) = score_target_hit_pos(
                previous_position,
                simulated_arrow.pos,
                &active_target,
            ) {
                arc_points.push(hit_position);
                return (arc_points, Some((hit_points, hit_position)), None);
            }
            if simulated_arrow.pos.z <= 0.0 {
                let ground_landing_position =
                    Vec3::new(simulated_arrow.pos.x, simulated_arrow.pos.y, 0.0);
                arc_points.push(ground_landing_position);
                return (arc_points, None, Some(ground_landing_position));
            }
            let max_preview_x = if matches!(
                self.config.mode,
                LevelMode::SeagullPoles
                    | LevelMode::KnightSiege
                    | LevelMode::KnightSummonerPair
                    | LevelMode::CubeBoss
            ) {
                24.0
            } else {
                active_target.pos.x + 2.0
            };
            if simulated_arrow.pos.x > max_preview_x {
                break;
            }
            arc_points.push(simulated_arrow.pos);
        }
        (arc_points, None, None)
    }

    /// Generates predicted ballistic arc points from the bow using current aim and power (or 0.75 nominal).
    pub fn preview_trajectory(&self, step_count: usize) -> Vec<Vec3> {
        self.preview_trajectory_with_hit(step_count).0
    }

    fn nearest_empty_pole_index(&self, origin_x: f32) -> Option<usize> {
        self.poles
            .iter()
            .enumerate()
            .filter(|(_, pole)| pole.is_empty)
            .min_by(|(_, left_pole), (_, right_pole)| {
                let left_distance = (left_pole.base_pos.x - origin_x).abs();
                let right_distance = (right_pole.base_pos.x - origin_x).abs();
                left_distance.total_cmp(&right_distance)
            })
            .map(|(index, _)| index)
    }

    fn next_seagull_direction(&self) -> f32 {
        // Alternate deterministically with a frame-rate-independent pseudo-random twist
        let mut seed = self
            .seagull_spawn_count
            .wrapping_mul(747796405)
            .wrapping_add(2891336453);
        seed = ((seed >> ((seed >> 28).wrapping_add(4))) ^ seed).wrapping_mul(277803737);
        seed ^= seed >> 22;
        if (self.seagull_spawn_count + (seed & 1)) % 2 == 0 {
            1.0
        } else {
            -1.0
        }
    }

    fn spawn_seagull(&mut self) {
        let travel_direction = self.next_seagull_direction();
        self.seagull_spawn_count = self.seagull_spawn_count.wrapping_add(1);
        let going_right = travel_direction > 0.0;
        let spawn_x = if going_right { -3.0 } else { 22.0 };
        let free_pole_index = self.nearest_empty_pole_index(spawn_x);
        let spawn_position = Vec3::new(spawn_x, 0.0, 3.8);
        let phase = if let Some(pole_index) = free_pole_index {
            self.poles[pole_index].is_empty = false;
            SeagullPhase::Approaching { pole_index }
        } else {
            SeagullPhase::Waiting { wait_timer: 0.0 }
        };
        self.seagulls.push(Seagull {
            pos: spawn_position,
            vel: Vec3::new(SEAGULL_FLIGHT_SPEED * travel_direction, 0.0, 0.0),
            facing_right: going_right,
            travel_direction,
            anim_time: 0.0,
            phase,
        });
    }

    fn update_seagulls(&mut self, delta_seconds: f32) {
        self.seagull_spawn_timer -= delta_seconds;
        if self.seagull_spawn_timer <= 0.0 {
            self.spawn_seagull();
            self.seagull_spawn_timer = SEAGULL_SPAWN_INTERVAL_SECONDS;
        }

        let mut index = 0;
        while index < self.seagulls.len() {
            let mut remove_current = false;
            let current_x = self.seagulls[index].pos.x;
            let free_pole_if_needed = self.nearest_empty_pole_index(current_x);
            let mut claim_pole: Option<usize> = None;
            let mut release_pole: Option<usize> = None;

            {
                let seagull = &mut self.seagulls[index];
                seagull.anim_time += delta_seconds;

                match seagull.phase {
                    SeagullPhase::Approaching { pole_index } => {
                        let destination = self.poles[pole_index].perch_pos();
                        let dx = destination.x - seagull.pos.x;
                        let dy = destination.y - seagull.pos.y;
                        let dz = destination.z - seagull.pos.z;
                        let distance = (dx * dx + dy * dy + dz * dz).sqrt();
                        let step = SEAGULL_FLIGHT_SPEED * delta_seconds;
                        if distance <= step + 0.15 {
                            seagull.pos = destination;
                            seagull.vel = Vec3::new(0.0, 0.0, 0.0);
                            seagull.phase = SeagullPhase::Landing {
                                pole_index,
                                timer: SEAGULL_TRANSITION_SECONDS,
                            };
                        } else {
                            let direction_x = dx / distance;
                            seagull.vel = Vec3::new(
                                direction_x * SEAGULL_FLIGHT_SPEED,
                                (dy / distance) * SEAGULL_FLIGHT_SPEED,
                                (dz / distance) * SEAGULL_FLIGHT_SPEED,
                            );
                            seagull.pos.x += seagull.vel.x * delta_seconds;
                            seagull.pos.y += seagull.vel.y * delta_seconds;
                            seagull.pos.z += seagull.vel.z * delta_seconds;
                            seagull.facing_right = direction_x >= 0.0;
                        }
                    }
                    SeagullPhase::Waiting { mut wait_timer } => {
                        wait_timer += delta_seconds;
                        if let Some(pole_index) = free_pole_if_needed {
                            claim_pole = Some(pole_index);
                            seagull.phase = SeagullPhase::Approaching { pole_index };
                        } else if wait_timer >= SEAGULL_WAIT_DURATION_SECONDS {
                            seagull.facing_right = seagull.travel_direction > 0.0;
                            seagull.vel = Vec3::new(
                                SEAGULL_FLIGHT_SPEED * seagull.travel_direction,
                                0.0,
                                0.4,
                            );
                            seagull.phase = SeagullPhase::FlyingAway;
                        } else {
                            // Circle gently above waiting zone
                            let hover_target_x = 8.5 + (seagull.anim_time * 3.0).cos() * 1.4;
                            let dx = hover_target_x - seagull.pos.x;
                            seagull.facing_right = dx >= -0.05;
                            seagull.pos.x += dx.clamp(
                                -SEAGULL_FLIGHT_SPEED * delta_seconds,
                                SEAGULL_FLIGHT_SPEED * delta_seconds,
                            );
                            seagull.pos.z = 3.8 + (seagull.anim_time * 3.2).sin() * 0.35;
                            seagull.phase = SeagullPhase::Waiting { wait_timer };
                        }
                    }
                    SeagullPhase::Landing { pole_index, timer } => {
                        let next_timer = timer - delta_seconds;
                        if next_timer <= 0.0 {
                            seagull.phase = SeagullPhase::Perched {
                                pole_index,
                                timer: SEAGULL_PERCH_DURATION_SECONDS,
                            };
                        } else {
                            seagull.phase = SeagullPhase::Landing {
                                pole_index,
                                timer: next_timer,
                            };
                        }
                    }
                    SeagullPhase::Perched { pole_index, timer } => {
                        let next_timer = timer - delta_seconds;
                        if next_timer <= 0.0 {
                            seagull.facing_right = seagull.travel_direction > 0.0;
                            seagull.phase = SeagullPhase::TakingOff {
                                pole_index,
                                timer: SEAGULL_TRANSITION_SECONDS,
                            };
                        } else {
                            seagull.phase = SeagullPhase::Perched {
                                pole_index,
                                timer: next_timer,
                            };
                        }
                    }
                    SeagullPhase::TakingOff { pole_index, timer } => {
                        let next_timer = timer - delta_seconds;
                        seagull.pos.z += 1.6 * delta_seconds;
                        seagull.pos.x += 2.2 * seagull.travel_direction * delta_seconds;
                        if next_timer <= 0.0 {
                            release_pole = Some(pole_index);
                            seagull.facing_right = seagull.travel_direction > 0.0;
                            seagull.vel = Vec3::new(
                                SEAGULL_FLIGHT_SPEED * seagull.travel_direction,
                                0.0,
                                0.8,
                            );
                            seagull.phase = SeagullPhase::FlyingAway;
                        } else {
                            seagull.phase = SeagullPhase::TakingOff {
                                pole_index,
                                timer: next_timer,
                            };
                        }
                    }
                    SeagullPhase::FlyingAway => {
                        seagull.facing_right = seagull.travel_direction > 0.0;
                        seagull.pos.x += seagull.vel.x * delta_seconds;
                        seagull.pos.z += seagull.vel.z * delta_seconds;
                        if (seagull.travel_direction > 0.0 && seagull.pos.x > 22.0)
                            || (seagull.travel_direction < 0.0 && seagull.pos.x < -4.0)
                        {
                            remove_current = true;
                        }
                    }
                    SeagullPhase::Orbiting => {}
                    SeagullPhase::Falling => {
                        seagull.vel.z -= self.config.gravity * delta_seconds;
                        seagull.pos.x += seagull.vel.x * delta_seconds;
                        seagull.pos.z += seagull.vel.z * delta_seconds;
                        if seagull.pos.z <= 0.0 {
                            seagull.pos.z = 0.0;
                            seagull.vel = Vec3::new(0.0, 0.0, 0.0);
                            seagull.phase = SeagullPhase::Vanishing { fade_progress: 0.0 };
                        }
                    }
                    SeagullPhase::Vanishing { fade_progress } => {
                        let next_fade =
                            fade_progress + delta_seconds / SEAGULL_VANISH_DURATION_SECONDS;
                        if next_fade >= 1.0 {
                            remove_current = true;
                        } else {
                            seagull.phase = SeagullPhase::Vanishing {
                                fade_progress: next_fade,
                            };
                        }
                    }
                }
            }

            if let Some(pole_index) = claim_pole {
                if let Some(pole) = self.poles.get_mut(pole_index) {
                    pole.is_empty = false;
                }
            }
            if let Some(pole_index) = release_pole {
                if let Some(pole) = self.poles.get_mut(pole_index) {
                    pole.is_empty = true;
                }
            }
            if remove_current {
                self.seagulls.remove(index);
            } else {
                index += 1;
            }
        }
    }

    fn next_knight_hair_variant(&self) -> KnightHairVariant {
        let mut seed = self
            .knight_spawn_count
            .wrapping_mul(747796405)
            .wrapping_add(2891336453);
        seed = ((seed >> ((seed >> 28).wrapping_add(4))) ^ seed).wrapping_mul(277803737);
        seed ^= seed >> 22;
        if seed & 1 == 0 {
            KnightHairVariant::Bald
        } else {
            KnightHairVariant::ShortHair
        }
    }

    fn append_blood_fountain_squirt(
        origin: Vec3,
        seed: u32,
        squirt_index: u32,
        particles: &mut Vec<SplatterParticle>,
    ) {
        let mut hash_state = seed
            .wrapping_mul(747796405)
            .wrapping_add(squirt_index.wrapping_mul(2654435761))
            .wrapping_add(2891336453);
        let (particle_count, min_vertical_speed, max_vertical_speed, max_horizontal_spread) =
            match squirt_index {
                0 => (14usize, 5.8_f32, 10.5_f32, 4.2_f32),
                1 => (12usize, 4.6_f32, 8.4_f32, 3.4_f32),
                _ => (9usize, 3.2_f32, 6.2_f32, 2.6_f32),
            };

        for particle_index in 0..particle_count {
            hash_state = hash_state
                .wrapping_mul(1664525)
                .wrapping_add(1013904223);
            let random_unit_x = (hash_state & 0xFFFF) as f32 / 65535.0;
            hash_state = hash_state
                .wrapping_mul(1664525)
                .wrapping_add(1013904223);
            let random_unit_z = (hash_state & 0xFFFF) as f32 / 65535.0;

            let centered_fan = (random_unit_x - 0.42) * 2.0;
            let horizontal_speed = centered_fan * max_horizontal_spread;
            let vertical_speed =
                min_vertical_speed + random_unit_z * (max_vertical_speed - min_vertical_speed);
            let is_core = particle_index < particle_count / 2 + 1;

            particles.push(SplatterParticle {
                pos: origin,
                vel: Vec3::new(horizontal_speed, 0.0, vertical_speed),
                is_core,
            });
        }
    }

    fn spawn_head_splatter(
        &mut self,
        origin: Vec3,
        seed: u32,
        anchor_motion: SplatterAnchorMotion,
    ) {
        let burst_seed = seed.wrapping_add(self.head_splatters.len() as u32 * 97);
        let mut particles = Vec::with_capacity(35);
        Self::append_blood_fountain_squirt(origin, burst_seed, 0, &mut particles);

        self.head_splatters.push(HeadSplatter {
            start_origin: origin,
            origin,
            elapsed_seconds: 0.0,
            duration_seconds: 1.65,
            vanish_duration_seconds: self.config.knight.vanish_duration_seconds.max(0.05),
            anchor_motion,
            squirts_spawned: 1,
            seed: burst_seed,
            particles,
        });
    }

    fn trigger_archer_death_with_splatter(&mut self) {
        self.archer_dead = true;
        self.archer_fade_progress = 0.0;
        self.charging = false;
        self.power = 0.0;
        let archer_neck_origin = Vec3::new(
            self.config.archer_pos.x + 0.6,
            self.config.archer_pos.y,
            self.config.archer_pos.z + 2.0,
        );
        self.spawn_head_splatter(
            archer_neck_origin,
            self.knight_spawn_count.wrapping_add(17),
            SplatterAnchorMotion::FixedPosition,
        );
    }

    fn update_head_splatters(&mut self, delta_seconds: f32) {
        let gravity = self.config.gravity;
        let squirt_trigger_times = [0.0_f32, 0.35, 0.72];
        for splatter in &mut self.head_splatters {
            splatter.elapsed_seconds += delta_seconds;
            let vanish_progress =
                (splatter.elapsed_seconds / splatter.vanish_duration_seconds.max(0.05))
                    .clamp(0.0, 1.0);
            let fall_progress = knight_fall_to_knees_progress(vanish_progress);
            let (forward_shift_x, drop_height_z) = match splatter.anchor_motion {
                SplatterAnchorMotion::StandingFallToKnees => {
                    (0.55 * fall_progress, 2.0 * fall_progress)
                }
                SplatterAnchorMotion::KneelingCollapse => {
                    (0.28 * fall_progress, 0.45 * fall_progress)
                }
                SplatterAnchorMotion::FixedPosition => (0.0, 0.0),
            };
            splatter.origin = Vec3::new(
                splatter.start_origin.x - forward_shift_x,
                splatter.start_origin.y,
                (splatter.start_origin.z - drop_height_z).max(1.2),
            );
            while (splatter.squirts_spawned as usize) < squirt_trigger_times.len()
                && splatter.elapsed_seconds >= squirt_trigger_times[splatter.squirts_spawned as usize]
            {
                let next_squirt_index = splatter.squirts_spawned;
                Self::append_blood_fountain_squirt(
                    splatter.origin,
                    splatter.seed,
                    next_squirt_index,
                    &mut splatter.particles,
                );
                splatter.squirts_spawned += 1;
            }
            for particle in &mut splatter.particles {
                if particle.pos.z > 0.0 || particle.vel.z > 0.0 {
                    particle.vel.z -= gravity * delta_seconds;
                    particle.pos.x += particle.vel.x * delta_seconds;
                    particle.pos.z += particle.vel.z * delta_seconds;
                    if particle.pos.z <= 0.0 {
                        particle.pos.z = 0.0;
                        particle.vel = Vec3::new(0.0, 0.0, 0.0);
                    }
                }
            }
        }
        self.head_splatters
            .retain(|splatter| splatter.elapsed_seconds < splatter.duration_seconds);
    }

    fn spawn_glass_shards(&mut self, origin: Vec3, color: (u8, u8, u8), count: usize) {
        let lifetime = self.config.cube.shard_lifetime_seconds.max(0.2);
        for index in 0..count {
            let angle = (index as f32 / count.max(1) as f32) * std::f32::consts::TAU
                + self.glass_shards.len() as f32 * 0.37;
            let speed = 2.8 + ((index * 17) % 7) as f32 * 0.7;
            let vel = Vec3::new(
                angle.cos() * speed - 1.2,
                angle.sin() * speed * 0.35,
                angle.sin().abs() * speed * 0.9 + 1.8,
            );
            self.glass_shards.push(GlassShard {
                pos: origin,
                vel,
                color,
                life: lifetime,
                max_life: lifetime,
            });
        }
    }

    fn update_glass_shards(&mut self, delta_seconds: f32) {
        let gravity = self.config.gravity;
        for shard in &mut self.glass_shards {
            shard.vel.z -= gravity * delta_seconds;
            shard.pos.x += shard.vel.x * delta_seconds;
            shard.pos.y += shard.vel.y * delta_seconds;
            shard.pos.z += shard.vel.z * delta_seconds;
            if shard.pos.z < 0.0 {
                shard.pos.z = 0.0;
                shard.vel.z = -shard.vel.z * 0.3;
                shard.vel.x *= 0.65;
            }
            shard.life -= delta_seconds;
        }
        self.glass_shards.retain(|shard| shard.life > 0.0);
    }

    fn update_cube_boss(&mut self, delta_seconds: f32) {
        let cube_cfg = self.config.cube;
        let phase = match self.cube_boss.as_ref() {
            Some(cube) => cube.phase,
            None => return,
        };

        if phase == CubeBossPhase::WaitingForKnight {
            self.update_knight_siege(delta_seconds);
            if self.knight.is_none() && self.knight_spawn_count >= self.config.knight.max_knights {
                if let Some(cube) = &mut self.cube_boss {
                    cube.phase = CubeBossPhase::Entering;
                    cube.entry_progress = 0.0;
                }
            }
            return;
        }

        let mut trigger_archer_death = false;
        let mut finish_round_over = false;

        if let Some(cube) = &mut self.cube_boss {
            let spin_multiplier = 1.0 + cube.spin_boost;
            cube.rot_y += cube_cfg.slow_spin_speed_y * spin_multiplier * delta_seconds;
            cube.rot_x += cube_cfg.slow_spin_speed_x * spin_multiplier * delta_seconds;
            if cube.phase != CubeBossPhase::TimeoutAttack {
                cube.spin_boost =
                    (cube.spin_boost - cube_cfg.hit_spin_decay * delta_seconds).max(0.0);
            }

            match cube.phase {
                CubeBossPhase::WaitingForKnight | CubeBossPhase::Defeated => {}
                CubeBossPhase::Entering => {
                    let duration = cube_cfg.entry_duration_seconds.max(0.1);
                    cube.entry_progress = (cube.entry_progress + delta_seconds / duration).min(1.0);
                    let eased = 1.0 - (1.0 - cube.entry_progress).powi(3);
                    cube.pos.x =
                        cube_cfg.entry_spawn_x + (cube_cfg.hover_x - cube_cfg.entry_spawn_x) * eased;
                    cube.pos.z = cube_cfg.hover_z + (self.time * 2.0).sin() * 0.18;
                    if cube.entry_progress >= 1.0 {
                        cube.phase = CubeBossPhase::Active;
                    }
                }
                CubeBossPhase::Active => {
                    cube.pos.x = cube_cfg.hover_x
                        + (self.time * cube_cfg.patrol_speed_x).sin() * cube_cfg.patrol_amplitude_x;
                    let min_hover_z = cube_cfg.half_size + 0.4;
                    cube.pos.z = (cube_cfg.hover_z
                        + (self.time * cube_cfg.patrol_speed_z).sin() * cube_cfg.patrol_amplitude_z)
                        .max(min_hover_z);
                    if cube.intact_face_count() < 6 {
                        cube.regen_idle_timer += delta_seconds;
                        if cube.regen_idle_timer >= cube_cfg.regen_interval_seconds {
                            if let Some(broken_index) =
                                cube.faces_intact.iter().position(|&intact| !intact)
                            {
                                cube.faces_intact[broken_index] = true;
                            }
                            cube.regen_idle_timer = 0.0;
                        }
                    } else {
                        cube.regen_idle_timer = 0.0;
                    }
                }
                CubeBossPhase::TimeoutAttack => {
                    cube.spin_boost = cube_cfg.death_spin_speed;
                    let step = cube_cfg.kill_rush_speed * delta_seconds;
                    if !self.archer_dead {
                        let target_head = Vec3::new(
                            self.config.archer_pos.x + 1.2,
                            self.config.archer_pos.y,
                            self.config.archer_pos.z + 2.2,
                        );
                        let dx = target_head.x - cube.pos.x;
                        let dy = target_head.y - cube.pos.y;
                        let dz = target_head.z - cube.pos.z;
                        let dist = (dx * dx + dy * dy + dz * dz).sqrt();
                        if dist <= step {
                            cube.pos = target_head;
                            trigger_archer_death = true;
                        } else {
                            cube.pos.x += dx / dist * step;
                            cube.pos.y += dy / dist * step;
                            cube.pos.z += dz / dist * step;
                        }
                    } else {
                        cube.pos.x -= step;
                        let fade_duration = self.config.knight.archer_death_fade_seconds.max(0.05);
                        self.archer_fade_progress =
                            (self.archer_fade_progress + delta_seconds / fade_duration).min(1.0);
                        cube.death_timer += delta_seconds;
                        if cube.pos.x <= cube_cfg.kill_exit_x
                            && self.archer_fade_progress >= 1.0
                        {
                            finish_round_over = true;
                        }
                    }
                }
            }
        }

        if trigger_archer_death {
            self.trigger_archer_death_with_splatter();
        }
        if finish_round_over {
            self.round_over = true;
            self.menu_index = 0;
        }
    }

    fn update_knight_siege(&mut self, delta_seconds: f32) {
        if let Some(mut helmet) = self.falling_helmet {
            if helmet.pos.z > 0.0 || helmet.vel.z > 0.0 {
                helmet.vel.z -= self.config.gravity * delta_seconds;
                helmet.pos.x += helmet.vel.x * delta_seconds;
                helmet.pos.z += helmet.vel.z * delta_seconds;
                if helmet.pos.z <= 0.0 {
                    helmet.pos.z = 0.0;
                    helmet.vel = Vec3::new(0.0, 0.0, 0.0);
                }
                self.falling_helmet = Some(helmet);
            } else {
                helmet.fade_progress += delta_seconds / 1.2;
                if helmet.fade_progress >= 1.0 {
                    self.falling_helmet = None;
                } else {
                    self.falling_helmet = Some(helmet);
                }
            }
        }

        if self.archer_dead {
            let fade_duration = self.config.knight.archer_death_fade_seconds.max(0.05);
            self.archer_fade_progress =
                (self.archer_fade_progress + delta_seconds / fade_duration).min(1.0);
            if self.archer_fade_progress >= 1.0 {
                self.round_over = true;
                self.menu_index = 0;
                self.charging = false;
                self.power = 0.0;
            }
            return;
        }

        if self.knight.is_none() {
            if self.config.knight.max_knights > 0
                && self.knight_spawn_count >= self.config.knight.max_knights
            {
                if self.config.mode == LevelMode::CubeBoss {
                    return;
                }
                self.round_over = true;
                self.menu_index = 0;
                self.charging = false;
                self.power = 0.0;
                return;
            }
            self.knight_spawn_timer -= delta_seconds;
            if self.knight_spawn_timer <= 0.0 {
                let spawn_index = self.knight_spawn_count;
                let hair_variant = self.next_knight_hair_variant();
                let is_golden = spawn_index == self.golden_knight_spawn_index;
                self.knight_spawn_count = self.knight_spawn_count.wrapping_add(1);
                self.knight = Some(Knight {
                    pos: Vec3::new(self.config.knight.spawn_x, 0.0, 0.0),
                    helmet_on: true,
                    hair_variant,
                    guard_active: false,
                    guard_timer: 0.0,
                    anim_time: 0.0,
                    phase: KnightPhase::Walking,
                    is_golden,
                });
            }
            return;
        }

        let arrow_in_flight = self.arrow.is_some() && !self.arrow_bouncing;
        let mut remove_knight = false;
        let mut trigger_archer_death = false;

        if let Some(mut knight) = self.knight {
            knight.anim_time += delta_seconds;
            if knight.guard_timer > 0.0 {
                knight.guard_timer = (knight.guard_timer - delta_seconds).max(0.0);
            }
            knight.guard_active = arrow_in_flight || knight.guard_timer > 0.0;

            match knight.phase {
                KnightPhase::Walking => {
                    knight.pos.x -= self.config.knight.walk_speed * delta_seconds;
                    if knight.pos.x <= self.config.knight.strike_distance_x {
                        knight.pos.x = self.config.knight.strike_distance_x;
                        knight.phase = KnightPhase::Striking {
                            timer: self.config.knight.strike_duration_seconds,
                        };
                    }
                }
                KnightPhase::Staggered { timer } => {
                    let next_timer = timer - delta_seconds;
                    if next_timer <= 0.0 {
                        knight.phase = if knight.pos.x <= self.config.knight.strike_distance_x {
                            KnightPhase::Striking {
                                timer: self.config.knight.strike_duration_seconds,
                            }
                        } else {
                            KnightPhase::Walking
                        };
                    } else {
                        knight.phase = KnightPhase::Staggered { timer: next_timer };
                    }
                }
                KnightPhase::Striking { timer } => {
                    let next_timer = timer - delta_seconds;
                    if next_timer <= 0.0 {
                        trigger_archer_death = true;
                        knight.phase = KnightPhase::Striking { timer: 0.0 };
                    } else {
                        knight.phase = KnightPhase::Striking { timer: next_timer };
                    }
                }
                KnightPhase::Vanishing { fade_progress } => {
                    let vanish_duration = self.config.knight.vanish_duration_seconds.max(0.05);
                    let next_fade = fade_progress + delta_seconds / vanish_duration;
                    if next_fade >= 1.0 {
                        remove_knight = true;
                    } else {
                        knight.phase = KnightPhase::Vanishing {
                            fade_progress: next_fade,
                        };
                    }
                }
            }

            if remove_knight {
                self.knight = None;
            } else {
                self.knight = Some(knight);
            }
        }

        if trigger_archer_death {
            self.trigger_archer_death_with_splatter();
        }
    }

    pub fn praying_knight_hit_config(&self) -> KnightConfig {
        let mut config = self.config.knight;
        if self.praying_knight_kneeling {
            config.hit_half_width_x = self.config.pair.praying_hit_half_width_x;
            config.foot_top_z = self.config.pair.praying_foot_top_z;
            config.shield_top_z = self.config.pair.praying_shield_top_z;
            config.head_top_z = self.config.pair.praying_head_top_z;
        }
        config
    }

    /// Applies an arrow hit to a knight, returning `(arrow_consumed, knight_killed)`.
    fn apply_knight_arrow_hit(
        &mut self,
        knight: &mut Knight,
        hit_zone: KnightHitZone,
        active_arrow: &mut Arrow,
        helmet_pop_height_z: f32,
    ) -> (bool, bool) {
        knight.phase = KnightPhase::Staggered {
            timer: self.config.knight.stagger_duration_seconds,
        };
        match hit_zone {
            KnightHitZone::Head => {
                if knight.helmet_on {
                    let can_pop_helmet = !knight.is_golden || self.arrow_launched_at_max_power;
                    if can_pop_helmet {
                        let helmet_points = if knight.is_golden { 20 } else { 10 };
                        knight.helmet_on = false;
                        self.falling_helmet = Some(FallingHelmet {
                            pos: Vec3::new(knight.pos.x, 0.0, helmet_pop_height_z),
                            vel: Vec3::new(1.6, 0.0, 3.8),
                            fade_progress: 0.0,
                            is_golden: knight.is_golden,
                        });
                        self.score += helmet_points;
                        self.last_hit = Some(helmet_points);
                        (true, false)
                    } else {
                        self.last_hit = Some(0);
                        self.arrow_bouncing = true;
                        active_arrow.vel.x = -active_arrow.vel.x.abs() * 0.35;
                        active_arrow.vel.z = 2.2;
                        (false, false)
                    }
                } else {
                    let kill_points = if knight.is_golden { 50 } else { 25 };
                    knight.phase = KnightPhase::Vanishing { fade_progress: 0.0 };
                    self.spawn_head_splatter(
                        Vec3::new(knight.pos.x, knight.pos.y, helmet_pop_height_z - 0.5),
                        self.knight_spawn_count,
                        if helmet_pop_height_z < 5.0 {
                            SplatterAnchorMotion::KneelingCollapse
                        } else {
                            SplatterAnchorMotion::StandingFallToKnees
                        },
                    );
                    self.score += kill_points;
                    self.last_hit = Some(kill_points);
                    (true, true)
                }
            }
            KnightHitZone::Shield => {
                knight.guard_active = true;
                knight.guard_timer = 0.6;
                self.last_hit = Some(0);
                self.arrow_bouncing = true;
                active_arrow.vel.x = -active_arrow.vel.x.abs() * 0.35;
                active_arrow.vel.z = 1.6;
                (false, false)
            }
            KnightHitZone::Foot => {
                self.last_hit = Some(0);
                self.arrow_bouncing = true;
                active_arrow.vel.x = -active_arrow.vel.x.abs() * 0.35;
                active_arrow.vel.z = 2.8;
                (false, false)
            }
        }
    }

    fn release_orbiting_seagulls(&mut self) {
        for seagull in &mut self.seagulls {
            if matches!(seagull.phase, SeagullPhase::Orbiting) {
                seagull.phase = SeagullPhase::FlyingAway;
                seagull.travel_direction = 1.0;
                seagull.facing_right = true;
                seagull.vel = Vec3::new(SEAGULL_FLIGHT_SPEED, 0.0, 1.4);
            }
        }
    }

    fn is_knight_alive(knight: &Option<Knight>) -> bool {
        matches!(knight, Some(unit) if !matches!(unit.phase, KnightPhase::Vanishing { .. }))
    }

    fn schedule_pair_respawn_if_cleared(&mut self) {
        if !Self::is_knight_alive(&self.knight) && !Self::is_knight_alive(&self.praying_knight) {
            self.knight_spawn_timer = self.config.pair.pair_respawn_interval_seconds;
        }
    }

    fn update_summoned_seagulls(&mut self, delta_seconds: f32) {
        let should_summon =
            Self::is_knight_alive(&self.praying_knight) && self.praying_has_summoned_initial;
        let has_orbiting = self
            .seagulls
            .iter()
            .any(|seagull| matches!(seagull.phase, SeagullPhase::Orbiting));

        if should_summon && !has_orbiting {
            self.summoned_seagull_respawn_timer -= delta_seconds;
            if self.summoned_seagull_respawn_timer <= 0.0 {
                let orbit_center_x = self
                    .knight
                    .as_ref()
                    .map(|front| front.pos.x)
                    .or_else(|| self.praying_knight.as_ref().map(|back| back.pos.x))
                    .unwrap_or(self.config.pair.praying_stop_x);
                let angle = self.summoned_seagull_angle;
                let spawn_x =
                    orbit_center_x + angle.cos() * self.config.pair.seagull_orbit_radius_x;
                let spawn_z = (self.config.pair.seagull_orbit_center_z
                    + angle.sin() * self.config.pair.seagull_orbit_radius_z)
                    .max(1.2);
                self.seagulls.push(Seagull {
                    pos: Vec3::new(spawn_x, 0.0, spawn_z),
                    vel: Vec3::new(0.0, 0.0, 0.0),
                    facing_right: angle.sin() <= 0.0,
                    travel_direction: -1.0,
                    anim_time: 0.0,
                    phase: SeagullPhase::Orbiting,
                });
                // Briefly kneel to show the summoning pose, then resume advancing/attacking
                self.praying_knight_kneeling = true;
                self.praying_summon_kneel_timer = self.config.pair.summon_kneel_duration_seconds;
            }
        }

        let orbit_center_x = self
            .knight
            .as_ref()
            .map(|front| front.pos.x)
            .or_else(|| self.praying_knight.as_ref().map(|back| back.pos.x))
            .unwrap_or(self.config.pair.praying_stop_x);
        self.summoned_seagull_angle +=
            self.config.pair.seagull_orbit_angular_speed * delta_seconds;

        let mut index = 0;
        while index < self.seagulls.len() {
            let mut remove_current = false;
            {
                let seagull = &mut self.seagulls[index];
                seagull.anim_time += delta_seconds;
                match seagull.phase {
                    SeagullPhase::Orbiting => {
                        let prev_x = seagull.pos.x;
                        let angle = self.summoned_seagull_angle;
                        seagull.pos.x = orbit_center_x
                            + angle.cos() * self.config.pair.seagull_orbit_radius_x;
                        seagull.pos.z = (self.config.pair.seagull_orbit_center_z
                            + angle.sin() * self.config.pair.seagull_orbit_radius_z)
                            .max(1.2);
                        seagull.facing_right = seagull.pos.x >= prev_x;
                    }
                    SeagullPhase::FlyingAway => {
                        seagull.facing_right = seagull.travel_direction > 0.0;
                        seagull.pos.x += seagull.vel.x * delta_seconds;
                        seagull.pos.z += seagull.vel.z * delta_seconds;
                        if seagull.pos.x > 24.0 || seagull.pos.x < -4.0 || seagull.pos.z > 12.0 {
                            remove_current = true;
                        }
                    }
                    SeagullPhase::Falling => {
                        seagull.vel.z -= self.config.gravity * delta_seconds;
                        seagull.pos.x += seagull.vel.x * delta_seconds;
                        seagull.pos.z += seagull.vel.z * delta_seconds;
                        if seagull.pos.z <= 0.0 {
                            seagull.pos.z = 0.0;
                            seagull.vel = Vec3::new(0.0, 0.0, 0.0);
                            seagull.phase = SeagullPhase::Vanishing { fade_progress: 0.0 };
                        }
                    }
                    SeagullPhase::Vanishing { fade_progress } => {
                        let next_fade =
                            fade_progress + delta_seconds / SEAGULL_VANISH_DURATION_SECONDS;
                        if next_fade >= 1.0 {
                            remove_current = true;
                        } else {
                            seagull.phase = SeagullPhase::Vanishing {
                                fade_progress: next_fade,
                            };
                        }
                    }
                    _ => {}
                }
            }
            if remove_current {
                self.seagulls.remove(index);
            } else {
                index += 1;
            }
        }
    }

    fn update_knight_summoner_pair(&mut self, delta_seconds: f32) {
        if let Some(mut helmet) = self.falling_helmet {
            if helmet.pos.z > 0.0 || helmet.vel.z > 0.0 {
                helmet.vel.z -= self.config.gravity * delta_seconds;
                helmet.pos.x += helmet.vel.x * delta_seconds;
                helmet.pos.z += helmet.vel.z * delta_seconds;
                if helmet.pos.z <= 0.0 {
                    helmet.pos.z = 0.0;
                    helmet.vel = Vec3::new(0.0, 0.0, 0.0);
                }
                self.falling_helmet = Some(helmet);
            } else {
                helmet.fade_progress += delta_seconds / 1.2;
                if helmet.fade_progress >= 1.0 {
                    self.falling_helmet = None;
                } else {
                    self.falling_helmet = Some(helmet);
                }
            }
        }

        if self.archer_dead {
            let fade_duration = self.config.knight.archer_death_fade_seconds.max(0.05);
            self.archer_fade_progress =
                (self.archer_fade_progress + delta_seconds / fade_duration).min(1.0);
            if self.archer_fade_progress >= 1.0 {
                self.round_over = true;
                self.menu_index = 0;
                self.charging = false;
                self.power = 0.0;
            }
            return;
        }

        // Spawn next pair when neither knight is active (waiting pair_respawn_interval_seconds)
        if !Self::is_knight_alive(&self.knight) && !Self::is_knight_alive(&self.praying_knight) {
            self.knight_spawn_timer -= delta_seconds;
            if self.knight_spawn_timer <= 0.0 {
                let front_hair = self.next_knight_hair_variant();
                let front_is_golden = next_knight_is_golden(self.knight_spawn_count);
                self.knight_spawn_count = self.knight_spawn_count.wrapping_add(1);
                let back_hair = self.next_knight_hair_variant();
                let back_is_golden = next_knight_is_golden(self.knight_spawn_count);
                self.knight_spawn_count = self.knight_spawn_count.wrapping_add(1);
                self.knight = Some(Knight {
                    pos: Vec3::new(self.config.knight.spawn_x, 0.0, 0.0),
                    helmet_on: true,
                    hair_variant: front_hair,
                    guard_active: false,
                    guard_timer: 0.0,
                    anim_time: 0.0,
                    phase: KnightPhase::Walking,
                    is_golden: front_is_golden,
                });
                self.praying_knight = Some(Knight {
                    pos: Vec3::new(
                        self.config.knight.spawn_x + self.config.pair.praying_spawn_offset_x,
                        0.0,
                        0.0,
                    ),
                    helmet_on: true,
                    hair_variant: back_hair,
                    guard_active: false,
                    guard_timer: 0.0,
                    anim_time: 0.0,
                    phase: KnightPhase::Walking,
                    is_golden: back_is_golden,
                });
                self.praying_knight_kneeling = false;
                self.praying_has_summoned_initial = false;
                self.praying_summon_kneel_timer = 0.0;
                self.summoned_seagull_respawn_timer = 0.0;
            }
        }

        let arrow_in_flight = self.arrow.is_some() && !self.arrow_bouncing;
        let mut remove_front = false;
        let mut remove_praying = false;
        let mut trigger_archer_death = false;

        if let Some(mut front) = self.knight {
            front.anim_time += delta_seconds;
            if front.guard_timer > 0.0 {
                front.guard_timer = (front.guard_timer - delta_seconds).max(0.0);
            }
            front.guard_active = arrow_in_flight || front.guard_timer > 0.0;
            match front.phase {
                KnightPhase::Walking => {
                    front.pos.x -= self.config.knight.walk_speed * delta_seconds;
                    if front.pos.x <= self.config.knight.strike_distance_x {
                        front.pos.x = self.config.knight.strike_distance_x;
                        front.phase = KnightPhase::Striking {
                            timer: self.config.knight.strike_duration_seconds,
                        };
                    }
                }
                KnightPhase::Staggered { timer } => {
                    let next_timer = timer - delta_seconds;
                    if next_timer <= 0.0 {
                        front.phase = if front.pos.x <= self.config.knight.strike_distance_x {
                            KnightPhase::Striking {
                                timer: self.config.knight.strike_duration_seconds,
                            }
                        } else {
                            KnightPhase::Walking
                        };
                    } else {
                        front.phase = KnightPhase::Staggered { timer: next_timer };
                    }
                }
                KnightPhase::Striking { timer } => {
                    let next_timer = timer - delta_seconds;
                    if next_timer <= 0.0 {
                        trigger_archer_death = true;
                        front.phase = KnightPhase::Striking { timer: 0.0 };
                    } else {
                        front.phase = KnightPhase::Striking { timer: next_timer };
                    }
                }
                KnightPhase::Vanishing { fade_progress } => {
                    let vanish_duration = self.config.knight.vanish_duration_seconds.max(0.05);
                    let next_fade = fade_progress + delta_seconds / vanish_duration;
                    if next_fade >= 1.0 {
                        remove_front = true;
                    } else {
                        front.phase = KnightPhase::Vanishing {
                            fade_progress: next_fade,
                        };
                    }
                }
            }
            self.knight = if remove_front { None } else { Some(front) };
        }

        if let Some(mut summoner) = self.praying_knight {
            summoner.anim_time += delta_seconds;
            if summoner.guard_timer > 0.0 {
                summoner.guard_timer = (summoner.guard_timer - delta_seconds).max(0.0);
            }
            summoner.guard_active = arrow_in_flight || summoner.guard_timer > 0.0;
            match summoner.phase {
                KnightPhase::Walking => {
                    if !self.praying_has_summoned_initial {
                        summoner.pos.x -= self.config.knight.walk_speed * delta_seconds;
                        if summoner.pos.x <= self.config.pair.praying_stop_x {
                            summoner.pos.x = self.config.pair.praying_stop_x;
                            self.praying_has_summoned_initial = true;
                            self.praying_knight_kneeling = true;
                            self.praying_summon_kneel_timer =
                                self.config.pair.summon_kneel_duration_seconds;
                            self.summoned_seagull_respawn_timer = 0.0;
                        }
                    } else if self.praying_knight_kneeling {
                        self.praying_summon_kneel_timer -= delta_seconds;
                        if self.praying_summon_kneel_timer <= 0.0 {
                            self.praying_knight_kneeling = false;
                            self.praying_summon_kneel_timer = 0.0;
                        }
                    } else {
                        // After summoning, act like a normal advancing knight
                        summoner.pos.x -= self.config.knight.walk_speed * delta_seconds;
                        if summoner.pos.x <= self.config.knight.strike_distance_x {
                            summoner.pos.x = self.config.knight.strike_distance_x;
                            summoner.phase = KnightPhase::Striking {
                                timer: self.config.knight.strike_duration_seconds,
                            };
                        }
                    }
                }
                KnightPhase::Staggered { timer } => {
                    let next_timer = timer - delta_seconds;
                    if next_timer <= 0.0 {
                        summoner.phase = if summoner.pos.x <= self.config.knight.strike_distance_x {
                            KnightPhase::Striking {
                                timer: self.config.knight.strike_duration_seconds,
                            }
                        } else {
                            KnightPhase::Walking
                        };
                    } else {
                        summoner.phase = KnightPhase::Staggered { timer: next_timer };
                    }
                }
                KnightPhase::Striking { timer } => {
                    let next_timer = timer - delta_seconds;
                    if next_timer <= 0.0 {
                        trigger_archer_death = true;
                        summoner.phase = KnightPhase::Striking { timer: 0.0 };
                    } else {
                        summoner.phase = KnightPhase::Striking { timer: next_timer };
                    }
                }
                KnightPhase::Vanishing { fade_progress } => {
                    let vanish_duration = self.config.knight.vanish_duration_seconds.max(0.05);
                    let next_fade = fade_progress + delta_seconds / vanish_duration;
                    if next_fade >= 1.0 {
                        remove_praying = true;
                    } else {
                        summoner.phase = KnightPhase::Vanishing {
                            fade_progress: next_fade,
                        };
                    }
                }
            }
            self.praying_knight = if remove_praying {
                None
            } else {
                Some(summoner)
            };
        }

        self.update_summoned_seagulls(delta_seconds);

        if trigger_archer_death {
            self.trigger_archer_death_with_splatter();
        }
    }

    pub fn reset(&mut self) {
        let current_level_index = self.current_level_index;
        let show_aim_arc = self.show_aim_arc;
        let next_round_seed = self.knight_round_seed.wrapping_add(1);
        *self = Self::new(self.config);
        self.current_level_index = current_level_index;
        self.show_aim_arc = show_aim_arc;
        self.knight_round_seed = next_round_seed;
        self.golden_knight_spawn_index =
            Self::pick_golden_knight_slot(next_round_seed, self.config.knight.max_knights);
    }
}

/// Returns preview points for a knight headshot at `preview_power`.
/// Normal knights pop helmet at any power (+10) and die at any power (+25).
/// Golden knights pop helmet only at max power (+20, else 0) and die at any power (+50).
fn knight_head_preview_points(knight: &Knight, preview_power: f32) -> u32 {
    if knight.helmet_on {
        if !knight.is_golden {
            10
        } else if preview_power >= HELMET_POP_MIN_POWER {
            20
        } else {
            0
        }
    } else if knight.is_golden {
        50
    } else {
        25
    }
}

/// Deterministic ~25% chance for a spawned Level 5 knight to be golden (frame-rate independent).
fn next_knight_is_golden(spawn_count: u32) -> bool {
    let mut seed = spawn_count
        .wrapping_mul(747796405)
        .wrapping_add(1442695041);
    seed = ((seed >> ((seed >> 28).wrapping_add(4))) ^ seed).wrapping_mul(277803737);
    seed ^= seed >> 22;
    (seed % 4) == 0
}

pub fn score_knight_hit(
    previous_position: Vec3,
    current_position: Vec3,
    knight: &Knight,
    knight_config: &KnightConfig,
) -> Option<KnightHitZone> {
    if matches!(knight.phase, KnightPhase::Vanishing { .. }) {
        return None;
    }
    let plane_x = knight.pos.x;
    let min_x = previous_position.x.min(current_position.x);
    let max_x = previous_position.x.max(current_position.x);
    if max_x < plane_x - knight_config.hit_half_width_x
        || min_x > plane_x + knight_config.hit_half_width_x
    {
        return None;
    }
    let dx = current_position.x - previous_position.x;
    let t = if dx.abs() < 1e-6 {
        0.5
    } else {
        ((plane_x - previous_position.x) / dx).clamp(0.0, 1.0)
    };
    let hit_z = previous_position.z + (current_position.z - previous_position.z) * t;
    if hit_z < 0.0 || hit_z > knight_config.head_top_z {
        return None;
    }
    if hit_z >= knight_config.shield_top_z {
        Some(KnightHitZone::Head)
    } else if hit_z >= knight_config.foot_top_z {
        Some(KnightHitZone::Shield)
    } else {
        Some(KnightHitZone::Foot)
    }
}

/// Checks if an arrow segment `[previous_position, current_position]` hits a seagull's head or body.
/// Returns `Some(points)`: flying head `15`, flying body `10`, perched head `10`, perched body `5`.
pub fn score_seagull_hit(
    previous_position: Vec3,
    current_position: Vec3,
    seagull: &Seagull,
) -> Option<u32> {
    if matches!(
        seagull.phase,
        SeagullPhase::Falling | SeagullPhase::Vanishing { .. }
    ) {
        return None;
    }
    let is_perched = seagull.is_perched_state();
    let head_center = Vec3::new(seagull.pos.x, seagull.pos.y, seagull.pos.z + 0.42);
    let head_radius = if is_perched { 0.26 } else { 0.28 };
    let body_radius = if is_perched { 0.55 } else { 0.62 };

    if segment_hits_sphere(previous_position, current_position, head_center, head_radius) {
        return Some(if is_perched { 10 } else { 15 });
    }
    if segment_hits_sphere(previous_position, current_position, seagull.pos, body_radius) {
        return Some(if is_perched { 5 } else { 10 });
    }
    None
}

fn segment_hits_sphere(start: Vec3, end: Vec3, center: Vec3, radius: f32) -> bool {
    let dir_x = end.x - start.x;
    let dir_y = end.y - start.y;
    let dir_z = end.z - start.z;
    let len_sq = dir_x * dir_x + dir_y * dir_y + dir_z * dir_z;
    let t = if len_sq < 1e-6 {
        0.0
    } else {
        (((center.x - start.x) * dir_x
            + (center.y - start.y) * dir_y
            + (center.z - start.z) * dir_z)
            / len_sq)
            .clamp(0.0, 1.0)
    };
    let closest_x = start.x + dir_x * t;
    let closest_y = start.y + dir_y * t;
    let closest_z = start.z + dir_z * t;
    let dist_sq = (closest_x - center.x).powi(2)
        + (closest_y - center.y).powi(2)
        + (closest_z - center.z).powi(2);
    dist_sq <= radius * radius
}

/// Constant-slope triangle wave in `[-1.0, 1.0]` with period `4.0`.
fn triangle_wave(phase: f32) -> f32 {
    let wrapped_phase = phase.rem_euclid(4.0);
    if wrapped_phase < 1.0 {
        wrapped_phase
    } else if wrapped_phase < 3.0 {
        2.0 - wrapped_phase
    } else {
        wrapped_phase - 4.0
    }
}

/// Evaluates the target's world center at `elapsed_seconds` according to its motion pattern.
pub fn target_position_at(target: &TargetConfig, elapsed_seconds: f32) -> Vec3 {
    match target.motion {
        TargetMotion::Static => target.pos,
        TargetMotion::FloatingPatrol {
            speed,
            amplitude_y,
            amplitude_z,
        } => Vec3::new(
            target.pos.x,
            target.pos.y + triangle_wave(elapsed_seconds * speed * 0.5) * amplitude_y,
            target.pos.z + triangle_wave(elapsed_seconds * speed) * amplitude_z,
        ),
    }
}

/// Evaluates shifting wind `(wind_x, wind_y)` at `elapsed_seconds`.
pub fn wind_at(wind_config: &WindConfig, elapsed_seconds: f32) -> (f32, f32) {
    match wind_config.pattern {
        WindPattern::Sine { frequency } => {
            let wave_phase = elapsed_seconds * frequency;
            (
                wind_config.base_x + wind_config.amplitude_x * wave_phase.cos(),
                wind_config.base_y + wind_config.amplitude_y * wave_phase.sin(),
            )
        }
        WindPattern::Gust { period, duty } => {
            let gust_is_active = period > 0.0 && (elapsed_seconds % period) < (period * duty);
            if gust_is_active {
                (
                    wind_config.base_x + wind_config.amplitude_x,
                    wind_config.base_y + wind_config.amplitude_y,
                )
            } else {
                (wind_config.base_x, wind_config.base_y)
            }
        }
    }
}

/// Computes initial arrow velocity from aim angles and normalized draw power.
pub fn launch_velocity(yaw: f32, pitch: f32, power: f32, max_speed: f32) -> Vec3 {
    let launch_speed = power.clamp(0.05, 1.0) * max_speed;
    let pitch_cosine = pitch.cos();
    Vec3::new(
        launch_speed * pitch_cosine * yaw.cos(),
        launch_speed * pitch_cosine * yaw.sin(),
        launch_speed * pitch.sin(),
    )
}

/// Advances arrow by `delta_seconds` under wind acceleration and gravity.
pub fn step_arrow(
    arrow: &mut Arrow,
    wind_force: (f32, f32),
    gravity: f32,
    delta_seconds: f32,
) {
    arrow.vel.x += wind_force.0 * delta_seconds;
    arrow.vel.y += wind_force.1 * delta_seconds;
    arrow.vel.z -= gravity * delta_seconds;
    arrow.pos.x += arrow.vel.x * delta_seconds;
    arrow.pos.y += arrow.vel.y * delta_seconds;
    arrow.pos.z += arrow.vel.z * delta_seconds;
}

/// Angled 3/4 isometric 2.5D projection into floating-point terminal `(column, row)`.
pub fn project_iso_f(world_position: Vec3, grid: &GridConfig) -> (f32, f32) {
    let width_scale = grid.width as f32 / 120.0;
    let height_scale = grid.height as f32 / 30.0;
    let projection_scale = width_scale.min(height_scale);
    let origin_column = grid.width as f32 * 0.16;
    let origin_row = grid.height as f32 * 0.56;

    let projected_column =
        origin_column + (world_position.x - world_position.y) * 5.0 * projection_scale;
    let projected_row = origin_row
        + (world_position.x + world_position.y) * 0.45 * projection_scale
        - world_position.z * 2.5 * projection_scale;
    (projected_column, projected_row)
}

/// Angled 3/4 isometric 2.5D projection into terminal `(column, row)` with 2:1 cell aspect compensation.
pub fn project_iso(world_position: Vec3, grid: &GridConfig) -> (i32, i32) {
    let (projected_column, projected_row) = project_iso_f(world_position, grid);
    (projected_column.round() as i32, projected_row.round() as i32)
}

/// Computes the arrow's projected screen-space angle in radians (`0` = right, negative = up, positive = down).
pub fn arrow_screen_angle(arrow: &Arrow, grid: &GridConfig) -> f32 {
    let sample_step_seconds = 0.05;
    let next_world_position = Vec3::new(
        arrow.pos.x + arrow.vel.x * sample_step_seconds,
        arrow.pos.y + arrow.vel.y * sample_step_seconds,
        arrow.pos.z + arrow.vel.z * sample_step_seconds,
    );
    let (current_column, current_row) = project_iso_f(arrow.pos, grid);
    let (next_column, next_row) = project_iso_f(next_world_position, grid);
    let screen_delta_x = next_column - current_column;
    let screen_delta_y = next_row - current_row;
    screen_delta_y.atan2(screen_delta_x)
}

/// Checks if an arrow segment `[previous_position, current_position]` crosses the target plane,
/// returning `(points, hit_position)`.
pub fn score_target_hit_pos(
    previous_position: Vec3,
    current_position: Vec3,
    target: &TargetConfig,
) -> Option<(u32, Vec3)> {
    let target_plane_x = target.pos.x;
    if previous_position.x > target_plane_x || current_position.x < target_plane_x {
        return None;
    }
    let segment_delta_x = current_position.x - previous_position.x;
    let interpolation_factor = if segment_delta_x.abs() < 1e-6 {
        0.0
    } else {
        ((target_plane_x - previous_position.x) / segment_delta_x).clamp(0.0, 1.0)
    };
    let hit_lateral_y =
        previous_position.y + (current_position.y - previous_position.y) * interpolation_factor;
    let hit_height_z =
        previous_position.z + (current_position.z - previous_position.z) * interpolation_factor;
    let distance_from_center = ((hit_lateral_y - target.pos.y).powi(2)
        + (hit_height_z - target.pos.z).powi(2))
    .sqrt();

    target
        .rings
        .iter()
        .find(|target_ring| distance_from_center <= target_ring.radius)
        .map(|target_ring| {
            (
                target_ring.points,
                Vec3::new(target_plane_x, hit_lateral_y, hit_height_z),
            )
        })
}

/// Checks if an arrow segment crosses the target plane and scores concentric rings.
pub fn score_target_hit(
    previous_position: Vec3,
    current_position: Vec3,
    target: &TargetConfig,
) -> Option<u32> {
    score_target_hit_pos(previous_position, current_position, target)
        .map(|(hit_points, _)| hit_points)
}

/// Returns a brief comic-style `(column_offset, row_offset)` micro-shake at pseudo-random intervals.
pub fn comic_shake(elapsed_seconds: f32) -> (i32, i32) {
    let shake_tick = (elapsed_seconds.max(0.0) / 0.08).floor() as u32;
    let burst_index = shake_tick / 3; // ~0.24s burst window
    let mut hash_value = burst_index
        .wrapping_mul(747796405)
        .wrapping_add(2891336453);
    hash_value = ((hash_value >> ((hash_value >> 28).wrapping_add(4))) ^ hash_value)
        .wrapping_mul(277803737);
    hash_value ^= hash_value >> 22;
    if (hash_value % 11) != 0 {
        return (0, 0);
    }
    let burst_step = shake_tick % 3;
    let column_offset = match (hash_value >> 4) % 3 {
        0 => -1,
        1 => 1,
        _ => 0,
    };
    let row_offset = if burst_step == 1 { -1 } else { 0 };
    (column_offset, row_offset)
}
