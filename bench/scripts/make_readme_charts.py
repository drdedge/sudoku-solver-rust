#!/usr/bin/env python3
"""Draw the README's charts as SVG files from the raw result files. Run from the repository root:

    python3 bench/scripts/make_readme_charts.py   -> docs/charts/*.svg

  summary.svg            comparisons ahead / level / behind: native (54) and browser (25)
  native_limit<L>.svg    per dataset: rival time ÷ apex time, lowest to highest single round over
                         the three conditions (AVX-512 flags, the same on transformed puzzles,
                         AVX2 flags), against the closest rival of each condition and against the
                         released tdoku
  browser_limit<L>.svg   per dataset: their median ÷ our median over the twelve browser rounds,
                         against the WebAssembly rival builds, the fastest correct npm package
                         and engine.js

The two modes never share a figure, and native and browser never share a scale. The rules are
those of bench/scripts/claim_facts.py (ratio = rival ÷ apex; closest rival = lowest fastest pass
among the solvers present in all three rounds; ahead = above 1.04 in every round, behind = below
1/1.04 in every round, otherwise level); the totals are asserted below so a chart cannot drift
from bench/results/round3_claim_facts.md, which is the table view of every figure here.
Colours: the first three slots of the documented categorical palette, validated all-pairs in
light and dark mode (dataviz skill, scripts/validate_palette.js).
"""
import collections, json, math, os

R = 'bench/results/'
OUT = 'docs/charts/'
OWN = {'apex', 'tdoku_port', 'tdoku_volume', 'faithful'}
CONDS = ['native_quick_tuned', 'native_quick_tuned_permuted', 'native_quick_portable']
ORDER = ['kaggle', 'unbiased', '17_clue', 'magictour_top1465', 'forum_hardest_1905', 'forum_hardest_1905_11+', 'forum_hardest_1106',
         'serg_benchmark', 'gen_puzzles']
short = lambda ds: ds.split('_', 1)[1]
verdict = lambda q: 'ahead' if min(q) > 1.04 else 'behind' if max(q) < 1 / 1.04 else 'level'

# ------------------------------------------------------------------ native
native = {1: {}, 2: {}}          # limit -> dataset -> {'closest': [ratios], 'tdoku': [ratios]}
count = collections.Counter()
for base in CONDS:
    d = collections.defaultdict(lambda: collections.defaultdict(dict))
    for i, f in enumerate([base + '.jsonl', base + '_r2.jsonl', base + '_r3.jsonl']):
        for l in open(R + f):
            r = json.loads(l)
            if r['status'] == 'ok':
                d[(short(r['dataset']), r['limit'])][r['solver']][i] = r['best_us']
    for (ds, lim), v in d.items():
        riv = {s: x for s, x in v.items() if len(x) == 3 and s not in OWN}
        best = min(riv, key=lambda s: min(riv[s].values()))
        q = [riv[best][i] / v['apex'][i] for i in range(3)]
        count[verdict(q)] += 1
        row = native[lim].setdefault(ds, {'closest': [], 'tdoku': []})
        row['closest'] += q
        row['tdoku'] += [v['tdoku'][i] / v['apex'][i] for i in range(3)]
assert (count['ahead'], count['level'], count['behind']) == (42, 12, 0), count
for lim, lo, hi in ((1, '1.16', '7.10'), (2, '1.21', '6.52')):
    t = [x for row in native[lim].values() for x in row['tdoku']]
    assert (f'{min(t):.2f}', f'{max(t):.2f}') == (lo, hi), (lim, min(t), max(t))

