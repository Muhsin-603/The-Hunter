# Levels (`src/levels.rs`)

All level definitions and tunables live in `src/levels.rs` (moved out of `src/engine.rs`).

## Structs & Enums
- `GridConfig { width: 120, height: 30 }`.
- `WindPattern`: `Sine { frequency }` | `Gust { period, duty }`.
- `WindConfig { base_x, base_y, amplitude_x, amplitude_y, pattern }`.
- `TargetRing { radius, points }`.
- `TargetMotion`: `Static` | `FloatingPatrol { speed, amplitude_y, amplitude_z }` (constant-slope triangle wave).
- `TargetSprite`: `Standing` | `Floating`.
- `TargetConfig { pos, rings: [TargetRing; 3], motion, sprite }`.
- `LevelMode`: `TargetRange` | `SeagullPoles` | `KnightSiege` | `KnightSummonerPair`.
- `KnightConfig`: all Level 4 knight delays, speed, spawn/strike distances, fade timers, and hitbox bounds (`spawn_x`, `strike_distance_x`, `walk_speed`, `first_spawn_delay_seconds`, `respawn_interval_seconds`, `stagger_duration_seconds`, `strike_duration_seconds`, `vanish_duration_seconds`, `archer_death_fade_seconds`, `hit_half_width_x`, `foot_top_z`, `shield_top_z`, `head_top_z`). Always place new level/enemy delay configs here.
- `KnightPairConfig`: Level 5 praying knight & orbiting seagull tuning (`praying_stop_x`, `praying_spawn_offset_x`, kneeling hitbox bounds, `pair_respawn_interval_seconds: 2.5`, `seagull_resummon_delay_seconds: 5.0`, `summon_kneel_duration_seconds: 1.0`, orbit radii/center/speed).
- `LevelConfig`: `grid`, `mode`, `max_arrows`, `archer_pos`, `target`, `wind`, `knight`, `pair`, `gravity`, `max_speed`, `charge_rate`, `max_hold_seconds`, `round_duration_seconds`.
- `LevelEntry { number, label, config }`.

## Current Levels (`available_levels() -> [LevelEntry; 5]`)

| Index | Label | Mode | Arrows | Timer | Hold Max | Key Difference |
| :--- | :--- | :--- | :--- | :--- | :--- | :--- |
| `0` | `LEVEL 1` | `TargetRange` | `5` | `15.0s` | `3.0s` | Static target at `(16.0, 0.0, 1.5)`, rings `10/5/2`, sine wind (`base 0.0, 0.3`, `amp 0.4, 1.6`, `freq 0.7`) |
| `1` | `LEVEL 2` | `TargetRange` | `5` | `15.0s` | `3.0s` | `Floating` target at `(16.0, 0.0, 2.2)`, `FloatingPatrol { speed: 0.9, amplitude_y: 0.65, amplitude_z: 1.05 }` |
| `2` | `LEVEL 3` | `SeagullPoles` | `8` | `25.0s` | `3.0s` | 2 poles on `y = 0.0`, bidirectional seagulls spawning every `3.0s` |
| `3` | `LEVEL 4` | `KnightSiege` | `12` (`max_arrows: 12`) | `40.0s` | `3.0s` | Wave of `5` armored knights (`max_knights: 5`) marching right->left, 2 headshots to kill (1st pops helmet revealing bald/short-hair), shield/foot bounce + 1.0s stagger, 2.0s respawn delay |
| `4` | `LEVEL 5` | `KnightSummonerPair` | `INF` (`max_arrows: 0`) | `60.0s` | `3.0s` | Paired normal knight + praying knight: briefly kneels (`1.0s`) at `x=18.0` to summon circling seagull (`+10`, `5.0s` resummon only if seagull dies), then advances & attacks like a normal knight; seagull leaves only when praying knight dies; next pair `2.5s` after clear |

## Adding a New Level
1. Add `LevelConfig::level_N()` and extend `available_levels()` in `src/levels.rs`.
2. Add matching `[ LEVEL N ]` button + `exports.wasm_load_level(N - 1)` handler in `web/index.html` (parity test enforces this).
3. Rust `LevelSelect` screen and `Round Over` `[ NEXT LEVEL ]` button auto-adapt from `available_levels()`.
4. Keep user's manual `max_hold_seconds: 3.0` tuning intact.
5. Update `LEVELS.md` (not `README.md`) with the level's full player-facing details, and update this file with structural changes.
