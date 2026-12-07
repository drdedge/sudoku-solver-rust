# Independent recomputation of bench/results/cpu207_facts.md from the raw result files.
# Written for the review in research/red_team/SECOND_MACHINE.md; shares no code with
# bench/scripts/cpu207_facts.py. Run from the repository root:
#   python3 research/red_team/second_machine/recompute.py [--passns]
# --passns takes each round's time as min(pass_ns)/n instead of the rounded best_us field.
import json, re, sys, statistics, collections
PASSNS = '--passns' in sys.argv
R = 'bench/results/'
CONDS = [('A', 'tuned'), ('T', 'tuned_permuted'), ('2', 'portable')]
def load(f):
    d = {}
    for l in open(f):
        if not l.strip(): continue
        r = json.loads(l); k = (r['solver'], r['dataset'], r['limit'])
        assert k not in d, (f, k)
        d[k] = r
    return d
N = {c: [load(f'{R}cpu207/native_quick_{n}{s}.jsonl') for s in ('', '_r2', '_r3', '_r4rev')] for c, n in CONDS}   # this CPU, rounds 1-4
O = {c: [load(f'{R}native_quick_{n}{s}.jsonl') for s in ('', '_r2', '_r3')] for c, n in CONDS}                    # first machine
SK = {c: [load(f'{R}native_quick_{n}_schoku{s}.jsonl') for s in ('', '_r2', '_r3')] for c, n in CONDS}           # earlier Schoku files
DS = ['puzzles0_kaggle', 'puzzles1_unbiased', 'puzzles2_17_clue', 'puzzles3_magictour_top1465', 'puzzles4_forum_hardest_1905',
      'puzzles5_forum_hardest_1905_11+', 'puzzles6_forum_hardest_1106', 'puzzles7_serg_benchmark', 'puzzles8_gen_puzzles']
sh = lambda d: d.split('_', 1)[1]
CELLS = [(d, l) for d in DS for l in (1, 2)]
SEVEN = ['tdoku', 'tdoku_cc_fs', 'tdoku_pr14', 'tdoku_pr14_fs', 'hydrosudoku', 'fastdoku', 'sudoku_race']
SCH = ['schoku', 'schoku_md', 'schoku_lib', 'schoku_clang', 'schoku_lib_clang', 'schoku_plain', 'schoku_lib_plain']
RIV = SEVEN + SCH
NAME = {'tdoku': 'tdoku', 'tdoku_cc_fs': 'tdoku', 'tdoku_pr14': 'tdoku + PR #14', 'tdoku_pr14_fs': 'tdoku + PR #14',
        'hydrosudoku': 'hydrosudoku', 'fastdoku': 'fastdoku', 'sudoku_race': 'Sudoku Race'}
def t(X, c, r, s, d, l):
    row = X[c][r][(s, d, l)]
    assert row['status'] == 'ok' and row['limit'] == l
    return min(row['pass_ns']) / row['n'] / 1000.0 if PASSNS else row['best_us']
def floor(X, c, s, d, l, rounds=(0, 1, 2)): return min(t(X, c, r, s, d, l) for r in rounds)
def nm(X, c, s, d, l):
    star = '*' if (l == 2 and not X[c][0][(s, d, l)]['returns_solution']) else ''
    return NAME.get(s, s) + star
def f2(x):
    s = f'{x:.2f}'
    return f'{x:.3f}' if s in ('1.04', '0.96') else s
def rng(q): return f'{f2(min(q))} to {f2(max(q))}'
def verdict(q): return 'ahead' if min(q) > 1.04 else 'behind' if max(q) < 1 / 1.04 else 'level'
def cls(x): return 'a' if x > 1.04 else 'b' if x < 1 / 1.04 else 'l'
mine = {}          # key -> printable value, compared with the facts file below
def closest(X, c, d, l, field): return min(field, key=lambda s: floor(X, c, s, d, l))
# ---------------- section 1
tot = collections.Counter(); tot_old = collections.Counter(); who = collections.Counter(); allq = []
fl = {}; fl_old = {}; every = []; diff = []; single = collections.Counter(); nsingle = 0
info = {}
for d, l in CELLS:
    cells = []; names = []; vs = []; vo = []
    for c, _ in CONDS:
        cr = closest(N, c, d, l, RIV)
        q = [t(N, c, r, cr, d, l) / t(N, c, r, 'apex', d, l) for r in range(3)]
        v = verdict(q); tot[v] += 1; allq += q; who[NAME.get(cr, cr)] += 1
        co = closest(O, c, d, l, SEVEN)
        qo = [t(O, c, r, co, d, l) / t(O, c, r, 'apex', d, l) for r in range(3)]
        vold = verdict(qo); tot_old[vold] += 1
        cells.append(rng(q)); names.append(nm(N, c, cr, d, l)); vs.append(v); vo.append(vold)
        fl[(d, l, c)] = floor(N, c, cr, d, l) / floor(N, c, 'apex', d, l)
        fl_old[(d, l, c)] = floor(O, c, co, d, l) / floor(O, c, 'apex', d, l)
        info[(d, l, c)] = dict(cr=cr, q=q, v=v, co=co, qo=qo, vold=vold)
        if max(q) < 1: every.append(f'{sh(d)} limit {l} ({c}): {nm(N, c, cr, d, l)} {rng(q)}')
        if v != vold: diff.append(f'{sh(d)} limit {l} ({c}): {vold} against {nm(O, c, co, d, l)} there ({rng(qo)}), {v} against {nm(N, c, cr, d, l)} here ({rng(q)})')
        for s in RIV:
            for r in range(3):
                nsingle += 1
                if t(N, c, r, s, d, l) < t(N, c, r, 'apex', d, l): single[f'{sh(d)} limit {l} ({c})'] += 1
    mine[('s1', sh(d), l)] = cells + [', '.join(names), ', '.join(vs), ', '.join(vo)]
