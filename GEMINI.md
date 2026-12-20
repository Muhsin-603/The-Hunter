# The-Hunter — Project Rules (Antigravity)

## Architecture
- **Target:** Windows-first pure-code Rust 2.5D angled 3/4 isometric ASCII archery game.
- **Separation of concerns:**
  - `src/engine.rs` — Pure simulation & projection (no terminal I/O, no `crossterm` types).
  - `src/assets.rs` — Pure-code ASCII glyphs/sprites and HUD strings.
  - `src/main.rs` — Thin Windows terminal loop (`crossterm` mouse + raw key fallback) and single-buffer frame flush.
  - `tests/engine_tests.rs` — Unit tests (TDD) covering ballistics, shifting wind, 3/4 isometric projection, and concentric ring scoring.
- **Modularity:** Keep grid size (`120x36` default, rendered as `120x72` TrueColor half-block pixels), arrow limit (`5`), wind intensity/pattern, and target ring radii/scores in configurable structs/constants so levels and tuning stay data-driven.
- **Dependencies:** Minimal crates (`crossterm` only). Do not add crates unless `std` + `crossterm` cannot do the job.
- **Naming & Readability (Mandatory):** Use clearly defined, descriptive English variable and function names so each identifier immediately states its purpose and the code reads like plain English (avoid cryptic short names).

## Commands
- Test: `cargo test`
- Run: `cargo run`
- Release build (size-optimized): `cargo build --release`
- **Standalone folder (Mandatory):** Keep both `standalone/the-hunter.html` and `standalone/the-hunter.exe` (copied from `target/release/the-hunter.exe`) updated in `standalone/` after builds.
