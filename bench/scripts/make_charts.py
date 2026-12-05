#!/usr/bin/env python3
"""Draw the RESULTS.md charts as SVG files from the native result files. Run from the
repository root:

    python3 bench/scripts/make_charts.py [--profile quick|full]   -> bench/results/charts/*.svg

Three figures per mode (the two modes never share a figure):
  time_vs_difficulty_limit<L>.svg   dot plot: µs/puzzle per dataset, datasets ordered by difficulty
  guesses_vs_time_limit<L>.svg      scatter: branch nodes per puzzle against µs/puzzle
  throughput_limit<L>.svg           bars: puzzles/s of our engine and of the fastest rival

Every value drawn is the floor (best pass over all rounds) of a row with status ok, tuned
build. Colours are the first three slots of the documented categorical palette, validated
all-pairs in light and dark mode (dataviz skill, scripts/validate_palette.js); each SVG
carries both sets and switches with the viewer's colour scheme. The tables in RESULTS.md are
the table view of these figures.
"""
import math, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import report

profile = sys.argv[sys.argv.index('--profile') + 1] if '--profile' in sys.argv else 'quick'
R = 'bench/results'
OUT = f'{R}/charts'
OURS = os.environ.get('CHART_OURS', 'apex')
OWN = {'apex', 'tdoku_port', 'tdoku_volume', 'faithful'}
SHORT = {'puzzles0_kaggle': 'kaggle', 'puzzles1_unbiased': 'unbiased', 'puzzles2_17_clue': '17_clue',
         'puzzles3_magictour_top1465': 'magictour', 'puzzles4_forum_hardest_1905': 'hardest_1905',
         'puzzles5_forum_hardest_1905_11+': '1905_11+', 'puzzles6_forum_hardest_1106': 'hardest_1106',
         'puzzles7_serg_benchmark': 'serg', 'puzzles8_gen_puzzles': 'gen_puzzles'}

CSS = '''
  .viz { --surface:#ffffff; --ink:#191919; --ink2:#666666; --grid:#e7e7e7; --axis:#c2c2c2;
         --s1:#257de0; --s2:#f47230; --s3:#00b894; }
  @media (prefers-color-scheme: dark) {
    .viz { --surface:#191919; --ink:#efefef; --ink2:#9c9c9c; --grid:#303030; --axis:#474747;
           --s1:#338ced; --s2:#e76624; --s3:#00a888; }
  }
  .viz text { font-family: system-ui, -apple-system, "Segoe UI", sans-serif; fill: var(--ink2); font-size: 12px; }
  .viz .title { fill: var(--ink); font-size: 15px; font-weight: 600; }
  .viz .name { fill: var(--ink); font-size: 12.5px; }
  .viz .val { fill: var(--ink); font-variant-numeric: tabular-nums; }
  .viz .tick { font-variant-numeric: tabular-nums; }
  .viz .grid { stroke: var(--grid); stroke-width: 1; }
  .viz .axis { stroke: var(--axis); stroke-width: 1; }
  .viz .dot { stroke: var(--surface); stroke-width: 2; }
  .viz .s1 { fill: var(--s1); } .viz .s2 { fill: var(--s2); } .viz .s3 { fill: var(--s3); }
'''


def esc(t):
    return str(t).replace('&', '&amp;').replace('<', '&lt;').replace('>', '&gt;')


def svg(w, h, body, label):
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {w} {h}" width="{w}" height="{h}" role="img" aria-label="{esc(label)}" class="viz">\n'
            f'<style>{CSS}</style>\n<rect width="{w}" height="{h}" fill="var(--surface)"/>\n' + '\n'.join(body) + '\n</svg>\n')


def sig(x):
    return f'{x:.3f}' if x < 10 else f'{x:.2f}' if x < 100 else f'{x:.1f}'


def compact(x):
    if x >= 1e6:
        return f'{x / 1e6:.2f}M'
    if x >= 1e4:
        return f'{x / 1e3:.0f}K'
    if x >= 1e3:
        return f'{x / 1e3:.1f}K'
    return f'{x:.0f}'


def legend(items, x, y):
    out = []
    for cls, text in items:
        out.append(f'<circle cx="{x + 5}" cy="{y - 4}" r="5" class="{cls}"/><text x="{x + 15}" y="{y}">{esc(text)}</text>')
        x += 15 + 6.6 * len(text) + 22
    return out


def logx(v, lo, hi, x0, x1):
    return x0 + (math.log10(v) - math.log10(lo)) / (math.log10(hi) - math.log10(lo)) * (x1 - x0)


def decades(lo, hi):
    d, out = lo, []
    while d <= hi * 1.0001:
        out.append(d)
        d *= 10
    return out


