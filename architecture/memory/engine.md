# Engine (`src/engine.rs`)

Pure simulation and projection. Zero `std::io`, zero `crossterm`. Uses angled 3/4 isometric 2.5D (`x/y` ground + `z` height) for depth cues without raycaster overhead.

## Core Types
- `Vec3 { x, y, z }`: `x` downrange, `y` lateral, `z` vertical height.
- `AppScreen`: `StartMenu`, `LevelSelect`, `Settings`, `Playing`, `Paused`.
- `ArcherPose`: `Idle`, `Charging(0..=2)`, `Release`.
- `Arrow { pos, vel }`.
- `StuckArrow { pos, local_offset, angle }` — `local_offset` keeps arrows attached to moving targets.
- `PoleState { base_pos, perch_height, sprite_variant, is_empty }` (`perch_pos()` returns top).
- `SeagullPhase`: `Approaching`, `Waiting`, `Landing`, `Perched`, `TakingOff`, `FlyingAway`, `Falling`, `Vanishing`.
- `Seagull { pos, vel, facing_right, travel_direction, anim_time, phase }`.
- `GameState`: holds `config`, aim (`yaw`, `pitch`), `power`, `hold_stamina`, `charging`, `recoil_timer`, `arrows_left`, `score`, `last_hit`, `arrow`, `trail` (cap `24`), `stuck_arrows`, `poles`, `seagulls`, `seagull_spawn_timer`, `seagull_spawn_count`, `time`, `round_time_remaining`, `round_over`, `screen`, `menu_index`, `show_aim_arc`, `current_level_index`.

## Physics & Aiming
- `project_iso_f` / `project_iso`: 3/4 isometric projection with 2:1 cell compensation relative to `120x30`.
- `launch_velocity(yaw, pitch, power, max_speed)`: clamps power `[0.05, 1.0]`.
- `step_arrow`: applies `wind_at` `(x, y)` acceleration and `-gravity` to `z`.
- `wind_at`: `WindPattern::Sine { frequency }` and `WindPattern::Gust { period, duty }`.
- `aim_from_cursor`:
  - `TargetRange`: solves onto `current_target_pos().x` plane with `+0.11` rad gravity lead.
  - `SeagullPoles`: locks `yaw = 0.0` and solves `(x, z)` directly on `y = 0.0` plane with `+0.09` rad lead.
- `arrow_spawn_pos()`: bow-hand world offset (`archer_pos + (2.4, 0.0, 1.5)`), used by `aim_from_cursor`, `release_fire`, and `preview_trajectory_with_hit`.
- `preview_trajectory_with_hit(step_count)`: returns `(points, Option<(points, hit_pos)>, Option<ground_pos>)`. Checks target rings in `TargetRange` (max `x = target.x + 2.0`) and seagulls in `SeagullPoles` (max `x = 22.0`).
- `arrow_screen_angle`: projected screen-space angle (negative = climbing, positive = falling).
- `comic_shake(elapsed_seconds)`: deterministic bounded `(-1..=1, -1..=1)` micro-shake bursts.

## Timers, Stamina & Round Flow
- `tick(delta_seconds)`: returns immediately when `screen == AppScreen::Paused`.
- Round timer counts down only during `Playing && !round_over`; sets `round_over = true`, `menu_index = 0`, stops charge at `0.0`.
- Hold stamina: drains at `(0.6 + 0.8 * power) / max_hold_seconds` while charging; at `0.0`, applies deterministic wobble and auto-releases. Recovers at `0.8/s` when not charging. `release_fire()` requires `screen == AppScreen::Playing && !round_over`.
- `pause()` / `resume()` toggle `Playing <-> Paused` (blocked when `round_over`).
- `load_level_index(idx)` resets state with `level_by_index(idx)` and preserves `show_aim_arc`.
- `next_level_index()` returns `Some(idx + 1)` only when `idx + 1 < available_levels().len()`.

## Level 3 Seagulls & Poles
- Poles (`default_level_3_poles()`): both on `y = 0.0` aim plane (`x=12.0, perch=2.6`, variant `0`; `x=16.0, perch=2.3`, variant `1`).
- Constants: spawn every `3.0s` (first at `0.4s`), perch `1.5s`, wait `1.0s` when full, land/takeoff transition `0.35s`, flight speed `5.4`, vanish fade `0.9s`.
- Direction: `next_seagull_direction()` hashes `seagull_spawn_count` only (frame-rate independent for native/WASM parity). `1.0` spawns at `x=-3.0`, `-1.0` spawns at `x=22.0`.
- Pole selection: `nearest_empty_pole_index(origin_x)` reserves closest empty pole (`min |x - origin_x|`).
- Exit: despawns at `x > 22.0` (going right) or `x < -4.0` (going left).
- `score_seagull_hit`: flying head `15`, flying body `10`, perched head `10`, perched body `5`. Head center `pos.z + 0.42` (radius `0.26` perched / `0.28` flying); body radius `0.55` perched / `0.62` flying.
- Hit frees reserved pole immediately (`is_empty = true`), drops seagull under gravity to `z = 0.0`, then fades in `Vanishing` **only after** hitting ground.

