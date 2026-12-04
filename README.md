<div align="center">

<img src="docs/hero.svg" alt="Menyoo DX12" width="100%"/>

[![Rust 2024](https://img.shields.io/badge/Rust-2024-f74c00?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![DirectX 12](https://img.shields.io/badge/DirectX_12-Universal_Proxy-00d4ff?style=flat-square&logo=windows&logoColor=white)](docs/INSTALL.md)
[![Schema v19](https://img.shields.io/badge/Schema-v19_(559_RVAs)-ff2e9f?style=flat-square)](config/rvas.example.json)
[![Discord](https://img.shields.io/badge/Discord-Join-5865F2?style=flat-square&logo=discord&logoColor=white)](https://discord.gg/P5yrCNCDFT)
[![MIT](https://img.shields.io/badge/License-MIT-7c4dff?style=flat-square)](LICENSE)

[Gallery](#gallery) · [Install](#install) · [Controls](#controls) · [Changelog](CHANGELOG.md) · [Known Issues](docs/KNOWN_ISSUES.md) · [Discord](https://discord.gg/P5yrCNCDFT)

</div>

---

Universal DirectX 12 mod menu overlay & trainer framework in pure Rust. Drop-in **`dxgi.dll`** works on any DX12 game or runner (SDR, HDR10, scRGB FP16, and ReShade/OptiScaler `dxgi.dll.bak` chaining) with true `0.00 ms` closed-menu GPU passthrough, a **4-slot ring-buffered partial `D3D12_BOX` renderer** (`0.518 ms` warm Modern UI / `0.041 ms` HUD, `-88.4%` to `-99.4%` upload bandwidth), **Modern Revamp Rounded Glass UI** *(with 18 built-in cleanroom SDF vector icons, optional `menyooStuff/icons/*.png` overrides, and 1-click **Classic** toggle across all 16 themes)*, **Arrow-Keys-Only / D-Pad-Only game input isolation** + **Search keyboard lock**, Schema v4 **Real Catalog Names (`names.json`, `12,052` entries including `27` body morphs, `1,458` tattoos, `145` decoded missions & `214` decoded stats)**, **Vehicle Keyless / Immobilizer Bypass**, **27-Slider Granular Body Sculptor & 1,458-Item Tattoo Studio** *(with 1-click atomic `Remove ALL Tattoos`)*, **Save-Persisted Relationship & Criminal Temperament Profiles**, **Pause-Menu Mission Stage Controls (`Skip Stage`, `Restart Stage`, `Restart Mission`, `Quit Mission`) + Async 145-Mission Launcher**, **RAM-Safe Chaos Randomizer** *(bounded `<= 6` FIFO ring across Cars/Boats/Planes with 3-Tier MetaVehicle Paint, NPC & Cop Random Weapons, Police Vehicle Swap, and Auto-Shuffle Next Mission)*, **Background Serialized Catalog Worker** *(zero-hitch live vehicle/weapon/ped/outfit rescans)*, **Phone Body & Nutrition / Workout Stats + 16 Official Body Shape Presets + Height**, **23,808-Entry Live Engine Stats Browser**, **Real MetaVehicle Paint Shop Items + Vehicle Tuning by Numeric ID** *(with watercraft safety guard)*, **Assign/Disarm Weapons on NPCs** *(with animal skip guard)*, **Play As Animals (`261` Wildlife)**, **Permanent Skin Override (Gameplay & Cutscenes)**, **Cross-Ped Wardrobe Part Saver / Transfer & 8,247-Item Hair/Beard/Shirt Browser**, **113-Clip Animation Player**, **Water & Sea Level (Flood World)**, **Gravity Gun** & **Vehicle Launch Gun**, **Zombie Apocalypse Mode**, **First-Person Mode**, **Detached Photo/Drone FreeCam**, native DX12 Vision Hax filters, **Snap Vehicle Thumbnail** + zero-syscall LRU studio preview cards, and external JSON offset schema (`Ctrl+F7` hot-reload).

## Gallery

<img src="docs/screenshots/ui_01_overview.png" width="100%"/>

<table>
  <tr>
    <td><img src="docs/screenshots/ui_02_customs_neon.png" width="100%"/></td>
    <td><img src="docs/screenshots/ui_03_armory_squad.png" width="100%"/></td>
  </tr>
</table>

<img src="docs/screenshots/ui_04_world_themes.png" width="100%"/>

## Install (3 Steps — All-In-One, No Rust Needed)

1. Download **`Menyoo-DX12-v2.6.0-Windows-x64.zip`** from **[Releases](https://github.com/joeplenty/menyoo-dx12/releases)** and unzip it.
2. Double-click **`Install-Menyoo.cmd`** and press **`1`**.
3. Pick the folder containing your Windows DirectX 12 **engine / game `.exe`** *(if you use a desktop GUI launcher that unpacks or runs the engine `.exe` in another folder, `Install-Menyoo.cmd` automatically detects the real DirectX 12 engine folder and offers to redirect there!)*, then launch normally and press **`F7`** (or **`RB + D-Pad Left`**).

- **Everything is included** in the Release zip (`dxgi.dll`, `menyooStuff\rvas.json`, `menyooStuff\names.json`, `menyooConfig.ini`, 32 studio preview cards, `Install-Menyoo.cmd`, and root **`Uninstall-Menyoo.cmd`**). You can also **drag-and-drop** `dxgi.dll` + `menyooStuff\` straight into your runner/game `.exe` folder manually.
- **ReShade / OptiScaler / Special K:** Any existing `dxgi.dll` backed up as `dxgi.dll.bak` (or named `dxgi_chain.dll`) is automatically chain-loaded!
- **Uninstall:** Double-click **`Uninstall-Menyoo.cmd`** right inside the unzipped Release folder (or inside your game folder) — it auto-detects installed engine folders and cleanly removes `dxgi.dll`, `menyooStuff`, and `Uninstall-Menyoo.cmd` without touching your game files or saves!
- **Desktop preview (no game):** Run `Install-Menyoo.cmd` and pick **`2`**.
- **Building from source:** Install [Rust](https://rustup.rs/) and run `Install-Menyoo.cmd`.

See **[docs/INSTALL.md](docs/INSTALL.md)** for CLI flags / Rust crate embedding and **[docs/KNOWN_ISSUES.md](docs/KNOWN_ISSUES.md)** for fixes.

## Controls

| Action | Keyboard | Controller |
| :--- | :--- | :--- |
| Open / Close | `F7` *(customizable)* | `RB + D-Pad Left` |
| Navigate *(isolated from game)* | Arrows / Numpad `8 2 4 6` | `D-Pad` |
| Select / Back *(isolated from game)* | `Enter` / `Backspace` | `A` / `B` |
| Search / Text Prompt | Type normally *(game keyboard locked; `Esc` closes prompt without pausing)* | — |
| Warp to Waypoint / Manager | `F6` / `Shift + F6` *(works with menu closed)* | — |
| Reload `rvas.json` & `names.json` | `Ctrl + F7` | — |
| FreeCam / Photo Cam | `WASD` + `Space`/`Ctrl` *(rebindable in Settings → FreeCam Keybinds)* | Left Stick + Triggers |
| First-Person Mode | **Player Options → First-Person & Camera** | Same |
| Fun Gun | `LMB` | `RT` |

## Tests
```powershell
cargo build --release
cargo test
```
