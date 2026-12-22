# x3Vice

**English** | [Türkçe](README.tr.md)

A DirectX 12 in-game mod menu and trainer: one DLL and one folder, dropped into a mods folder.
Open source, MIT.

![The x3Vice main menu and the Handling page](docs/x3vice-menu.png)

## What it is

**One home per option.** Each option sits on exactly one page, and a test fails the build if one
ever appears twice.

- 10 main entries: Player, Appearance, Vehicle, Weapons, Teleport, World, Peds & Squad, Spooner,
  Camera & HUD, System (plus Search).
- Short pages such as Handling, Protection & Security and Area Actions.
- Plain labels: "God Mode", "Grip", "Repair & Wash".

**Its own look.**

- A flat black panel with two cut corners, blue accent edges and a slanted selection bar.
- Chakra Petch for titles and labels, Barlow for rows. Both are embedded in the DLL.
- No rounded corners, gradients, drop shadows or header banners.
- On screens wider than 16:9 the menu keeps its shape and is centred, not stretched.

**Defaults.** Game input passes through while the menu is open; typing in a text field is still
captured. Turn "Block ALL Game Input While Menu Open" on in System > Settings to block it.

## Install

1. Download the zip from [Releases](https://github.com/Alexr03/x3Vice/releases) and unzip it.
2. Drag `x3Vice.dll` and the `x3viceStuff` folder into larp's mods folder,
   `%LOCALAPPDATA%\larp\mods` (make it if it is not there).
3. Start the game and press Page Down (Page Up toggles no-clip). The key is `open_key` in `x3viceStuff/x3viceConfig.ini`, and can
   be changed in System > Settings.

That is the whole install, and updating is the same drag: your settings and saved data are not
in the zip, so they are kept. To remove x3Vice, delete the two.

Without a mod loader, rename `x3Vice.dll` to `dxgi.dll` and put it, with `x3viceStuff`, beside
the program that renders the game.

Releases are built by GitHub Actions (`.github/workflows/release.yml`): pushing a branch named
`release/<version>` publishes that version, tagged `v<version>`. The version in `Cargo.toml` must
match.

## Build

Rust 1.88 or newer, on Windows.

```
cargo build --release      # target\release\dxgi.dll
cargo test --release
```

`scripts/package-release.ps1` builds the release zip into `dist`.

Three test switches help when working on the menu. Each is an environment variable for
`cargo test --release --lib`:

| Variable | Writes |
| --- | --- |
| `X3VICE_SHOTS=<dir>` | a few pages rendered to BMP |
| `X3VICE_TREE=<file>` | the whole menu as text |
| `X3VICE_HIDDEN=<file>` | options that no page shows |

`src/layout.rs` is the menu: a table of pages, each composed from the rows built in
`src/menu.rs`.

## Origin and licence

x3Vice began as a fork of Menyoo DX12 by joeplenty and contains its code up to v3.1.8, the last
version released with source under the MIT licence. Later versions of that project are
closed-source; x3Vice takes nothing from them and is developed independently. It stays open
source.

- MIT, see `LICENSE`. The original copyright notice is kept, as the licence requires.
- `config/rvas.json` and `config/names.json` are the tables from the Menyoo DX12 v3.1.8 release.
- The locations with height 0 in `config/names.json` are from
  [GTA VI Landmarks Data](https://map.gtadb.org) by gtadb.org and contributors, CC BY 4.0, as
  reformatted by [Kerosene](https://github.com/ACDevkit/Kerosene) (MIT). They are community-placed
  and approximate; same-named places have their district added.
- The animations in categories `Scenario: ...` in `config/names.json` are the scenario list of
  [Kerosene](https://github.com/ACDevkit/Kerosene) (MIT).
- `config/nativedb.tsv` is the GTA VI NativeDB from
  [ScriptHook VI](https://github.com/modpapi/scripthook-vi), licensed under
  [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/), reformatted to one line per native.
  `scripts/check-natives.py` checks every native call against it.
- [Chakra Petch](https://github.com/m4rc1e/Chakra-Petch) and
  [Barlow](https://github.com/jpt/barlow), SIL Open Font License. The licences are in
  `assets/fonts`.
