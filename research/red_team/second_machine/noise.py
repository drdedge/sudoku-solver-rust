# Where the spread of the second machine sits: per file, each row's fastest pass relative to
# that solver's fastest pass over the four rounds of the same condition; and the first
# machine by the measures the facts file applies only to the second. Run from the repository root.
import json, statistics, collections
R = 'bench/results/'
CONDS = [('A', 'tuned'), ('T', 'tuned_permuted'), ('2', 'portable')]
SUF = ('', '_r2', '_r3', '_r4rev')
def load(f): return {(r['solver'], r['dataset'], r['limit']): r for r in map(json.loads, open(f))}
N = {c: [load(f'{R}cpu207/native_quick_{n}{s}.jsonl') for s in SUF] for c, n in CONDS}
O = {c: [load(f'{R}native_quick_{n}{s}.jsonl') for s in SUF] for c, n in CONDS}
SEVEN = ['tdoku', 'tdoku_cc_fs', 'tdoku_pr14', 'tdoku_pr14_fs', 'hydrosudoku', 'fastdoku', 'sudoku_race']
print('second machine: row time / own fastest of four rounds, per file (all 16 solvers; apex alone)')
for c, n in CONDS:
    for r in range(4):
        q = []; qa = []
        for k, row in N[c][r].items():
            x = row['best_us'] / min(N[c][i][k]['best_us'] for i in range(4)); q.append(x)
            if k[0] == 'apex': qa.append(x)
        print(f'   {n + SUF[r]:28s} all: median {statistics.median(q):.3f}, >1.10 in {sum(x > 1.1 for x in q)} of {len(q)}, max {max(q):.2f} | apex: median {statistics.median(qa):.3f}, >1.10 in {sum(x > 1.1 for x in qa)} of 18')
print('second machine: median_us / best_us inside one row (pass-to-pass spread), all rows:', round(statistics.median(row['median_us'] / row['best_us'] for c in N for r in range(4) for row in N[c][r].values()), 3),
      '| first machine:', round(statistics.median(row['median_us'] / row['best_us'] for c in O for r in range(4) for row in O[c][r].values() if row['status'] == 'ok'), 3))
print('dirty rows by commit (second machine):', dict(collections.Counter((row['env']['commit'][:7], row['env']['dirty']) for c in N for r in range(4) for row in N[c][r].values())))
b = lambda X, c, r, s, d, l: X[c][r][(s, d, l)]['best_us']
DS = sorted(set(k[1] for k in N['A'][0])); CELLS = [(d, l) for d in DS for l in (1, 2)]
print('first machine by the readings of adversary.py:')
f4 = []; m4 = []
for d, l in CELLS:
    for c, _ in CONDS:
        f4.append((min(min(b(O, c, r, s, d, l) for r in range(4)) for s in SEVEN) / min(b(O, c, r, 'apex', d, l) for r in range(4)), d[9:], l, c))
        cr = min(SEVEN, key=lambda s: min(b(O, c, r, s, d, l) for r in range(3)))
        m4.append((statistics.median(b(O, c, r, cr, d, l) / b(O, c, r, 'apex', d, l) for r in range(4)), d[9:], l, c))
print(f'   floor of four rounds: {min(f4)[0]:.3f} to {max(f4)[0]:.2f}; >1.04 {sum(x[0] > 1.04 for x in f4)}, within {sum(1/1.04 <= x[0] <= 1.04 for x in f4)}, <1/1.04 {sum(x[0] < 1/1.04 for x in f4)}; lowest', sorted(f4)[:3])
print(f'   median of four same-round ratios: below 1 in {sum(x[0] < 1 for x in m4)}, below 1/1.04 in {sum(x[0] < 1/1.04 for x in m4)}; lowest', sorted(m4)[:3])
