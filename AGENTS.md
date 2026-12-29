# The-Hunter — Agent Guidelines

Follow [architecture/memory/README.md](architecture/memory/README.md) and [GEMINI.md](GEMINI.md).

## Workflow
1. Check the relevant file(s) in `architecture/memory/` before editing.
2. **Mandatory:** Default to the `/egm` (`egm-lite`) workflow for coding tasks in this workspace (`critique pause` -> `checklist` -> `goldfish`/`review` -> `exec` -> `review`).
3. Write or update failing unit tests in `tests/engine_tests.rs` before implementing simulation changes in `src/engine.rs`.
3. Keep `src/engine.rs` and `src/assets.rs` 100% pure (zero `std::io`, zero `crossterm` imports) so tests run fast and headless.
4. Render each frame into a single pre-allocated `String` and flush once per tick in `src/main.rs`.
5. Verify `cargo test` and `cargo build --release` after changes, and keep an eye on release `.exe` size.
6. **Mandatory:** Use clearly defined, descriptive English variable names so every variable identifies its exact use and the code reads simply like English.
7. **Mandatory:** Always keep `standalone/the-hunter.exe` (copied from `target/release/the-hunter.exe`) updated in `standalone/` alongside `standalone/the-hunter.html`.
8. **Mandatory:** Update the affected `architecture/memory/*.md` file(s) whenever a prompt changes code, config, architecture, or verified facts.
9. **Mandatory:** Update `LEVELS.md` (not `README.md`) whenever a level is added, removed, or its config/mechanics/timings/scoring change.