print('S1 here', dict(tot), 'per-round', rng(allq), '| first machine', dict(tot_old))
print('S1 closest rival counts', dict(who))
print('S1 differing verdicts', len(diff)); [print('   ', x) for x in diff]
c1 = collections.Counter(cls(x) for x in fl.values()); c0 = collections.Counter(cls(x) for x in fl_old.values())
print('S1 floor ratio here', f'{min(fl.values()):.3f} to {max(fl.values()):.2f}', dict(c1), '| first machine', dict(c0),
      '| same class', sum(cls(fl[k]) == cls(fl_old[k]) for k in fl))
print('   below 1:', sorted((round(v, 3), sh(k[0]), k[1], k[2], nm(N, k[2], info[k]['cr'], k[0], k[1])) for k, v in fl.items() if v < 1))
print('   class differs:', [(sh(k[0]), k[1], k[2], round(fl_old[k], 3), round(fl[k], 3)) for k in fl if cls(fl[k]) != cls(fl_old[k])])
print('S1 closest rival faster in each of three rounds:', every)
print('S1 single timings rival faster:', sum(single.values()), 'of', nsingle, dict(single))
# ---------------- section 2
tot4 = collections.Counter(); chg = []; a4 = []; r4 = []; any4 = []
for d, l in CELLS:
    for c, _ in CONDS:
        i = info[(d, l, c)]; cr = i['cr']
        q4 = t(N, c, 3, cr, d, l) / t(N, c, 3, 'apex', d, l)
        ao = t(N, c, 3, 'apex', d, l) / floor(N, c, 'apex', d, l); ro = t(N, c, 3, cr, d, l) / floor(N, c, cr, d, l)
        v4 = verdict(i['q'] + [q4]); tot4[v4] += 1; a4.append(ao); r4.append(ro)
        if v4 != i['v']: chg.append(f'{sh(d)} limit {l} ({c}): {i["v"]} -> {v4} (round 4: {f2(q4)})')
        mine[('s2', sh(d), l, c)] = [nm(N, c, cr, d, l), rng(i['q']), f2(q4), f'{ao:.3f}', f'{ro:.3f}', i['v'], v4]
        for s in RIV:
            x = t(N, c, 3, s, d, l) / t(N, c, 3, 'apex', d, l)
            if x < 1: any4.append(f'{sh(d)} limit {l} ({c}): {nm(N, c, s, d, l)} {f2(x)}')
print('S2 over four rounds', dict(tot4)); print('S2 changes', chg)
print('S2 round-4 rival rows faster than apex:', len(any4)); [print('   ', x) for x in any4]
print(f'S2 apex r4/own fastest {min(a4):.3f} to {max(a4):.3f}, median {statistics.median(a4):.3f}; rival {min(r4):.3f} to {max(r4):.3f}, median {statistics.median(r4):.3f}')
# ---------------- section 3
med = statistics.median
for c, cn in zip('AT2', ['AVX-512 flags', 'AVX-512 flags, transformed puzzles', 'AVX2 flags']):
    for rule, base in (('command line', 'schoku'), ('own entry point', 'schoku_lib')):
        out = []
        for suf in ('_clang', '_plain'):
            q = [floor(N, c, base + suf, d, l) / floor(N, c, base, d, l) for d, l in CELLS]
            out.append(f'{min(q):.2f} to {max(q):.2f}, median {med(q):.2f}')
        mine[('s3a', cn, rule)] = out
GROUPS = [('g++, Ubuntu defaults', ['schoku', 'schoku_md', 'schoku_lib']), ('clang++', ['schoku_clang', 'schoku_lib_clang']),
          ('g++ without hardening', ['schoku_plain', 'schoku_lib_plain']), ('all seven rows', SCH)]
