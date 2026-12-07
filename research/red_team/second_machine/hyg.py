# Data hygiene of bench/results/cpu207/*.jsonl (independent of bench/scripts/cpu207_facts.py).
import json, glob, collections, os, sys
R = 'bench/results/cpu207/'
files = sorted(glob.glob(R + '*.jsonl'))
tot = 0
allst = collections.Counter(); dirty = 0; commits = collections.Counter()
for f in files:
    rows = [json.loads(l) for l in open(f) if l.strip()]
    tot += len(rows)
    st = collections.Counter(r['status'] for r in rows)
    allst.update(st)
    sol = collections.Counter(r['solver'] for r in rows)
    cpu = collections.Counter((r['env']['cpu_model_id'], r['env']['cpu'], r['env']['nproc'], r['env']['rustflags'], r['env']['build_tag'], r['env'].get('ffi_flavour'), r['env'].get('ffi_build')) for r in rows)
    ns = sorted(set((r['dataset'], r['n'], r['n_total'], r['sample'], r['permute']) for r in rows))
    lim = collections.Counter((r['limit'], r['mode']) for r in rows)
    dup = [k for k, v in collections.Counter((r['solver'], r['dataset'], r['limit']) for r in rows).items() if v > 1]
    rs = collections.Counter((r['solver'], r['limit'], r['returns_solution']) for r in rows)
    d = sum(1 for r in rows if r['env']['dirty']); dirty += d
    for r in rows: commits[r['env']['commit'][:7]] += 1
    order = []
    for r in rows:
        if r['solver'] not in order: order.append(r['solver'])
    print(os.path.basename(f), len(rows), dict(st), 'dups', len(dup), 'dirty', d)
    print('   solvers', len(sol), set(sol.values()), 'order:', ','.join(order))
    for k, v in cpu.items(): print('   env', k, v)
    print('   n', [(a[9:], b, c, s, p) for a, b, c, s, p in ns])
    print('   lim', dict(lim), 'cpu pin', set(r['cpu'] for r in rows), 'timeout', set(r['timeout_ms'] for r in rows), 'min passes', min(r['passes'] for r in rows))
    print('   returns_solution False:', sorted(k[:2] for k, v in rs.items() if not k[2]))
    # order per (dataset, limit) group identical?
    grp = collections.OrderedDict()
    for r in rows: grp.setdefault((r['dataset'], r['limit']), []).append(r['solver'])
    print('   group orders distinct:', len(set(tuple(v) for v in grp.values())), 'groups', len(grp))
    # best_us consistent with pass_ns
    bad = [(r['solver'], r['dataset'], r['limit']) for r in rows if abs(min(r['pass_ns']) / r['n'] / 1000 - r['best_us']) > 0.00006 + 1e-4 * r['best_us']]
    print('   best_us != min(pass_ns)/n:', len(bad))
print('TOTAL', tot, dict(allst), 'dirty', dirty, dict(commits))
