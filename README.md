<div align="center">

<img src="docs/hero.svg" alt="Menyoo DX12" width="100%"/>

[![Rust 2024](https://img.shields.io/badge/Rust-2024-f74c00?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![DirectX 12](https://img.shields.io/badge/DirectX_12-Universal_Proxy-00d4ff?style=flat-square&logo=windows&logoColor=white)](docs/INSTALL.md)
[![Schema v12](https://img.shields.io/badge/Schema-v12_(210_RVAs)-ff2e9f?style=flat-square)](config/rvas.example.json)
[![Discord](https://img.shields.io/badge/Discord-Join-5865F2?style=flat-square&logo=discord&logoColor=white)](https://discord.gg/P5yrCNCDFT)
[![MIT](https://img.shields.io/badge/License-MIT-7c4dff?style=flat-square)](LICENSE)

[Gallery](#gallery) · [Install](#install) · [Controls](#controls) · [Known Issues](docs/KNOWN_ISSUES.md) · [Discord](https://discord.gg/P5yrCNCDFT)

</div>

---

Universal DirectX 12 mod menu overlay & trainer framework in pure Rust. Drop-in **`dxgi.dll`** works on any DX12 game or runner with `0.00 ms` closed-menu GPU overhead, native DX12 Vision Hax filters, studio preview cards, and external JSON offset schema (`Ctrl+F7` hot-reload).

## Gallery

<img src="docs/screenshots/ui_01_overview.png" width="100%"/>

<table>
  <tr>
    <td><img src="docs/screenshots/ui_02_customs_neon.png" width="100%"/></td>
    <td><img src="docs/screenshots/ui_03_armory_squad.png" width="100%"/></td>
  </tr>
</table>

<img src="docs/screenshots/ui_04_world_themes.png" width="100%"/>

## Install (3 Steps)

1. Install [Rust](https://rustup.rs/) (with Visual Studio C++ Build Tools) once.
2. Download this repo and double-click **`Install-Menyoo.cmd`**.
3. Pick **`[1]`**, select the folder with your DX12 game or runner `.exe`, then launch your game normally and press **`F8`** (or **`RB + D-Pad Left`**).

- **Live trainer cheats:** Put your local `rvas.json` inside `<game-folder>\menyooStuff\` (auto-detected on launch; press `Ctrl+F7` to reload). Without it, the menu UI, themes, HUD, previews, and DX12 Vision Hax filters still work on any DX12 game.
- **Uninstall:** Double-click `Uninstall-Menyoo.cmd` in your game folder (or delete `dxgi.dll`).
- **Desktop preview (no game):** Run `Install-Menyoo.cmd` and pick **`[2]`**.

See **[docs/INSTALL.md](docs/INSTALL.md)** for CLI flags / Rust crate embedding and **[docs/KNOWN_ISSUES.md](docs/KNOWN_ISSUES.md)** for fixes.

## Controls

| Action | Keyboard | Controller |
| :--- | :--- | :--- |
| Open / Close | `F8` *(or `F7`)* | `RB + D-Pad Left` |
| Navigate | Arrows / Numpad `8 2 4 6` | `D-Pad` |
| Select / Back | `Enter` / `Backspace` | `A` / `B` |
| Reload `rvas.json` | `Ctrl + F7` | — |
| FreeCam | `WASD` + `Space`/`Ctrl` | Left Stick + Triggers |
| Fun Gun | `LMB` | `RT` |

## Tests
```powershell
cargo build --release
cargo test
```
