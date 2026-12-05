#!/usr/bin/env python3
"""Tabulate timing jsonl files: per (dataset, limit) and solver/variant the per-run best_us values,
their minimum (floor) and median over runs, and the ratio of floors to a reference.
usage: tab_time.py <ref-key> file.jsonl[:label] ...   (label defaults to solver name; with a label the key is label/solver)"""
import json, sys, collections, statistics as st
ref = sys.argv[1]; data = collections.defaultdict(lambda: collections.defaultdict(list)); order = []
for spec in sys.argv[2:]:
    f, _, label = spec.partition(":")
    for l in open(f):
        r = json.loads(l)
        key = f"{label}/{r['solver']}" if label else r["solver"]
        if r["status"] != "ok":
            print(f"NOT OK: {key} {r.get('dataset')} limit {r.get('limit')}: {r['status']}"); continue
        if key not in order: order.append(key)
        data[(r["dataset"], r["limit"], r["n"])][key].append(r["best_us"])
print("| dataset (n) | mode | " + " | ".join(f"{k}: floor (median of runs; runs)" for k in order) + " | floor ratios vs " + ref + " |")
print("|---|---|" + "---|" * (len(order) + 1))
for (ds, lim, n), v in sorted(data.items(), key=lambda x: (x[0][1], x[0][0])):
    cells = []; ratios = []
    for k in order:
        if k in v:
            b = v[k]; cells.append(f"{min(b):.4g} ({st.median(b):.4g}; {len(b)})")
            if ref in v: ratios.append(f"{min(b)/min(v[ref]):.3f}")
        else: cells.append("-"); ratios.append("-")
    print(f"| {ds} ({n}) | limit {lim} | " + " | ".join(cells) + " | " + " / ".join(ratios) + " |")