for gname, rows in GROUPS:
    cnt = collections.Counter(); qs = []; fs = []
    for d, l in CELLS:
        for c, _ in CONDS:
            b = closest(N, c, d, l, rows)
            q = [t(N, c, r, b, d, l) / t(N, c, r, 'apex', d, l) for r in range(3)]
            cnt[verdict(q)] += 1; qs += [(x, sh(d), l, c, b) for x in q]
            fs.append((floor(N, c, b, d, l) / floor(N, c, 'apex', d, l), sh(d), l, c, b))
    lo = min(qs); lof = min(fs)
    mine[('s3b', gname)] = [cnt['ahead'], cnt['level'], cnt['behind'], f'{min(qs)[0]:.2f} to {max(qs)[0]:.2f}', f'{min(fs)[0]:.2f} to {max(fs)[0]:.2f}']
    print('S3', gname, mine[('s3b', gname)], '| lowest per-round at', lo, '| lowest floor at', lof)
comp = collections.Counter(); r4s = []; r4s_same = []
for d, l in CELLS:
    for c, _ in CONDS:
        b = closest(N, c, d, l, SCH)
        comp['clang++' if 'clang' in b else 'g++ without hardening' if 'plain' in b else 'g++, Ubuntu defaults'] += 1
        r4s.append(min(t(N, c, 3, s, d, l) for s in SCH) / t(N, c, 3, 'apex', d, l))
        r4s_same.append(t(N, c, 3, b, d, l) / t(N, c, 3, 'apex', d, l))
print('S3 compilation of fastest row', dict(comp))
print(f'S3 round 4 fastest Schoku row / apex: {min(r4s):.2f} to {max(r4s):.2f} (fastest row of round 4); {min(r4s_same):.2f} to {max(r4s_same):.2f} (row chosen in rounds 1-3)')
for s in ('apex', 'schoku', 'schoku_lib'):
    q = [floor(N, c, s, d, l) / floor(SK, c, s, d, l) for d, l in CELLS for c, _ in CONDS]
    print(f'S3 vs earlier Schoku files {s}: {min(q):.2f} to {max(q):.2f}, median {med(q):.2f}')
# ---------------- section 4
for X, mname in ((N, 'this CPU'), (O, 'first machine')):
    for s in ('apex', 'tdoku', 'sudoku_race'):
        q = []
        for d, l in CELLS:
            for c, _ in CONDS:
                v = [t(X, c, r, s, d, l) for r in range(3)]; q.append(max(v) / min(v) - 1)
        mine[('s4', s, mname)] = [f'{med(q) * 100:.0f}%', f'{max(q) * 100:.0f}%', f'{sum(x > 0.10 for x in q)} of 54']
# ---------------- section 5
for c, cn in zip('AT2', ['AVX-512 flags', 'AVX-512 flags, transformed puzzles', 'AVX2 flags']):
    out = []
    for s in ['apex'] + SEVEN:
        q = [floor(N, c, s, d, l) / floor(O, c, s, d, l) for d, l in CELLS]
        out.append(f'{min(q):.2f} to {max(q):.2f}')
    mine[('s5', cn)] = out
# ---------------- compare with the facts file
txt = open(R + 'cpu207_facts.md').read()
secs = re.split(r'\n## ', txt)
def table(sec, nth=0):
    tabs = []; cur = None
    for line in sec.splitlines():
        if line.startswith('|'):
            if cur is None: cur = []; tabs.append(cur)
            cur.append([x.strip() for x in line.strip().strip('|').split('|')])
        else: cur = None
    return [r for r in tabs[nth][2:]]
n = 0; bad = []
def chk(key, a, b):
    global n
    n += 1
    if str(a) != str(b): bad.append((key, a, b))
for row in table(secs[1]):
    for i, v in enumerate(mine[('s1', row[0], int(row[1]))]): chk(('s1', row[0], row[1], i), v, row[2 + i])
for row in table(secs[2]):
    for i, v in enumerate(mine[('s2', row[0], int(row[1]), row[2])]): chk(('s2', row[0], row[1], row[2], i), v, row[3 + i])
for row in table(secs[3], 0):
    for i, v in enumerate(mine[('s3a', row[0], row[1])]): chk(('s3a', row[0], row[1], i), v, row[2 + i])
for row in table(secs[3], 1):
    for i, v in enumerate(mine[('s3b', row[0])]): chk(('s3b', row[0], i), v, row[1 + i])
for row in table(secs[4]):
    for i, v in enumerate(mine[('s4', row[0], row[1])]): chk(('s4', row[0], row[1], i), v, row[2 + i])
for row in table(secs[5]):
    for i, v in enumerate(mine[('s5', row[0])]): chk(('s5', row[0], i), v, row[1 + i])
# text lists that can be compared verbatim
def textchk(label, items):
    global n
    for it in items:
        n += 1
        if it not in txt: bad.append((label, it, 'NOT FOUND IN FACTS FILE'))
textchk('differs', diff); textchk('every-round', every); textchk('changes4', chg); textchk('round4-faster', any4)
print('table cells and verbatim list items checked:', n, 'mismatches:', len(bad))
for b in bad: print('   MISMATCH', b)
