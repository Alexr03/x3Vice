# Known Issues, Troubleshooting & Host Integration Guide

This document collects real-world issues, engine quirks, and host-integration gotchas verified across live DirectX 12 testing so users and integrators can get every feature working cleanly on the first try.

---

## 1. Known Issues & Expected Engine Behavior

### 1.1 Safe-Zone / Story-Area Weapon Restrictions
- **Symptom:** Weapons granted via *Give All Weapons* or *Balanced Loadout* are added to inventory (`WEAPONS_GIVEN` increments), but the game immediately holsters or blocks equipping them while standing inside certain story safe houses or restricted neighborhoods (often accompanied by an in-game prompt such as *"You can't equip a weapon while in your neighborhood"*).
- **Cause:** Engine-level gameplay zone rules override ped weapon-equip requests inside restricted hubs.
- **Workaround:** Walk or teleport a short distance outside the safe zone, or use camera-ray *Fun Guns* / *Explosions* which do not require a restricted weapon slot.

### 1.2 Spawned Bodyguards or Player Clones Appearing Invisible
- **Symptom:** Newly spawned bodyguards or clones exist in the ped pool (and can even fire weapons) but render invisibly when using an incomplete `rvas.json`.
- **Cause:** Titles using a layered `MetaPed` outfit system leave freshly instantiated peds with `0` active outfit layers unless a `MetaPed` outfit is applied and entity alpha is reset after adding the ped to the world.
- **Solution (built-in since Schema v12.0+):** Populate these optional keys in your local `menyooStuff/rvas.json`:
  - `meta_ped_outfit_store`
  - `get_ped_metaped_comp`
  - `lookup_metaped_outfit` / `pick_random_metaped_outfit`
  - `stream_and_apply_metaped_outfit` / `apply_metaped_outfit_direct`
  - `reset_entity_alpha`
  
  When configured, Menyoo automatically resolves a valid humanoid ped (skipping wildlife/animals), applies a live `MetaPed` outfit, resets alpha to `255`, spawns bodyguards directly in front of the active camera view (`+3.0m` R/L flanks), and issues a guard task so they remain visibly on screen until you move more than `6.5m` away.

### 1.3 Live Camera Vertical FOV Slider Not Visibly Zooming
- **Symptom:** Adjusting *Camera Vertical FOV* updates the readback value in memory, yet the rendered 3D perspective does not zoom out or in.
- **Cause:** Writing `cam_fov_deg` during the main simulation tick (`main_tick_callsite`) gets overwritten later in the same frame by the engine's camera manager before the viewport perspective projection matrix is built.
- **Solution (built-in since Schema v12.0+):** Populate the optional post-camera-update hook keys in your local `menyooStuff/rvas.json`:
  - `hooks.cam_update_callsite`
  - `hooks.cam_update_orig_target`
  - `globals.cam_fov_deg`
  
  Menyoo installs a self-validating 5-byte `CALL rel32` trampoline right after camera directors finish updating and immediately before viewport perspective calculation, lock-freely injecting your chosen FOV (`35°–115°`) and cleanly restoring default gameplay FOV when reset to `0`.

### 1.4 Closed-Menu Performance & Persistent HUD Widgets
- **Symptom:** Slight frame-time increase even when the main Menyoo menu is closed.
- **Cause:** Leaving persistent HUD widgets enabled (`display_clock = true`, `display_xyzh = true`, `display_fps = true`, `display_compass = true`, `display_telemetry_bar = true`, `display_letterbox = true`) keeps `has_overlay_to_draw()` returning `true`, which composites the fullscreen 1080p overlay texture every frame.
- **Solution:** For **`0.00 ms` closed-menu GPU overhead**, leave persistent HUD overlays disabled in `menyooStuff/menyooConfig.ini` (the default) when benchmarking or playing normally; `has_overlay_to_draw()` then executes a single ~0.5 ns relaxed atomic load and skips all DX12 overlay work.

### 1.5 Floating 320×180 Studio Preview Cards Not Showing
- **Symptom:** Hovering over vehicles, weapons, peds, props, or weathers shows the menu list without a floating thumbnail card on the right.
- **Cause:** Either *Visual Preview Cards* is disabled in *Settings*, or `menyooStuff/Previews/` is missing the category PNGs.
- **Solution:**
  1. Run `scripts/install.ps1` (which automatically stages the included 32 original studio `320×180` PNGs from `assets/Previews/` into `menyooStuff/Previews/`), **or** copy `assets/Previews/*` into your runtime `menyooStuff/Previews/` folder.
  2. Toggle **Settings → Preview Cards** ON.

### 1.6 Authentic Fonts (`Pricedown`, `Chalet`, `HouseScript`) Falling Back to System Fonts
- **Symptom:** Title banners or option rows use standard Windows fallback fonts (`Impact` / `Segoe UI` / `Arial`).
- **Cause:** Menyoo DX12 ships zero proprietary font files.
- **Solution:** Drop any `.ttf` or `.otf` font files you own into `menyooStuff/Fonts/`. `render::register_private_fonts()` loads them privately per-process at startup (`FR_PRIVATE`, no Windows registry or system install required) and automatically prefers them ahead of stock fallbacks.

