<div align="center">

<img src="docs/hero.svg" alt="Menyoo DX12" width="100%"/>

[![Rust 2024](https://img.shields.io/badge/Rust-2024-f74c00?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![DirectX 12](https://img.shields.io/badge/DirectX_12-Overlay-00d4ff?style=flat-square&logo=windows&logoColor=white)](docs/INSTALL.md)
[![Schema v12](https://img.shields.io/badge/Schema-v12_(210_RVAs)-ff2e9f?style=flat-square)](config/rvas.example.json)
[![Discord](https://img.shields.io/badge/Discord-Join-5865F2?style=flat-square&logo=discord&logoColor=white)](https://discord.gg/P5yrCNCDFT)
[![MIT](https://img.shields.io/badge/License-MIT-7c4dff?style=flat-square)](LICENSE)

[Gallery](#gallery) · [Install](#install) · [Controls](#controls) · [Known Issues](docs/KNOWN_ISSUES.md) · [Discord](https://discord.gg/P5yrCNCDFT)

</div>

---

Pure-Rust DirectX 12 mod menu overlay & trainer framework. Zero external UI crates, `0.00 ms` closed-menu GPU overhead, native DX12 Post-FX filters, studio preview cards, and external JSON offset schema (`Ctrl+F7` hot-reload).

## Gallery

<img src="docs/screenshots/ui_01_overview.png" width="100%"/>

<table>
  <tr>
    <td><img src="docs/screenshots/ui_02_customs_neon.png" width="100%"/></td>
    <td><img src="docs/screenshots/ui_03_armory_squad.png" width="100%"/></td>
  </tr>
</table>

<img src="docs/screenshots/ui_04_world_themes.png" width="100%"/>

## Highlights
- **Player:** God mode, 6-star wanted control, live 3D Camera FOV (`35°–115°`), FreeCam/NoClip, invisibility, scale, live MetaPed outfits, pocket/bank cash.
- **Vehicles:** Live spawner, Menyoo Customs (paint, neon, extras 1–13, doors, fuel, gravity, grip, auto-pilot, JSON saves).
- **Weapons:** Full arsenal, 3D attachments, wear sliders, infinite ammo/no-reload, 18 camera-ray Fun Guns.
- **World & Squads:** Visible armed bodyguards/clones, 3D Object Spooner, GPS waypoint set/clear, weather/clock, 69 explosions, DX12 Vision Hax (FLIR/NVG/Noir/CRT), 16 themes.

## Install

Requires Windows 10/11 (x64) and [Rust 1.88+](https://rustup.rs/).

### Standalone Preview
```powershell
git clone https://github.com/joeplenty/menyoo-dx12.git
cd menyoo-dx12
powershell -ExecutionPolicy Bypass -File .\scripts\install.ps1 -LaunchPreview
```

### Embed in a DX12 Host
```toml
[dependencies]
menyoo-dx12 = { git = "https://github.com/joeplenty/menyoo-dx12.git" }
```
```rust
menyoo_dx12::note_present_frame();
menyoo_dx12::record_present_postfx(&device, &cmd_list, &backbuffer, format);
if menyoo_dx12::has_overlay_to_draw() {
    menyoo_dx12::record_present_overlay(&device, &cmd_list, &backbuffer, format, (w, h));
}
```

See **[docs/INSTALL.md](docs/INSTALL.md)** for setup details and **[docs/KNOWN_ISSUES.md](docs/KNOWN_ISSUES.md)** for troubleshooting.

## Controls

| Action | Keyboard | Controller |
| :--- | :--- | :--- |
| Open / Close | `F7` / `F8` | `RB + D-Pad Left` |
| Navigate | Arrows / Numpad `8 2 4 6` | `D-Pad` |
| Select / Back | `Enter` / `Backspace` | `A` / `B` |
| Reload `rvas.json` | `Ctrl + F7` | — |
| FreeCam | `WASD` + `Space`/`Ctrl` | Left Stick + Triggers |
| Fun Gun | `LMB` | `RT` |

## Tests
```powershell
cargo test
```
