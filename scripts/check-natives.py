#!/usr/bin/env python3
"""Check every native call in src/hook.rs against the native database.

    python scripts/check-natives.py                       # check
    python scripts/check-natives.py --import <natives.json>   # rebuild config/nativedb.tsv first

A native reads a fixed number of 8-byte argument cells. Passing more or fewer is how a call
crashes the game, so this counts the cells each natives::call passes (a handle or a vector is
two) and compares with what the database says the handler reads.

config/nativedb.tsv is the GTA VI NativeDB from ScriptHook VI
(https://github.com/modpapi/scripthook-vi), CC BY 4.0, reformatted to one line per native.
--import takes that project's nativedb/db/<build>/natives.json.
"""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DB = ROOT / "config" / "nativedb.tsv"

if "--import" in sys.argv:
    src = json.load(open(sys.argv[sys.argv.index("--import") + 1], encoding="utf-8"))
    out = ["# GTA VI NativeDB from ScriptHook VI (https://github.com/modpapi/scripthook-vi), CC BY 4.0. "
           "Reformatted: one line per native.",
           "# hash\tname\targument cells\tcells per parameter\tparameter types\treturn type\tconfidence\tseen in game"]
    rows = []
    for ns, items in src.items():
        for h, e in items.items():
            vi = e.get("vi", {})
            rows.append((int(h, 16), f"{ns}::{e['name']}", vi.get("argc", ""),
                         ",".join(map(str, vi.get("cells") or [])), ",".join(p["type"] for p in e.get("params", [])),
                         e.get("return_type", ""), vi.get("confidence", ""), "yes" if vi.get("confirmed_in_game") else ""))
    out += [f"0x{h:016X}\t" + "\t".join(map(str, rest)) for h, *rest in sorted(rows)]
    DB.write_text("\n".join(out) + "\n", encoding="utf-8", newline="\n")
    print(f"wrote {len(rows)} natives to {DB}")

db = {}
for line in DB.read_text(encoding="utf-8").splitlines():
    f = line.split("\t")
    if not line.startswith("#") and len(f) >= 8:
        db[int(f[0], 16)] = f
routes = {}
for line in (ROOT / "config" / "natives.txt").read_text(encoding="utf-8").splitlines():
    f = line.split("\t")
    if not line.startswith("#") and len(f) >= 2:
        routes[f[0]] = int(f[1], 16)

CELLS = {"I": 1, "F": 1, "B": 1, "P": 1, "H": 2, "V": 2}
problems, checked, unknown = [], 0, 0
text, lines = "", []


def key_of(var, line):
    """The route key behind a variable holding a native's hash, looking up to 80 lines back."""
    for _ in range(3):
        for back in range(line - 1, max(0, line - 80), -1):
            src_line = lines[back - 1]
            m = re.search(r'prefer\(\s*"([a-z0-9_]+)"', src_line)
            if m and re.search(rf"\b{var}\b", src_line):
                return m.group(1)
            hop = re.search(rf"Some\({var}\)\s*=\s*(\w+)", src_line)
            if hop and hop.group(1) != var:
                var, line = hop.group(1), back
                break
        else:
            return None
    return None


for name in ("src/hook.rs", "src/hook/extras.rs", "src/hook/esp.rs", "src/hook/script_spawn.rs",
             "src/hook/script_calls.rs", "src/hook/animal.rs", "src/hook/trips.rs", "src/hook/street.rs",
             "src/hook/rides.rs", "src/hook/cast.rs", "src/hook/groom.rs", "src/hook/roulette.rs"):
    text = (ROOT / name).read_text(encoding="utf-8")
    lines = text.split("\n")
    for m in re.finditer(r"natives::call\(", text):
        a = text.find("&[", m.end())
        end, depth = a + 1, 0
        while True:
            end += 1
            if text[end] == "[":
                depth += 1
            elif text[end] == "]":
                if depth == 0:
                    break
                depth -= 1
        line = text.count("\n", 0, m.start()) + 1
        first = text[m.end():a].split(",")[0].strip()
        lit = re.match(r"0x[0-9A-Fa-f_]+", first)
        if lit:
            h = int(lit.group(0).replace("_", ""), 16)
        else:
            key = key_of(first, line)
            if key not in routes:
                unknown += 1  # a helper that takes the hash as a parameter, or a key with no route
                continue
            h = routes[key]
        got = sum(CELLS[k] for k in re.findall(r"Arg::([IFBHVP])\(", text[a:end]))
        checked += 1
        if h not in db:
            problems.append(f"{name}:{line}: {h:#018x} is not a native of this build")
        elif db[h][2] and got != int(db[h][2]):
            problems.append(f"{name}:{line}: {db[h][1]} is passed {got} cells; it reads {db[h][2]} "
                            f"({db[h][4]}; cells {db[h][3]}; {db[h][6]})")
for key, h in routes.items():
    if h not in db:
        problems.append(f"config/natives.txt: {key} routes to {h:#018x}, not a native of this build")

print(f"{checked} native calls checked, {unknown} not traced to a native, {len(problems)} problems")
print("\n".join(problems))
sys.exit(1 if problems else 0)
