<div align="center">

<img src="docs/hero.svg" alt="Menyoo DX12 — Pure-Rust DirectX 12 Mod Menu Overlay for GTA" width="100%"/>

<br/><br/>

[![Rust 2024](https://img.shields.io/badge/Rust-2024_Edition-f74c00?style=for-the-badge&logo=rust&logoColor=white)](https://www.rust-lang.org/)
[![DirectX 12](https://img.shields.io/badge/DirectX_12-Native_Swapchain-00d4ff?style=for-the-badge&logo=windows&logoColor=white)](docs/INSTALL.md)
[![Schema v12.0](https://img.shields.io/badge/External_Schema-v12.0_(210_RVAs)-ff2e9f?style=for-the-badge)](config/rvas.example.json)
[![Zero Overhead](https://img.shields.io/badge/Closed_Cost-0.00ms_GPU-00e676?style=for-the-badge)](#-architecture)
[![License: MIT](https://img.shields.io/badge/License-MIT-7c4dff?style=for-the-badge)](LICENSE)

<br/>

<p>
  <a href="#-ui-gallery"><b>UI Gallery</b></a> &nbsp;·&nbsp;
  <a href="#-complete-feature-matrix"><b>Feature Matrix</b></a> &nbsp;·&nbsp;
  <a href="#-architecture"><b>Architecture</b></a> &nbsp;·&nbsp;
  <a href="#-quick-install"><b>Quick Install</b></a> &nbsp;·&nbsp;
  <a href="#-controls--keybinds"><b>Controls</b></a> &nbsp;·&nbsp;
  <a href="docs/KNOWN_ISSUES.md"><b>Known Issues &amp; Troubleshooting</b></a>
</p>

</div>

---

<table>
  <tr>
    <td align="center" width="16.6%"><h3><code>0.00 ms</code></h3><sub>Closed GPU Cost</sub></td>
    <td align="center" width="16.6%"><h3><code>210</code></h3><sub>External Schema RVAs</sub></td>
    <td align="center" width="16.6%"><h3><code>18</code></h3><sub>Live 3D Fun Guns</sub></td>
    <td align="center" width="16.6%"><h3><code>69</code></h3><sub>Native Explosion Tags</sub></td>
    <td align="center" width="16.6%"><h3><code>16</code></h3><sub>Built-In Themes</sub></td>
    <td align="center" width="16.6%"><h3><code>0</code></h3><sub>External UI Crates</sub></td>
  </tr>
</table>

---

## 🎨 UI Gallery

Every image below shows **pure UI output** rendered directly by Menyoo DX12's native Rust software rasterizer (`1920×1080` premultiplied-BGRA canvas composited via a single DirectX 12 fullscreen triangle pass).

### Core Menu, 6-Star Wanted, Survival & Live Telemetry HUD
<div align="center">
  <img src="docs/screenshots/ui_01_overview.png" alt="Menyoo DX12 Main Menu, Player Options 6-Star Scale, Survival & Cores, and Live Telemetry HUD" width="100%"/>
</div>

<br/>

<table>
  <tr>
    <td width="50%" align="center">
      <b>Menyoo Customs — Tuning, Custom Plate, Extras (1–13) &amp; Per-Channel Neon</b><br/><br/>
      <img src="docs/screenshots/ui_02_customs_neon.png" alt="Menyoo Customs and Per-Channel Underglow Neon & Vehicle Extras 1-13 UI" width="100%"/>
    </td>
    <td width="50%" align="center">
      <b>Ammu-Nation &amp; Armed Squad AI — Optics, Wear, Defenders, Hitmen &amp; Pets</b><br/><br/>
      <img src="docs/screenshots/ui_03_armory_squad.png" alt="Ammu-Nation Weapon Options and Armed Squad AI UI" width="100%"/>
    </td>
  </tr>
</table>

<br/>

### Weather & Native FX · 3D Object Spooner · 31 World Landmarks (3 Live Built-In Themes)
<div align="center">
  <img src="docs/screenshots/ui_04_world_themes.png" alt="Weather Options (Cyan Theme), 3D Object Spooner (Sunset Neon Theme), and 31 World Landmarks (Midnight Theme)" width="100%"/>
</div>

---

## ⚡ Complete Feature Matrix

<details open>
<summary><b>👤 Player Powers, 6-Star Wanted Uncap, Survival Cores &amp; Wardrobe</b></summary>
<br/>

| System | Capabilities |
| :--- | :--- |
| **Wanted & Heat Control** | **True 6-Star Wanted Scale (`0..=6`)** raising native max cap, **Never Wanted**, **Wipe All Crime Heat & ID** (clears wanted, bounty, vehicle heat & blood/dirt), **CCTV / Surveillance Shield**, **No Open-Carry Panic**, **Heat Shield (No Witnesses)**. |
| **Powers & Camera** | **Live Vertical Camera FOV Override (`45°–120°`)**, **FreeCam / No-Clip Flight**, **Breathe Fire**, **Ghost Rider Mode**, **Forcefield Repulse Aura**, **Player Scale (`0.5x–2.0x`)**, **Player Opacity (`0–255`)**, **Super Run / Super Jump / Super Swim**, **Sky-Launch Parachute**, **Scuba / Infinite Breath**, **Drunk Mode**, **Max All Stats**. |
| **Survival & Proofs** | **Invincibility (God Mode)**, granular **Damage Proofs** (Bullet, Fire, Collision, Melee, Explosion, Projectile), **No Ragdoll**, **Seatbelt**, **Ignored By Everyone**, **Infinite Cores / Stamina / Special / Eagle Eye**, **One-Shot NPCs**, **Never Drown**, **Bulletproof Inside Vehicles**. |
| **Wardrobe, Emotes & Cash** | **Animations, Emotes, Moods & Walking Styles**, **Live `MetaPed` Story Mode Outfit Scanner & Streamed Outfit Swapper**, Random & Deterministic Outfit Presets, **Saved Outfits (`menyooStuff/Outfits/*.json`)**, and **Direct Pocket / Wallet / Bank Cash Editor**. |

</details>

<details open>
<summary><b>🏎️ Vehicle Spawner, Menyoo Customs, Extras (1–13), Auto-Pilot &amp; Physics</b></summary>
<br/>

| System | Capabilities |
| :--- | :--- |
| **Spawner & Auto-Pilot** | Live catalog streaming spawner with ground-drop settling, **AI Auto-Pilot Driver** (Drive to Waypoint / Cruise Wander / Speed & Driving Style), **Bodyguard Escort Convoy**, **Keep Spawned Cars**, **Spawn Inside**, Search & Hash64 input. |
| **Menyoo Customs & Neon** | **One-Click Max Upgrade & Repair**, **Per-Channel Underglow Neon (`Left / Right / Front / Back`)**, **Rainbow Paint & Rainbow Neon**, Primary & Secondary RGB, **Custom Plate Tag**, **Symmetrical Toggle Mods (incl. Subwoofer Mod 25)**, **Vehicle Extras `#1–#13`**, **Paint Gloss / Sheen**, **Livery Index**, **Window / Clearcoat Tint**, **Vehicle Opacity (`0–255`)**, **4-Layer Super Wash**. |
| **Physics, Tires & Tech** | **Native Vehicle Gravity Presets (`Zero-G` to `3x Downforce`)**, **Bulletproof Tires**, **Drift / Low-Grip Tires**, **Persistent Custom Tire Grip Multiplier (`0.25x–2.50x`)**, **Drive On Water**, **Drive On Walls**, **Phantom Wedge / Ramp Plow**, **Lowered Stance / Slam**, **Slipstream Draft Boost**, **Vehicle Tow / Winch Magnet**, **Wheel Fire / Steam Trails**, **Car Jump / Super Brake / Sticky Tires**, **Vehicle Stunts**, **Real-Time Fuel & Burn Rate (`0.0x–5.0x`)**, **High-Security Locks, Alarm, Radio Mute, Engine Power & Doors**, and **Full JSON Vehicle Builds (`menyooStuff/Vehicles/*.json`)**. |

</details>

<details open>
<summary><b>🔫 Ammu-Nation, Optics, 3-Channel Wear &amp; 18 Live 3D Fun Guns</b></summary>
<br/>

| System | Capabilities |
| :--- | :--- |
| **Arsenal & Maintenance** | **Balanced Multi-Class Loadout** + **Resolved Loadout Catalog**, **Give All Weapons** (batched hitch-free grant), **Full Clip + Reserve Ammo Refill**, **Weapon Strip**, **Physical 3D Weapon Component Mount/Unmount (`CWeaponComponentInfo`) + Catalog Attachments**, **Tactical Flashlight / Laser Toggle**, **3-Channel Soot / Dirt / Rust Wear Sliders**, **No Weapon Degradation Hardware Lock**, **Auto-Grant Alternate Ammo Cycling**. |
| **Combat Hax** | **Infinite Ammo**, **No Reload**, **Fast Reload**, **One-Hit Kill**, **Damage Multiplier**, **Explosive Ammo**, **Fire Ammo**, **Explosive Melee**, **Rapid-Fire (`4–25 Hz`)**, **Soft-Lock Aimbot (`RMB+LMB`)**, **Triggerbot**, **Tranquilizer / Freeze Rounds**, and **Custom Crosshairs**. |
| **18 Camera-Ray Fun Guns** | `Teleport` · `Explosive` · `Delete` · `Vehicle Launcher` · `Gravity / Magnet` · `Airstrike Barrage` · `Slingshot Launch` · `Bodyguard Spawner` · `Attacker Spawner` · `Flame Stream` · `Grapple Hook` · `Freeze Entity` · `Vehicle Hijack` · `Soul-Switch` · `Revive Gun` · `Rope / Tow Tether` · `Paintball Gun` · `Lightning Strike`. |

</details>

<details>
<summary><b>🛡️ Armed Squads, Pets, 3D Object Spooner, Portals &amp; World Chaos</b></summary>
<br/>

| System | Capabilities |
| :--- | :--- |
| **Armed Squads & Pets** | **Summon Armed Defending Bodyguards** & **Armed Attacking Hitmen** (live combat tasks & relationship groups), **Bodyguard Escort Car**, **3v3 Gang War**, **Clone Player (Friendly / Evil Twin)**, **Tamed Pet Companion**, **Ride Nearest Ped (Mount)**, **Warp Into Nearest Train**, **Ped Riot Mode**. |
| **3D Object Spooner** | Camera-aligned 3D Free-Cam, **Crosshair Ray Entity Picker (`Grab Aimed Entity`)**, **Entity Database** (`Teleport To`, `Bring Here`, `Clone`, `Freeze`, `God Mode`, `Per-Entity Alpha / Scale / Collision`, `5 Ped Task Sequences`, `Delete`), **9-Slot Attach Bone Selector**, **6-DOF Menya-Car Attachment** (`Player`, `Vehicle`, or `Prev Entity` with XYZ + Pitch/Roll/Yaw), **Teleporter Portals (`Portal A ↔ Portal B`)**, and **Full Attached Scene JSON Save/Load (`menyooStuff/Spooner/*.json`)**. |
| **World, Weather & Post-FX** | **Live Map/GPS Waypoint Setter & Clearer** + **31 World Landmarks**, **69-Type Native Explosion Tag Selector** (incl. **Lightning Strike** & **6-Burst Firework Show**), **Native Weather / Wind Intensity**, **Native Engine Night Vision & Thermal FX**, Live Weather Catalog + Lock, World Clock + Pause + Game Speed / Bullet Time, Moon Gravity, Anti-Gravity & Rainbow Traffic, Black Hole Vortex, Meteor Shower, **16 Built-In Themes + Custom Theme Save/Load**, Cinematic `2.39:1` Letterbox, and **Procedural WinMM PCM Audio**. |

</details>

---

## 🏗️ Architecture

<div align="center">
  <img src="docs/architecture.svg" alt="Menyoo DX12 Architecture Diagram" width="100%"/>
</div>

- **Zero External UI Dependencies:** Custom anti-aliased GDI text + premultiplied-BGRA vector rasterizer (`render.rs`) with automatic `menyooStuff/Fonts/*.ttf/*.otf` private font loading, auto-fitting section headers, animated glare, rank-globe toggle orbs, floating `320×180` studio preview cards, and color swatches.
- **0.00 ms Closed Overhead:** `has_overlay_to_draw()` checks a single relaxed `AtomicBool` (~0.5 ns) before touching any DirectX 12 command list.
- **Native DX12 Vision Hax Post-FX (`d3d12_quad.rs`):** Full-screen HLSL shader pass (`record_present_postfx`) supporting FLIR Thermal Vision, Night Vision (NVG), Noir, Sepia, and Retro CRT directly on the swapchain backbuffer.
- **External Cleanroom Schema (`rvas.json`):** Zero hardcoded binary offsets in Rust. All 210 runtime globals, hooks (including optional post-camera-update FOV injection), and functions (plus 46 struct offsets) load from an external JSON schema ([`config/rvas.example.json`](config/rvas.example.json)) with **`Ctrl + F7` live hot-reload** and O(1) pool liveness validation (`is_entity_live_in_pool`).

---

## 🚀 Quick Install

### Prerequisites
- **Windows 10 / 11 (x64)** with DirectX 12 GPU
- **Rust `1.88+`** ([rustup.rs](https://rustup.rs/))

### Option 1 — Standalone Interactive Preview Window

```powershell
git clone https://github.com/joeplenty/menyoo-dx12.git
cd menyoo-dx12
powershell -ExecutionPolicy Bypass -File .\scripts\install.ps1 -LaunchPreview
```

Stages `menyooStuff/` (`Outfits/`, `Vehicles/`, `Spooner/`, `Fonts/`, `Captures/`, 32 studio `Previews/*.png` cards, `menyooConfig.ini`, `rvas.example.json`), builds the release binary (`menyoo-preview.exe`), and launches the live desktop preview window so you can explore every submenu, theme, preview card, and sound cue immediately.

### Option 2 — Integrate into a DirectX 12 Swapchain Host

```toml
[dependencies]
menyoo-dx12 = { git = "https://github.com/joeplenty/menyoo-dx12.git" }
```

```rust
use menyoo_dx12::host_bridge::{HostPerfSnapshot, update_perf};

// 1. Optional: push host telemetry & present tick for live FPS / HUD counters
menyoo_dx12::note_present_frame();
update_perf(HostPerfSnapshot {
    fps, frame_ms, gpu_ms, draws, vram_used_mb, vram_budget_mb,
    ..Default::default()
});

// 2. Optional: Vision Hax full-screen DX12 Post-FX (0.00 ms when stock/off)
menyoo_dx12::record_present_postfx(
    &device, &command_list, &backbuffer, backbuffer_format,
);

// 3. ~0.5 ns atomic fast-path when menu & HUD are hidden
if menyoo_dx12::has_overlay_to_draw() {
    menyoo_dx12::record_present_overlay(
        &device,
        &command_list,
        &backbuffer,
        backbuffer_format,
        (width, height),
    );
}
```

> 📖 See **[docs/INSTALL.md](docs/INSTALL.md)** for environment variables (`MENYOO_DX12`, `MENYOO_DX12_DIR`, `MENYOO_DX12_LIVE_HOOKS`), custom `.wav` sounds, private `Fonts/`, and Schema v12.0 hot-reload instructions.
>
> 🛠️ Hitting an issue (invisible MetaPed bodyguards, FOV slider not zooming, safe-zone weapon restrictions, missing preview cards, or DX12 swapchain state)? Check **[docs/KNOWN_ISSUES.md](docs/KNOWN_ISSUES.md)** for root causes, fixes, and the host integrator checklist.

---

## 🎮 Controls & Keybinds

| Action | Keyboard | Controller (XInput) |
| :--- | :--- | :--- |
| **Open / Close Menu** | `F7` *(customizable in Settings)* | `RB + D-Pad Left` |
| **Navigate Up / Down** | `↑` / `↓` or `Numpad 8` / `2` | `D-Pad Up` / `Down` |
| **Adjust Sliders / Values** | `←` / `→` or `Numpad 4` / `6` | `D-Pad Left` / `Right` |
| **Select / Toggle** | `Enter` or `Numpad 5` | `A` |
| **Back / Close** | `Backspace` or `Numpad 0` | `B` |
| **Hot-Reload `rvas.json`** | `Ctrl + F7` | — |
| **Free-Cam / No-Clip Flight** | `W A S D` + `Space` / `Ctrl` + `Shift` | Left Stick + Triggers |
| **Fun Gun / Gravity Gun** | `Left Mouse Button` *(hold for Gravity Gun)* | `RT` |

---

## 🧪 Verification & Tests

```powershell
cargo test
```

- `hook::tests::five_byte_callsite_hook_executes_and_restores_cleanly` — Live x64 executable callsite trampoline install, execution & byte-exact restore
- `trainer::tests::custom_vehicle_and_spooner_scene_roundtrip` — Full Schema v12.0 vehicle, outfit & attached 3D Spooner JSON persistence
- `trainer::tests::weapon_categories_and_balanced_loadout` — Multi-class weapon classification & balanced wheel loadout
- `tests::renders_menyoo_main_postfx_banners_and_mouse_cleanly` — Full 1080p UI rasterization, banners, Post-FX & mouse hit-testing
- `render::tests::font_chain_detects_installed_faces_and_falls_back` — Private font-chain detection & Windows stock fallback resolution
- `previews::tests::png_encode_decode_and_preview_cache_roundtrip` — Pure-Rust `zlib-rs` PNG codec
- `sound::tests::all_synthesized_cues_are_nonempty_and_bounded` — Procedural WinMM PCM cue bounds

---

<div align="center">

Released under the **[MIT License](LICENSE)** · Crafted in Pure Rust for DirectX 12

</div>
