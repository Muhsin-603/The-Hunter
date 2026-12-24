<div align="center">

# The Hunter

<!-- EDIT: Keep only the badges you want -->
[![Deploy Web PWA to GitHub Pages](https://img.shields.io/github/actions/workflow/status/Muhsin-603/The-Hunter-/deploy-pages.yml?branch=main&label=pages&style=flat-square)](https://github.com/Muhsin-603/The-Hunter-/actions)
[![Rust](https://img.shields.io/badge/Rust-2021-000000?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![WebAssembly](https://img.shields.io/badge/WebAssembly-PWA-654FF0?style=flat-square&logo=webassembly&logoColor=white)](https://webassembly.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg?style=flat-square)](LICENSE.md)

<p align="center">
  <!-- EDIT: Replace with your own short tagline -->
  A 2.5D angled 3/4 isometric archery game built in pure Rust for Web/Android PWA and Windows terminal.
  <br />
  <a href="https://muhsin-603.github.io/The-Hunter-/"><strong>Play Live Demo »</strong></a>
  <br />
  <br />
  <a href="https://github.com/Muhsin-603/The-Hunter-/issues/new?labels=bug">Report Bug</a>
  ·
  <a href="https://github.com/Muhsin-603/The-Hunter-/issues/new?labels=enhancement">Request Feature</a>
</p>

</div>

---

## Demo

<div align="center">
  <img src="assets/demo.png" alt="The Hunter Gameplay" width="100%">
</div>

---

## Table of Contents

- [About The Project](#about-the-project)
  - [Built With](#built-with)
- [Play Now](#play-now)
- [Controls](#controls)
- [Project Structure](#project-structure)
- [Getting Started](#getting-started)
  - [Prerequisites](#prerequisites)
  - [Build & Test](#build--test)
- [Roadmap](#roadmap)
- [Contributing](#contributing)
- [License](#license)
- [Contact](#contact)

---

## About The Project

<!-- EDIT: Expand on what makes the game unique -->
**The Hunter** renders a `120x30` 2.5D isometric archery range with mixed ASCII/Braille shading, selective-color half-block player and arrow sprites, shifting wind, concentric ring scoring, and a live 3D ballistic arc preview. The core engine and renderer run identically on both **WebAssembly (offline Landscape PWA)** and **Windows terminal (`.exe`)**.

### Features

- 2.5D isometric range (`120x30` grid) with mixed ASCII + Braille shading
- Selective-color player (`p-draw-0..3`), standing target, and floating target sprites over a grayscale world
- 4-stage bow draw/release animation with comic micro-shake and hold-stamina drain
- Rotating arrows that flex with power/speed and stick into moving or static targets
- Combined sun-clock `15s` round timer at top center with shrinking dial and sweeping hand
- White-gradient rectangular `PWR` and `HLD` HUD bars at top right
- Shifting wind (sine wave and gust patterns, configurable per level)
- Concentric ring scoring (`10 / 5 / 2` points) with limited arrows (`5` default)
- Data-driven level configs in `src/levels.rs` (**Level 1** static target, **Level 2** constant-speed floating patrol target)
- Live 3D ballistic arc preview with ground shadow and `[+]` target-lock marker
- Unified Start, Level Select, Settings, Pause, and Round Over menus (with conditional `Next Level`) across `.exe` and web
- Offline-capable Landscape PWA (network-first service worker) with movable/resizable phone joystick
- Minimal dependencies (`crossterm` on desktop only; zero extra crates on WASM)

<!-- EDIT: Add or remove feature items as you add levels -->

### Built With

- [![Rust][rust-badge]][rust-url]
- [![WebAssembly][wasm-badge]][wasm-url]
- [![HTML5][html5-badge]][html5-url]
- [![crossterm][crossterm-badge]][crossterm-url]

---

## Play Now

| Platform | How to Play |
| :--- | :--- |
| **Web / Android PWA** | Open [https://muhsin-603.github.io/The-Hunter-/](https://muhsin-603.github.io/The-Hunter-/) (HTTPS supports offline install) |
| **Offline Single File** | Double-click `standalone/the-hunter.html` in any browser (no server required) |
| **Windows Terminal** | Run `.\standalone\the-hunter.exe` or `.\target\release\the-hunter.exe` (local testing) |

<!-- EDIT: Add Android APK or itch.io links here -->
<!-- | **Android APK** | [Download link](#) | -->

---

## Controls

### Desktop (`.exe` & Browser)

| Action | Input |
| :--- | :--- |
| Aim | Mouse move (or `W` `A` `S` `D`) |
| Charge / Fire | Hold `Left Click` or `Space`, release to fire |
| Pause Menu | `Esc`, `P`, or `Q` (or top-right `II` button on web) — `Resume`, `Restart`, `Main Menu`, `Quit` |
| Menu Navigation | Arrow keys, `W` `A` `S` `D`, mouse hover/click, `Enter` / `Space` to select |

### Phone / Touch (Web PWA)

| Action | Input |
| :--- | :--- |
| Aim & Charge | Pull joystick (default bottom-left); pull distance sets power |
| Fire | Release joystick |
| Direct Touch | Tap/drag anywhere on canvas, release to fire |
| Pause Menu | Tap `II` (top-right) for `Resume`, `Restart`, `Main Menu`, `Quit` |
| Customize Joystick | Tap `⚙` (top-right) to toggle, resize (`80–200px`), move anywhere, or reset layout |

> [!TIP]
> For the best aiming experience on mobile, use the joystick to draw and charge the bow while tapping directly on the range to set where you want the arrow to land.

---

## Project Structure

<details>
<summary>Click to expand directory layout</summary>

```text
The-Hunter/
├── src/
│   ├── engine.rs          # Pure simulation, physics, shifting wind, projection, scoring
│   ├── levels.rs          # Data-driven level configs (Level 1, Level 2) & target motion
│   ├── assets.rs          # Mixed ASCII/Braille/half-block renderer, sun-clock, HUD & menus
│   ├── sixel_sprites.rs   # Baked selective-color player & target sprite arrays
│   ├── wasm.rs            # Raw extern "C" exports for WebAssembly
│   ├── lib.rs             # Crate library root
│   └── main.rs            # Windows terminal loop (crossterm)
├── tests/
│   └── engine_tests.rs    # Unit, regression, menu, WASM, and native/WASM parity tests
├── web/
│   ├── index.html         # Canvas host, touch joystick, Start/Level/Settings/Pause/Round Over UI
│   ├── manifest.json      # Fullscreen landscape PWA manifest
│   ├── sw.js              # Network-first offline service worker
│   ├── icon.svg           # App icon
│   └── the_hunter.wasm    # Compiled Rust WASM module
├── standalone/            # Git-ignored local standalone outputs
│   ├── the-hunter.html    # Self-contained offline HTML (base64-embedded WASM)
│   └── the-hunter.exe     # Copy of release Windows executable
├── assets/                # Source player & target PNG assets (incl. target-floating.png)
├── ref/                   # Visual reference images
├── architecture/
│   └── memory/            # Modular current-state architecture memory docs
├── GEMINI.md / AGENTS.md  # Project rules & coding guidelines
└── Cargo.toml
```

</details>

---

## Getting Started

### Prerequisites

- [Rust](https://rustup.rs/) (edition 2021)
- Visual Studio Build Tools with C++ (for Windows `.exe` linking)
- `wasm32-unknown-unknown` target (for web builds):
  ```powershell
  rustup target add wasm32-unknown-unknown
  ```

### Build & Test

1. Run unit, regression, and native/WASM parity tests:
   ```powershell
   cargo test
   ```
2. Build WebAssembly (`web/the_hunter.wasm`):
   ```powershell
   cargo build --lib --target wasm32-unknown-unknown --release
   copy /Y target\wasm32-unknown-unknown\release\the_hunter.wasm web\the_hunter.wasm
   ```
3. Build Windows `.exe` (local testing):
   ```powershell
   cargo build --release
   ```
4. Serve the Web PWA locally:
   ```powershell
   python -m http.server 8080 --directory web
   ```
   Open `http://localhost:8080`.

> [!NOTE]
> The GitHub Pages workflow uploads the prebuilt `web/` folder directly. Rebuild `web/the_hunter.wasm` before pushing Rust changes to `main`.

---

## Roadmap

- [x] Level 1 range, ballistics, shifting wind, ring scoring
- [x] Selective-color player draw/release animation, standing target & flexing/stuck arrows
- [x] Combined sun-clock `15s` round timer & hold-stamina drain mechanic
- [x] Unified Start, Level Select, Settings, Pause & Round Over menus (`.exe` & web)
- [x] Data-driven `src/levels.rs` + Level 2 constant-speed floating target
- [x] WebAssembly + offline Landscape PWA (network-first SW) + GitHub Pages deploy
- [x] Self-contained standalone HTML & `.exe` sync
- [x] Movable & resizable phone joystick
- [ ] Level 3+ (new wind patterns, target distances, obstacles)
- [ ] Android `.apk` wrapper
- [ ] Sound effects / feedback
- [ ] <!-- EDIT: Add your next planned feature -->

See the [open issues](https://github.com/Muhsin-603/The-Hunter-/issues) for proposed features and known issues.

---

## Contributing

Contributions are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines and PR steps.

---

## License

Distributed under the MIT License. See [LICENSE.md](LICENSE.md) for details.

---

## Contact

<!-- EDIT: Fill in your details -->
- **Author:** Muhsin P
- **Email:** muhsinpootheri@gmail.com
- **Project Link:** [https://github.com/Muhsin-603/The-Hunter-](https://github.com/Muhsin-603/The-Hunter-)

<!-- MARKDOWN REFERENCE LINKS -->
[rust-badge]: https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white
[rust-url]: https://www.rust-lang.org/
[wasm-badge]: https://img.shields.io/badge/WebAssembly-654FF0?style=for-the-badge&logo=webassembly&logoColor=white
[wasm-url]: https://webassembly.org/
[html5-badge]: https://img.shields.io/badge/HTML5_Canvas-E34F26?style=for-the-badge&logo=html5&logoColor=white
[html5-url]: https://developer.mozilla.org/docs/Web/API/Canvas_API
[crossterm-badge]: https://img.shields.io/badge/crossterm-0.28-2C2C2C?style=for-the-badge
[crossterm-url]: https://crates.io/crates/crossterm
