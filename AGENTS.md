# The-Hunter — Agent Guidelines

Follow [architecture/lvl-1-arch.md](architecture/lvl-1-arch.md) and [GEMINI.md](GEMINI.md).

## Workflow
1. Write or update failing unit tests in `tests/engine_tests.rs` before implementing simulation changes in `src/engine.rs`.
2. Keep `src/engine.rs` and `src/assets.rs` 100% pure (zero `std::io`, zero `crossterm` imports) so tests run fast and headless.
3. Render each frame into a single pre-allocated `String` and flush once per tick in `src/main.rs`.
4. Verify `cargo test` and `cargo build --release` after changes, and keep an eye on release `.exe` size.
5. **Mandatory:** Use clearly defined, descriptive English variable names so every variable identifies its exact use and the code reads simply like English.
6. **Mandatory:** Always keep `standalone/the-hunter.exe` (copied from `target/release/the-hunter.exe`) updated in `standalone/` alongside `standalone/the-hunter.html`.