def tick_label(v):
    return f'{v:g}' if v < 1000 else f'{v / 1000:g}K'


rows = report.load([p for p in (f'{R}/native_{profile}_tuned.jsonl', f'{R}/native_{profile}_tuned_r2.jsonl', f'{R}/native_{profile}_tuned_r3.jsonl') if os.path.exists(p)])
rows = [r for r in rows if r.get('status') == 'ok']
env = (rows[0].get('env') or {}) if rows else {}
HW = 'Intel Xeon, AVX-512 (KVM guest, 4 vCPU), one pinned core'
commit = (next((r['env'].get('commit') for r in rows if r['solver'] == OURS and r.get('env')), '') or '')[:10]
FOOT = f'tuned build (-C target-cpu=native), {HW}; floor over all passes; commit {commit}'
os.makedirs(OUT, exist_ok=True)


def cells(limit):
    by = {}
    for r in rows:
        if r.get('limit') == limit:
            by.setdefault(r['dataset'], {})[r['solver']] = r
    return by


def difficulty_order(by):
    """Datasets by tdoku's branch nodes per puzzle in this mode, then by tdoku's time."""
    def key(ds):
        t = by[ds].get('tdoku') or by[ds].get('tdoku_port')
        return (t['guesses_per_puzzle'], t['best_us']) if t else (0, 0)
    return sorted(by, key=key)


def fastest_rival(c):
    riv = {k: v for k, v in c.items() if k not in OWN}
    return min(riv.values(), key=lambda r: r['best_us']) if riv else None


def chart_time(limit):
    by = cells(limit)
    order = [d for d in difficulty_order(by) if OURS in by[d]]
    if not order:
        return
    mode = 'first solution (limit 1)' if limit == 1 else 'uniqueness proof (limit 2)'
    W, left, right, top, rh = 800, 190, 96, 92, 34
    x0, x1 = left, W - right
    H = top + rh * len(order) + 62
    vals = [c[s]['best_us'] for c in by.values() for s in c if s in (OURS, 'tdoku')] + [fastest_rival(by[d])['best_us'] for d in order]
    lo = 10 ** math.floor(math.log10(min(vals)))
    hi = 10 ** math.ceil(math.log10(max(vals)))
    b = [f'<text x="16" y="26" class="title">Time per puzzle by dataset difficulty: {mode}</text>',
         f'<text x="16" y="45">µs per puzzle, log scale; datasets ordered by tdoku\'s guesses per puzzle (in brackets). Lower is faster.</text>']
    b += legend([('s1', 'apex (ours)'), ('s2', 'fastest rival on that dataset'), ('s3', 'tdoku (upstream C++)')], 16, 68)
    b.append(f'<text x="{W - 16}" y="{top - 10}" text-anchor="end">apex ÷ rival</text>')
    for d in decades(lo, hi):
        x = logx(d, lo, hi, x0, x1)
        b.append(f'<line x1="{x:.1f}" y1="{top}" x2="{x:.1f}" y2="{top + rh * len(order)}" class="grid"/>')
        b.append(f'<text x="{x:.1f}" y="{top + rh * len(order) + 18}" text-anchor="middle" class="tick">{tick_label(d)}</text>')
    b.append(f'<text x="{(x0 + x1) / 2:.1f}" y="{top + rh * len(order) + 38}" text-anchor="middle">µs per puzzle</text>')
    for i, ds in enumerate(order):
        c = by[ds]
        y = top + rh * i + rh / 2
        t = c.get('tdoku')
        g = (t or c[OURS])['guesses_per_puzzle']
        b.append(f'<text x="{x0 - 12}" y="{y + 4:.1f}" text-anchor="end" class="name">{esc(SHORT.get(ds, ds))} <tspan fill="var(--ink2)">({g:.2f})</tspan></text>')
        riv = fastest_rival(c)
        pts = [(c[OURS], 's1', 'apex')] + ([(riv, 's2', riv['solver'] + ' (fastest rival)')] if riv else []) + ([(t, 's3', 'tdoku')] if t else [])
        xs = [logx(r['best_us'], lo, hi, x0, x1) for r, _, _ in pts]
        b.append(f'<line x1="{min(xs):.1f}" y1="{y:.1f}" x2="{max(xs):.1f}" y2="{y:.1f}" class="axis"/>')
        for (r, cls, name), x in sorted(zip(pts, xs), key=lambda p: -p[1]):
            star = '' if r.get('returns_solution') else ' (returns no solution grid)'
            b.append(f'<circle cx="{x:.1f}" cy="{y:.1f}" r="6" class="dot {cls}"><title>{esc(name)}, {esc(SHORT.get(ds, ds))}: {sig(r["best_us"])} µs/puzzle{star}</title></circle>')
        if riv:
            b.append(f'<text x="{W - 16}" y="{y + 4:.1f}" text-anchor="end" class="val">{c[OURS]["best_us"] / riv["best_us"]:.2f}</text>')
    b.append(f'<text x="16" y="{H - 10}">{esc(FOOT)}</text>')
    open(f'{OUT}/time_vs_difficulty_limit{limit}.svg', 'w').write(svg(W, H, b, f'Time per puzzle by dataset, {mode}'))