### 1.7 Spawning Vehicles Near Water / Tight Indoor Spaces
- **Symptom:** A freshly spawned vehicle drops partially into water or collides with porch beams/walls.
- **Cause:** Vehicles spawn a short distance ahead of the player ped; spawning next to a dock or inside an interior places the chassis over water or geometry.
- **Workaround:** Step onto open road or flat ground before spawning large trucks/aircraft, or enable **Keep Previous Spawned Cars** / **Warp Into Vehicle** as needed.

### 1.8 `rvas.json` Missing or Partially Filled
- **Symptom:** Menu UI, themes, Vision Hax Post-FX, HUD, and audio work, but live world/trainer actions show *"Hook Off"* or skip specific sub-features.
- **Cause:** `menyoo-dx12` intentionally contains **zero hardcoded target binary offsets**. `config/rvas.example.json` ships with all `210` entries set to `"0x0"`.
- **Solution:** Provide your own locally resolved `menyooStuff/rvas.json` (kept strictly outside git via `.gitignore`). Any key left at `"0x0"` is safely skipped without crashing. Edit `rvas.json` while running and press **`Ctrl + F7`** to hot-reload without restarting.

---

## 2. Recently Resolved Issues (Fixed in Schema v12.0+)

| Issue | Root Cause | Fix Applied |
| :--- | :--- | :--- |
| **Invisible MetaPed Bodyguards & Clones** | Newly created peds had no `MetaPed` outfit layer and alpha was not reset | Added `apply_metaped_outfit_for_ped()`, `fn_reset_entity_alpha`, humanoid-first ped sorting, camera-aligned spawn & `fn_task_guard_pos` |
| **Camera FOV Not Visually Changing** | Main-tick write clobbered before `grcViewport::Perspective` | Added optional `cam_update_callsite` 5-byte trampoline injecting FOV lock-freely right before projection |
| **Vehicle Doors Staying Closed** | Swapped `(openInstantly, bLoose)` argument order (`(0, 1)` left angle clamped to `0.0`) | Fixed to `(1, 0)` + `fn_veh_set_door_control` latch/physics wake-up |
| **Custom Paint Reset by Max Upgrade** | `apply_max_upgrade_vehicle` overwrote custom primary color | Cached `LAST_VEH_CUSTOM_RGB` and re-applied native primary RGB + shader RGB after mod bits |
| **Bank vs Pocket Cash Collision** | Both currency leaves shared a SwissTable slot hash | Disambiguated leaf selection using live `inv_get_currency_balance` readback |
| **Spooner Selecting Invisible / Existing Props** | Pool scan grabbed index `0` without checking drawables or excluding pre-existing props | Required `draw_handler != 0`, sorted solid human-scale props (`0.65m–4.5m`) first, and excluded pre-existing pool pointers before attach |
| **Slow Weapon Hand-Equip on Give All** | Hand-equip waited until all ~95 queued weapons finished | Scheduled immediate hand-equip on batch 1 |
| **Toasts Remaining After Turning Notifications Off** | `ToggleShowNotifications` flipped config without clearing active toast queue | Immediately clears active `toasts` and syncs overlay bridge |
| **Screenshot Capture Skipped When Menu Hidden** | `has_overlay_to_draw()` returned `false` while PNG readback was pending | Included `composited_png_pending()` in fast-path and added `step_composited_snapshot_only()` |

---

## 3. DirectX 12 Host Integrator Checklist

When embedding `menyoo-dx12` into a DX12 swapchain host or compatibility layer:

1. **Present Counter:** Call `menyoo_dx12::note_present_frame()` once per swapchain `Present` (even when the menu is closed) so live FPS and frame counters stay accurate.
2. **Vision Hax Post-FX (Before Overlay):** While the backbuffer is in `D3D12_RESOURCE_STATE_RENDER_TARGET`, call `menyoo_dx12::record_present_postfx(&device, &list, &backbuffer, format)`. When no Vision Hax filter is active, this returns `false` immediately with zero GPU work.
3. **Menu & HUD Overlay:** Guard with `if menyoo_dx12::has_overlay_to_draw()` and call `menyoo_dx12::record_present_overlay(&device, &list, &backbuffer, format, (w, h))` while the backbuffer is in `D3D12_RESOURCE_STATE_RENDER_TARGET`.
4. **Mouse Wheel Scrolling:** Forward `WM_MOUSEWHEEL` deltas (`GET_WHEEL_DELTA_WPARAM(wparam)`) from the host `WndProc` into `menyoo_dx12::notify_mouse_wheel(delta)`.
5. **Input Suppression:** Poll `menyoo_dx12::should_suppress_game_controls()` so keyboard/gamepad navigation inside Menyoo does not also trigger character movement or weapon firing.
6. **Build Tools on Windows:** Requires **Rust `1.88+`** and Visual Studio Build Tools (**Desktop development with C++** MSVC linker). Run `cargo test` (`7/7` tests) to verify your toolchain before building your host.
