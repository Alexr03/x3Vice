# Install & Setup

## 1. Requirements
- Windows 10/11 (x64) with DX12 GPU
- [Rust 1.88+](https://rustup.rs/) + Visual Studio C++ Build Tools

## 2. Quick Setup
```powershell
powershell -ExecutionPolicy Bypass -File .\scripts\install.ps1 -LaunchPreview
```
Flags: `-InstallDir <path>`, `-SkipBuild`, `-LaunchPreview`.

## 3. Folder Layout (`menyooStuff/`)
```text
menyooStuff/
├── menyooConfig.ini   # Saved theme, HUD, sound & hotkeys
├── rvas.json          # Local offset schema (see config/rvas.example.json)
├── Previews/          # 320x180 PNG cards (auto-staged from assets/Previews/)
├── Fonts/             # Optional .ttf/.otf fonts (Pricedown, Chalet, etc.)
├── Sounds/            # Optional custom .wav overrides
├── Captures/          # In-game PNG screenshots
└── Outfits/ Vehicles/ Spooner/
```

## 4. Environment Variables
| Variable | Default | Purpose |
| :--- | :--- | :--- |
| `MENYOO_DX12` | `0` | Set `1` to enable overlay in host |
| `MENYOO_DX12_DIR` | `./menyooStuff` | Path to `menyooStuff` folder |
| `MENYOO_DX12_LIVE_HOOKS` | `0` | Set `1` to auto-install hooks on start |

## 5. DX12 Host Integration
1. Call `menyoo_dx12::note_present_frame()` once per `Present`.
2. With `backbuffer` in `D3D12_RESOURCE_STATE_RENDER_TARGET`, call `record_present_postfx(...)`, then `if has_overlay_to_draw() { record_present_overlay(...) }`.
3. Forward `WM_MOUSEWHEEL` via `menyoo_dx12::notify_mouse_wheel(delta)`.
4. Press **`Ctrl + F7`** anytime to hot-reload `rvas.json` (any `"0x0"` field is safely skipped).

Having trouble? See **[KNOWN_ISSUES.md](KNOWN_ISSUES.md)**.
