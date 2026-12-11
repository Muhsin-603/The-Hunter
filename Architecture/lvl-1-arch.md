\### Architecture \& Layout (Windows-First, Pure-Code Rust)



Use an **angled 3/4 isometric 2.5D depth-layered TrueColor half-block (`▀`) grid** (`120x36` terminal cells = `120x72` pixels default, configurable via `GridConfig`) in Rust targeting **Windows first** (via `std::io::stdout` and standard Windows Terminal TrueColor/UTF-8 ANSI output). Keep all game logic pure and decoupled from terminal I/O so TDD stays fast and zero external asset files are shipped.



\#### Antigravity Project Layout



Place project rules in `GEMINI.md` or `AGENTS.md` (and workspace customizations under `.agents/`) at the repository root:



\* `GEMINI.md` \& `AGENTS.md` — Project rules and build/test commands for Antigravity (both created at repo root).

\* `.agents/skills/` — Optional workspace-scoped skills for ASCII/game tasks.

\* `Cargo.toml` — Minimal dependencies (`crossterm` only for real-time Windows mouse + raw key input); small release profile (`opt-level = "z"`, `lto = true`, `codegen-units = 1`, `strip = true`).

\* `src/main.rs` — Thin Windows terminal loop (`crossterm` mouse aim/hold-fire + `WASD`/`Space` fallback), and frame printer.

\* `src/engine.rs` — Pure simulation: bow charge/power, angled 3/4 isometric 2.5D projection + height/depth (`z`) layering, configurable per-level shifting wind (intensity & shift pattern), gravity drop, arrow step, and round-target concentric ring scoring.

\* `src/assets.rs` — Pure-code `PixelCanvas` (`2:1` half-block TrueColor encoder), painted sky/mountain/forest BG, isometric grass/dirt ground with shadows, 4-frame kneeling armored archer sprite, 3/4 angled target on tripod, and HUD.

\* `tests/engine\_tests.rs` — Unit tests written first (TDD) for ballistics, wind drift, power scaling, and hit detection.



\---



\### Execution Steps \& TDD Workflow



1\. \*\*Bootstrap project \& TDD baseline (`src/engine.rs` + `tests/engine\_tests.rs`):\*\*

\* Write failing unit tests first for: arrow launch velocity from draw power, horizontal/vertical deflection from shifting wind and gravity over time, 3/4 isometric 2.5D projection, and concentric ring scoring against the round target at Level 1 coordinates.

\* Implement the minimal pure structs and step functions in `src/engine.rs` until `cargo test` passes.





2\. \*\*Build pure-code ASCII assets \& 2.5D renderer (`src/assets.rs` + `src/engine.rs`):\*\*

\* Define compact ASCII character art and angled 3/4 isometric projection on a fixed-size grid (mapping world `(x, y, z)` to terminal `(col, row)` with a `2:1` cell aspect ratio compensation so round targets don't stretch vertically).

\* Render into a single pre-allocated `String` / byte buffer per frame and write in one `stdout` flush to avoid flicker on Windows terminals.





3\. \*\*Wire Level 1 loop \& controls (`src/main.rs`):\*\*

\* Map mouse move + left-button hold/release (with `WASD` yaw/pitch + `Space` hold/release fallback) to aim and charge/fire, plus reset (`R`) and quit (`Q`/`Esc`), updating shifting wind and checking concentric ring score (`10 / 5 / 2`) across limited arrows (`5` default, configurable).

\* Keep `src/main.rs` free of physics math or asset tables.





4\. \*\*Optimize \& measure binary size:\*\*

\* Build with `cargo build --release` using size-focused profile flags (`opt-level = "z"`, `lto = true`, `codegen-units = 1`, `strip = true`).

\* Check size and function bloat (`cargo bloat --release -n 10` if desired) before adding any features.







\---



\### Resource-Light Choices \& Alternatives



\* \*\*Minimal crates (`crossterm` only):\*\* Avoid heavy game engines or big TUI frameworks for a single-level prototype; `crossterm` handles Windows raw key + mouse capture cleanly with minimal bloat.

\* \*\*Angled 3/4 isometric 2.5D grid vs. full 3D raycaster vs. 2D range:\*\* A full raycaster adds wall-hit ray math you do not need for an open target range, while plain 2D drops depth/isometric feel. An angled 3/4 isometric projection (`x/y` ground plane + `z` height/layering, archer at one corner and target at the other) gives depth cues with minimal math.

\* \*\*Windows real-time mouse + raw key input:\*\* `crossterm` provides non-blocking mouse move/click-hold and key-down/release events on Windows (`WASD` yaw/pitch + `Space` fallback).

\* \*\*Configurable shifting wind:\*\* Model wind as a per-level config (base intensity + shift pattern/rate) so Level 1 stays predictable while later levels vary wind behavior cleanly.



\---



\### Complexity Checks



\* \*\*Physics \& projection size check:\*\* Keep simulation math pure and compact—if `engine.rs` grows tangled or hard to trace in unit tests, split angle/power calculation from per-tick integration.

\* \*\*Asset complexity check:\*\* Keep ASCII art in small fixed arrays/strings; avoid procedural multi-pass ASCII shading in Level 1.

\* \*\*Dependency \& binary bloat check:\*\* Do not add a crate unless `std` cannot do the job; verify release `.exe` size after every milestone.