# ------------------------------------------------------------------ browser
WEB_ORDER = ['puzzles0_kaggle', 'puzzles2_17_clue', 'puzzles3_magictour_top1465', 'puzzles5_forum_hardest_1905_11+', 'puzzles6_forum_hardest_1106']
GROUPS = [['tdoku-sse41', 'tdoku-ssse3'], ['tdoku-sse41-firstsol'], ['rival-hydrosudoku-wasm', 'rival-fastdoku-wasm']]
OURS = 'rust-wasm-apex-simd'
browser = {'limit1': {}, 'limit2': {}}   # mode -> dataset -> {'wasm': [...], 'npm': [...], 'js': [...]}
wcount = collections.Counter()
for b in ('chromium', 'firefox'):
    rows = [r for r in json.load(open(f'{R}raw/web_{b}.json'))['results'] if r['status'] == 'ok']
    newest = max((r for r in rows if r['solver'] == OURS), key=lambda r: r['date'])['adapterNotes']['wasmSha256']
    big = {ds: max(r['n'] for r in rows if r['dataset'] == ds) for ds in WEB_ORDER}
    cells = collections.defaultdict(dict)
    for r in rows:
        if r['dataset'] in big and r['n'] == big[r['dataset']] and r['boundary'] == 'api':
            if r['solver'] == OURS and r['adapterNotes']['wasmSha256'] != newest:
                continue
            cells[(r['dataset'], r['mode'], r.get('round', 0))][r['solver']] = r
    for ds in WEB_ORDER:
        for mode in browser:
            row = browser[mode].setdefault(short(ds), {'wasm': [], 'npm': [], 'js': [], 'groups': [[] for _ in GROUPS]})
            mine = [c for (d2, m2, _), c in cells.items() if (d2, m2) == (ds, mode) and OURS in c]
            ours = [c[OURS]['medianUsPerPuzzle'] for c in mine]
            assert len(ours) == 6
            for g, ss in enumerate(GROUPS):
                row['groups'][g] += [c[s]['medianUsPerPuzzle'] / c[OURS]['medianUsPerPuzzle'] for c in mine for s in ss if s in c]
            one = lambda keep: [r for r in rows if keep(r) and r['dataset'] == ds and r['mode'] == mode and r['n'] == big[ds]]
            ej = one(lambda r: r['solver'] == 'engine-js')
            assert len(ej) == 1
            row['js'] += [ej[0]['medianUsPerPuzzle'] / x for x in ours]
            pkg = min(one(lambda r: r['group'] == 'competitor'), key=lambda r: r['medianUsPerPuzzle'])
            row['npm'] += [pkg['medianUsPerPuzzle'] / x for x in ours]
for mode in browser:
    for row in browser[mode].values():
        for q in row.pop('groups'):
            if q:
                wcount[verdict(q)] += 1
                row['wasm'] += q
assert (wcount['ahead'], wcount['level'], wcount['behind']) == (15, 10, 0), wcount

# ------------------------------------------------------------------ drawing
CSS = '''
  .viz { --surface:#ffffff; --ink:#191919; --ink2:#666666; --grid:#e7e7e7; --axis:#c2c2c2; --band:#efefef; --level:#c2c2c2; --on-level:#0b0b0b;
         --s1:#257de0; --s2:#f47230; --s3:#00b894; }
  @media (prefers-color-scheme: dark) {
    .viz { --surface:#191919; --ink:#efefef; --ink2:#9c9c9c; --grid:#303030; --axis:#474747; --band:#2a2a2a; --level:#5c5c5c; --on-level:#ffffff;
           --s1:#338ced; --s2:#e76624; --s3:#00a888; }
  }
  .viz text { font-family: system-ui, -apple-system, "Segoe UI", sans-serif; fill: var(--ink2); font-size: 13px; }
  .viz .title { fill: var(--ink); font-size: 16px; font-weight: 600; }
  .viz .name { fill: var(--ink); }
  .viz .tick { font-variant-numeric: tabular-nums; }
  .viz .grid { stroke: var(--grid); stroke-width: 1; }
  .viz .axis { stroke: var(--axis); stroke-width: 1; }
  .viz .band { fill: var(--band); }
  .viz .s1 { fill: var(--s1); } .viz .s2 { fill: var(--s2); } .viz .s3 { fill: var(--s3); } .viz .level { fill: var(--level); }
  .viz .on { fill: #ffffff; font-weight: 600; } .viz .on-level { fill: var(--on-level); font-weight: 600; }
'''
W, LEFT, RIGHT = 800, 206, 776
esc = lambda t: str(t).replace('&', '&amp;').replace('<', '&lt;').replace('>', '&gt;')
width = lambda text: 7.1 * len(text)        # rough advance of 13px system-ui


def svg(h, body, label):
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {h}" width="{W}" height="{h}" role="img" aria-label="{esc(label)}" class="viz">\n'
            f'<style>{CSS}</style>\n<rect width="{W}" height="{h}" fill="var(--surface)"/>\n' + '\n'.join(body) + '\n</svg>\n')


def legend(items, y, x=16):
    out = []
    for cls, text in items:
        out.append(f'<rect x="{x}" y="{y - 10}" width="16" height="8" rx="4" class="{cls}"/><text x="{x + 22}" y="{y}">{esc(text)}</text>')
        x += 22 + width(text) + 22
    return out


