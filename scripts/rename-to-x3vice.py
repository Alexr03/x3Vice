"""Rename menyoo -> x3Vice across upstream's tracked text files.

Run from the repo root on a clean checkout of an upstream commit, commit the result, then
cherry-pick our own commits on top. See the x3vice entry in the workspace CLAUDE.md.

Shown text gets the brand spelling (x3Vice); code names get the casing Rust expects
(x3vice_dx12, X3ViceState, X3VICE_DX12_DIR).
"""
import re, subprocess

SELF = 'scripts/rename-to-x3vice.py'
KEEP_FILES = {'LICENSE', 'CHANGELOG.md', SELF}    # upstream's licence and history stay as written
KEEP_DIRS = ('docs/',)
# upstream's own names: the project we forked from and the original trainer it credits
PROTECT = ['joeplenty/menyoo-dx12', 'MenyooSP']
ID = r'[A-Za-z0-9_]'
# number plates are upper case
PLATES = [
    ('b"x3Vice\\0\\0"', 'b"X3VICE\\0\\0"'),
    ('last_vehicle_plate_diag().0, "x3Vice"', 'last_vehicle_plate_diag().0, "X3VICE"'),
    ('veh_plate_text: "x3Vice"', 'veh_plate_text: "X3VICE"'),
]


def rename(t):
    for i, p in enumerate(PROTECT):
        t = t.replace(p, f'\x01{i}\x01')
    # part of a longer identifier -> code casing; standing alone -> brand spelling
    t = re.sub(rf'(?<={ID})MENYOO|MENYOO(?={ID})', 'X3VICE', t)
    t = re.sub(rf'(?<={ID})Menyoo|Menyoo(?={ID})', 'X3Vice', t)
    t = t.replace('MENYOO', 'x3Vice').replace('Menyoo', 'x3Vice').replace('menyoo', 'x3vice')
    for i, p in enumerate(PROTECT):
        t = t.replace(f'\x01{i}\x01', p)
    for old, new in PLATES:
        t = t.replace(old, new)
    return t


files = [f for f in subprocess.run(['git', 'ls-files'], capture_output=True, text=True,
                                   check=True).stdout.split('\n')
         if f and f not in KEEP_FILES and not f.startswith(KEEP_DIRS)]
changed = 0
for f in files:
    raw = open(f, 'rb').read()
    if b'\0' in raw:
        continue
    try:
        s = raw.decode('utf-8')
    except UnicodeDecodeError:
        print('skip (not utf-8):', f)
        continue
    t = rename(s)
    if t != s:
        open(f, 'wb').write(t.encode('utf-8'))
        changed += 1
print('files changed:', changed)

subprocess.run(['git', 'mv', 'crates/menyoo-plugin-sdk', 'crates/x3vice-plugin-sdk'], check=True)
for f in files:
    if 'menyoo-plugin-sdk' in f:
        continue
    n = rename(f)
    if n != f:
        subprocess.run(['git', 'mv', f, n], check=True)
        print('moved', f, '->', n)
