#!/usr/bin/env python3
"""Aggregate sbench JSONL timing files: per (dataset, limit, solver) the minimum over runs of
best_us and of median_us, the ratio to tdoku_port (min-of-best / min-of-best, and the range of
same-run median ratios), and guesses per puzzle."""
import json, sys, glob, collections
rows = collections.defaultdict(list)
for f in sorted(sys.argv[1:]):
    run = {}
    for line in open(f):
        try:
            r = json.loads(line)
        except Exception:
            continue
        if r.get("status") != "ok":
            print("NOT OK:", f, r.get("solver"), r.get("dataset"), r.get("status"))
            continue
        run[(r["dataset"], r["limit"], r["solver"])] = r
    for (d, l, s), r in run.items():
        base = run.get((d, l, "tdoku_port"))
        rows[(d, l, s)].append((r["best_us"], r["median_us"], r["median_us"] / base["median_us"] if base else None, r["guesses_per_puzzle"], f.split("/")[-1]))
last = None
for (d, l, s) in sorted(rows, key=lambda k: (k[0], k[1], k[2] != "tdoku_port", k[2])):
    v = rows[(d, l, s)]
    if (d, l) != last:
        print(f"\n{d} limit {l}")
        last = (d, l)
    best = min(x[0] for x in v); med = min(x[1] for x in v)
    b = rows.get((d, l, "tdoku_port"))
    bbest = min(x[0] for x in b) if b else float("nan")
    ratios = [x[2] for x in v if x[2] is not None]
    rr = f"{min(ratios):.2f}-{max(ratios):.2f}" if ratios else "-"
    print(f"  {s:<14} runs {len(v)} guesses {v[0][3]:>8.3f}  min best_us {best:>8.3f}  min median_us {med:>8.3f}  ratio(min best) {best / bbest:.3f}  same-run median ratios {rr}")