def ranges(title, label, rows, series, lo, hi, ticks):
    """One row per dataset, one pill per series from its lowest to its highest ratio, log scale."""
    x = lambda v: LEFT + (math.log(v) - math.log(lo)) / (math.log(hi) - math.log(lo)) * (RIGHT - LEFT)
    step, top = 14, 78
    rowh = step * len(series) + 14
    bottom = top + rowh * len(rows)
    body = [f'<text x="16" y="28" class="title">{esc(title)}</text>']
    body += legend([(cls, text) for cls, _, text in series] + [('level', 'within 4%: level')], 54)
    body.append(f'<rect x="{x(1 / 1.04):.1f}" y="{top}" width="{x(1.04) - x(1 / 1.04):.1f}" height="{bottom - top}" class="band"/>')
    for t in ticks:
        body.append(f'<line x1="{x(t):.1f}" y1="{top}" x2="{x(t):.1f}" y2="{bottom}" class="{"axis" if t == 1 else "grid"}"/>')
        body.append(f'<text x="{x(t):.1f}" y="{bottom + 20}" text-anchor="middle" class="tick">{t:g}×</text>')
    for i, (ds, row) in enumerate(rows.items()):
        y0 = top + rowh * i + 7
        body.append(f'<text x="{LEFT - 14}" y="{y0 + step * len(series) / 2 + 4:.1f}" text-anchor="end" class="name">{esc(ds)}</text>')
        for k, (cls, key, _) in enumerate(series):
            a, b = x(min(row[key])), x(max(row[key]))
            if b - a < 8:
                a, b = (a + b) / 2 - 4, (a + b) / 2 + 4
            assert LEFT <= a and b <= RIGHT, (ds, key, row[key])
            body.append(f'<rect x="{a:.1f}" y="{y0 + step * k + 3}" width="{b - a:.1f}" height="8" rx="4" class="{cls}"/>')
    return svg(bottom + 36, body, label)


def summary():
    """Two segmented bars, each its own whole: the count of comparisons ahead, level and behind."""
    body, y = legend([('s1', 'ahead: more than 4% faster in every round'), ('level', 'level'), ('s2', f"behind: {count['behind'] + wcount['behind']}")], 26, LEFT), 44
    for name, c in (('Native, 54 comparisons', count), ('Browser, 25 comparisons', wcount)):
        total, x = sum(c.values()), LEFT
        body.append(f'<text x="{LEFT - 14}" y="{y + 19}" text-anchor="end" class="name">{name}</text>')
        for cls, on, key in (('s1', 'on', 'ahead'), ('level', 'on-level', 'level'), ('s2', 'on', 'behind')):
            w = (RIGHT - LEFT) * c[key] / total
            if c[key]:
                body.append(f'<rect x="{x:.1f}" y="{y}" width="{w - 2:.1f}" height="28" rx="4" class="{cls}"/>'
                            f'<text x="{x + 10:.1f}" y="{y + 19}" class="{on}">{c[key]}</text>')
            x += w
        y += 44
    label = (f"Native: {count['ahead']} comparisons ahead, {count['level']} level, {count['behind']} behind of 54. "
             f"Browser: {wcount['ahead']} ahead, {wcount['level']} level, {wcount['behind']} behind of 25.")
    return svg(y, body, label)


def said(rows, key):
    return f"{min(min(r[key]) for r in rows.values()):.2f} to {max(max(r[key]) for r in rows.values()):.2f}"


os.makedirs(OUT, exist_ok=True)
files = {'summary.svg': summary()}
MODE = {1: 'First solution', 2: 'Uniqueness proof'}
for lim in (1, 2):
    rows = {ds: native[lim][ds] for ds in ORDER}
    files[f'native_limit{lim}.svg'] = ranges(
        f'{MODE[lim]}, native: rival time ÷ apex time', f'{MODE[lim]}, native, nine datasets. Rival time divided by apex time: closest rival '
        f'{said(rows, "closest")}, released tdoku {said(rows, "tdoku")}.', rows,
        [('s1', 'closest', 'closest rival'), ('s2', 'tdoku', 'tdoku')], 0.9, 8, [1, 1.5, 2, 3, 4, 6, 8])
    rows = browser[f'limit{lim}']
    files[f'browser_limit{lim}.svg'] = ranges(
        f'{MODE[lim]}, browser: their time ÷ apex time', f'{MODE[lim]}, WebAssembly in Chromium and Firefox, five datasets. Their median time divided by '
        f'ours: WebAssembly builds of tdoku, hydrosudoku and fastdoku {said(rows, "wasm")}, fastest correct npm package {said(rows, "npm")}, engine.js {said(rows, "js")}.',
        rows, [('s1', 'wasm', 'tdoku, hydrosudoku, fastdoku in WebAssembly'), ('s2', 'npm', 'fastest npm package'), ('s3', 'js', 'engine.js')],
        0.6, 50, [1, 2, 5, 10, 20, 50])
for name, text in files.items():
    open(OUT + name, 'w').write(text)
    print(OUT + name)
