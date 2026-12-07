# Is the lead over the closest rival systematically smaller on the second machine, or only noisier?
# Floor ratio (closest rival's fastest pass / apex's fastest pass) here divided by the same on the
# first machine, for the same rival build in both. Run from the repository root.
import json, statistics
R = 'bench/results/'
CONDS = [('A', 'tuned'), ('T', 'tuned_permuted'), ('2', 'portable')]
def load(f): return {(r['solver'], r['dataset'], r['limit']): r for r in map(json.loads, open(f))}
SEVEN = ['tdoku', 'tdoku_cc_fs', 'tdoku_pr14', 'tdoku_pr14_fs', 'hydrosudoku', 'fastdoku', 'sudoku_race']
for nr, label in ((3, 'rounds 1-3'), (4, 'all four rounds')):
    SUF = ('', '_r2', '_r3', '_r4rev')[:nr]
    q = []; qsame = []; byc = {}
    for c, n in CONDS:
        N = [load(f'{R}cpu207/native_quick_{n}{s}.jsonl') for s in SUF]; O = [load(f'{R}native_quick_{n}{s}.jsonl') for s in SUF]
        fl = lambda X, s, d, l: min(X[r][(s, d, l)]['best_us'] for r in range(nr))
        for d in sorted(set(k[1] for k in N[0])):
            for l in (1, 2):
                cn = min(SEVEN, key=lambda s: fl(N, s, d, l)); co = min(SEVEN, key=lambda s: fl(O, s, d, l))
                a = fl(N, cn, d, l) / fl(N, 'apex', d, l); b = fl(O, co, d, l) / fl(O, 'apex', d, l)
                q.append((a / b, d[9:], l, c)); byc.setdefault(c, []).append(a / b)
                qsame.append((fl(N, co, d, l) / fl(N, 'apex', d, l)) / b)
    v = [x[0] for x in q]
    print(f'{label}: closest-rival floor ratio here / on the first machine over 54 comparisons: median {statistics.median(v):.3f}, range {min(v):.2f} to {max(v):.2f}, below 1 in {sum(x < 1 for x in v)}; by condition medians', {c: round(statistics.median(x), 3) for c, x in byc.items()})
    print(f'   same rival build as on the first machine: median {statistics.median(qsame):.3f}, below 1 in {sum(x < 1 for x in qsame)}')
    print('   lowest:', [(round(a, 2), b, c, d) for a, b, c, d in sorted(q)[:5]], 'highest:', [(round(a, 2), b, c, d) for a, b, c, d in sorted(q)[-3:]])
# per-solver slowdown medians (how much slower each build runs here)
for c, n in CONDS:
    N = [load(f'{R}cpu207/native_quick_{n}{s}.jsonl') for s in ('', '_r2', '_r3')]; O = [load(f'{R}native_quick_{n}{s}.jsonl') for s in ('', '_r2', '_r3')]
    out = []
    for s in ['apex'] + SEVEN:
        x = [min(N[r][k]['best_us'] for r in range(3)) / min(O[r][k]['best_us'] for r in range(3)) for k in N[0] if k[0] == s]
        out.append(f'{s} {statistics.median(x):.3f}')
    print(c, 'median slowdown here vs first machine:', ', '.join(out))
