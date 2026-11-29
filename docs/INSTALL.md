# Installation & Configuration Guide — Menyoo DX12

This guide covers building **Menyoo DX12**, staging the `menyooStuff/` runtime folder, integrating the overlay into a DirectX 12 host, and configuring an external `rvas.json` schema.

---

## 1. Quick Windows Setup

### Requirements
- Windows 10/11 (64-bit) with a DirectX 12 capable GPU
- Rust `1.88+` (`winget install Rustlang.Rustup` or https://rustup.rs/)
- Visual Studio Build Tools (Desktop development with C++ workload, for MSVC linker)

### Automated Installer

Run from the repository root:

```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\install.ps1 -LaunchPreview
```

Available flags:
- `-InstallDir "D:\MyGame\menyooStuff"` — stage config & preset folders into a custom directory.
- `-SkipBuild` — only stage default `.ini` / `.json` config files.
- `-LaunchPreview` — immediately open the standalone interactive Win32 preview window after building.

---

## 2. Directory Layout (`menyooStuff/`)

```text
menyooStuff/
├── menyooConfig.ini            # Persisted theme, HUD, sound & hotkey preferences
├── rvas.json                   # (User-supplied) External target offset/function schema
├── Fonts/                      # (Optional) Drop .ttf/.otf fonts (Pricedown, Chalet, HouseScript)
├── Sounds/                     # (Optional) Drop custom PCM .wav files to override synth audio
├── Previews/                   # 320×180 studio PNG thumbnails (staged from assets/Previews/)
├── Captures/                   # Saved in-game PNG backbuffer screenshots
├── Outfits/                    # Saved wardrobe presets (*.json)
├── Vehicles/                   # Saved custom vehicle builds (*.json)
└── Spooner/                    # Saved 3D Object Spooner scenes (*.json)
```

---

## 3. Environment Variables

| Variable | Default | Description |
| :--- | :--- | :--- |
| `MENYOO_DX12` | `0` | Set to `1` to enable the DirectX 12 overlay in a host runtime. |
| `MENYOO_DX12_DIR` | `./menyooStuff` | Explicit path to the `menyooStuff` folder (`menyooConfig.ini`, `rvas.json`, saves). |
| `MENYOO_DX12_LIVE_HOOKS` | `0` | Set to `1` to auto-install the external-schema main-thread & optional FOV callsite hooks on startup. |

---

## 4. External Schema (`rvas.json`) & Live Hot-Reload

By design, `menyoo-dx12` contains **zero hardcoded target binary offsets**. All runtime memory globals, component offsets, and callable addresses are read from `menyooStuff/rvas.json` (see [`config/rvas.example.json`](../config/rvas.example.json) for the full Schema v12.0 template with 210 external entries).

- Any field left as `"0x0"` or omitted is safely skipped — all UI menus, Post-FX shaders, Sound synthesis, and HUD elements continue working with zero crashes.
- Edit `rvas.json` while running and press **`Ctrl + F7`** to reload the schema live.

---

## 5. DirectX 12 Host Integration

When integrating `menyoo_dx12` into a DX12 application or swapchain wrapper:

1. Call `menyoo_dx12::note_present_frame()` once per swapchain `Present` so FPS/frame telemetry remains live even while the menu is closed.
2. Ensure the target backbuffer is transitioned into `D3D12_RESOURCE_STATE_RENDER_TARGET` prior to calling `menyoo_dx12::record_present_postfx(&device, &list, &back, format)` and `menyoo_dx12::record_present_overlay(&device, &list, &back, format, (w, h))`.
3. `menyoo_dx12::has_overlay_to_draw()` checks a single `AtomicBool` (~0.5 ns), guaranteeing **0.00 ms GPU overhead** whenever the menu and HUD counters are hidden.
4. Forward host `WM_MOUSEWHEEL` deltas via `menyoo_dx12::notify_mouse_wheel(delta)` to enable smooth mouse-wheel scrolling in all submenus.
5. `d3d12_quad.rs` lazily compiles minimal `vs_5_0` / `ps_5_0` fullscreen triangle PSOs for both overlay blending and Vision Hax Post-FX matching the swapchain's exact `DXGI_FORMAT` (`B8G8R8A8_UNORM`, `R8G8B8A8_UNORM`, `R10G10B10A2_UNORM`, etc.).

> 🛠️ See **[KNOWN_ISSUES.md](KNOWN_ISSUES.md)** for troubleshooting tips, engine-specific quirks, and the complete host integration checklist.
