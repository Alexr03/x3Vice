# Install Guide

## 1. Easy Way (Works on Any DX12 Game or Runner)
1. Install [Rust](https://rustup.rs/) (accept the default Visual Studio C++ Build Tools prompt if asked).
2. Download or clone this repo and double-click **`Install-Menyoo.cmd`**.
3. Choose **`1`** and pick the folder containing your DirectX 12 game `.exe` (or runner `.exe`).
   - It automatically builds `dxgi.dll`, copies it next to your `.exe`, sets up `menyooStuff/` (config + 32 preview PNGs), and drops an `Uninstall-Menyoo.cmd` file there.
4. *(Optional)* Drop your own `rvas.json` into `<that-folder>\menyooStuff\rvas.json` to enable live trainer cheats.
5. Launch your game normally and press **`F8`** (or **`RB + D-Pad Left`** on controller).

### PowerShell One-Liner (Optional)
```powershell
# Install into a game or runner folder
powershell -ExecutionPolicy Bypass -File .\scripts\install.ps1 -GameDir "C:\Path\To\YourGame"

# Uninstall cleanly
powershell -ExecutionPolicy Bypass -File .\scripts\install.ps1 -Uninstall -GameDir "C:\Path\To\YourGame"

# Desktop UI preview (no game needed)
powershell -ExecutionPolicy Bypass -File .\scripts\install.ps1 -LaunchPreview
```

## 2. Folder Layout (`menyooStuff/`)
```text
<game-folder>/
├── dxgi.dll               # Universal DX12 proxy (delete or run Uninstall-Menyoo.cmd to remove)
└── menyooStuff/
    ├── menyooConfig.ini   # Theme, HUD, sound & hotkeys
    ├── rvas.json          # (Optional) Your local offset schema (see rvas.example.json)
    ├── Previews/          # 320x180 PNG cards (auto-installed)
    ├── Fonts/             # (Optional) Drop .ttf/.otf fonts (Pricedown, Chalet, etc.)
    ├── Sounds/            # (Optional) Custom .wav overrides
    └── Captures/ Outfits/ Vehicles/ Spooner/
```

## 3. Embed Directly in a Rust DX12 Host (Advanced)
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
Set `MENYOO_DX12=1` (and `MENYOO_DX12_LIVE_HOOKS=1` for hooks). In `dxgi.dll` proxy mode, both are automatic (`MENYOO_DX12=0` disables temporarily).

Problems? See **[KNOWN_ISSUES.md](KNOWN_ISSUES.md)**.
