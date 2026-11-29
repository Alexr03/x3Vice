# Known Issues & Fixes

- **Menu doesn't open in-game:**
  - Make sure `dxgi.dll` is in the **exact same folder as the Windows `.exe`** that renders DirectX 12 (if using an emulator/runner, install into the **runner `.exe` folder**, NOT the game files folder!).
  - Check `menyooStuff\menyoo_proxy.log` right after launching — if that file wasn't created, `dxgi.dll` is in the wrong folder.
  - To change the hotkey in `menyooStuff\menyooConfig.ini`, set `open_key = F10` (or `open_key = 121`).
  - Set `MENYOO_DX12=0` to disable temporarily without deleting `dxgi.dll`.
- **Anti-cheat / online games:** Do **not** drop `dxgi.dll` into multiplayer/anti-cheat games — offline single-player only.
- **Trainer cheats say "Hook Off":** `rvas.example.json` is all `"0x0"` by design. Put your local `rvas.json` inside `<game-folder>\menyooStuff\` and press **`Ctrl + F7`** to reload live.
- **Weapons won't equip in safe zones:** Engine restriction inside certain hubs/neighborhoods. Step outside the zone or use Fun Guns.
- **Invisible bodyguards / clones:** Set `meta_ped_outfit_store`, `get_ped_metaped_comp`, `lookup_metaped_outfit`, `pick_random_metaped_outfit`, `apply_metaped_outfit_direct`, and `reset_entity_alpha` in your local `rvas.json`.
- **FOV slider doesn't visually zoom:** Set `hooks.cam_update_callsite`, `hooks.cam_update_orig_target`, and `globals.cam_fov_deg` in `rvas.json`.
- **FPS drop with menu closed:** Keep persistent HUD widgets (`display_clock`, `display_xyzh`, `display_fps`, etc.) OFF in `menyooConfig.ini` for `0.00 ms` closed overhead.
- **No preview cards showing:** Re-run `Install-Menyoo.cmd` (copies `assets/Previews/` to `menyooStuff/Previews/`) and turn **Settings → Preview Cards** ON.
- **Default Windows fonts used:** Drop `.ttf`/`.otf` fonts you own into `menyooStuff/Fonts/`.
- **Vehicles spawning in water / walls:** Move to flat open ground before spawning large vehicles.