# label positions for the datasets whose points sit close together: (dx, dy, anchor)
CANDIDATES = [(10, -8, 'start'), (10, 18, 'start'), (-10, -8, 'end'), (-10, 18, 'end'), (0, -14, 'middle'), (0, 26, 'middle'), (14, 5, 'start'), (-14, 5, 'end')]


def place_label(px, py, text, dots, boxes, xmax):
    """First label position around (px, py) whose box touches no dot and no earlier label."""
    w, h = 6.4 * len(text) + 4, 14
    best = None
    for dx, dy, anchor in CANDIDATES:
        x = px + dx
        bx0 = x if anchor == 'start' else x - w if anchor == 'end' else x - w / 2
        box = (bx0, py + dy - h + 3, bx0 + w, py + dy + 3)
        hits = sum(1 for cx, cy in dots if box[0] - 7 < cx < box[2] + 7 and box[1] - 7 < cy < box[3] + 7)
        hits += sum(2 for o in boxes if box[0] < o[2] and o[0] < box[2] and box[1] < o[3] and o[1] < box[3])
        hits += 4 * (box[2] > xmax)
        if best is None or hits < best[0]:
            best = (hits, x, py + dy, anchor, box)
        if hits == 0:
            break
    boxes.append(best[4])
    return best[1], best[2], best[3]


def chart_guesses(limit):
    by = cells(limit)
    series = [(OURS, 's1', 'apex (ours)'), ('tdoku_pr14', 's2', 'tdoku + PR #14'), ('tdoku', 's3', 'tdoku (upstream C++)')]
    pts = [(ds, s, cls, c[s]) for ds, c in by.items() for s, cls, _ in series if s in c]
    if not pts:
        return
    mode = 'first solution (limit 1)' if limit == 1 else 'uniqueness proof (limit 2)'
    W, H, left, right, top, bottom = 800, 470, 70, 40, 92, 70
    zero_w = 46                       # separate column for "no guesses at all"
    x0, x1, y0, y1 = left + zero_w, W - right, H - bottom, top
    gs = [r['guesses_per_puzzle'] for _, _, _, r in pts if r['guesses_per_puzzle'] > 0]
    ts = [r['best_us'] for _, _, _, r in pts]
    glo, ghi = 10 ** math.floor(math.log10(min(gs))), 10 ** math.ceil(math.log10(max(gs)))
    tlo, thi = 10 ** math.floor(math.log10(min(ts))), 10 ** math.ceil(math.log10(max(ts)))
    fy = lambda v: y0 - (math.log10(v) - math.log10(tlo)) / (math.log10(thi) - math.log10(tlo)) * (y0 - y1)
    fx = lambda g: left + zero_w / 2 - 6 if g <= 0 else logx(g, glo, ghi, x0, x1)
    b = [f'<text x="16" y="26" class="title">Guesses against time: {mode}</text>',
         f'<text x="16" y="45">One point per solver and dataset. Guesses = search nodes at which the solver had to branch, per puzzle. Both axes log.</text>']
    b += legend([(cls, name) for _, cls, name in series], 16, 68)
    for d in decades(tlo, thi):
        y = fy(d)
        b.append(f'<line x1="{left}" y1="{y:.1f}" x2="{x1}" y2="{y:.1f}" class="grid"/>')
        b.append(f'<text x="{left - 8}" y="{y + 4:.1f}" text-anchor="end" class="tick">{tick_label(d)}</text>')
    for d in decades(glo, ghi):
        x = fx(d)
        b.append(f'<line x1="{x:.1f}" y1="{y1}" x2="{x:.1f}" y2="{y0}" class="grid"/>')
        b.append(f'<text x="{x:.1f}" y="{y0 + 18}" text-anchor="middle" class="tick">{tick_label(d)}</text>')
    b.append(f'<line x1="{left}" y1="{y0}" x2="{x1}" y2="{y0}" class="axis"/>')
    b.append(f'<text x="{fx(0):.1f}" y="{y0 + 18}" text-anchor="middle" class="tick">0</text>')
    b.append(f'<text x="{(x0 + x1) / 2:.1f}" y="{y0 + 38}" text-anchor="middle">guesses per puzzle</text>')
    b.append(f'<text x="16" y="{top - 8}">µs per puzzle</text>')
    # one name per dataset, beside its tdoku point (the reference series)
    dots = [(fx(r['guesses_per_puzzle']), fy(r['best_us'])) for _, _, _, r in pts]
    boxes = []
    for ds, c in by.items():
        r = c.get('tdoku') or c.get(OURS)
        if r:
            name = SHORT.get(ds, ds)
            lx, ly, anchor = place_label(fx(r['guesses_per_puzzle']), fy(r['best_us']), name, dots, boxes, W - 8)
            b.append(f'<text x="{lx:.1f}" y="{ly:.1f}" text-anchor="{anchor}" class="name">{esc(name)}</text>')
    for ds, s, cls, r in sorted(pts, key=lambda p: p[1] == OURS):
        b.append(f'<circle cx="{fx(r["guesses_per_puzzle"]):.1f}" cy="{fy(r["best_us"]):.1f}" r="5.5" class="dot {cls}">'
                 f'<title>{esc(s)}, {esc(SHORT.get(ds, ds))}: {r["guesses_per_puzzle"]:.2f} guesses, {sig(r["best_us"])} µs/puzzle</title></circle>')
    b.append(f'<text x="16" y="{H - 10}">{esc(FOOT)}</text>')
    open(f'{OUT}/guesses_vs_time_limit{limit}.svg', 'w').write(svg(W, H, b, f'Guesses against time, {mode}'))


