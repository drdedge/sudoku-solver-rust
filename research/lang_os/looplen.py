#!/usr/bin/env python3
"""Find the first backward conditional branch in a listing whose body contains a popcount
(vpopcnt*/vpshufb): report the loop's instruction count and opcode highlights."""
import sys, re, collections
for f in sys.argv[1:]:
    ins = []
    for line in open(f):
        m = re.match(r"\s+([0-9a-f]+):\s+(\S+)\s*(.*)", line)
        if m: ins.append((int(m.group(1), 16), m.group(2), m.group(3)))
    for i, (a, op, rest) in enumerate(ins):
        m = re.match(r"([0-9a-f]+)", rest)
        if op.startswith("j") and op != "jmp" and m and int(m.group(1), 16) < a and int(m.group(1), 16) >= ins[0][0]:
            t = int(m.group(1), 16); body = [x for x in ins if t <= x[0] <= a]
            c = collections.Counter(x[1] for x in body)
            tern = sum(v for k, v in c.items() if k.startswith("vpternlog"))
            logic = sum(v for k, v in c.items() if k in ("vpand", "vpor", "vpxor", "vpandn", "vpandq", "vporq", "vpxorq", "vpandnq", "vpandd", "vpord", "vpandnd", "vpxord"))
            shuf = sum(v for k, v in c.items() if k.startswith(("vpshuf", "vperm", "vextract", "vinsert", "vpbroadcast", "vbroadcast")))
            pop = sum(v for k, v in c.items() if k.startswith("vpopcnt"))
            stores = sum(1 for x in body if x[1].startswith("vmov") and re.search(r",\s*[-0-9a-fx]*\(", x[2]))
            print(f"{f}: loop {t:x}..{a:x} = {len(body)} instructions; vpternlog {tern}, 2-input logic {logic}, shuffle/permute/extract/insert/broadcast {shuf}, vpopcnt {pop}, vector stores {stores}, total in function {len(ins)}")
            break
