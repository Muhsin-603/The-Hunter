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

/// Round target placement and ring scoring table.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TargetConfig {
    pub pos: Vec3,
    pub rings: [TargetRing; 3],
}

/// Complete data-driven level configuration.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LevelConfig {
    pub grid: GridConfig,
    pub max_arrows: u32,
    pub archer_pos: Vec3,
    pub target: TargetConfig,
    pub wind: WindConfig,
    pub gravity: f32,
    pub max_speed: f32,
    pub charge_rate: f32,
    pub max_hold_seconds: f32,
}

impl LevelConfig {
    /// Default Level 1 setup (120x30 grid, 5 arrows, gentle sine-shifting crosswind).
    pub fn level_1() -> Self {
        Self {
            grid: GridConfig::default(),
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
            },
            wind: WindConfig {
                base_x: 0.0,
                base_y: 0.3,
                amplitude_x: 0.4,
                amplitude_y: 1.6,
                pattern: WindPattern::Sine { frequency: 0.7 },
            },
            gravity: 9.8,
            max_speed: 30.0,
            charge_rate: 0.85,
            max_hold_seconds: 3.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppScreen {
    StartMenu,
    Settings,
    Playing,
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
    pub angle: f32,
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
    pub time: f32,
    pub round_over: bool,
    pub screen: AppScreen,
    pub menu_index: usize,
    pub show_aim_arc: bool,
}

impl GameState {
    pub fn new(config: LevelConfig) -> Self {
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
            time: 0.0,
            round_over: false,
            screen: AppScreen::Playing,
            menu_index: 0,
            show_aim_arc: true,
        }
    }

    pub fn menu_prev(&mut self) {
        let item_count = if self.screen == AppScreen::Settings {
            2
        } else {
            3
        };
        self.menu_index = (self.menu_index + item_count - 1) % item_count;
    }

    pub fn menu_next(&mut self) {
        let item_count = if self.screen == AppScreen::Settings {
            2
        } else {
            3
        };
        self.menu_index = (self.menu_index + 1) % item_count;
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

    /// Maps mouse cursor `(cursor_column, cursor_row)` directly onto the target plane.
    pub fn aim_from_cursor(&mut self, cursor_column: u16, cursor_row: u16) {
        let width_scale = self.config.grid.width as f32 / 120.0;
        let height_scale = self.config.grid.height as f32 / 30.0;
        let projection_scale = width_scale.min(height_scale).max(0.01);
        let origin_column = self.config.grid.width as f32 * 0.16;
        let origin_row = self.config.grid.height as f32 * 0.56;

        let target_downrange_x = self.config.target.pos.x;
        let aim_lateral_y =
            target_downrange_x - (cursor_column as f32 - origin_column) / (5.0 * projection_scale);
        let aim_height_z = (origin_row
            + (target_downrange_x + aim_lateral_y) * 0.45 * projection_scale
            - cursor_row as f32)
            / (2.5 * projection_scale);

        let downrange_distance = (target_downrange_x - self.config.archer_pos.x).max(0.1);
        let lateral_distance = aim_lateral_y - self.config.archer_pos.y;
        let vertical_distance = aim_height_z - self.config.archer_pos.z;
        let ground_distance = (downrange_distance * downrange_distance
            + lateral_distance * lateral_distance)
            .sqrt();

        self.yaw = lateral_distance.atan2(downrange_distance).clamp(-0.65, 0.65);
        // Add slight gravity lead (+0.11 rad) so ~75% power arcs naturally onto the cursor
        self.pitch = (vertical_distance.atan2(ground_distance) + 0.11).clamp(-0.2, 0.75);
    }

    pub fn start_charge(&mut self) {
        if self.screen == AppScreen::Playing
            && self.arrow.is_none()
            && !self.round_over
            && self.arrows_left > 0
            && !self.charging
        {
            self.charging = true;
            self.power = 0.1;
            self.hold_stamina = 1.0;
        }
    }

    pub fn release_fire(&mut self) {
        if self.charging && self.arrow.is_none() && self.arrows_left > 0 {
            self.charging = false;
            self.recoil_timer = 0.28;
            self.arrows_left -= 1;
            self.last_hit = None;
            self.trail.clear();
            let initial_velocity =
                launch_velocity(self.yaw, self.pitch, self.power, self.config.max_speed);
            self.arrow = Some(Arrow {
                pos: self.config.archer_pos,
                vel: initial_velocity,
            });
            self.power = 0.0;
            self.hold_stamina = 1.0;
        }
    }

    pub fn tick(&mut self, delta_seconds: f32) {
        self.time += delta_seconds;
        if self.recoil_timer > 0.0 {
            self.recoil_timer = (self.recoil_timer - delta_seconds).max(0.0);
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

            if let Some((hit_points, hit_position)) =
                score_target_hit_pos(previous_position, active_arrow.pos, &self.config.target)
            {
                let impact_angle = arrow_screen_angle(&active_arrow, &self.config.grid);
                self.score += hit_points;
                self.last_hit = Some(hit_points);
                self.stuck_arrows.push(StuckArrow {
                    pos: hit_position,
                    angle: impact_angle,
                });
                self.arrow = None;
                if self.arrows_left == 0 {
                    self.round_over = true;
                }
            } else if active_arrow.pos.z <= 0.0
                || active_arrow.pos.x > self.config.target.pos.x + 4.0
            {
                self.last_hit = Some(0);
                self.arrow = None;
                if self.arrows_left == 0 {
                    self.round_over = true;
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
            pos: self.config.archer_pos,
            vel: launch_velocity(self.yaw, self.pitch, preview_power, self.config.max_speed),
        };
        let current_wind = wind_at(&self.config.wind, self.time);
        let simulation_step_seconds = 0.035;
        let mut arc_points = Vec::with_capacity(step_count);
        for _ in 0..step_count {
            let previous_position = simulated_arrow.pos;
            step_arrow(
                &mut simulated_arrow,
                current_wind,
                self.config.gravity,
                simulation_step_seconds,
            );
            if let Some((hit_points, hit_position)) = score_target_hit_pos(
                previous_position,
                simulated_arrow.pos,
                &self.config.target,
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
            if simulated_arrow.pos.x > self.config.target.pos.x + 2.0 {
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

    pub fn reset(&mut self) {
        *self = Self::new(self.config);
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
