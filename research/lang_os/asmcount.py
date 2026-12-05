#!/usr/bin/env python3
"""Count instructions in an objdump listing between two addresses (inclusive) by class."""
import sys, re, collections
f, a, b = sys.argv[1], int(sys.argv[2], 16), int(sys.argv[3], 16)
c = collections.Counter()
for line in open(f):
    m = re.match(r"\s+([0-9a-f]+):\s+(\S+)(.*)", line)
    if not m: continue
    addr = int(m.group(1), 16)
    if not (a <= addr <= b): continue
    op, rest = m.group(2), m.group(3)
    c["total"] += 1
    if op.startswith("v"): c["simd"] += 1
    if "(" in rest and op.startswith("v") and not op.startswith("vmov"): c["simd_mem_operand"] += 1
    if op.startswith("vmov") and re.search(r",\s*[-0-9a-fx]*\(", rest): c["simd_store"] += 1
    if op.startswith("vmov") and re.search(r"^\s*[-0-9a-fx]*\(", rest): c["simd_load"] += 1
    if op.startswith("j"): c["branch"] += 1
print(f, hex(a), hex(b), dict(c))
