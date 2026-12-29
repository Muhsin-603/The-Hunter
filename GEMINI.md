# The-Hunter — Project Rules (Antigravity)

## Architecture
- **Target:** Windows-first pure-code Rust 2.5D angled 3/4 isometric ASCII archery game.
- **Separation of concerns:**
  - `src/engine.rs` — Pure simulation & projection (no terminal I/O, no `crossterm` types).
  - `src/assets.rs` — Pure-code ASCII glyphs/sprites and HUD strings.
  - `src/main.rs` — Thin Windows terminal loop (`crossterm` mouse + raw key fallback) and single-buffer frame flush.
  - `tests/engine_tests.rs` — Unit tests (TDD) covering ballistics, shifting wind, 3/4 isometric projection, and concentric ring scoring.
- **Memory (Mandatory):** Check the relevant file(s) in `architecture/memory/` (indexed by `architecture/memory/README.md`) before making changes, and update the affected file(s) whenever a prompt changes code, config, architecture, or verified facts.
- **Level Docs (Mandatory):** Keep per-level details in `LEVELS.md` (not in `README.md`). Update `LEVELS.md` every time a level is added, removed, or updated (mechanics, timers, arrows, hitboxes, scoring, or tuning).
- **EGM Workflow (Mandatory):** Default to the `/egm` (`egm-lite`) workflow for coding tasks in this workspace.
- **Modularity:** Keep grid size (`120x30` default, rendered as `240x120` Braille dots + ASCII/TrueColor half-blocks), arrow limit, wind intensity/pattern, target ring radii/scores, and all enemy/level delays & tuning (e.g., `KnightConfig`) in `src/levels.rs` so levels and tuning stay data-driven and easy to change in one place.
- **Dependencies:** Minimal crates (`crossterm` only). Do not add crates unless `std` + `crossterm` cannot do the job.
- **Naming & Readability (Mandatory):** Use clearly defined, descriptive English variable and function names so each identifier immediately states its purpose and the code reads like plain English (avoid cryptic short names).

## Commands
- Test: `cargo test`
- Run: `cargo run`
- Release build (size-optimized): `cargo build --release`
- **Standalone folder (Mandatory):** Keep both `standalone/the-hunter.html` and `standalone/the-hunter.exe` (copied from `target/release/the-hunter.exe`) updated in `standalone/` after builds.
