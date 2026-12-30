# UI & Input (`src/assets.rs`, `src/main.rs`, `web/index.html`)

## Shared Visual Design Tokens
- Panel bg `#0c0c0e` `(12, 12, 14)`, border `#8a929a` `(138, 146, 154)`, dim border `#4e545c` `(78, 84, 92)`, accent green `#7da868` `(125, 168, 104)`, main text `#e8eef4` `(232, 238, 244)`, muted `#8a929a`.
- Selected button: solid `#7da868` fill with dark `(12, 12, 14)` text. Only ONE button may be highlighted green at a time (never hardcode `class="modal-btn primary"` on web modal buttons).

## Screens & Menus
- `StartMenu`: fullscreen frame (`v0.1.0` | `LEVEL 01`), bow emblem, `THE HUNTER`, `2.5D ARCHERY RANGE`, horizontal `[ START ]` `[ SETTINGS ]` (`[ QUIT ]` on `.exe`).
- `LevelSelect`: fullscreen frame (`v0.1.0` | `LEVEL SELECT`), `SELECT LEVEL`, `CHOOSE A RANGE`, horizontal `[ LEVEL 1 ]` `[ LEVEL 2 ]` `[ LEVEL 3 ]` `[ BACK ]`.
- `Settings`: centered double-outlined modal (`SETTINGS` / `OPTIONS`, dashed divider). `.exe` has `AIM ARC` `[ ON]`/`[OFF]` + `[ DONE ]`. Web has touch joystick toggle/size (`80–200px`)/move/reset persisted in `localStorage`.
- `Paused`: centered double-outlined modal (`PAUSED` / `LEVEL N`), `[ RESUME ]`, `[ RESTART ]`, `[ MAIN MENU ]`, `[ QUIT ]`.
- `Round Over`: centered double-outlined modal (`ROUND OVER` / `SCORE: N`), conditional `[ NEXT LEVEL ]` (only when `next_level_index().is_some()`), `[ RESTART ]`, `[ MAIN MENU ]`, `[ QUIT ]`.

## Shared Hit-Test Rects (`.exe`)
`src/assets.rs` exports `UiRect` + `start_menu_button_rects`, `level_select_button_rects`, `settings_button_rects`, `pause_menu_button_rects`, `round_over_button_rects`. `src/main.rs` maps mouse coordinates through `compute_terminal_viewport` / `map_terminal_point_to_grid` (crisp 1:1 centered `120x30`, resize prompt below `120x30`) and updates/clears on `Event::Resize` + per-frame `size()` refresh so menus and aiming stay accurate at any window size.

## Controls & Anti-Overlap Rules
- Direct in-game quit (`Q`) and reset (`R`) removed. During play, `Esc`/`P`/`Q` (or web top-right `II` button) opens Pause menu.
- Menus accept Arrows, `WASD`, mouse hover/click (or touch), `Enter`/`Space` to select, `Esc` to go back/resume.
- On web, `[ QUIT ]` returns to Main Menu (browsers block closing tabs).
- **Single-menu rule:** `wasm_render_frame()` passes `draw_modals = false` to `render_frame_with_modals` so ASCII Pause/Round Over boxes never appear behind HTML overlays.
- **Timer & key guard:** `web/index.html` calls `exports.wasm_tick(deltaSeconds)` only when `isGameStarted && !isPausedOpen && !isSettingsOpen && !isMoveModeActive`, short-circuits `keydown` when `isSettingsOpen || isMoveModeActive` (`Esc` closes modal), and uses `exports.wasm_start_charge()` on Spacebar so aim is preserved.
- Mobile web: landscape-only PWA with bottom-left pull-to-aim/charge joystick; direct canvas tap aims directly. Includes top-right fullscreen button (`⛶`) and `Fullscreen` toggle in Settings (auto-enters fullscreen + landscape orientation lock on `[ START ]` / level selection; hidden when Fullscreen API is unavailable).
