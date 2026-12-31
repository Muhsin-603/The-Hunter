# UI & Input (`src/assets.rs`, `src/main.rs`, `web/index.html`)

## Shared Visual Design Tokens
- Panel bg `#0c0c0e` `(12, 12, 14)`, dim border `#4e545c` `(78, 84, 92)`, title cream `#f2ede4` `(242, 237, 228)`, title shadow `#8c3b2e` `(140, 59, 46)`, accent rust `#e06b48` `(224, 107, 72)`, main text `#e8eef4` `(232, 238, 244)`, muted `#8a929a`.
- Selected item: borderless `▸ LABEL` (`\u{25b8}`) in rust `#e06b48` (zero solid green boxes, zero `[ ]` brackets). Only ONE item may be highlighted rust at a time (never hardcode `class="modal-btn primary"` on web modal buttons).

## Screens & Menus
- `StartMenu`: live atmospheric landscape backdrop (`draw_menu_backdrop`: Braille mountains, pine treeline, centered retro banded sun-dial, sparse meadow dots), bold cream block-pixel `THE HUNTER` title with rust drop-shadow, `2.5D ARCHERY RANGE`, borderless vertical stack (`START`, `SETTINGS`, plus `QUIT` on `.exe`).
- `LevelSelect`: same live atmospheric backdrop, `SELECT LEVEL` / `CHOOSE A RANGE`, borderless vertical stack (`LEVEL 1..5`, `BACK`).
- `Settings`: dark scrim over backdrop (borderless, no box). `.exe`: `SETTINGS` / `OPTIONS`, `AIM ARC ON`/`OFF`, `DONE`. Web: touch joystick toggle/size (`80–200px`)/move/reset persisted in `localStorage` with rust toggle/slider accents.
- `Paused`: dark scrim over live frame (`PAUSED` / `LEVEL N`), borderless vertical stack (`RESUME`, `RESTART`, `MAIN MENU`, `QUIT`).
- `Round Over`: dark scrim over live frame (`ROUND OVER` / `SCORE: N`), borderless vertical stack: conditional `NEXT LEVEL` (only when `next_level_index().is_some()`), `RESTART`, `MAIN MENU`, `QUIT`.

## Shared Hit-Test Rects (`.exe`)
`src/assets.rs` exports `UiRect` + `start_menu_button_rects`, `level_select_button_rects`, `settings_button_rects`, `pause_menu_button_rects`, `round_over_button_rects`. `src/main.rs` maps mouse coordinates through `compute_terminal_viewport` / `map_terminal_point_to_grid` (crisp 1:1 centered `120x30`, resize prompt below `120x30`) and updates/clears on `Event::Resize` + per-frame `size()` refresh so menus and aiming stay accurate at any window size.

## Controls & Anti-Overlap Rules
- Direct in-game quit (`Q`) and reset (`R`) removed. During play, `Esc`/`P`/`Q` (or web top-right `II` button) opens Pause menu.
- Menus accept Arrows, `WASD`, mouse hover/click (or touch), `Enter`/`Space` to select, `Esc` to go back/resume.
- On web, `[ QUIT ]` returns to Main Menu (browsers block closing tabs).
- **1:1 single-source-of-truth menus:** `wasm_render_frame()` passes `draw_modals = true` so `StartMenu`, `LevelSelect`, `Paused`, and `Round Over` render identically from Rust on both `.exe` and `<canvas>`. Web routes canvas clicks/hovers/keys through `wasm_menu_click`, `wasm_menu_hover`, `wasm_menu_prev`, `wasm_menu_next`, `wasm_menu_select`, `wasm_menu_back`. Only `#settings-backdrop` stays HTML on web (for web-only touch joystick & browser fullscreen controls).
- **Timer & key guard:** `web/index.html` calls `exports.wasm_tick(deltaSeconds)` only when `wasm_screen() === 3 && !isSettingsOpen && !isMoveModeActive`, short-circuits `keydown` when `isSettingsOpen || isMoveModeActive` (`Esc` closes modal), and uses `exports.wasm_start_charge()` on Spacebar so aim is preserved.
- Mobile web: landscape-only PWA with bottom-left pull-to-aim/charge joystick; direct canvas tap aims directly. Includes top-right fullscreen button (`⛶`) and `Fullscreen` toggle in Settings (auto-enters fullscreen + landscape orientation lock on `[ START ]` / level selection; hidden when Fullscreen API is unavailable).
