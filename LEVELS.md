# The Hunter — Levels Guide

Detailed breakdown of every playable level. All level configs, timers, speeds, and hitboxes are defined in [`src/levels.rs`](src/levels.rs) and should be kept in sync here whenever a level is added or changed.

## Overview

| Level | Index | Label | Mode | Arrows | Round Timer | Max Hold |
| :--- | :---: | :--- | :--- | :---: | :---: | :---: |
| **Level 1** | `0` | `LEVEL 1` | `TargetRange` | `5` | `15.0s` | `3.0s` |
| **Level 2** | `1` | `LEVEL 2` | `TargetRange` | `5` | `15.0s` | `3.0s` |
| **Level 3** | `2` | `LEVEL 3` | `SeagullPoles` | `8` | `25.0s` | `3.0s` |
| **Level 4** | `3` | `LEVEL 4` | `KnightSiege` | `12` | `40.0s` | `3.0s` |
| **Level 5** | `4` | `LEVEL 5` | `KnightSummonerPair` | `INF` | `60.0s` | `3.0s` |
| **Level 6** | `5` | `LEVEL 6` | `CubeBoss` | `INF` | `45.0s` | `3.0s` |

---

## Shared Physics & Controls
- **Grid:** `120x30` terminal cells (`240x120` Braille dots + ASCII/TrueColor half-blocks)
- **Archer position:** `(0.0, 0.0, 0.8)`
- **Gravity:** `9.8` | **Max arrow speed:** `30.0` | **Charge rate:** `0.85/s`
- **Hold stamina:** Drains faster at high draw power (`max_hold_seconds: 3.0`), auto-releases with wobble when depleted
- **Default wind:** Sine crosswind (`base_x: 0.0`, `base_y: 0.3`, `amplitude_x: 0.4`, `amplitude_y: 1.6`, `frequency: 0.7`)

---

## Level 1 — Standing Target Range
- **Mode:** `TargetRange` | **Arrows:** `5` | **Timer:** `15.0s`
- **Target:** Static tripod target (`TargetSprite::Standing`) at `(16.0, 0.0, 1.5)`
- **Concentric ring scoring:**
  - Inner bullseye (`radius: 0.45`): **`+10`**
  - Middle ring (`radius: 0.95`): **`+5`**
  - Outer ring (`radius: 1.45`): **`+2`**
- **Notes:** Arrows stick into the target face at the exact impact point and angle.

---

## Level 2 — Floating Target
- **Mode:** `TargetRange` | **Arrows:** `5` | **Timer:** `15.0s`
- **Target:** Floating straw target (`TargetSprite::Floating`) centered at `(16.0, 0.0, 2.2)`
- **Movement:** `FloatingPatrol` constant-speed triangle wave (`speed: 0.9`, `amplitude_y: 0.65`, `amplitude_z: 1.05`)
- **Scoring:** Same concentric rings as Level 1 (`10 / 5 / 2`)
- **Notes:** Stuck arrows ride along with the moving target via `local_offset`.

---

## Level 3 — Seagull Poles
- **Mode:** `SeagullPoles` | **Arrows:** `8` | **Timer:** `25.0s`
- **Aim plane:** Locked onto `y = 0.0` (overlay `'·'` arc stays visible over poles/seagulls)
- **Poles:** Two wooden poles on `y = 0.0`:
  - Pole 1: `x = 12.0`, `perch_height = 2.6`
  - Pole 2: `x = 16.0`, `perch_height = 2.3`
- **Seagull behavior:**
  - Spawns every `3.0s` (first at `0.4s`) from alternating left (`x = -3.0`) and right (`x = 22.0`) sides
  - Reserves nearest empty pole, lands (`0.35s`), perches (`1.5s`), takes off (`0.35s`), and flies off-screen
  - If all poles are occupied, waits briefly (`1.0s`) hovering before flying away
  - Hit seagull frees its pole immediately, falls under gravity to `z = 0.0`, then fades out (`0.9s`)
- **Scoring:**
  - Flying head: **`+15`** | Flying body: **`+10`**
  - Perched head: **`+10`** | Perched body: **`+5`**

---

## Level 4 — Knight Siege
- **Mode:** `KnightSiege` | **Arrows:** `12` (`max_arrows: 12`) | **Knights:** `5` (`max_knights: 5`) | **Timer:** `40.0s`
- **Enemy:** Single armored knight marching right → left toward the archer (`KnightConfig`)
- **Timing & movement:**
  - Spawns at `x = 23.5` (first at `0.4s`), walks left at `1.65`
  - Respawns `2.0s` after the previous knight finishes vanishing (`1.55s` fall-to-knees & fade)
  - Strikes at sword reach `x = 5.4` (`0.45s` windup), fades archer out (`1.55s`), and ends the round
