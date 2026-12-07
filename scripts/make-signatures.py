#!/usr/bin/env python3
"""Turn config/rvas.json into config/signatures.txt: a byte signature for every address.

    python scripts/make-signatures.py <path to the game executable the table was made for>

rvas.json holds fixed addresses for one build. A signature finds the same place by the bytes
around it, with everything that moves between builds (4-byte displacements, jump targets and
immediates) wildcarded, so x3Vice can locate it again in another build. Needs capstone and numpy.

One line per key: key, kind, o, e, pattern.
  at     the address is where the pattern matches, plus o
  rel    the pattern holds a 4-byte relative displacement at o; the address is match + e + it
  const  not an address (a struct offset, a count, a hash): keep the table's value on any build
  lost   an address no unique signature was found for: unknown on any other build
"""
import bisect
import json
import re
import struct
import sys
from pathlib import Path

import numpy as np
from capstone import CS_ARCH_X86, CS_MODE_64, Cs

ROOT = Path(__file__).resolve().parent.parent
exe = Path(sys.argv[1]).read_bytes()
u16 = lambda b, o: struct.unpack_from("<H", b, o)[0]
u32 = lambda b, o: struct.unpack_from("<I", b, o)[0]

nt = u32(exe, 0x3C)
opt = nt + 24
timestamp, size_of_image, headers = u32(exe, nt + 8), u32(exe, opt + 56), u32(exe, opt + 60)
img = bytearray(size_of_image)  # laid out as the loader maps it: img[rva]
img[:headers] = exe[:headers]
exec_ranges, data_ranges = [], []
for s in range(u16(exe, nt + 6)):
    h = opt + u16(exe, nt + 20) + s * 40
    vsize, va, raw_len, raw, flags = (u32(exe, h + o) for o in (8, 12, 16, 20, 36))
    n = min(raw_len, len(exe) - raw, size_of_image - va)
    img[va:va + n] = exe[raw:raw + n]
    (exec_ranges if flags & 0x20000000 else data_ranges).append((va, va + max(vsize, n)))
img = bytes(img)
code = [(lo, img[lo:hi]) for lo, hi in exec_ranges]
in_ranges = lambda v, ranges: any(lo <= v < hi for lo, hi in ranges)

