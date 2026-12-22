x3Vice - Language Packs Folder (x3viceStuff\languages\)
============================================================

HOW TO SWITCH LANGUAGES:
- Open x3Vice in-game (F7 or RB/R1 + D-Pad Left).
- Go to Settings -> Menu Language and press Left/Right to cycle live between
  English (built-in, 0.00 ms bypass) and any *.json pack installed in this folder.
- Your choice is saved automatically in x3viceStuff\x3viceConfig.ini (`[ui] language`).
- Press Ctrl + F7 at any time to hot-reload edited or newly added language packs.

INCLUDED STARTER PACKS:
- pt-BR.json  -> Português (BR)
- fr-FR.json  -> Français
- es-ES.json  -> Español
- tr-TR.json  -> Türkçe

HOW TO CREATE YOUR OWN LANGUAGE PACK:
1. Copy any *.json file in this folder (for example, es-ES.json) to `<code>.json`
   such as `de-DE.json` or `it-IT.json`.
2. Edit `"code"`, `"name"`, and any key/value entries under `"strings"` using UTF-8.
3. Missing keys automatically fall back to English — partial translations work cleanly.
