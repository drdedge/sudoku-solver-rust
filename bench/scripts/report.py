#!/usr/bin/env python3
"""Turn sbench JSON lines into markdown tables. One table per (dataset, mode, n, permute):
modes are never mixed, and rows measured on different puzzle sets never share a table.

usage: report.py [--out FILE] [--solvers a,b] [--tags tuned,portable] [--matrix 1] [--ours name] file.jsonl [...]
--matrix 1 prints one compact standings table per (mode, build, permutation): datasets down,
solvers across, median µs/puzzle, fastest in bold, plus leader and our ratio to the leader.
Rows that repeat (solver, build tag, dataset, mode, n, permute) are rounds of one cell and are pooled.
"""
import json, sys, collections

def load(paths):
    """Rows of the given files. A (solver, build, dataset, mode, n, permute) cell measured in
    several process-level rounds (several files, or several lines) becomes one row: its passes
    are pooled, `best_us` is the floor over all passes of all rounds, `median_us` the median
    over all passes, `rounds` the number of rounds and `round_best_us` each round's own best.
    A cell with any round that is not `ok` keeps that status: correctness gates results."""
    groups = collections.OrderedDict()
    for p in paths:
        for line in open(p):
            line = line.strip()
            if not line.startswith('{'):
                continue
            r = json.loads(line)
            env = r.get('env', {})
            key = (r['solver'], env.get('build_tag', ''), r['dataset'], r.get('limit'), r.get('n'), r.get('permute', 0))
            groups.setdefault(key, []).append(r)
    out = []
    for rs in groups.values():
        bad = [r for r in rs if r.get('status') != 'ok']
        if bad:
            r = dict(bad[0]); r['rounds'] = len(rs)
            out.append(r)
            continue
        r = dict(rs[-1])
        passes = [x for q in rs for x in q['pass_ns']]
        n = r['n']
        srt = sorted(passes)
        med = srt[len(srt) // 2] if len(srt) % 2 else (srt[len(srt) // 2 - 1] + srt[len(srt) // 2]) / 2
        r['pass_ns'], r['passes'], r['rounds'] = passes, len(passes), len(rs)
        r['best_us'], r['median_us'] = srt[0] / n / 1000, med / n / 1000
        r['best_pps'], r['median_pps'] = n * 1e9 / srt[0], n * 1e9 / med
        r['round_best_us'] = [q['best_us'] for q in rs]
        r['commits'] = sorted({(q.get('env') or {}).get('commit') or '?' for q in rs})
        out.append(r)
    return out

def fmt(x, nd=2):
    return '—' if x is None else f'{x:,.{nd}f}'

def tables(rows, solvers=None, tags=None):
    out = []
    groups = collections.OrderedDict()
    for r in rows:
        tag = r.get('env', {}).get('build_tag', '')
        if solvers and r['solver'] not in solvers: continue
        if tags and tag not in tags: continue
        groups.setdefault((r['dataset'], r.get('limit'), r.get('n'), r.get('permute', 0)), []).append(r)
    for (ds, limit, n, permute), rs in sorted(groups.items(), key=lambda kv: (kv[0][0], kv[0][1] or 0)):
        mode = 'first solution (limit 1)' if limit == 1 else 'uniqueness proof (limit 2)'
        sample = next((r.get('sample') for r in rs if r.get('sample')), '?')
        ntot = next((r.get('n_total') for r in rs if r.get('n_total')), None)
        what = f'all {n:,} puzzles' if sample == 'all' else f'{n:,} of {ntot:,} puzzles ({sample} sample)'
        out.append(f'\n#### {ds} — {mode} — {what}' + (f' — permuted, seed {permute}' if permute else '') + '\n')
        out.append('| solver | build | µs/puzzle (median) | µs (best) | puzzles/s (median) | guesses/puzzle | no-guess % | returns solution | status |')
        out.append('|---|---|---:|---:|---:|---:|---:|:-:|---|')
        ok = sorted([r for r in rs if r['status'] == 'ok'], key=lambda r: r['median_us'])
        bad = [r for r in rs if r['status'] != 'ok']
        for r in ok:
            g = r['guesses_per_puzzle']
            out.append(f"| {r['solver']} | {r['env'].get('build_tag') or '-'} | {fmt(r['median_us'], 3)} | {fmt(r['best_us'], 3)} | {fmt(r['median_pps'], 0)} | {fmt(g)} | {fmt(r['no_guess_pct'], 1)} | {'yes' if r['returns_solution'] else 'no'} | ok, {r['passes']} passes |")
        for r in bad:
            out.append(f"| {r['solver']} | {r.get('env', {}).get('build_tag') or '-'} | — | — | — | — | — | — | **{r['status']}**: {r.get('detail', '')[:160]} |")
    return '\n'.join(out)

def sig(x):
    return '—' if x is None else (f'{x:.3f}' if x < 10 else f'{x:.2f}' if x < 100 else f'{x:.1f}')

def matrix(rows, solvers=None, tags=None, ours=None, metric='best_us'):
    """Compact standings. A cell is µs/puzzle by `metric` (`best_us`: the floor over all
    passes of all rounds; `median_us`); a status other than ok is printed instead of a number.
    '*' marks rows where the solver returns no solution grid (count only)."""
    what = 'best (floor) µs/puzzle' if metric == 'best_us' else 'median µs/puzzle'
    out = []
    groups = collections.OrderedDict()
    for r in rows:
        tag = r.get('env', {}).get('build_tag', '')
        if tags and tag not in tags: continue
        if solvers and r['solver'] not in solvers: continue
        groups.setdefault((r.get('limit'), tag, r.get('permute', 0)), []).append(r)
    for (limit, tag, permute), rs in sorted(groups.items(), key=lambda kv: (kv[0][1], kv[0][0] or 0, kv[0][2])):
        mode = 'first solution (limit 1)' if limit == 1 else 'uniqueness proof (limit 2)'
        cols = solvers or sorted({r['solver'] for r in rs})
        cols = [c for c in cols if any(r['solver'] == c for r in rs)]
        dsets = list(collections.OrderedDict(((r['dataset'], r.get('n')), None) for r in rs))
        out.append(f"\n#### {mode} — build `{tag or '-'}`" + (f' — permuted (seed {permute})' if permute else ' — file order, original orientation') + f' — {what}\n')
        out.append('| dataset (puzzles timed) | ' + ' | '.join(cols) + ' | leader | ' + (f'{ours} ÷ leader |' if ours else ''))
        out.append('|---|' + '---:|' * len(cols) + '---|' + ('---:|' if ours else ''))
        for ds, n in dsets:
            cell = {r['solver']: r for r in rs if r['dataset'] == ds and r.get('n') == n}
            ok = {k: v for k, v in cell.items() if v['status'] == 'ok'}
            if not cell: continue
            lead = min(ok, key=lambda k: ok[k][metric]) if ok else None
            line = f'| {ds} ({n:,}) |' if n else f'| {ds} |'
            for c in cols:
                r = cell.get(c)
                if r is None: line += ' |'
                elif r['status'] != 'ok': line += f" {r['status']} |"
                else:
                    t = sig(r[metric]) + ('' if r.get('returns_solution') else '*')
                    line += f' **{t}** |' if c == lead else f' {t} |'
            line += f' {lead} |' if lead else ' — |'
            if ours:
                line += f" {ok[ours][metric] / ok[lead][metric]:.2f} |" if ours in ok and lead else ' — |'
            out.append(line)
    return '\n'.join(out)

def env_block(rows):
    seen, out = set(), []
    for r in rows:
        e = r.get('env')
        if not e: continue
        k = (e.get('build_tag'), e.get('commit'), e.get('rustflags'), e.get('ffi_build'))
        if k in seen: continue
        seen.add(k)
        out.append(f"- build `{e.get('build_tag') or '-'}`: {e.get('cpu')} ({e.get('cpu_model_id')}, {e.get('cpu_mhz')} MHz, {e.get('nproc')} vCPU, hypervisor={e.get('hypervisor')}), ISA: {e.get('isa')}; "
                   f"{e.get('rustc')}, RUSTFLAGS=`{e.get('rustflags')}`, profile `{e.get('profile')}`, target features `{e.get('target_features')}`; "
                   f"C/C++ solvers: {e.get('ffi_build') or 'not linked'}; commit `{e.get('commit')}`{' (dirty tree)' if e.get('dirty') else ''}; kernel {e.get('kernel')}; pinned to cpu {r.get('cpu')}")
    return '\n'.join(out)

if __name__ == '__main__':
    a = sys.argv[1:]
    opt = {}
    while a and a[0].startswith('--'):
        opt[a[0][2:]] = a[1]; a = a[2:]
    rows = load(a)
    sel = opt.get('solvers', '').split(',') if opt.get('solvers') else None
    tg = opt.get('tags', '').split(',') if opt.get('tags') else None
    if opt.get('matrix'):
        text = matrix(rows, sel, tg, opt.get('ours')) + '\n'
    else:
        text = '### Measurement environment\n\n' + env_block(rows) + '\n' + tables(rows, sel, tg) + '\n'
    if 'out' in opt: open(opt['out'], 'w').write(text)
    else: sys.stdout.write(text)
