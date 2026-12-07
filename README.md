# x3Vice

A DirectX 12 in-game mod menu and trainer, shipped as a drop-in `dxgi.dll`.

x3Vice is a fork of [Menyoo DX12](https://github.com/joeplenty/menyoo-dx12) by joeplenty. It has
every feature of upstream v3.1.7, with a reorganised menu and its own look. The trainer code is
upstream's and unchanged; this fork changes what you see and where things are.

![The x3Vice main menu and the Handling page](docs/x3vice-menu.png)

## What is different from Menyoo

**One home per option.** Upstream lists the same option on several pages (119 of them), and some
look-alikes run different code. Here each option sits on exactly one page, and a test fails the
build if one ever appears twice.

- 10 main entries instead of 15: Player, Appearance, Vehicle, Weapons, Teleport, World,
  Peds & Squad, Spooner, Camera & HUD, System (plus Search).
- The 60 to 70 row pages are split into short ones such as Handling, Protection & Security and
  Area Actions.
- Where two options did the same job, one is kept. The hidden ones are listed by
  `X3VICE_HIDDEN` (see below).
- Plain labels: "God Mode", "Grip", "Repair & Wash".

**Its own look.**

- A flat black panel with two cut corners, blue accent edges and a slanted selection bar.
- Chakra Petch for titles and labels, Barlow for rows. Both are embedded in the DLL.
- No rounded corners, gradients, drop shadows or header banners.
- On screens wider than 16:9 the menu keeps its shape and is centred, not stretched.

**Defaults.** Game input passes through while the menu is open; typing in a text field is still
captured. Turn "Block ALL Game Input While Menu Open" on in System > Settings for the old
behaviour.

## Install

1. Build `dxgi.dll` (below).
2. Put it beside the game's executable, with a folder named `x3viceStuff` next to it.
3. Put `rvas.json` and `names.json` in `x3viceStuff`. These are the game-address tables. They
   are not in this repository: take them from the `menyooStuff` folder of upstream's
   [Release zip](https://github.com/joeplenty/menyoo-dx12/releases) for the same version
   (v3.1.7). Without them the menu opens with the trainer pages missing.
4. Start the game and press F7. The key is `open_key` in `x3viceStuff/x3viceConfig.ini`, and can
   be changed in System > Settings.

Coming from Menyoo: copy the contents of `menyooStuff` into `x3viceStuff` to keep your saved
outfits, vehicles, maps and scripts. To keep your settings, copy `menyooConfig.ini` in as
`x3viceConfig.ini`; delete its `[colours]` and `[fonts]` sections to get the x3Vice look.

`Install-x3Vice.cmd` and `scripts/install.ps1` are upstream's installer with the names changed.
They have not been tested in this fork.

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
| `X3VICE_HIDDEN=<file>` | upstream options that no page shows |

## How the fork is built

- `src/layout.rs` is the menu: a table of pages, each composed from upstream's rows. Upstream's
  row builder in `src/menu.rs` is untouched, so its updates apply cleanly.
- `scripts/rename-to-x3vice.py` renames Menyoo to x3Vice across upstream's source.
- `main` is upstream, then one commit made by that script, then this fork's commits.

To take an upstream update: branch from upstream's `main`, run the rename script, commit, and
cherry-pick this fork's commits on top. Then run the tests with `X3VICE_HIDDEN` set; any new
option in that list needs a page in `src/layout.rs`.

## Credits and licence

- [Menyoo DX12](https://github.com/joeplenty/menyoo-dx12) by joeplenty, MIT. See `LICENSE`.
  `CHANGELOG.md` and `docs/` are upstream's and describe upstream.
- The original Menyoo trainer by MAFINS, which upstream recreates.
- [Chakra Petch](https://github.com/m4rc1e/Chakra-Petch) and
  [Barlow](https://github.com/jpt/barlow), SIL Open Font License. The licences are in
  `assets/fonts`.
