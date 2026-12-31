# Rendering (`src/assets.rs` & `src/sixel_sprites.rs`)

Pure rendering into a single pre-allocated ANSI `String` (flushed once per tick in `src/main.rs` to prevent flicker). Zero `std::io`, zero `crossterm`.

## `MixedCanvas`
- Grid: `120x30` terminal cells = `240x120` Braille dots (`2x4` per cell).
- Background: `TERMINAL_BACKGROUND_COLOR = (12, 12, 14)` (`#0c0c0e`).
- Two layers: `braille_dot_luminances` (underlay) and `overlay_cells` (ASCII chars + TrueColor half-blocks `\u{2580}`/`\u{2584}`).
- **Layer rule:** `overlay_cells` ALWAYS overrides Braille dots regardless of draw order.
  - Because poles/seagulls are half-block overlay sprites, Level 3 draws the aim arc as overlay `'·'` (`(245, 250, 255)`) so poles never hide it.
- Output ends with `\x1b[0m`; NO Sixel (`\x1bP`) and NO synchronized-update (`\x1b[?2026`).

## Baked Selective-Color Sprites (`src/sixel_sprites.rs`)
- `HB_P_DRAW_0..3` (`28x24`): kneeling archer, olive hood + exact wood-bow mask, rest grayscale. Drawn at `(archer_col - 11, archer_row - 8)` + `comic_shake`.
- `HB_TARGET` (`20x24`): Level 1 tripod target, red ring revealed, high-contrast black/white rings. Aligned at `(target_col - 6, target_row - 4)` (red centroid `col 6.42, cell_row 4.18`).
- `HB_TARGET_FLOATING` (`16x20`): Level 2 straw target (`assets/target/target-floating.png`), yellow/red bullseye revealed. Aligned at `(target_col - 7, target_row - 5)` (yellow centroid `col 6.65, cell_row 5.29`).
- `HB_SEAGULL_FLY_1`, `HB_SEAGULL_FLY_2`, `HB_SEAGULL_LAND` (`16x14`), `HB_SEAGULL_SIT` (`12x10`): white/grayscale body, yellow beak/legs revealed. Mirrored horizontally when `facing_right` via `draw_color_halfblock_sprite_ex`.
- `HB_POLE_1` (`8x16`): bollard post, green cap revealed.
- `HB_POLE_2` (`8x16`): grayscale wooden piling.
- **Level 4 & 5 knights (`src/knight_sprites.rs`):** 18 sprites baked from `assets/knights/*.png` (`28x32` standing/walk/guard/kneel-pray, `38x32` strike) + `HB_KNIGHT_HELMET` (`10x8`). Armor/scarf grayscale; unhelmeted frames stamp sculpted warm-skin/brown-hair/dark-eye head overlays. Level 5 renders `praying_knight` behind the front knight and draws `Orbiting` seagulls with the flying flap animation.
- **Golden knight tint (`src/assets.rs`):** `tint_gold_pixel` / `draw_color_halfblock_sprite_clipped_tinted` tints grayscale armor/helmet pixels (`r == g && g == b`, `lum >= 30`) metallic gold for `Knight.is_golden` and `FallingHelmet.is_golden`, leaving skin, hair, and dark eye untouched.
- `draw_color_halfblock_sprite_ex` also supports dithered gradient `fade_progress` (`0.0..=1.0`) for ground-only seagull vanishing, knight death, falling helmet, and archer death.
- `MixedCanvas::draw_contact_shadow` renders height- and fade-aware dithered Braille elliptical ground shadows (dense core, soft rim, ordered dither) under archer, targets (floating target scales with `z`), poles, seagulls (scales with `z`), knights (widens during `Striking`), and `falling_helmet`.
- `draw_head_splatters` renders a slow 3-pulse vertical crimson blood fountain (`(235, 22, 30)` jet & streaks, `(105, 8, 14)` ground pools; pulses `0.0–0.16s`, `0.35–0.50s`, `0.72–0.86s`) tracking the knight's falling neck stump (or fixed at the crouched archer's neck on `archer_dead`); `draw_color_halfblock_sprite_clipped` immediately hides head rows (`6` standing/strike knight, `15` kneeling pray knight, `7` archer), switches killed knights to the baked headless kneeling sprite shifted forward when `knight_fall_to_knees_progress >= 0.35`, and `knight_visual_fade_after_splatter` holds both killed knights and the killed archer (plus archer shadow) solid for the first `72%` (`~1.12s` of `1.55s`) before fading out.
- **Level 6 Cube Boss (`draw_cube_boss`):** Pure 3D rotating cube rasterized directly with TrueColor half-blocks (`\u{2580}`/`\u{2584}`) via `fill_halfblock_triangle` and `draw_halfblock_line`, back-to-front painter's sort along isometric depth (`x + y`), exact 6 RGB colors from `CUBE_FACE_COLORS`. Broken faces draw dim dashed wireframe gaps before intact solid faces so hollow interiors reveal intact back faces. Renders tumbling `glass_shards` and an altitude-scaled Braille contact shadow; no boss label or health bar.

## World, HUD & Sun-Clock
- Separate sun removed; combined into `draw_round_clock` at top-center (`dot_x = dot_width/2`, `dot_y = 20`, `radius = 9.0`): dithered Braille halo, 8 radiating rays, bezel, clockwise-shrinking sector, sweeping hand, `{:>2}s` label below.
- Row 0 left: `SCORE | ARROWS | WIND | HIT`.
- Row 0 right: rectangular `█`/`░` white-gradient `PWR` and `HLD` bars.
- Bottom row: `AIM(yaw,pitch) | LClick/Space:Draw  Mouse/WASD:Aim  Esc/P:Pause`.
- Flying/stuck/nocked arrows: `draw_rotated_arrow` bends with speed flex wave and embeds into target face using `local_offset`. Only at full draw (`ArcherPose::Charging(2)`, `power >= 0.75`), a nocked arrow draws right **before** the archer sprite (behind the bow at `spawn_position.z + 0.2`, `tip_advance = 0.65`); `draw_flying_arrow` also runs before `draw_archer` so launched arrows pass behind the bow while staying in front of world sprites.
- Entry points: `render_frame_with_modals(state, out, draw_modals)`, `render_frame(state, out)` (`draw_modals = true`), and `render_frame_scaled(state, out, term_cols, term_rows)` (crisp 1:1 centered `120x30` viewport with `#0c0c0e` fill for native `.exe`, plus a clean resize prompt when smaller than `120x30`).
