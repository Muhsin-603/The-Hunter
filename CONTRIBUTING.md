# Contributing to The Hunter

Contributions are welcome. Follow the workflow below to keep the Windows terminal and Web/Android WASM builds in sync.

## How to Contribute

1. Fork the repository
2. Create a feature branch:
   ```powershell
   git checkout -b feature/your-feature
   ```
3. Make your changes following the guidelines below
4. Verify tests and builds pass
5. Commit your changes:
   ```powershell
   git commit -m "Add your feature"
   ```
6. Push to your branch:
   ```powershell
   git push origin feature/your-feature
   ```
7. Open a Pull Request

## Guidelines

- **Tests first (TDD):** Add or update tests in `tests/engine_tests.rs` before changing simulation logic in `src/engine.rs`.
- **Keep core modules pure:** Do not add `std::io` or `crossterm` imports to `src/engine.rs` or `src/assets.rs` so both WASM and headless tests keep working.
- **Readable naming (Mandatory):** Use clearly defined, descriptive English variable and function names so the code reads like plain English.
- **Minimal dependencies:** Keep `crossterm` desktop-only and avoid adding extra crates unless `std` cannot do the job.
- **Keep Web and `.exe` in sync:** Whenever Rust code changes, rebuild `web/the_hunter.wasm` and run `cargo test` (which includes the native-vs-WASM frame parity test).

## Verify Before Opening a PR

```powershell
cargo test
cargo build --lib --target wasm32-unknown-unknown --release
cargo build --release
```

<!-- EDIT: Add code-of-conduct, issue template links, or contact info if needed -->
