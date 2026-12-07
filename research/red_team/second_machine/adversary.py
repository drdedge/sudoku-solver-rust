# Adversarial variants on the second-machine files: does any other reasonable reading put
# `apex` behind a rival? Run from the repository root.
import json, statistics, collections
R = 'bench/results/'
CONDS = [('A', 'tuned'), ('T', 'tuned_permuted'), ('2', 'portable')]
def load(f): return {(r['solver'], r['dataset'], r['limit']): r for r in map(json.loads, open(f))}
N = {c: [load(f'{R}cpu207/native_quick_{n}{s}.jsonl') for s in ('', '_r2', '_r3', '_r4rev')] for c, n in CONDS}
O = {c: [load(f'{R}native_quick_{n}{s}.jsonl') for s in ('', '_r2', '_r3')] for c, n in CONDS}
DS = sorted(set(k[1] for k in N['A'][0])); sh = lambda d: d.split('_', 1)[1]
CELLS = [(d, l) for d in DS for l in (1, 2)]
SEVEN = ['tdoku', 'tdoku_cc_fs', 'tdoku_pr14', 'tdoku_pr14_fs', 'hydrosudoku', 'fastdoku', 'sudoku_race']
SCH = ['schoku', 'schoku_md', 'schoku_lib', 'schoku_clang', 'schoku_lib_clang', 'schoku_plain', 'schoku_lib_plain']
RIV = SEVEN + SCH
b = lambda X, c, r, s, d, l: X[c][r][(s, d, l)]['best_us']
m = lambda X, c, r, s, d, l: X[c][r][(s, d, l)]['median_us']
def verdict(q): return 'ahead' if min(q) > 1.04 else 'behind' if max(q) < 1 / 1.04 else 'level'
print('1. verdict rule against EVERY rival row (not only the one with the lowest floor), rounds 1-3 and 1-4')
for nr in (3, 4):
    cnt = collections.Counter(); notahead = collections.Counter(); allfaster = []
    for d, l in CELLS:
        for c, _ in CONDS:
            for s in RIV:
                q = [b(N, c, r, s, d, l) / b(N, c, r, 'apex', d, l) for r in range(nr)]
                v = verdict(q); cnt[v] += 1
                if max(q) < 1: allfaster.append((sh(d), l, c, s, [round(x, 3) for x in q]))
    print(f'   rounds 1-{nr}: {dict(cnt)} of {sum(cnt.values())}; rival row faster in every round: {len(allfaster)}')
    for x in allfaster: print('      ', x)
print('2. per round, the fastest rival row of that round / apex (envelope), rounds 1-3: cells where the envelope is below 1 in every round')
for d, l in CELLS:
    for c, _ in CONDS:
        q = [min(b(N, c, r, s, d, l) for s in RIV) / b(N, c, r, 'apex', d, l) for r in range(4)]
        if max(q[:3]) < 1: print('   ', sh(d), l, c, [round(x, 3) for x in q[:3]], 'round 4:', round(q[3], 3), 'verdict3', verdict(q[:3]), 'verdict4', verdict(q))
        if max(q[:3]) < 1 / 1.04: print('    BEHIND by envelope', sh(d), l, c)
print('3. floor ratios (closest rival floor / apex floor) over rounds 1-3 and over all four rounds, and median-of-rounds ratio')
rows = []
for d, l in CELLS:
    for c, _ in CONDS:
        f3 = min(min(b(N, c, r, s, d, l) for r in range(3)) for s in RIV) / min(b(N, c, r, 'apex', d, l) for r in range(3))
        f4 = min(min(b(N, c, r, s, d, l) for r in range(4)) for s in RIV) / min(b(N, c, r, 'apex', d, l) for r in range(4))
        # pooled median of pass medians
        md = min(statistics.median(m(N, c, r, s, d, l) for r in range(4)) for s in RIV) / statistics.median(m(N, c, r, 'apex', d, l) for r in range(4))
        rows.append((sh(d), l, c, f3, f4, md))
