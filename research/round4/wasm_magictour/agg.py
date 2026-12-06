"""Aggregate wb.mjs JSON lines over invocations.
usage: agg.py file.jsonl [--base NAME] [--sets a,b] [--solvers x,y] [--browser chromium|firefox] [--mod STEM] [--md]
Per set, limit, solver: floor = min over invocations of the per-invocation floor; med = median of the
per-invocation medians; ratio columns = per-invocation (solver / base) of floor and of median, same process."""
import sys, json, collections, statistics
args = sys.argv[1:]
f = args[0]
opt = {}
i = 1
while i < len(args):
    if args[i] == '--md':
        opt['md'] = True; i += 1
    else:
        opt[args[i][2:]] = args[i + 1]; i += 2
rows = [json.loads(l) for l in open(f) if l.startswith('{') and '"error"' not in l]
if opt.get('browser'):
    rows = [r for r in rows if r.get('browser') == opt['browser']]
base_name = opt.get('base')
want_sets = opt.get('sets', '').split(',') if opt.get('sets') else None
want_sol = opt.get('solvers', '').split(',') if opt.get('solvers') else None
by = collections.OrderedDict()
basev = {}
for r in rows:
    k = (r['set'], r['limit'], r['solver'])
    by.setdefault(k, []).append(r)
for r in rows:
    if base_name and r['solver'] == base_name:
        basev[(r['set'], r['limit'], r['inv'])] = r
md = opt.get('md')
if md:
    print('| set | limit | variant | nodes | floor µs | median µs | floor ratio per invocation | median ratio per invocation |')
    print('|---|---|---|--:|--:|--:|---|---|')
for (s, l, sol), rs in by.items():
    if want_sets and s not in want_sets:
        continue
    if want_sol and sol not in want_sol:
        continue
    fl = min(r['floor'] for r in rs)
    md_ = statistics.median(r['med'] for r in rs)
    if base_name:
        rf = [r['floor'] / basev[(s, l, r['inv'])]['floor'] for r in rs if (s, l, r['inv']) in basev]
        rm = [r['med'] / basev[(s, l, r['inv'])]['med'] for r in rs if (s, l, r['inv']) in basev]
    else:
        rf = [r['rfloor'] for r in rs]; rm = [r['rmed'] for r in rs]
    nodes = rs[0]['nodes']
    if md:
        print(f"| {s} | {l} | `{sol.split(':')[0] + ':' if not sol.startswith(opt.get('mod', 'lab2') + ':') else ''}{sol.split(':')[1]}` | {nodes if nodes is not None else ''} | {fl:.3f} | {md_:.3f} | {' / '.join(f'{x:.3f}' for x in rf)} | {' / '.join(f'{x:.3f}' for x in rm)} |")
    else:
        print(f"{s:7s} L{l} {sol:26s} n {str(nodes):8s} floor {fl:8.3f} med {md_:8.3f}  rf {' '.join(f'{x:.3f}' for x in rf)}   rm {' '.join(f'{x:.3f}' for x in rm)}")
