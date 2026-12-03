# Changelog

All notable updates to **Menyoo DX12** (`dxgi.dll` universal DirectX 12 overlay + cleanroom trainer).

## v2.0.3 — Smart GUI-Launcher Detection, RVA Auto-Upgrade & Early Proxy Diagnostics

### Fixes & Improvements
- **Smart DirectX 12 Engine Detection (`Install-Menyoo.cmd` / `scripts/install.ps1`):** Added a native PE import-table scanner (`d3d12.dll` / `dxgi.dll`) + generic companion engine auto-discovery so if you accidentally select a desktop GUI launcher/shortcut/wrapper folder instead of the actual DirectX 12 engine `.exe` folder (for example, a Tauri/WebView2 frontend that unpacks its engine under `%LOCALAPPDATA%\<launcher>\engine\` or `target\*\release\`), the installer warns you immediately and offers 1-key redirect straight to the real DirectX 12 engine directory.
- **Automatic `rvas.json` Upgrade & Zero Self-Chaining on Upgrade (`scripts/install.ps1` + `proxy/src/lib.rs`):** Upgrading from older versions (`v2.0.0` / `v2.0.1` / `v2.0.2`) now compares active populated entry counts and automatically upgrades stale `rvas.json` files (backing up your previous file to `menyooStuff\rvas.json.bak`). Both the installer and `dxgi.dll` (`MenyooDX12ProxyMarker`) now detect existing Menyoo DLLs so upgrading a manual drag-and-drop install never creates or chains a duplicate `dxgi.dll.bak`.
- **Always-On Early `menyoo_proxy.log` Diagnostics (`proxy/src/lib.rs`):** Fixed log path resolution so `menyoo_proxy.log` always writes inside `<dxgi.dll folder>\menyooStuff\` regardless of working directory, logs immediately on first DXGI load (`v2.0.3`, PID, executable path, chain backend), and explicitly logs when a non-DX12 (D3D11/WebView2) swapchain or D3D12 init step is skipped — making install troubleshooting instant.

---

## v2.0.2 — Waypoint Manager, Auto-Teleport & F6 Quick Hotkeys

### New Features & Fixes
- **Dedicated Waypoint Manager & GPS (`Teleport & Waypoints → Waypoint Manager [Shift+F6]`):** Renamed `Teleport Options` to **`Teleport & Waypoints`** right on the Main Menu and added a complete **Waypoint Manager** submenu showing live active pin coordinates + distance, **Drop Waypoint By X, Y...**, **Drop Waypoint Ahead (+120m / +500m)**, **Drop Waypoint At Any of 31 Landmarks**, **Drop Waypoint At Saved Favourite**, **Save Active Waypoint To Favourites**, **Auto-Pilot: Drive To Waypoint**, and **Clear Active Waypoint**.
- **1-Key Waypoint Hotkeys (`F6` & `Shift+F6` — works even with menu closed!):**
  - Press **`F6`** anytime in-game to warp straight to your active map waypoint (on foot or in a vehicle).
  - Press **`Shift+F6`** anytime to jump straight into **`Waypoint Manager & GPS`** without navigating submenus.
- **Auto-Teleport To Waypoint Toggle:** Turn it ON once, open the Pause Map (`Esc` / `Start`), drop a pin anywhere on the map, and Menyoo automatically teleports you (and your vehicle) safely onto solid ground once per pin.
- **Native World HeightMap Ground-Z & Anti-Fall-Through Streaming Settle:** Added native `get_world_height_at_xy` (`305` active RVAs bundled) + rejected negative/zero 2D map-pin sentinel Z values (`0.0`, `-200.0`) + added an 18-tick collision-streaming rescue net so cross-map teleports (`5+ km`) always land cleanly on solid ground instead of falling under unloaded terrain.

---

## v2.0.1 — Real-Time 3D Body Fat / Muscle Sculptor Fix

### Fixes & Improvements
- **Real-Time 3D Body Fat, Muscle & Skinny Sculpting (`Player Options → Body, Fat & Muscle`):** Replaced expression-only morphing with a thread-safe **GPU skinning-matrix Physique Sculptor** hooked across all 4 live skinning upload paths (base `3x4`, remapped LOD, MetaPed `3x4` + Dual-Quaternion+Scale, and per-ped sub-skeleton uploads) so **Body Fat** (`-1.50` to `+2.00`), **Body Muscle** (`-1.00` to `+2.00`), and presets (**Skinny / Lean**, **Shredded / Ripped**, **Bodybuilder / Jacked**, **Heavy / Max Fat**, **Reset**) unmistakably sculpt torso, belly, chest, shoulders, biceps, forearms, thighs & calves in real time on both protagonists and swapped skins.
- **Clean Clothing Fit & Zero Head/Hand Distortion:** Propagates topological parent-to-child bone offsets across attached clothing sub-skeletons while locking axial spine vertebrae & hip-socket anchors to their natural centerline — eliminating shirt & shorts clipping and immediately restoring `ObjectTransform` after each GPU upload so head, face, hands, feet, physics, and IK stay strictly at `1.0x`.
- **RVA & Packaging Update:** Fixed `expr_slot_idx_global` RVA for gameplay weight/locomotion parity, added 15 new skinning/skeleton RVA keys (`304` active RVAs total bundled), and auto-synced the in-menu version tag (`v2.0.1 Universal DX12`).

---

## v2.0.0 — Community Requests & Universal DX12 Release

### New Features
- **Player Skin / Model Changer (`Player Options → Skin / Model Changer`):** Become ANY playable ped skin/model from the live game catalog (Story/Player skins, NPCs/Civilians, Animals/Wildlife, or custom `0xHASH64`/name) with full post-swap camera rebinding, **Restore Original Character**, and automatic **Wardrobe** outfit refresh so you can customize clothing on whichever skin you're wearing.
- **Body Fat, Muscle & Height (`Player Options → Body, Fat & Muscle`):** Live **Body Fat** (`-1.50` Ultra Skinny to `+2.00` Super Fat), **Body Muscle / Brawniness** (`-0.50` Lean to `+2.00` Hulk), and **Body Height / Scale** (`0.50x` Mini to `2.00x` Giant) sliders powered by a real-time GPU skinning-matrix Physique Sculptor (topological bone & clothing sub-skeleton scaling across standard 3x4 and Dual-Quaternion skinning uploads, leaving head, hands, feet, physics, and IK strictly at `1.0x` natural scale) plus expression-map parity, **Lock Fat/Muscle Across Outfits**, 6 quick physique presets, and all 16 native engine body build presets.
- **Outfits by Numeric ID / Hash (`Player Options → Wardrobe & Saved Outfits`):** Live **Active Outfit ID** display (`#idx / N (0xHASH)`), exact **Outfit Numeric ID Stepper** (`#0..#N-1`), **`Apply Outfit by Numeric ID / Hash...`** prompt (accepts numeric index `15`/`#60`, hex hash `0x...`, decimal hash, or JOAAT32 name), and `#ID [0xHASH]` shown on every outfit row.
- **Disable / Adjust NPCs & Traffic (`Misc Options` & `Peds, Squad & AI`):** 1-click **Disable All NPCs (Ghost Town)** and **Disable All Traffic (Empty Roads)** toggles that zero all population globals AND clear nearby NPCs/vehicles continuously (cleanly restoring `1.00x` when turned off), plus widened **Ped Density** (`0.00x – 3.00x` across all 6 globals) and **Traffic Density** (`0.00x – 3.00x`) sliders.
- **World LOD (Level of Detail) Scale (`Misc Options` & `Vision Hax`):** Live native `OverrideLodscaleThisFrame` **World LOD Scale** slider (`0.10x` Ultra-Low/FPS boost to `3.00x` Ultra-Sharp distant detail) with 5 instant presets (`0.25x`, `0.50x`, `1.00x`, `1.75x`, `2.50x`).
- **First-Person Mode (`Player Options → First-Person & Camera`):** Live on-foot eye-level POV (auto-hides own body to prevent head/hair clipping, cleanly restores on exit) + Vehicle **Driver Seat / Hood Cam / Bumper Cam** presets + live **FP FOV**, **Eye Height**, and **Forward Offset** sliders + automatic cutscene guard.
- **Detached Photo / Drone FreeCam & Mannequin Freeze:** Fly ONLY the camera freely using your custom FreeCam binds while your character stays posed, **Teleport Player To Photo Cam**, and **Freeze World (Mannequin Photo Mode)** to pause nearby NPCs, traffic & world clock mid-action.
- **Customizable FreeCam Keybinds (`Settings → FreeCam Keybinds`):** Live `<Press Key...>` capture (`Enter`, `Esc` cancels, `Backspace` unbinds) with key-swallowing, Left/Right cycling, 5 instant presets (**WASD**, **ZQSD AZERTY**, **WASD + E/Q**, **Arrows + PgUp/PgDn**, **Numpad Flight**), optional 1-key **Quick Toggle Hotkey**, and `[freecam]` persistence in `menyooConfig.ini`. Vehicle Fly also uses your custom Up/Down/Turbo binds.
- **NPC Vehicle Chaos & Superpowers:**
  - **Mayhem / Aggressive Traffic**, **Launch Looked-At Car**, **Explode Looked-At Car**, and **Steal Nearest Car Instantly**.
  - **Orbital Strike At Crosshair** (5-stage cascading sky-to-ground beam), **Hulk Ground Slam** (instant + `Space+E` / `LB+X` hotkey), and **Grapple / Web Pull** (Hold `G` / `LB+RB`).

### Universal DirectX 12 Proxy & Compatibility
- **Works across all DirectX 12 games:** Full SDR (`RGBA`/`BGRA`), sRGB, Typeless, **HDR10** (`R10G10B10A2`), and **scRGB FP16 HDR** support, Win32 + UWP/Game Pass (`CoreWindow`) + Composition swapchains, `Present`/`Present1`, `ResizeBuffers`/`ResizeBuffers1`, `DXGI_PRESENT_TEST`, and multi-device safety (zero COM refcount held on the game's swapchain).
- **ReShade / OptiScaler / Special K Chaining:** Automatically chains `dxgi_chain.dll` or `dxgi.dll.bak` while falling back to `System32\dxgi.dll` for any unexported internal functions.
- **Universal DX12 Mode (zero dead buttons):** On any DX12 title without a matching `rvas.json`, shows only 100%-working universal tools (**Vision Hax** 16 HLSL shaders, live **FPS / VRAM / RAM** Telemetry Bar, **Frame Rate Cap**, **PNG Screenshot** for SDR/HDR10/FP16, **Live Memory Scanner**, and **Themes**).
- **Instant PE Base Detection & Diagnostics:** Uses `K32EnumProcessModules` (0.05 ms, immune to heap fragmentation), multi-path `rvas.json` auto-discovery, live menu unlock on hook attach, `Ctrl+F7` re-scan, and writes `menyooStuff\menyoo_proxy.log` on launch.

### Fixes & Packaging
- **Drag-and-Drop + 1-Click Installer:** Release zip now ships both `Install-Menyoo.cmd` and a ready-to-drop `dxgi.dll` + `menyooStuff/` folder (Schema v13 with 285+ active RVAs, 32 studio preview PNGs, default `0.00 ms` closed-menu config), auto-unblocks downloaded files (`Unblock-File`), replaces empty `"0x0"` template `rvas.json` files, and warns if installed into a game data folder instead of the runner `.exe` folder.
- **Config Hotkeys:** Accepts both `open_key` and `startup_key` in `menyooConfig.ini` using VK numbers (`118`, `121`) or key names (`F7`, `F10`, `INSERT`).
- **Controller, Physique & Armory Fixes:** Fixed real-time 3D body sculpting for Fat / Muscle / Skinny / Hulk presets via thread-safe GPU skinning-matrix hooks (`skin_mtx_*` + `expr_slot_idx_global` fix) with clean clothing fit across shirts and shorts; fixed `RB + D-Pad Left` repeated open/close/re-open toggle; removed the inventory-cluttering `Give All Weapons` flood button in favor of `Give Balanced Wheel Loadout` + Weapon Browser; and verified visible bodyguards/clones, live 3D FOV, vehicle doors/paint, and Spooner props.
