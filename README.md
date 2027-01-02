<!-- markdownlint-disable MD033 MD041 -->
<div align="center">

# The Hunter

[![Deploy Web PWA to GitHub Pages](https://img.shields.io/github/actions/workflow/status/Muhsin-603/The-Hunter/deploy-pages.yml?branch=main&label=pages&style=flat-square)](https://github.com/Muhsin-603/The-Hunter/actions)
[![Rust](https://img.shields.io/badge/Rust-2021-000000?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![WebAssembly](https://img.shields.io/badge/WebAssembly-PWA-654FF0?style=flat-square&logo=webassembly&logoColor=white)](https://webassembly.org/)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg?style=flat-square)](LICENSE.md)

A 2.5D angled 3/4 isometric archery game built in pure Rust for Web/Android PWA and Windows terminal.

[**Play Live Demo »**](https://muhsin-603.github.io/The-Hunter/)

[Report Bug](https://github.com/Muhsin-603/The-Hunter/issues/new?labels=bug) · [Request Feature](https://github.com/Muhsin-603/The-Hunter/issues/new?labels=enhancement)

</div>
<!-- markdownlint-enable MD033 MD041 -->

---

## Demo

![The Hunter Gameplay](assets/ref/demo.png)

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
- [Contributors](#contributors)
- [License](#license)
- [Contact](#contact)

---

## About The Project

<!-- EDIT: Expand on what makes the game unique -->
**The Hunter** renders a `120x30` 2.5D isometric archery range with mixed ASCII/Braille shading, selective-color half-block player and arrow sprites, shifting wind, concentric ring scoring, and a live 3D ballistic arc preview. The core engine and renderer run identically on both **WebAssembly (offline Landscape PWA)** and **Windows terminal (`.exe`)**.

### Features

- 2.5D isometric range (`120x30` grid) with mixed ASCII + Braille shading
- Selective-color player (`p-draw-0..3`), standing/floating targets, poles, bidirectional seagulls, and armored knights (including unhelmeted bald/short-hair heads & kneel-pray frames) over a grayscale world
- 4-stage bow draw/release animation with comic micro-shake and hold-stamina drain (`3.0s` max hold)
- Rotating arrows that flex with power/speed, stick into targets, or bounce off knight shields and boots
- Combined sun-clock round timer at top center with shrinking dial and sweeping hand
- White-gradient rectangular `PWR` and `HLD` HUD bars at top right
- Shifting wind (sine wave and gust patterns, configurable per level)
- **6 data-driven levels** in `src/levels.rs` (Target Range, Floating Target, Seagull Poles, Knight Siege, Knight Summoner Pair, The Rotating Cube)
- Live 3D ballistic arc preview with ground shadow and `[+]` target-lock marker (overlay dots in Levels 3–6 so sprites never hide the arc)
- Unified Start, Level Select, Settings, Pause, and Round Over menus (with conditional `Next Level`) across `.exe` and web
- Offline-capable Landscape PWA (network-first service worker) with movable/resizable phone joystick
- Minimal dependencies (`crossterm` on desktop only; zero extra crates on WASM)

### Levels

The game currently features **6 data-driven levels** (`Target Range`, `Floating Target`, `Seagull Poles`, `Knight Siege`, `Knight Summoner Pair`, and `The Rotating Cube`).

See [**LEVELS.md**](LEVELS.md) for the full breakdown of each level's arrows, timers, wind, hitboxes, scoring, and enemy mechanics.

### Built With

- [![Rust][rust-badge]][rust-url]
- [![WebAssembly][wasm-badge]][wasm-url]
- [![HTML5][html5-badge]][html5-url]
- [![crossterm][crossterm-badge]][crossterm-url]

---

## Play Now

| Platform | How to Play |
| :--- | :--- |
| **Web / Android PWA** | Open [https://muhsin-603.github.io/The-Hunter/](https://muhsin-603.github.io/The-Hunter/) (HTTPS supports offline install) |
| **Offline Single File** | Double-click `standalone/the-hunter.html` in any browser (no server required) |
| **Windows Terminal** | Run `.\standalone\the-hunter.exe` or `.\target\release\the-hunter.exe` (local testing) |

| **Android APK** | Download from [Latest Release](https://github.com/Muhsin-603/The-Hunter/releases/latest) (or local `standalone/the-hunter.apk`) |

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

```text
The-Hunter/
├── src/
│   ├── engine.rs          # Pure simulation, physics, shifting wind, projection, seagulls, knights & cube boss
│   ├── levels.rs          # Data-driven level configs (Levels 1–6) & enemy/target tuning
│   ├── assets.rs          # Mixed ASCII/Braille/half-block renderer, 3D cube, sun-clock, HUD & menus
│   ├── sixel_sprites.rs   # Baked selective-color player, target, pole & seagull sprite arrays
│   ├── knight_sprites.rs  # Baked armored knight sprites (standing, guard, strike, kneel-pray, helmet)
│   ├── wasm.rs            # Raw extern "C" exports for WebAssembly
│   ├── lib.rs             # Crate library root
│   └── main.rs            # Windows terminal loop (crossterm)
├── tests/
│   └── engine_tests.rs    # Unit, regression, menu, WASM, and native/WASM parity tests
├── web/
│   ├── index.html         # Canvas host, touch joystick & web-only Settings modal (menus rendered by WASM)
│   ├── manifest.json      # Fullscreen landscape PWA manifest
│   ├── sw.js              # Network-first offline service worker
│   ├── shell-version.json # Minimum Android shell version for update prompts
│   ├── icon.svg           # App icon
│   └── the_hunter.wasm    # Compiled Rust WASM module
├── android/               # Minimal Kotlin WebView APK wrapper (auto-update + offline fallback)
│   ├── app/               # Gradle app module, MainActivity.kt & adaptive vector icon
│   ├── gradlew.bat        # Gradle wrapper (called by build-all.bat)
│   └── README.md          # Android build & update docs
├── standalone/            # Git-ignored local standalone outputs
│   ├── the-hunter.apk     # Local Android debug APK build
│   ├── the-hunter.html    # Self-contained offline HTML (base64-embedded WASM)
│   └── the-hunter.exe     # Copy of release Windows executable
├── assets/                # Source PNG assets (player, target, arrow, pole, seagull, knights, cube)
├── architecture/
│   └── memory/            # Modular current-state architecture memory docs
├── LEVELS.md              # Full details for every level (arrows, timers, hitboxes, mechanics)
├── GEMINI.md / AGENTS.md  # Project rules & coding guidelines
└── Cargo.toml
```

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
- [x] Combined sun-clock round timer & hold-stamina drain mechanic
- [x] Unified Start, Level Select, Settings, Pause & Round Over menus (`.exe` & web)
- [x] Data-driven `src/levels.rs` + Level 2 constant-speed floating target
- [x] Level 3 seagull poles (bidirectional spawning, head/body scoring, falling & vanish fade)
- [x] Level 4 knight siege (shield/foot bounce, helmet pop, 2-headshot kill, golden knight, 12 arrows, 5 knights, `40.0s`)
- [x] Level 5 knight summoner pair (praying knight summons circling seagull with `5.0s` resummon, then advances & attacks)
- [x] Level 6 rotating cube boss (intro knight, 6-face glass shatter, pass-through broken faces, `3.0s` ascending regen, `45.0s` timer, timeout pass-through kill)
- [x] WebAssembly + offline Landscape PWA (network-first SW) + GitHub Pages deploy
- [x] Self-contained standalone HTML & `.exe` sync
- [x] Movable & resizable phone joystick
- [ ] Level 7+ (new enemy types, wind patterns, obstacles)
- [x] Android `.apk` wrapper (WebView auto-update + offline fallback)
- [ ] Sound effects / feedback

See the [open issues](https://github.com/Muhsin-603/The-Hunter/issues) for proposed features and known issues.

---

## Contributing

Contributions are welcome. See [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines and PR steps.

---

## Contributors

Thanks to everyone who has contributed to **The Hunter** — sorted live by commit count:

[![Contributors](https://contrib.rocks/image?repo=Muhsin-603/The-Hunter)](https://github.com/Muhsin-603/The-Hunter/graphs/contributors)

## Activity

[![Muhsin-603's Activity Graph](https://github-readme-activity-graph.vercel.app/graph?username=Muhsin-603&theme=github-dark&hide_border=true)](https://github.com/Muhsin-603/The-Hunter/graphs/commit-activity)

---

## License

Distributed under the MIT License. See [LICENSE.md](LICENSE.md) for details.

---

## Contact

- **Author:** Muhsin P
- **Email:** [muhsinpootheri@gmail.com](mailto:muhsinpootheri@gmail.com)
- **Project Link:** [https://github.com/Muhsin-603/The-Hunter](https://github.com/Muhsin-603/The-Hunter)

<!-- MARKDOWN REFERENCE LINKS -->
[rust-badge]: https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white
[rust-url]: https://www.rust-lang.org/
[wasm-badge]: https://img.shields.io/badge/WebAssembly-654FF0?style=for-the-badge&logo=webassembly&logoColor=white
[wasm-url]: https://webassembly.org/
[html5-badge]: https://img.shields.io/badge/HTML5_Canvas-E34F26?style=for-the-badge&logo=html5&logoColor=white
[html5-url]: https://developer.mozilla.org/docs/Web/API/Canvas_API
[crossterm-badge]: https://img.shields.io/badge/crossterm-0.28-2C2C2C?style=for-the-badge
[crossterm-url]: https://crates.io/crates/crossterm
