# x3Vice

A DirectX 12 in-game mod menu and trainer, shipped as a drop-in `dxgi.dll`. Open source, MIT.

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
2. Drag `dxgi.dll` and the `x3viceStuff` folder beside the game's executable.
3. Start the game and press F7. The key is `open_key` in `x3viceStuff/x3viceConfig.ini`, and can
   be changed in System > Settings.

The zip holds everything, including the game-address tables (`rvas.json`, `names.json`).
`Install-x3Vice.cmd` in the zip does the same copy for you; it is untested.

Releases are built by GitHub Actions (`.github/workflows/release.yml`): pushing a branch named
`release/<version>` publishes that version, tagged `v<version>`. The version in `Cargo.toml` must
match.

## Build

Rust 1.88 or newer, on Windows.

```
cargo build --release      # target\release\dxgi.dll
cargo test --release
```

`cargo run --release` opens the menu in a desktop preview window, without a game.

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
- [Chakra Petch](https://github.com/m4rc1e/Chakra-Petch) and
  [Barlow](https://github.com/jpt/barlow), SIL Open Font License. The licences are in
  `assets/fonts`.
