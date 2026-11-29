# Known Issues & Fixes

- **Weapons won't equip in safe zones:** Engine restriction inside certain hubs/neighborhoods. Step outside the zone or use Fun Guns.
- **Invisible bodyguards / clones:** Make sure `meta_ped_outfit_store`, `get_ped_metaped_comp`, `lookup_metaped_outfit`, `pick_random_metaped_outfit`, `apply_metaped_outfit_direct`, and `reset_entity_alpha` are set in your local `rvas.json`.
- **FOV slider doesn't visually zoom:** Set `hooks.cam_update_callsite`, `hooks.cam_update_orig_target`, and `globals.cam_fov_deg` in `rvas.json` so FOV is injected before viewport projection.
- **FPS drop with menu closed:** Keep persistent HUD widgets (`display_clock`, `display_xyzh`, `display_fps`, etc.) OFF in `menyooConfig.ini` for `0.00 ms` closed overhead.
- **No preview cards showing:** Run `scripts/install.ps1` (or copy `assets/Previews/` into `menyooStuff/Previews/`) and turn **Settings → Preview Cards** ON.
- **Default Windows fonts used:** Drop `.ttf`/`.otf` fonts you own into `menyooStuff/Fonts/` — loaded automatically on startup.
- **Vehicles spawning in water / walls:** Move to flat open ground before spawning large vehicles.
- **Trainer actions say "Hook Off":** `config/rvas.example.json` is all `"0x0"` by design. Supply your own local `menyooStuff/rvas.json` and press **`Ctrl + F7`** to reload live.
- **DX12 host crash / black screen:** Ensure `backbuffer` is in `D3D12_RESOURCE_STATE_RENDER_TARGET` when calling `record_present_postfx` and `record_present_overlay`.