for name, i in (('floor of 3', 3), ('floor of 4', 4), ('median of the four rounds\' pass medians', 5)):
    v = [r[i] for r in rows]
    print(f'   {name}: {min(v):.3f} to {max(v):.2f}; >1.04: {sum(x > 1.04 for x in v)}, within: {sum(1/1.04 <= x <= 1.04 for x in v)}, <1/1.04: {sum(x < 1/1.04 for x in v)}; below 1: {sum(x < 1 for x in v)}')
    print('      below 1:', sorted((round(r[i], 3), r[0], r[1], r[2]) for r in rows if r[i] < 1))
print('4. the cells the documents name: every single timing (rounds 1-4), rival / apex, with each side relative to its own floor of 4')
for d, l, s in (('puzzles2_17_clue', 1, 'sudoku_race'), ('puzzles3_magictour_top1465', 2, 'tdoku_pr14'), ('puzzles3_magictour_top1465', 2, 'tdoku_pr14_fs'), ('puzzles0_kaggle', 2, 'sudoku_race'), ('puzzles1_unbiased', 1, 'sudoku_race')):
    for c, _ in CONDS:
        fa = min(b(N, c, r, 'apex', d, l) for r in range(4)); fs = min(b(N, c, r, s, d, l) for r in range(4))
        q = [b(N, c, r, s, d, l) / b(N, c, r, 'apex', d, l) for r in range(4)]
        print(f'   {sh(d):18s} l{l} {c} {s:14s} ratios', ' '.join(f'{x:.3f}' for x in q), '| apex/own floor', ' '.join(f"{b(N, c, r, 'apex', d, l) / fa:.2f}" for r in range(4)),
              '| rival/own floor', ' '.join(f'{b(N, c, r, s, d, l) / fs:.2f}' for r in range(4)), f'| floor3 {min(b(N,c,r,s,d,l) for r in range(3))/min(b(N,c,r,"apex",d,l) for r in range(3)):.3f} floor4 {fs / fa:.3f}')
    fo = {c: min(b(O, c, r, s, d, l) for r in range(3)) / min(b(O, c, r, 'apex', d, l) for r in range(3)) for c, _ in CONDS}
    print('      first machine floor ratios', {k: round(v, 3) for k, v in fo.items()})
print('5. datasets x limit where the rival floor is below apex floor in all three conditions (this CPU, rounds 1-3 / rounds 1-4)')
for d, l in CELLS:
    f3 = [min(min(b(N, c, r, s, d, l) for r in range(3)) for s in RIV) / min(b(N, c, r, 'apex', d, l) for r in range(3)) for c, _ in CONDS]
    f4 = [min(min(b(N, c, r, s, d, l) for r in range(4)) for s in RIV) / min(b(N, c, r, 'apex', d, l) for r in range(4)) for c, _ in CONDS]
    if max(f3) < 1 or max(f4) < 1 or min(f3) < 1: print('   ', sh(d), l, 'floor3', [round(x, 3) for x in f3], 'floor4', [round(x, 3) for x in f4])
print('6. single timings in which a rival row is faster than apex, all four rounds:')
tot = 0; n = 0; byr = collections.Counter()
for d, l in CELLS:
    for c, _ in CONDS:
        for s in RIV:
            for r in range(4):
                n += 1
                if b(N, c, r, s, d, l) < b(N, c, r, 'apex', d, l): tot += 1; byr[s] += 1
print('   ', tot, 'of', n, dict(byr))
print('7. first machine, same count over the seven builds, rounds 1-3:')
tot = 0; n = 0
for d, l in CELLS:
    for c, _ in CONDS:
        for s in SEVEN:
            for r in range(3):
                n += 1; tot += b(O, c, r, s, d, l) < b(O, c, r, 'apex', d, l)
print('   ', tot, 'of', n)