- **Hitboxes (`x` half-width `0.9`) & combat:**
  - **Foot** (`z: 0.0–1.1`): Arrow bounces off (`BLOCKED!`, `+0`), knight staggers `1.0s`
  - **Shield** (`z: 1.1–4.5`): Arrow bounces off (`BLOCKED!`, `+0`), knight raises guard & staggers `1.0s`
  - **Head** (`z: 4.5–6.4`):
    - **Normal knight:** Hit #1 pops helmet off at **any draw power** (**`+10`**), revealing bald or short-hair head and staggering `1.0s`. Hit #2 (bare head) kills at **any power** (**`+25`**).
    - **Golden knight** (*gold-tinted armor + helmet; **1 of the 5 knights** at random in Level 4*): Hit #1 pops the golden helmet **only at max draw power (`100%`)** (**`+20`**) — lower-power hits bounce off (`BLOCKED!`, `+0`) and stagger `1.0s`. Hit #2 (bare head) kills at **any power** (**`+50`**).

---

## Level 5 — Knight Summoner Pair
- **Mode:** `KnightSummonerPair` | **Arrows:** `INF` (`max_arrows: 0`) | **Timer:** `60.0s`
- **Enemies:** Paired **normal knight** (front) + **praying knight** (back) (`KnightPairConfig`). Either knight in a pair has a random chance (`~25%`) to spawn as a **golden knight**.
- **Spawning & formation:**
  - Normal knight spawns at `x = 23.5`; praying knight spawns behind at `x = 25.7` (`+2.2` offset)
  - Praying knight walks to `x = 18.0`, briefly **kneels (`1.0s`)** to summon a circling seagull, then **stands up and advances/attacks like a normal knight**
  - When both knights are cleared, the next pair spawns after **`2.5s`**
- **Orbiting seagull shield:**
  - Orbits the pair in `(x, z)` on the `y = 0.0` plane (`radius_x: 2.6`, `radius_z: 2.4`, `center_z: 3.6`, `angular_speed: 2.1`)
  - Intercepts incoming arrows (**`+10`**, arrow stops, seagull falls & vanishes)
  - After a seagull dies, the praying knight waits **`5.0s`**, briefly kneels (`1.0s`), and summons another seagull (even while advancing or after the front knight dies)
  - **Front knight death** does **not** release the seagull — it stays orbiting the praying knight
  - **Only praying knight death** stops summoning and sends the orbiting seagull flying away
- **Hitboxes & combat:**
  - Both knights use the Level 4 2-headshot + helmet-pop + shield/foot bounce rules (including golden knight bonus `+20/+50` and max-power golden helmet pop)
  - While the praying knight is kneeling to summon, its hitbox is lower (`foot: 0.0–0.9`, `shield: 0.9–3.2`, `head: 3.2–4.8`); while standing/advancing, it uses the full standing knight hitboxes

---

## Level 6 — The Rotating Cube
- **Mode:** `CubeBoss` | **Arrows:** `INF` (`max_arrows: 0`) | **Timer:** `45.0s` (`CubeBossConfig`)
- **Presentation:** No health bar and no boss label in the HUD.
- **Intro flow:**
  - Starts with 1 normal Level 4 armored knight (`max_knights: 1`). The `45.0s` timer stays paused until the knight is killed and finishes vanishing.
  - Once cleared, the rotating 6-face cube slides smoothly from off-screen right (`x = 24.5`) into hover position (`x = 16.5, z = 3.2`), and the `45.0s` countdown begins.
- **Cube mechanics:**
  - Slowly rotates in 3D displaying the exact 6 solid face colors from `assets/cube/*.png`: red `(255,72,72)`, blue `(18,155,255)`, lavender `(183,173,242)`, magenta `(185,42,255)`, lime `(159,228,47)`, indigo `(66,54,143)`.
  - Hitting an intact face shatters it like glass (**`+50`**, colored glass shard particles, brief spin boost, resets the `3.0s` regeneration timer).
  - Broken faces render as hollow dashed wireframe gaps — subsequent arrows pass straight through a broken face to hit intact faces behind it.
  - **Movement:** Smoothly drifts in X/Z around `(16.5, 3.2)` (`patrol_amplitude_x: 2.2`, `patrol_amplitude_z: 1.05`, `patrol_speed_x: 1.15`, `patrol_speed_z: 1.75`).
  - **Regeneration:** If no face is broken for `3.0s`, broken faces regenerate one by one in ascending index order (`0..5`) every `3.0s`.
- **Win / Timeout:**
  - Breaking all 6 faces destroys the cube (**`+200`** defeat bonus) and ends the round.
  - If the `45.0s` timer reaches `0.0s`, the cube spins rapidly, rushes straight through the archer's head (same head-gone + blood splatter + archer fade animation as knight kills), continues straight left off-screen (`x <= -8.0`), and ends the round.

---

## Updating This File
Whenever you add a new level or modify an existing level's config, mechanics, scoring, or timings:
1. Update [`src/levels.rs`](src/levels.rs) (and matching engine/render/web files).
2. Update this file (`LEVELS.md`) so the player-facing specs stay accurate.
3. Update [`architecture/memory/levels.md`](architecture/memory/levels.md) with any technical/structural changes.
