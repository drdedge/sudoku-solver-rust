#!/usr/bin/env python3
"""Pool every run of the fixed tuned binary (tdoku_port) from the noise holds and describe the
distribution of the per-run 'best of 9 passes' statistic relative to the global floor."""
import json, glob, collections, statistics as st, random
runs = collections.defaultdict(list)      # dataset -> [(hold, cond, best_us, median_us)]
for d in ("noise", "noiseB", "noiseE"):
    for f in glob.glob(f"out/{d}/*.jsonl"):
        cond = f.split("/")[-1][:-6]
        for l in open(f):
            r = json.loads(l)
            assert r["status"] == "ok"
            runs[r["dataset"]].append((d, cond, r["best_us"], r["median_us"]))
print("| dataset | runs | floor (min best) µs | runs within 1% / 2% / 5% of floor | slow-mode runs (>5% above floor) | slow-mode range | fast-mode sd | best-of-run, min over k=3 / k=5 random runs: 95th pct above floor |")
print("|---|---:|---:|---|---:|---|---:|---|")
random.seed(1)
for ds, v in sorted(runs.items()):
    b = [x[2] for x in v]; fl = min(b)
    w = lambda p: sum(1 for x in b if x <= fl * (1 + p))
    slow = [x for x in b if x > fl * 1.05]; fast = [x for x in b if x <= fl * 1.05]
    def p95(k):
        s = sorted(min(random.sample(b, k)) / fl - 1 for _ in range(20000))
        return s[int(0.95 * len(s))] * 100
    print(f"| {ds} | {len(b)} | {fl:.4g} | {w(.01)} / {w(.02)} / {w(.05)} | {len(slow)} ({100*len(slow)/len(b):.0f}%) | +{100*(min(slow)/fl-1):.0f}% .. +{100*(max(slow)/fl-1):.0f}% | {100*st.pstdev(fast)/fl:.2f}% | {p95(3):.1f}% / {p95(5):.1f}% |")
# per-condition floors
print()
print("| dataset | condition (hold) | runs | min best µs | median best µs |")
print("|---|---|---:|---:|---:|")
for ds, v in sorted(runs.items()):
    by = collections.defaultdict(list)
    for d, c, b, m in v: by[(c, d)].append(b)
    for (c, d), b in sorted(by.items()):
        print(f"| {ds} | {c} ({d}) | {len(b)} | {min(b):.4g} | {st.median(b):.4g} |")