def chart_throughput(limit):
    by = cells(limit)
    order = [d for d in difficulty_order(by) if OURS in by[d] and fastest_rival(by[d])]
    if not order:
        return
    mode = 'first solution (limit 1)' if limit == 1 else 'uniqueness proof (limit 2)'
    W, left, right, top, rh, bar = 800, 250, 96, 92, 40, 11
    x0, x1 = left, W - right
    H = top + rh * len(order) + (54 if limit == 2 else 36)
    b = [f'<text x="16" y="26" class="title">Puzzles per second, one core: {mode}</text>',
         f'<text x="16" y="45">Each dataset has its own scale (the longer bar of a pair is full width); read the numbers at the bar ends.</text>']
    b += legend([('s1', 'apex (ours)'), ('s2', 'fastest rival on that dataset (named at left)')], 16, 68)
    b.append(f'<line x1="{x0}" y1="{top - 4}" x2="{x0}" y2="{top + rh * len(order) - 6}" class="axis"/>')
    for i, ds in enumerate(order):
        c = by[ds]
        riv = fastest_rival(c)
        a = c[OURS]
        y = top + rh * i
        m = max(a['best_pps'], riv['best_pps'])
        star = '' if riv.get('returns_solution') else '*'
        b.append(f'<text x="{x0 - 12}" y="{y + 12}" text-anchor="end" class="name">{esc(SHORT.get(ds, ds))}</text>')
        b.append(f'<text x="{x0 - 12}" y="{y + 27}" text-anchor="end">vs {esc(riv["solver"])}{star}</text>')
        for j, (r, cls, name) in enumerate(((a, 's1', 'apex'), (riv, 's2', riv['solver']))):
            w = max(4.0, r['best_pps'] / m * (x1 - x0))
            yy = y + 3 + j * (bar + 2)
            rr = min(4, w)
            path = f'M{x0},{yy} h{w - rr:.1f} a{rr},{rr} 0 0 1 {rr},{rr} v{bar - 2 * rr} a{rr},{rr} 0 0 1 -{rr},{rr} h-{w - rr:.1f} z'
            b.append(f'<path d="{path}" class="{cls}"><title>{esc(name)}, {esc(SHORT.get(ds, ds))}: {r["best_pps"]:,.0f} puzzles/s</title></path>')
            b.append(f'<text x="{x0 + w + 6:.1f}" y="{yy + bar - 1}" class="val">{compact(r["best_pps"])}</text>')
    if limit == 2:
        b.append(f'<text x="16" y="{H - 28}">* returns no solution grid in this mode (count only); apex always returns the solution.</text>')
    b.append(f'<text x="16" y="{H - 10}">{esc(FOOT)}</text>')
    open(f'{OUT}/throughput_limit{limit}.svg', 'w').write(svg(W, H, b, f'Puzzles per second, {mode}'))


for L in (1, 2):
    chart_time(L)
    chart_guesses(L)
    chart_throughput(L)
print('charts written to', OUT, sorted(os.listdir(OUT)))
