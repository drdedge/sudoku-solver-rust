"""Pivot wb.mjs / bw.mjs JSON lines: one row per variant, one column per set and limit.
usage: piv.py file.jsonl --base NAME [--sets a,b,...] [--solvers x,y] [--browser chromium] [--what floor|med|nodes|both]
Cell (both): floor µs (min over invocations) and, in brackets, the middle one of the per-invocation
ratios to the base (floor / base floor in the same invocation); `med`: median of the per-invocation
medians and the middle per-invocation median ratio; a trailing ! marks cells whose per-invocation
ratios span more than 0.03. Last line: number of invocations per cell (min..max)."""
import sys, json, collections, statistics
args = sys.argv[1:]
f = args[0]
opt = {}
i = 1
while i < len(args):
    opt[args[i][2:]] = args[i + 1]; i += 2
rows = [json.loads(l) for l in open(f) if l.startswith('{') and '"error"' not in l]
if opt.get('browser'):
    rows = [r for r in rows if r.get('browser') == opt['browser']]
base = opt['base']
what = opt.get('what', 'both')
sets = opt['sets'].split(',') if opt.get('sets') else None
sol = opt['solvers'].split(',') if opt.get('solvers') else None
cols = []
vars_ = []
cell = collections.defaultdict(list)
bv = {}
for r in rows:
    if sets and r['set'] not in sets:
        continue
    c = (r['set'], r['limit'])
    if c not in cols:
        cols.append(c)
    if r['solver'] not in vars_ and (not sol or r['solver'] in sol):
        vars_.append(r['solver'])
    cell[(r['solver'], c)].append(r)
    if r['solver'] == base:
        bv[(c, r['inv'])] = r
if sets:
    cols.sort(key=lambda c: (sets.index(c[0]), c[1]))
if sol:
    vars_.sort(key=sol.index)
name = lambda s: s.split(':', 1)[1] if opt.get('strip', '1') == '1' and len({v.split(':')[0] for v in vars_}) == 1 else s
print('| variant | ' + ' | '.join(f'{s} L{l}' for s, l in cols) + ' |')
print('|---|' + '--:|' * len(cols))
ninv = []
for v in vars_:
    out = []
    for c in cols:
        rs = cell.get((v, c))
        if not rs:
            out.append(''); continue
        ninv.append(len(rs))
        if what == 'nodes':
            out.append(f"{rs[0]['nodes']:.2f}" if rs[0]['nodes'] is not None else ''); continue
        key = 'med' if what == 'med' else 'floor'
        val = statistics.median(r['med'] for r in rs) if what == 'med' else min(r['floor'] for r in rs)
        rr = sorted(r[key] / bv[(c, r['inv'])][key] for r in rs if (c, r['inv']) in bv)
        mark = '!' if rr and rr[-1] - rr[0] > 0.03 else ''
        out.append(f"{val:.2f} ({statistics.median_low(rr):.3f}{mark})" if rr else f"{val:.2f}")
    print(f"| `{name(v)}` | " + ' | '.join(out) + ' |')
print(f"\ninvocations per cell: {min(ninv)}..{max(ninv)}")