pdata, pdata_size = u32(img, opt + 136), u32(img, opt + 140)
funcs = sorted(struct.unpack_from("<II", img, pdata + i * 12) for i in range(pdata_size // 12))
func_begins = [f[0] for f in funcs]

md = Cs(CS_ARCH_X86, CS_MODE_64)
md.detail = True


def function_of(rva):
    i = bisect.bisect_right(func_begins, rva) - 1
    return funcs[i] if i >= 0 and funcs[i][0] <= rva < funcs[i][1] else None


def masked(insn):
    """The instruction's bytes, with None for what moves between builds: every 4-byte
    displacement (a struct offset or a RIP-relative address), every branch target, and small
    4-byte immediates (sizes and offsets). 8-byte immediates and large 4-byte ones are hashes
    and stay: they are what tells one native's code from the next."""
    out = list(insn.bytes)
    if insn.disp_offset and insn.disp_size >= 4:
        out[insn.disp_offset:insn.disp_offset + insn.disp_size] = [None] * insn.disp_size
    if insn.imm_offset and insn.imm_size == 4:
        branch = insn.mnemonic.startswith(("j", "call", "loop", "xbegin"))
        value = struct.unpack_from("<I", insn.bytes, insn.imm_offset)[0]
        if branch or value < 0x01000000 or value >= 0xFF000000:
            out[insn.imm_offset:insn.imm_offset + 4] = [None] * 4
    return out


def count(pattern):
    """How many places in the code match, stopping at two."""
    # The first byte is consumed and the rest looked ahead at, so overlapping matches count too.
    unit = [b"." if b is None else re.escape(bytes([b])) for b in pattern]
    rx = re.compile(unit[0] + b"(?=" + b"".join(unit[1:]) + b")", re.S)
    n = 0
    for _, blob in code:
        for _ in rx.finditer(blob):
            n += 1
            if n > 1:
                return n
    return n


def unique_from(insns, first_len=14, tries=10):
    """The shortest run of whole instructions from insns[0] that matches in one place only."""
    pattern = []
    for insn in insns:
        pattern += masked(insn)
        fixed = sum(b is not None for b in pattern)
        # The scanner indexes a pattern by a run of four fixed bytes: it must have one.
        run4 = any(all(b is not None for b in pattern[i:i + 4]) for i in range(len(pattern) - 3))
        if len(pattern) < first_len or fixed < 8 or not run4 or pattern[0] is None:
            continue
        if count(pattern) == 1:
            return pattern
        tries -= 1
        if tries == 0 or len(pattern) > 160:
            break
    return None


def text(pattern):
    return " ".join("??" if b is None else f"{b:02X}" for b in pattern)


def sig_at(rva):
    f = function_of(rva)
    end = min(rva + 220, f[1] if f else rva + 220)
    pattern = unique_from(list(md.disasm(img[rva:end], rva)))
    return ("at", 0, 0, text(pattern)) if pattern else None


def find_xrefs(wanted):
    """rva -> [(position of a rel32 that resolves to it, bytes between the rel32 and the end
    of its instruction)]. A raw byte search; each hit is checked by disassembly later."""
    want = np.array(sorted(wanted), dtype=np.int64)
    found = {w: [] for w in wanted}
    for lo, blob in code:
        b = np.frombuffer(blob, dtype=np.uint8)
        for start in range(0, len(b) - 8, 1 << 23):
            c = b[start:start + (1 << 23) + 3].astype(np.uint32)
            rel = (c[:-3] | c[1:-2] << 8 | c[2:-1] << 16 | c[3:] << 24).view(np.int32).astype(np.int64)
            base = lo + start + np.arange(len(rel), dtype=np.int64) + 4 + rel
            for tail in (0, 1, 2, 4):
                hits = np.nonzero(np.isin(base + tail, want))[0]
                for i in hits:
                    refs = found[int(base[i]) + tail]
                    if len(refs) < 60:
                        refs.append((lo + start + int(i), tail))
    return found


def sig_rel(target, refs):
    for pos, tail in refs:
        f = function_of(pos)
        if not f or pos - f[0] > 0x8000:
            continue
        insns = list(md.disasm(img[f[0]:min(f[1], pos + 96)], f[0]))
        j = next((k for k, i in enumerate(insns) if i.address <= pos < i.address + i.size), None)
        if j is None:
            continue
        insn, at = insns[j], pos - insns[j].address
        is_rel = (insn.disp_size == 4 and insn.disp_offset == at and "rip" in insn.op_str) or (
            insn.imm_size == 4 and insn.imm_offset == at and insn.mnemonic in ("call", "jmp"))
        if not is_rel or insn.address + insn.size != pos + 4 + tail:
            continue
        for back in (2, 4, 0, 6, 1, 3):
            first = max(0, j - back)
            if len(insns) - first < 2:
                continue
            pattern = unique_from(insns[first:], tries=8)
            start = insns[first].address
            if pattern and len(pattern) >= pos + 4 + tail - start:
                return ("rel", pos - start, pos + 4 + tail - start, text(pattern))
    return None


rvas = json.loads((ROOT / "config" / "rvas.json").read_text(encoding="utf-8"))
keys = [(sec, k, int(v, 16)) for sec in ("functions", "hooks", "globals", "offsets")
        for k, v in rvas.get(sec, {}).items() if isinstance(v, str)]
out, need_rel = {}, {}
for n, (sec, key, value) in enumerate(keys):
    if sec == "offsets" or value == 0:
        out[key] = ("const", 0, 0, "")
    elif in_ranges(value, exec_ranges) and sec != "globals":
        out[key] = sig_at(value)
        if out[key] is None:
            need_rel[key] = value
    elif in_ranges(value, data_ranges):
        need_rel[key] = value
    else:
        out[key] = ("const", 0, 0, "")  # too small or too large to be an address
    if n % 100 == 0:
        print(f"{n}/{len(keys)}", file=sys.stderr, flush=True)

print(f"{len(need_rel)} keys need a reference in code", file=sys.stderr, flush=True)
xrefs = find_xrefs(set(need_rel.values()))
for key, value in need_rel.items():
    out[key] = sig_rel(value, xrefs[value]) or ("lost", 0, 0, "")

lines = [f"#build {timestamp:08x} {size_of_image:08x}"]
lines += [f"{key}\t{kind}\t{o}\t{e}\t{pattern}" for key, (kind, o, e, pattern) in out.items()]
(ROOT / "config" / "signatures.txt").write_text("\n".join(lines) + "\n", encoding="ascii", newline="\n")
tally = {}
for kind, *_ in out.values():
    tally[kind] = tally.get(kind, 0) + 1
print(tally)
