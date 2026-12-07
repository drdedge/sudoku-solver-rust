# The two machines together, and a few readings the facts file does not print.
# Run from the repository root.
import json, statistics, collections
R = 'bench/results/'
CONDS = [('A', 'tuned'), ('T', 'tuned_permuted'), ('2', 'portable')]
def load(f): return {(r['solver'], r['dataset'], r['limit']): r for r in map(json.loads, open(f))}
N = {c: [load(f'{R}cpu207/native_quick_{n}{s}.jsonl') for s in ('', '_r2', '_r3', '_r4rev')] for c, n in CONDS}
O = {c: [load(f'{R}native_quick_{n}{s}.jsonl') for s in ('', '_r2', '_r3', '_r4rev')] for c, n in CONDS}
DS = sorted(set(k[1] for k in N['A'][0])); sh = lambda d: d.split('_', 1)[1]
CELLS = [(d, l) for d in DS for l in (1, 2)]
SEVEN = ['tdoku', 'tdoku_cc_fs', 'tdoku_pr14', 'tdoku_pr14_fs', 'hydrosudoku', 'fastdoku', 'sudoku_race']
SCH = ['schoku', 'schoku_md', 'schoku_lib', 'schoku_clang', 'schoku_lib_clang', 'schoku_plain', 'schoku_lib_plain']
b = lambda X, c, r, s, d, l: X[c][r][(s, d, l)]['best_us']
def verdict(q): return 'ahead' if min(q) > 1.04 else 'behind' if max(q) < 1 / 1.04 else 'level'
def cl(X, c, d, l, field): return min(field, key=lambda s: min(b(X, c, r, s, d, l) for r in range(3)))
v3 = {}; v4 = {}; med4 = []; allq_new = []; allq_old = []
for d, l in CELLS:
    for c, _ in CONDS:
        cn = cl(N, c, d, l, SEVEN + SCH); co = cl(O, c, d, l, SEVEN)
        qn = [b(N, c, r, cn, d, l) / b(N, c, r, 'apex', d, l) for r in range(4)]
        qo = [b(O, c, r, co, d, l) / b(O, c, r, 'apex', d, l) for r in range(4)]
        v3[(d, l, c)] = (verdict(qo[:3]), verdict(qn[:3])); v4[(d, l, c)] = (verdict(qo), verdict(qn))
        med4.append((statistics.median(qn), sh(d), l, c, cn, [round(x, 2) for x in qn]))
        allq_new += qn[:3]; allq_old += qo[:3]
for name, v in (('three rounds', v3), ('four rounds', v4)):
    c = collections.Counter(v.values())
    print(name, 'first machine:', dict(collections.Counter(a for a, _ in v.values())), 'second:', dict(collections.Counter(x for _, x in v.values())))
    print('   (first, second):', dict(c), '| ahead on both:', c[('ahead', 'ahead')], '| ahead on at least one:', sum(n for k, n in c.items() if 'ahead' in k), '| level on both:', c[('level', 'level')])
print(f'single-round ratios against the closest rival, rounds 1-3: first machine {min(allq_old):.2f} to {max(allq_old):.2f}; second {min(allq_new):.2f} to {max(allq_new):.2f}')
print('median of the four same-round ratios against the closest rival, second machine: below 1 in', sum(x[0] < 1 for x in med4), '; below 1/1.04 in', sum(x[0] < 1 / 1.04 for x in med4))
for x in sorted(med4)[:8]: print('   ', x)
print('same-round timings (3 conditions x 4 rounds = 12) in which a rival row beats apex, per dataset and limit, second machine:')
for d, l in CELLS:
    out = []
    for s in SEVEN:
        n = sum(b(N, c, r, s, d, l) < b(N, c, r, 'apex', d, l) for c, _ in CONDS for r in range(4))
        if n: out.append(f'{s} {n}/12')
    if out: print('   ', sh(d), l, ', '.join(out))
print('caveat 6 on the second machine: limit 2 against rivals that return the solution (verdict rule, closest such rival, rounds 1-3)')
for d in DS:
    vs = []; qs = []
    for c, _ in CONDS:
        field = [s for s in SEVEN + SCH if N[c][0][(s, d, 2)]['returns_solution']]
        cr = cl(N, c, d, 2, field); q = [b(N, c, r, cr, d, 2) / b(N, c, r, 'apex', d, 2) for r in range(3)]
        vs.append(verdict(q)); qs += q
    print(f'   {sh(d):24s} {min(qs):.2f} to {max(qs):.2f}', vs)
