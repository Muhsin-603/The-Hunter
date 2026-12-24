# The-Hunter — Memory Index

Read only the file(s) relevant to the current task. Keep every file factual and under ~200 lines; split into a new topic file when it outgrows that.

| File | Covers | Update when |
| :--- | :--- | :--- |
| [engine.md](engine.md) | Pure sim, physics, projection, wind, aiming, timer, seagulls | Changing `src/engine.rs` |
| [levels.md](levels.md) | `LevelConfig`, `LevelMode`, Level 1/2/3 specs | Adding/tuning levels in `src/levels.rs` |
| [rendering.md](rendering.md) | `MixedCanvas`, half-block sprites, sun-clock, HUD, colors | Changing `src/assets.rs` or `src/sixel_sprites.rs` |
| [ui-and-input.md](ui-and-input.md) | Menus, `UiRect`, controls, `.exe`/web modal rules | Changing menus, input, or `web/index.html` UI |
| [build-and-web.md](build-and-web.md) | `build-all.bat`, WASM exports, `sw.js`, GitHub Pages, `.gitignore` | Changing build scripts, `src/wasm.rs`, or `web/sw.js` |
| [testing-and-gotchas.md](testing-and-gotchas.md) | Test coverage, TDD workflow, regressions, known quirks | Adding tests or hitting a new bug/constraint |

## Maintenance Rules
- Keep tracked in git and strictly current-state (git log holds history).
- Update the matching file(s) whenever a prompt changes code, config, architecture, or verified facts (skip pure Q&A).
- Prefer short bullets with exact file paths, constants, and symbols over prose.
- `memory_index_links_resolve_to_existing_files` in `tests/engine_tests.rs` verifies links stay valid.
