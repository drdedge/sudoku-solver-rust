#!/usr/bin/env python3
"""Tabulate ir_matrix output: Ir/puzzle per solver, ratio to tdoku_port; plus Bcm (simulated mispredicts)."""
import sys, re, collections
rows = collections.OrderedDict()
for l in open(sys.argv[1]):
    m = re.match(r"(\S+) (\S+) limit(\d) n=(\d+) Ir=(-?\d+) Bc=(-?\d+) Bcm=(-?\d+)", l)
    if not m: continue
    s, d, lim, n, ir, bc, bcm = m.groups()
    rows.setdefault((d, lim, int(n)), {})[s] = (int(ir) / int(n), int(bcm) / int(n))
solvers = ["tdoku_port", "tdoku_clang_fs", "tdoku_gcc_fs", "tdoku_clang", "tdoku_gcc"]
print("| dataset (n) | mode | " + " | ".join(solvers) + " | clang_fs/port | gcc_fs/port | Bcm/puzzle port / clang_fs / gcc_fs |")
print("|---|---|" + "---:|" * (len(solvers) + 3))
for (d, lim, n), v in rows.items():
    if "tdoku_port" not in v: continue
    p = v["tdoku_port"][0]
    cells = [f"{v[s][0]:.0f}" if s in v else "-" for s in solvers]
    r = lambda s: f"{v[s][0]/p:.3f}" if s in v else "-"
    b = " / ".join(f"{v[s][1]:.1f}" if s in v else "-" for s in solvers[:3])
    print(f"| {d} ({n}) | limit {lim} | " + " | ".join(cells) + f" | {r('tdoku_clang_fs')} | {r('tdoku_gcc_fs')} | {b} |")
