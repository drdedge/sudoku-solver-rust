#!/usr/bin/env python3
"""Spread of repeated runs of one binary per launch condition.
For each (condition, dataset): the per-run 'best_us' and 'median_us' over the repetitions:
min, median, max, and spread = (max-min)/min in percent. Also the within-run spread of passes."""
import json, sys, glob, os, statistics as st, collections
d = sys.argv[1]
rows = collections.defaultdict(list)
for f in sorted(glob.glob(os.path.join(d, "*.jsonl"))):
    cond = os.path.basename(f)[:-6]
    for l in open(f):
        r = json.loads(l)
        if r["status"] != "ok":
            print("NOT OK", cond, r); continue
        n = r["n"]; passes = [x / n / 1000 for x in r["pass_ns"]]
        rows[(r["dataset"], r["solver"], cond)].append((r["best_us"], r["median_us"], (max(passes) - min(passes)) / min(passes) * 100))
print("| dataset | solver | condition | runs | best-of-run µs: min / median / max | spread of best (max-min)/min | median-of-run µs: min / median / max | spread of median | mean within-run pass spread |")
print("|---|---|---|---:|---|---:|---|---:|---:|")
for (ds, s, c), v in sorted(rows.items()):
    b = [x[0] for x in v]; m = [x[1] for x in v]; w = [x[2] for x in v]
    f = lambda a: f"{min(a):.4g} / {st.median(a):.4g} / {max(a):.4g}"
    sp = lambda a: f"{(max(a)-min(a))/min(a)*100:.1f}%"
    print(f"| {ds} | {s} | {c} | {len(v)} | {f(b)} | {sp(b)} | {f(m)} | {sp(m)} | {st.mean(w):.1f}% |")