## Level 4 Knight Siege
- Types: `KnightHairVariant` (`Bald` | `ShortHair`), `KnightHitZone` (`Head` | `Shield` | `Foot`), `KnightPhase` (`Walking`, `Staggered`, `Striking`, `Vanishing`), `Knight`, `FallingHelmet`.
- All knight delays, movement speeds, spawn/strike distances, fade durations, and hitbox bounds come from `self.config.knight` (`KnightConfig` in `src/levels.rs`).
- Single knight spawns off-screen right at `spawn_x` (`23.5`, first at `0.4s`, respawn `2.0s` after kill vanish). Walks left at `walk_speed` (`1.65`); strikes at sword reach `x <= strike_distance_x` (`5.4`, `0.45s` windup) then fades archer out over `0.8s` and sets `round_over = true`.
- Variant hash uses `knight_spawn_count` only (frame-rate independent for native/WASM parity). Revealed head shown only when `!helmet_on`.
- Limited/unlimited arrows: `has_unlimited_arrows()` returns `self.config.max_arrows == 0`; `has_arrow_available()` checks `has_unlimited_arrows() || arrows_left > 0`. Level 4 uses `12` arrows, `5` knights (`max_knights: 5`, ends round once all 5 are cleared), and `40.0s`; Level 5 uses `0` (unlimited arrows & knights).
- Hitboxes (`x` half-width `0.9`, `y = 0.0`): `Foot` (`0.0..1.1`), `Shield` (`1.1..4.5`), `Head` (`4.5..6.4`). Any hit staggers `1.0s`. `Shield`/`Foot` bounce arrow (`arrow_bouncing = true`, reversed `vel.x`).
- **Golden Knight (`Knight.is_golden`, `FallingHelmet.is_golden`):** Normal knights pop helmet at **any power** (`+10`) and die on bare-head hit at any power (`+25`). **Only golden knights** require `arrow_launched_at_max_power` (`power >= HELMET_POP_MIN_POWER = 0.99`) to pop their helmet (`+20`, else bounce with `BLOCKED!` / `+0`); bare-head kills at any power (`+50`). Level 4 picks exactly `1` golden slot in `0..max_knights` (`golden_knight_spawn_index` from `knight_round_seed`, rotated on `reset()`). Level 5 uses deterministic `next_knight_is_golden(spawn_count)` (`~25%`). Bare-head kills spawn a deterministic 3-squirt `HeadSplatter` fountain (`head_splatters`, pulses at `0.0s`, `0.35s`, `0.72s` with 14/12/9 droplets under gravity over `1.65s`). `KnightSiege` reuses `apply_knight_arrow_hit()`.

## Level 5 Knight Summoner Pair
- `SeagullPhase::Orbiting` circles the front knight (or praying knight fallback) in `(x, z)` at `y = 0.0` using `KnightPairConfig`.
- `GameState` adds `praying_knight`, `praying_knight_kneeling`, `praying_has_summoned_initial`, `praying_summon_kneel_timer`, `summoned_seagull_respawn_timer`, `summoned_seagull_angle`.
- Pair spawns with normal knight at `spawn_x` (`23.5`) and praying knight at `spawn_x + praying_spawn_offset_x` (`25.7`). Praying knight walks to `praying_stop_x` (`18.0`), briefly kneels (`1.0s`) to summon an `Orbiting` seagull, then stands up and advances/attacks like a normal knight.
- Arrow hit order & preview (`knight_head_preview_points`): `Orbiting` seagull (`+10`, stops arrow, `5.0s` resummon timer) -> front knight -> praying knight (lower kneeling hitboxes via `praying_knight_hit_config()` while kneeling, full standing bounds otherwise). Both knights can spawn golden via `next_knight_is_golden`.
- When the orbiting seagull dies, the praying knight waits `5.0s` then briefly kneels and resummons another seagull (even while advancing or if the front knight died). Front knight death does NOT release the seagull; **only** praying knight death stops summoning and releases the orbiting seagull (`FlyingAway`). Pair respawns `2.5s` after both knights are cleared.

## Level 6 Cube Boss
- Types: `CubeBossPhase` (`WaitingForKnight`, `Entering`, `Active`, `TimeoutAttack`, `Defeated`), `CubeBoss`, `GlassShard`, `CUBE_FACE_COLORS` (exact RGBs from `assets/cube/*.png`), `CUBE_FACE_INDICES`.
- Helpers: `rotate_cube_point`, `cube_world_corners`, `score_cube_face_hit` (Möller–Trumbore ray/triangle test over all 6 faces sorted front-to-back; skips `!faces_intact[i]` so arrows pass through broken faces to hit intact faces behind them).
- Intro flow holds `round_time_remaining` at `45.0s` while `WaitingForKnight`. After the single intro knight clears (`self.knight.is_none() && knight_spawn_count >= max_knights`), cube enters (`Entering` -> `Active`) and timer begins ticking.
- Shattering a face awards `+50`, spawns colored `GlassShard` particles, boosts spin, and resets `regen_idle_timer = 0.0`. While `Active`, the cube smoothly patrols in X/Z around `(hover_x, hover_z)` (`y = 0.0`). Every `3.0s` idle, lowest-index broken face regenerates. Breaking all 6 faces enters `Defeated` (`+200` bonus, `round_over = true`). Timeout triggers `TimeoutAttack` (rapid spin, rush through archer head with head-gone blood splatter + archer fade, continue straight left off-screen past `kill_exit_x`, then `round_over = true`).

