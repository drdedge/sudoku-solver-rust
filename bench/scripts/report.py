#!/usr/bin/env python3
"""Turn sbench JSON lines into markdown tables. One table per (dataset, mode, n, permute):
modes are never mixed, and rows measured on different puzzle sets never share a table.

usage: report.py [--out FILE] [--solvers a,b] [--tags tuned,portable] file.jsonl [...]
The last row wins when (solver, build tag, dataset, mode, n, permute) repeats.
"""
import json, sys, collections

def load(paths):
    rows = collections.OrderedDict()
    for p in paths:
        for line in open(p):
            line = line.strip()
            if not line.startswith('{'):
                continue
            r = json.loads(line)
            env = r.get('env', {})
            key = (r['solver'], env.get('build_tag', ''), r['dataset'], r.get('limit'), r.get('n'), r.get('permute', 0))
            rows[key] = r
    return list(rows.values())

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
    text = '### Measurement environment\n\n' + env_block(rows) + '\n' + tables(rows, opt.get('solvers', '').split(',') if opt.get('solvers') else None, opt.get('tags', '').split(',') if opt.get('tags') else None) + '\n'
    if 'out' in opt: open(opt['out'], 'w').write(text)
    else: sys.stdout.write(text)
