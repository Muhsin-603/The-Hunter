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
        }
    }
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

#[derive(Debug, Clone)]
pub struct GameState {
    pub config: LevelConfig,
    pub yaw: f32,
    pub pitch: f32,
    pub power: f32,
    pub charging: bool,
    pub recoil_timer: f32,
    pub arrows_left: u32,
    pub score: u32,
    pub last_hit: Option<u32>,
    pub arrow: Option<Arrow>,
    pub trail: Vec<Vec3>,
    pub stuck_arrows: Vec<Vec3>,
    pub time: f32,
    pub round_over: bool,
}

impl GameState {
    pub fn new(config: LevelConfig) -> Self {
        Self {
            arrows_left: config.max_arrows,
            config,
            yaw: 0.0,
            pitch: 0.22,
            power: 0.0,
            charging: false,
            recoil_timer: 0.0,
            score: 0,
            last_hit: None,
            arrow: None,
            trail: Vec::with_capacity(24),
            stuck_arrows: Vec::with_capacity(config.max_arrows as usize),
            time: 0.0,
            round_over: false,
        }
    }

    pub fn archer_pose(&self) -> ArcherPose {
        if self.recoil_timer > 0.0 {
            ArcherPose::Release
        } else if self.charging {
            let stage = if self.power < 0.4 {
                0
            } else if self.power < 0.75 {
                1
            } else {
                2
            };
            ArcherPose::Charging(stage)
        } else {
            ArcherPose::Idle
        }
    }

    pub fn aim_delta(&mut self, dyaw: f32, dpitch: f32) {
        self.yaw = (self.yaw + dyaw).clamp(-0.65, 0.65);
        self.pitch = (self.pitch + dpitch).clamp(-0.2, 0.75);
    }

    /// Maps mouse cursor `(col, row)` directly onto the target plane `(x = target.pos.x, y, z)`.
    pub fn aim_from_cursor(&mut self, col: u16, row: u16) {
        let sx = self.config.grid.width as f32 / 120.0;
        let sy = self.config.grid.height as f32 / 30.0;
        let scale = sx.min(sy).max(0.01);
        let origin_col = self.config.grid.width as f32 * 0.16;
        let origin_row = self.config.grid.height as f32 * 0.56;

        let tx = self.config.target.pos.x;
        let y = tx - (col as f32 - origin_col) / (5.0 * scale);
        let z = (origin_row + (tx + y) * 0.45 * scale - row as f32) / (2.5 * scale);

        let dx = (tx - self.config.archer_pos.x).max(0.1);
        let dy = y - self.config.archer_pos.y;
        let dz = z - self.config.archer_pos.z;
        let dist_xy = (dx * dx + dy * dy).sqrt();

        self.yaw = dy.atan2(dx).clamp(-0.65, 0.65);
        // Add slight gravity lead (+0.11 rad) so ~75% power arcs naturally onto the cursor
        self.pitch = (dz.atan2(dist_xy) + 0.11).clamp(-0.2, 0.75);
    }

    pub fn start_charge(&mut self) {
        if self.arrow.is_none() && !self.round_over && self.arrows_left > 0 && !self.charging {
            self.charging = true;
            self.power = 0.1;
        }
    }

    pub fn release_fire(&mut self) {
        if self.charging && self.arrow.is_none() && self.arrows_left > 0 {
            self.charging = false;
            self.recoil_timer = 0.28;
            self.arrows_left -= 1;
            self.last_hit = None;
            self.trail.clear();
            let vel = launch_velocity(self.yaw, self.pitch, self.power, self.config.max_speed);
            self.arrow = Some(Arrow {
                pos: self.config.archer_pos,
                vel,
            });
            self.power = 0.0;
        }
    }

    pub fn tick(&mut self, dt: f32) {
        self.time += dt;
        if self.recoil_timer > 0.0 {
            self.recoil_timer = (self.recoil_timer - dt).max(0.0);
        }
        if self.charging {
            self.power = (self.power + self.config.charge_rate * dt).min(1.0);
        }
        if let Some(mut arrow) = self.arrow {
            let prev = arrow.pos;
            let wind = wind_at(&self.config.wind, self.time);
            step_arrow(&mut arrow, wind, self.config.gravity, dt);
            if self.trail.len() >= 24 {
                self.trail.remove(0);
            }
            self.trail.push(arrow.pos);

            if let Some((pts, hit_pos)) = score_target_hit_pos(prev, arrow.pos, &self.config.target)
            {
                self.score += pts;
                self.last_hit = Some(pts);
                self.stuck_arrows.push(hit_pos);
                self.arrow = None;
                if self.arrows_left == 0 {
                    self.round_over = true;
                }
            } else if arrow.pos.z <= 0.0 || arrow.pos.x > self.config.target.pos.x + 4.0 {
                self.last_hit = Some(0);
                self.arrow = None;
                if self.arrows_left == 0 {
                    self.round_over = true;
                }
            } else {
                self.arrow = Some(arrow);
            }
        }
    }

