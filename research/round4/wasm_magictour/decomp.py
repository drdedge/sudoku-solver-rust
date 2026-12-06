"""Decomposition table from m2.jsonl (floors, min over 3 invocations) and the counting builds.
Counts per puzzle (untimed, cnt_ent.wasm / cnt_vc.wasm, see lab/patch_cnt.py), stage 3 only:
  ent_cheap = entries of the search function under tdoku's rule (= chooser calls of burn0 / burn1)
  vc_rw120  = volume-chooser calls of the default rule
  n_cheap, n_rw120 = stage 3 branch nodes (total nodes minus the stage 2 nodes)"""
import json, collections
rows = [json.loads(l) for l in open('m2.jsonl') if l.startswith('{')]
fl = collections.defaultdict(lambda: 1e9)
nodes = {}
for r in rows:
    k = (r['set'], r['limit'], r['solver'].split(':')[1]) if r['solver'].startswith('lab2:') else None
    if k:
        fl[k] = min(fl[k], r['floor']); nodes[k] = r['nodes']
# stage 2 nodes per puzzle (apex_rw120_stop2); 0 where stage 2 never runs
s2 = {('mt', 1): 0.59, ('mt', 2): 0.62, ('h1106', 1): 0.0, ('h1106', 2): 0.0, ('h1905', 1): 0.0, ('h1905', 2): 0.0}
# totals from the counting builds (include the stage 2 nodes)
ent_cheap = {('mt', 1): 7.22, ('mt', 2): 10.15, ('h1106', 1): 33.48, ('h1106', 2): 58.71, ('h1905', 1): 19.69, ('h1905', 2): 33.53}
vc_rw120 = {('mt', 1): 5.01, ('mt', 2): 6.51, ('h1106', 1): 20.09, ('h1106', 2): 39.62, ('h1905', 1): 12.66, ('h1905', 2): 21.71}
print('| set | limit | apex µs | stages 1+2+inject+template µs | stage 3 µs | nodes rw120 / cheap (stage 3) | chooser calls rw120 | µs per call v0 / cv1 | chooser µs (share of apex) | µs per node, cheap tree | µs per node without the chooser, rw120 tree | apex_cheap µs |')
print('|---|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|')
for (s, l) in s2:
    a = fl[(s, l, 'apex')]; c = fl[(s, l, 'apex_cheap')]; st3 = fl[(s, l, 'apex_rw120_stop3')]
    b0 = fl[(s, l, 'apex_burn0')]; b1 = fl[(s, l, 'apex_burn1')]
    ent = ent_cheap[(s, l)] - s2[(s, l)]; vc = vc_rw120[(s, l)] - s2[(s, l)]
    nr = nodes[(s, l, 'apex')] - s2[(s, l)]; nc = nodes[(s, l, 'apex_cheap')] - s2[(s, l)]
    pc0 = (b0 - c) / ent; pc1 = (b1 - c) / ent
    ch = vc * pc0
    pn = (c - st3) / nc
    print(f"| {s} | {l} | {a:.2f} | {st3:.2f} | {a - st3:.2f} | {nr:.2f} / {nc:.2f} | {vc:.2f} | {pc0:.3f} / {pc1:.3f} | {ch:.2f} ({100 * ch / a:.0f}%) | {pn:.3f} | {(a - st3 - ch) / nr:.3f} | {c:.2f} |")
