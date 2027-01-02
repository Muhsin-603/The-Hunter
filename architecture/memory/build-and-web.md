# Build, WASM & Web Deployment

## Build Targets (synced by `build-all.bat`)
1. `target\release\the-hunter.exe` — Windows release binary.
2. `standalone\the-hunter.exe` — copy of release `.exe` (mandatory rule in `GEMINI.md` / `AGENTS.md`).
3. `web\the_hunter.wasm` — `wasm32-unknown-unknown` release `cdylib` (zero extra crates).
4. `standalone\the-hunter.html` — self-contained offline HTML with base64-embedded WASM.

Run `cmd /c build-all.bat` after changes (loads VS2022 `vcvars64.bat`, runs `cargo test --offline`, builds both targets, copies outputs, regenerates standalone HTML).

## `src/wasm.rs` Exports
`wasm_init`, `wasm_screen`, `wasm_set_menu_highlight_visible(visible)`, `wasm_menu_hover(col, row)`, `wasm_menu_click(col, row)`, `wasm_menu_prev`, `wasm_menu_next`, `wasm_menu_select`, `wasm_menu_back`, `wasm_load_level(index)`, `wasm_tick(dt)`, `wasm_pointer_move(col, row)`, `wasm_pointer_down(col, row)`, `wasm_start_charge()`, `wasm_pointer_up()`, `wasm_set_power(p)`, `wasm_aim_delta(dyaw, dpitch)`, `wasm_reset()`, `wasm_pause()`, `wasm_resume()`, `wasm_is_paused()`, `wasm_has_next_level()`, `wasm_next_level()`, `wasm_score()`, `wasm_current_level_index()`, `wasm_grid_width()`, `wasm_grid_height()`, `wasm_is_round_over()`, `wasm_render_frame()`, `wasm_frame_ptr()`.

## Offline PWA (`web/sw.js` & GitHub Pages)
- Live URL: `https://muhsin-603.github.io/The-Hunter/` (deploys `web/` via `.github/workflows/deploy-pages.yml` split into separate `build` upload and `deploy` jobs with `needs: build` so re-running a failed deploy never uploads a duplicate `github-pages` artifact).
- **`web/sw.js` MUST stay network-first** (try `fetch`, update cache on `200`, fall back to `caches.match` when offline) so online users never get stuck on stale `index.html` or `the_hunter.wasm`.
- Bump `CACHE_NAME` (currently `"the-hunter-offline-v43"`) on web releases.
- `web/` files (`index.html`, `manifest.json`, `icon.svg`, `sw.js`, `shell-version.json`, `the_hunter.wasm`) must be rebuilt and pushed to `main` for GitHub Pages updates.
- **Deploy safety (`.github/workflows/deploy-pages.yml`):** keep `build` (upload `web/`) and `deploy` (`needs: build`) as **separate jobs** with default artifact name `"github-pages"`. Do not add a second workflow calling `actions/upload-pages-artifact`. If a run ever fails with `Found 0` or `Found 2` `"github-pages"` artifacts, start a **fresh** run (push or `workflow_dispatch`) instead of re-running the old run. Enforced by `deploy_pages_workflow_separates_upload_and_deploy_jobs`.

## Android APK Wrapper (`android/`)
- Minimal Kotlin `WebView` shell (`com.muhsin603.thehunter`, `sensorLandscape`, immersive sticky fullscreen, adaptive vector icon matching `web/icon.svg`).
- **Auto-update:** loads `https://muhsin-603.github.io/The-Hunter/` directly using network-first `web/sw.js` so normal game/WASM updates arrive silently with zero APK rebuilds.
- **Offline fallback:** copies `web/` into `android/app/src/main/assets/web/` (gitignored) and serves it via `WebViewAssetLoader` if offline on first launch.
- **Shell update check:** checks `web/shell-version.json` (`minShellVersion`, `releaseUrl`); only prompts **Update APK** when `BuildConfig.SHELL_VERSION < minShellVersion`.
- **Web UA guard:** `MainActivity.kt` appends `TheHunterAndroid/<SHELL_VERSION>` to the user agent; `web/index.html` hides the redundant browser fullscreen UI when present.
- **Local `build-all.bat` integration:** see `android/README.md` for the optional `xcopy` + `gradlew.bat assembleDebug` block copying to `standalone\the-hunter.apk`.

## `.gitignore`
Ignores `/target/`, `/standalone/`, `/build-all.bat`, `Cargo.lock`, plus Gradle build outputs and `android/app/src/main/assets/web/`. Do NOT re-track `/standalone/` or `/build-all.bat`.

## Dependencies & Release Profile
- Desktop: `crossterm` only.
- WASM: zero extra crates.
- `Cargo.toml` release profile: `opt-level = "z"`, `lto = true`, `codegen-units = 1`, `strip = true`.