    /// Generates predicted ballistic arc, optional target-ring hit `(points, pos)`, and ground landing `pos`.
    pub fn preview_trajectory_with_hit(
        &self,
        steps: usize,
    ) -> (Vec<Vec3>, Option<(u32, Vec3)>, Option<Vec3>) {
        let preview_power = if self.charging { self.power } else { 0.75 };
        let mut arrow = Arrow {
            pos: self.config.archer_pos,
            vel: launch_velocity(self.yaw, self.pitch, preview_power, self.config.max_speed),
        };
        let wind = wind_at(&self.config.wind, self.time);
        let dt = 0.035;
        let mut pts = Vec::with_capacity(steps);
        for _ in 0..steps {
            let prev = arrow.pos;
            step_arrow(&mut arrow, wind, self.config.gravity, dt);
            if let Some((points, hit_pos)) =
                score_target_hit_pos(prev, arrow.pos, &self.config.target)
            {
                pts.push(hit_pos);
                return (pts, Some((points, hit_pos)), None);
            }
            if arrow.pos.z <= 0.0 {
                let ground_pos = Vec3::new(arrow.pos.x, arrow.pos.y, 0.0);
                pts.push(ground_pos);
                return (pts, None, Some(ground_pos));
            }
            if arrow.pos.x > self.config.target.pos.x + 2.0 {
                break;
            }
            pts.push(arrow.pos);
        }
        (pts, None, None)
    }

    /// Generates predicted ballistic arc points from the bow using current aim and power (or 0.75 nominal).
    pub fn preview_trajectory(&self, steps: usize) -> Vec<Vec3> {
        self.preview_trajectory_with_hit(steps).0
    }

    pub fn reset(&mut self) {
        *self = Self::new(self.config);
    }
}

/// Evaluates shifting wind `(wx, wy)` at `time` seconds.
pub fn wind_at(cfg: &WindConfig, time: f32) -> (f32, f32) {
    match cfg.pattern {
        WindPattern::Sine { frequency } => {
            let phase = time * frequency;
            (
                cfg.base_x + cfg.amplitude_x * phase.cos(),
                cfg.base_y + cfg.amplitude_y * phase.sin(),
            )
        }
        WindPattern::Gust { period, duty } => {
            let active = period > 0.0 && (time % period) < (period * duty);
            if active {
                (cfg.base_x + cfg.amplitude_x, cfg.base_y + cfg.amplitude_y)
            } else {
                (cfg.base_x, cfg.base_y)
            }
        }
    }
}

/// Computes initial arrow velocity from aim angles and normalized draw power.
pub fn launch_velocity(yaw: f32, pitch: f32, power: f32, max_speed: f32) -> Vec3 {
    let speed = power.clamp(0.05, 1.0) * max_speed;
    let cos_p = pitch.cos();
    Vec3::new(
        speed * cos_p * yaw.cos(),
        speed * cos_p * yaw.sin(),
        speed * pitch.sin(),
    )
}

/// Advances arrow by `dt` under wind acceleration and gravity.
pub fn step_arrow(arrow: &mut Arrow, wind: (f32, f32), gravity: f32, dt: f32) {
    arrow.vel.x += wind.0 * dt;
    arrow.vel.y += wind.1 * dt;
    arrow.vel.z -= gravity * dt;
    arrow.pos.x += arrow.vel.x * dt;
    arrow.pos.y += arrow.vel.y * dt;
    arrow.pos.z += arrow.vel.z * dt;
}

/// Angled 3/4 isometric 2.5D projection into floating-point terminal `(col, row)`.
pub fn project_iso_f(pos: Vec3, grid: &GridConfig) -> (f32, f32) {
    let sx = grid.width as f32 / 120.0;
    let sy = grid.height as f32 / 30.0;
    let scale = sx.min(sy);
    let origin_col = grid.width as f32 * 0.16;
    let origin_row = grid.height as f32 * 0.56;

    let col = origin_col + (pos.x - pos.y) * 5.0 * scale;
    let row = origin_row + (pos.x + pos.y) * 0.45 * scale - pos.z * 2.5 * scale;
    (col, row)
}

/// Angled 3/4 isometric 2.5D projection into terminal `(col, row)` with 2:1 cell aspect compensation.
pub fn project_iso(pos: Vec3, grid: &GridConfig) -> (i32, i32) {
    let (col, row) = project_iso_f(pos, grid);
    (col.round() as i32, row.round() as i32)
}

/// Checks if an arrow segment `[prev, curr]` crosses the target plane, returning `(points, hit_pos)`.
pub fn score_target_hit_pos(prev: Vec3, curr: Vec3, target: &TargetConfig) -> Option<(u32, Vec3)> {
    let tx = target.pos.x;
    if prev.x > tx || curr.x < tx {
        return None;
    }
    let dx = curr.x - prev.x;
    let t = if dx.abs() < 1e-6 {
        0.0
    } else {
        ((tx - prev.x) / dx).clamp(0.0, 1.0)
    };
    let hit_y = prev.y + (curr.y - prev.y) * t;
    let hit_z = prev.z + (curr.z - prev.z) * t;
    let dist = ((hit_y - target.pos.y).powi(2) + (hit_z - target.pos.z).powi(2)).sqrt();

    target
        .rings
        .iter()
        .find(|ring| dist <= ring.radius)
        .map(|ring| (ring.points, Vec3::new(tx, hit_y, hit_z)))
}

/// Checks if an arrow segment `[prev, curr]` crosses the target plane and scores concentric rings.
pub fn score_target_hit(prev: Vec3, curr: Vec3, target: &TargetConfig) -> Option<u32> {
    score_target_hit_pos(prev, curr, target).map(|(pts, _)| pts)
}
