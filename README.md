<div align="center">

<img src="docs/hero.svg" alt="Menyoo DX12" width="100%"/>

[![Rust 2024](https://img.shields.io/badge/Rust-2024-f74c00?style=flat-square&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![DirectX 12](https://img.shields.io/badge/DirectX_12-Universal_Proxy-00d4ff?style=flat-square&logo=windows&logoColor=white)](docs/INSTALL.md)
[![Schema v21](https://img.shields.io/badge/Schema-v21_(625_RVAs)-ff2e9f?style=flat-square)](config/rvas.example.json)
[![Plugin SDK v1](https://img.shields.io/badge/Plugin_SDK-v1_(Rust_%2F_C--ABI)-10b981?style=flat-square)](crates/menyoo-plugin-sdk/src/lib.rs)
[![Discord](https://img.shields.io/badge/Discord-Join-5865F2?style=flat-square&logo=discord&logoColor=white)](https://discord.gg/P5yrCNCDFT)
[![MIT](https://img.shields.io/badge/License-MIT-7c4dff?style=flat-square)](LICENSE)

[Gallery](#gallery) · [Install](#install) · [Plugins & SDK](#native-rust-plugin-loader--sdk-v270) · [Controls](#controls) · [Changelog](CHANGELOG.md) · [Known Issues](docs/KNOWN_ISSUES.md) · [Discord](https://discord.gg/P5yrCNCDFT)

</div>

---

Universal DirectX 12 mod menu overlay & trainer framework in pure Rust. Drop-in **`dxgi.dll`** works across DX12 games, multi-fork runners, and Streamline / FSR 3 Frame-Gen / ReShade / OptiScaler layers (`dxgi.dll.bak` chaining, SDR, HDR10, scRGB FP16) with true `0.00 ms` closed-menu GPU passthrough, a **4-slot ring-buffered partial `D3D12_BOX` renderer** (`0.518 ms` warm Modern UI / `0.041 ms` HUD, `-88.4%` to `-99.4%` upload bandwidth), **Saved Outfits (`menyooStuff/Outfits/*.json`) & Saved Vehicle Garage (`menyooStuff/Vehicles/*.json`)**, **Dynamic LSC Visual Vehicle Mods** *(live MetaVehicle category/item enumeration, 1-click Max Out, Window Tint, Neon RGB, Headlights & Native Wash)*, **22 Fun Gun Mods + Sync 3D WorldProbe Raycast + Engine Rapid Fire + One-Hit Kill (`1000x`)**, **Custom Teleport Bookmarks (`menyooStuff/teleports.json`) & 152-Location World Atlas**, **True `SET_TIME_SCALE` (`0.10x–2.00x` Slow-Mo / Fast-Mo) + Cinema FreeCam Roll (`Q/E`, `LB/RB`, `L1/R1`) + Keyframe Dolly Cam + Wave Survival Arena**, **322 Native Hair Colors & Clothing Texture Variant Cycling** *(fixing dark defaults on equipped attire)*, **Native PS5 DualSense / PS4 DS4 / DirectInput Controller Support** *(USB & Bluetooth without DS4Windows, analytical vector PlayStation `✕`/`◯`/`R1 + ◀` prompts, native `hid.dll` isolation & stationary mouse-focus guard)*, **Persistent Startup Presets (`menyooStuff/startup_preset.ini`)**, **Vehicle Tracker Removal (Sellable Cars)**, **241-Item Inventory & Consumables Spawner**, **Gender & Grooming-Filtered Wardrobe (`9,987` items across `22` slots + `353` gender-tagged outfits) with Multi-Accessory Stack Mode**, **Opt-In Crash-Safe Live 3D Ghost Vehicle Preview**, **Native Rust & C-ABI Plugin Loader + `menyoo-plugin-sdk` v1** *(drop `*.dll` plugins into `menyooStuff/plugins/` with live Hot-Reload)*, **Modern Revamp Rounded Glass UI** *(23 built-in cleanroom SDF vector icons, optional `menyooStuff/icons/*.png` overrides, and 1-click **Classic** toggle across all 16 themes)*, Schema v6 **Real Catalog Names (`names.json`, `14,185` entries)**, **Vehicle Keyless Bypass**, **27-Slider Granular Body Sculptor & 1,458-Item Tattoo Studio**, **Save-Persisted Relationship & Criminal Profiles**, **Pause-Menu Mission Stage Controls + Async 145-Mission Launcher**, **RAM-Safe Chaos Randomizer**, **23,808-Entry Live Engine Stats Browser**, **Play As Animals (`261` Wildlife)**, **Permanent Skin Override**, **113-Clip Animation Player**, **Water & Sea Level (Flood World)**, **Zombie Apocalypse Mode**, **Object Spooner with Native Entity Attach/Detach**, and external JSON offset schema (`Ctrl+F7` hot-reload).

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

1. Download **`Menyoo-DX12-v2.9.0-Windows-x64.zip`** from **[Releases](https://github.com/joeplenty/menyoo-dx12/releases)** and unzip it.
2. Double-click **`Install-Menyoo.cmd`** and press **`1`**.
3. Pick the folder containing your Windows DirectX 12 **engine / game `.exe`** *(if you use a desktop GUI launcher that unpacks or runs the engine `.exe` in another folder, `Install-Menyoo.cmd` automatically detects the real DirectX 12 engine folder and offers to redirect there!)*, then launch normally and press **`F7`** (or **`RB + D-Pad Left`** on Xbox / **`R1 + D-Pad Left`** on PS5 DualSense & PS4 DualShock).

- **Everything is included** in the Release zip (`dxgi.dll`, `menyooStuff\rvas.json`, `menyooStuff\names.json`, `menyooConfig.ini`, 32 studio preview cards, `Install-Menyoo.cmd`, and root **`Uninstall-Menyoo.cmd`**). You can also **drag-and-drop** `dxgi.dll` + `menyooStuff\` straight into your runner/game `.exe` folder manually.
- **ReShade / OptiScaler / Special K:** Any existing `dxgi.dll` backed up as `dxgi.dll.bak` (or named `dxgi_chain.dll`) is automatically chain-loaded!
- **Uninstall:** Double-click **`Uninstall-Menyoo.cmd`** right inside the unzipped Release folder (or inside your game folder) — it auto-detects installed engine folders and cleanly removes `dxgi.dll`, `menyooStuff`, and `Uninstall-Menyoo.cmd` without touching your game files or saves!
- **Desktop preview (no game):** Run `Install-Menyoo.cmd` and pick **`2`**.
- **Building from source:** Install [Rust](https://rustup.rs/) and run `Install-Menyoo.cmd`.

See **[docs/INSTALL.md](docs/INSTALL.md)** for CLI flags / Rust crate embedding and **[docs/KNOWN_ISSUES.md](docs/KNOWN_ISSUES.md)** for fixes.

## Native Rust Plugin Loader & SDK (`v2.7.0`)

Extend Menyoo DX12 with native 64-bit Windows `*.dll` plugins written in Rust (or any C-ABI language) without recompiling `dxgi.dll`:

- **Zero-Friction Drop-In:** Place compiled `*.dll` plugins inside **`menyooStuff/plugins/`** (controlled by `[plugins] enabled = true` in `menyooStuff/menyooConfig.ini`). Diagnostics log cleanly to **`menyooStuff/plugins.log`**.
- **In-Game `Main Menu → Plugins`:** Browse every plugin's registered submenu(s) with native **Modern Revamp** & **Classic** Actions, live ON/OFF Toggles, and Left/Right Sliders, plus live **`Reload Plugins`** (hot-reload updated DLLs without restarting) and **`Unload All Plugins`**.
- **`0.00 ms` Empty-Host Overhead:** When `menyooStuff/plugins/` has zero loaded DLLs, `tick_plugins()` short-circuits on a single relaxed atomic check.
- **Cleanroom SDK (`crates/menyoo-plugin-sdk`):** Stable C-ABI v1 (`MENYOO_PLUGIN_API_VERSION = 1`, `MenyooPluginInfo`, `MenyooPluginApi`) plus safe panic-guarded Rust wrappers (`PluginContext`, `MenuHandle`, `define_menyoo_plugin!`) exposing:
  - Logging (`log`) & native in-game toast notifications (`notify`)
  - Host process & schema access (`game_base`, `lookup_rva`, page-validated `safe_read` / `safe_write`)
  - Live world & player helpers (`local_ped`, `current_vehicle`, `get_player_pos`, `teleport_player`)
  - Native UI registration (`register_submenu`, `on_action` / `add_action`, `on_toggle` / `add_toggle`, `on_slider` / `add_slider`) and optional main-thread `menyoo_plugin_tick` / `menyoo_plugin_shutdown` hooks.
- **Working Template (`examples/hello-plugin`):** Build the included demo plugin in one command and copy `target\release\hello_plugin.dll` into `menyooStuff\plugins\`:
  ```powershell
  cargo build --release -p hello-plugin
  ```

## Controls

| Action | Keyboard | Controller (Xbox / PlayStation) |
| :--- | :--- | :--- |
| Open / Close | `F7` *(customizable)* | `RB + D-Pad Left` / `R1 + D-Pad Left` |
| Navigate *(isolated from game)* | Arrows / Numpad `8 2 4 6` | `D-Pad` |
| Select / Back *(isolated from game)* | `Enter` / `Backspace` | `A` / `B` · `✕` / `◯` |
| Page Scroll | `PageUp` / `PageDown` | `LB` / `RB` · `L1` / `R1` |
| Search / Text Prompt | Type normally *(game keyboard locked; `Esc` closes prompt without pausing)* | — |
| Warp to Waypoint / Manager | `F6` / `Shift + F6` *(works with menu closed)* | — |
| Reload `rvas.json` & `names.json` | `Ctrl + F7` | — |
| FreeCam / Photo Cam & Roll | `WASD` + `Space`/`Ctrl` · Roll `Q`/`E` *(rebindable in Settings → FreeCam Keybinds)* | Left Stick + Triggers · Roll `LB`/`RB` · `L1`/`R1` |
| First-Person Mode | **Player Options → First-Person & Camera** | Same |
| Fun Gun | `LMB` | `RT` / `R2` |

## Tests
```powershell
cargo build --release
cargo test
```
