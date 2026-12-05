#!/usr/bin/env python3
"""Markdown tables from the locked harness runs: out/<tag>.<dataset>.jsonl.
Usage: tabulate.py <tag> [<tag> ...]   (median µs/puzzle, ratio to tdoku_port of the same run)"""
import sys, json, glob, os
here = os.path.dirname(os.path.abspath(__file__))
for tag in sys.argv[1:]:
    rows = {}
    solvers = []
    for f in sorted(glob.glob(f"{here}/out/{tag}.*.jsonl")):
        for line in open(f):
            line = line.strip()
            if not line.startswith("{"):
                continue
            j = json.loads(line)
            if "median_us" not in j:
                continue
            key = (j["dataset"], j["limit"], j["n"])
            rows.setdefault(key, {})[j["solver"]] = j
            if j["solver"] not in solvers:
                solvers.append(j["solver"])
    if not rows:
        continue
    print(f"\nSeries `{tag}` (median µs/puzzle; in brackets the ratio to tdoku_port in the same invocation; * = status not ok)\n")
    print("| dataset | limit | n | " + " | ".join(solvers) + " |")
    print("|---|---:|---:|" + "---:|" * len(solvers))
    for (ds, lim, n), r in rows.items():
        base = r.get("tdoku_port", {}).get("median_us")
        cells = []
        for s in solvers:
            if s not in r:
                cells.append("")
                continue
            m = r[s]["median_us"]
            flag = "" if r[s]["status"] == "ok" else "*"
            cells.append(f"{m:.3f}{flag}" + (f" ({m / base:.2f})" if base and s != "tdoku_port" else ""))
        print(f"| {ds.replace('puzzles', '')} | {lim} | {n} | " + " | ".join(cells) + " |")
    print()
    print("| dataset | limit | " + " | ".join(f"{s} best" for s in solvers) + " | branch nodes/puzzle: " + ", ".join(solvers) + " |")
    print("|---|---:|" + "---:|" * (len(solvers) + 1))
    for (ds, lim, n), r in rows.items():
        base = r.get("tdoku_port", {}).get("best_us")
        cells = [(f"{r[s]['best_us']:.3f}" + (f" ({r[s]['best_us'] / base:.2f})" if base and s != "tdoku_port" else "")) if s in r else "" for s in solvers]
        g = ", ".join(f"{r[s].get('guesses_per_puzzle', 0):.3f}" if s in r else "-" for s in solvers)
        print(f"| {ds.replace('puzzles', '')} | {lim} | " + " | ".join(cells) + f" | {g} |")
