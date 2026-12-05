#!/usr/bin/env python3
"""Assemble BENCHMARK.md from the result files. Run from the repository root:

    python3 bench/scripts/make_benchmark_md.py [--profile quick|full] > BENCHMARK.md

Inputs (all optional except the tuned native file):
  bench/results/native_<profile>_tuned.jsonl            native matrix, tuned build
  bench/results/native_<profile>_portable.jsonl         native matrix, portable build
  bench/results/native_<profile>_tuned_permuted.jsonl   same, puzzles randomly transformed
  bench/results/native_<profile>_tuned_rest.jsonl       the remaining comparison solvers
  bench/results/differential.jsonl                      differential test
  bench/results/tdoku_bench_summary.md                  tdoku's own run_benchmark, same machine
  bench/web/RESULTS_PRELIM.md                           browser tables (bench/web/report.mjs)
Nothing is typed in by hand: every number in the output comes from one of these files.
"""
import collections, json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import report

profile = 'quick'
if '--profile' in sys.argv:
    profile = sys.argv[sys.argv.index('--profile') + 1]
R = 'bench/results'
OURS = [s for s in os.environ.get('OURS', 'tdoku_port').split(',') if s]


def rows_of(name):
    p = f'{R}/{name}'
    return report.load([p]) if os.path.exists(p) else []


def env_lines(rows):
    seen, out = set(), []
    for r in rows:
        e = r.get('env') or {}
        k = (e.get('build_tag'), e.get('rustflags'), e.get('ffi_build'))
        if k in seen:
            continue
        seen.add(k)
        commits = sorted({(x.get('env') or {}).get('commit', '?')[:10] + ('+dirty' if (x.get('env') or {}).get('dirty') else '')
                          for x in rows if (x.get('env') or {}).get('build_tag') == e.get('build_tag')})
        out.append(f"- build `{e.get('build_tag')}`: {e.get('rustc')}, RUSTFLAGS=`{e.get('rustflags')}`, profile `{e.get('profile')}`; "
                   f"C/C++ solvers: {e.get('ffi_build') or 'not linked'}; repository commit(s) at run time: {', '.join(commits)}")
    e = (rows[0].get('env') or {}) if rows else {}
    head = (f"- CPU: {e.get('cpu')} ({e.get('cpu_model_id')}), {e.get('nproc')} vCPU, KVM guest; ISA extensions used: {e.get('isa')}\n"
            f"- kernel {e.get('kernel')}; every timed process pinned to core {rows[0].get('cpu') if rows else '?'}; one timing job at a time (`flock /tmp/sudoku-bench.lock`)")
    return head + '\n' + '\n'.join(out)


def leaders(rows, ours):
    """Per (mode, dataset): leader among solvers that are not ours, and each of ours over it."""
    out = []
    for limit in (1, 2):
        mode = 'first solution (limit 1)' if limit == 1 else 'uniqueness proof (limit 2)'
        out.append(f'\n**{mode}**\n')
        out.append('| dataset | fastest rival | µs/puzzle | ' + ' | '.join(f'{o} µs | {o} ÷ rival' for o in ours) + ' |')
        out.append('|---|---|---:|' + '---:|---:|' * len(ours))
        dsets = list(collections.OrderedDict((r['dataset'], None) for r in rows))
        for ds in dsets:
            cell = {r['solver']: r for r in rows if r['dataset'] == ds and r.get('limit') == limit and r['status'] == 'ok'}
            rivals = {k: v for k, v in cell.items() if k not in ours and k != 'faithful'}
            if not rivals:
                continue
            lead = min(rivals, key=lambda k: rivals[k]['median_us'])
            star = '' if rivals[lead].get('returns_solution') else '*'
            line = f"| {ds} | {lead}{star} | {report.sig(rivals[lead]['median_us'])} |"
            for o in ours:
                if o in cell:
                    line += f" {report.sig(cell[o]['median_us'])} | {cell[o]['median_us'] / rivals[lead]['median_us']:.2f} |"
                else:
                    line += ' — | — |'
            out.append(line)
    return '\n'.join(out)


def differential():
    p = f'{R}/differential.jsonl'
    if not os.path.exists(p):
        return 'not run yet'
    per, bad, runs = collections.Counter(), [], 0
    for line in open(p):
        if not line.startswith('{'):
            continue
        r = json.loads(line)
        runs += 1
        if r['status'] != 'ok':
            bad.append(f"{r['solver']} / {r['dataset']} / limit {r.get('limit')}: {r['status']}")
        else:
            per[r['solver']] += r.get('n', 0)
    out = [f'{runs} runs (solver x dataset x mode), {len(bad)} not ok.', '', '| solver | puzzle-solves validated (both modes) |', '|---|---:|']
    out += [f'| {s} | {n:,} |' for s, n in per.items()]
    out += [f'- **{b}**' for b in bad]
    return '\n'.join(out)


def include(path, skip_title=True):
    if not os.path.exists(path):
        return None
    t = open(path).read().strip().split('\n')
    if skip_title and t and t[0].startswith('# '):
        t = t[1:]
    return '\n'.join(('#' + l) if l.startswith('#') else l for l in t).strip()


tuned = rows_of(f'native_{profile}_tuned.jsonl')
portable = rows_of(f'native_{profile}_portable.jsonl')
permuted = rows_of(f'native_{profile}_tuned_permuted.jsonl')
rest = rows_of(f'native_{profile}_tuned_rest.jsonl')
ours = [o for o in OURS if any(r['solver'] == o for r in tuned)]
main = ours[0] if ours else None

print(f'''# BENCHMARK — current standings

Generated by `bench/scripts/make_benchmark_md.py --profile {profile}` from the files in
`bench/results/`; nothing here is typed by hand. How the numbers are produced, and how to
reproduce them, is in [`bench/README.md`](bench/README.md). Decisions are in
[`DECISIONS.md`](DECISIONS.md).

Reading rules:

- **Two modes, never compared with each other.** *First solution* (`limit 1`) and *uniqueness
  proof* (`limit 2`: find a solution and prove there is no second) are different workloads.
- A `*` after a number means the solver **returned no solution grid** in that mode (count
  only). Upstream tdoku, hydrosudoku and fastdoku do this at limit 2; our engines always
  return the solution. `tdoku_cc_fs` and `tdoku_pr14_fs` are the C++ solvers patched to keep
  the first solution, so that the comparison can also be made like for like.
- Every answer of every pass is validated against the golden files; a row with a wrong
  answer, a timeout or a crash shows that status instead of a number and is excluded.
- Numbers are median µs/puzzle over whole passes on one pinned core, parsing and solution
  output included. The machine is a shared 4-vCPU cloud guest: differences under about 10%
  between two rows are within run-to-run noise unless a section says otherwise.

## Environment

{env_lines(tuned + portable)}
- datasets: tdoku commit af42618 `data/puzzles0..8`, unchanged (sha256 in `bench/data/SHA256SUMS`),
  plus `bench/data/mixed` and `bench/data/props`.

## The field and its licences

Solver licences were recorded before any implementation was read
([`bench/LICENSES.md`](bench/LICENSES.md)). Code is ported only from BSD-2-Clause sources
(tdoku, tdoku PR #14) with attribution; everything else is run as a black box.

| solver id | what | licence | in our binary as |
|---|---|---|---|
| `tdoku` | tdoku af42618, `TdokuSolverDpllTriadSimd` (Tom Dillon, 2019-2023) | BSD-2-Clause | C++, linked |
| `tdoku_pr14` | tdoku pull request #14, e1098a5 (branch-volume heuristic, 2026) | BSD-2-Clause | C++, linked |
| `hydrosudoku` | hydrosudoku 567ac27 (2026) | BSD-2-Clause | Rust crate |
| `fastdoku` | fastdoku 93250e4 (2026) | BSD-2-Clause | Rust crate |
| `jczsolve` | JCZSolve 1.0 (zhouyundong_2012, champagne, JasonLion) | none stated | C, linked |
| `sk_bforce2` | SK_BFORCE2 (G. Penet) | GPL-3.0 | C++, linked |
| `fsss2`, `fsss2_locked` | fsss2 (M. Dobrichev) | none stated | C++, linked |
| `rust_sudoku` | crate `sudoku` 0.7 (Emerentius) | AGPL-3.0 | cdylib |
| others (`jsolve`, `fsss`, `bb_sudoku`, `kudoku`, `fast_solv_9r2`, `zerodoku`, `norvig`, `lhl_sudoku`, `minisat_*`, `tdev_*`) | tdoku's remaining comparison solvers | see licence file | C/C++, linked |
| `faithful` | Rust port of the app's `engine.js` (baseline) | ours | Rust |
| `tdoku_port` | our Rust port of tdoku (strong baseline) | ours, BSD-2 attribution | Rust |

The comparison archives contain GPL, AGPL, non-commercial and unlicensed code: they are
fetched and built locally by the scripts, never committed and never distributed.
''')

if main:
    print('## Where we stand against the fastest rival, per dataset\n')
    print(f'Build `tuned`, {profile} profile. "Rival" = every solver that is not ours.')
    print(leaders(tuned, ours))

print('\n## Native standings, tuned build (`-C target-cpu=native`)\n')
print(report.matrix(tuned, None, None, main))
if portable:
    print('\n## Native standings, portable build (`-C target-cpu=x86-64-v3`: AVX2, no AVX-512)\n')
    print(report.matrix(portable, None, None, main))
if permuted:
    print('\n## Native standings, tuned build, puzzles randomly transformed\n')
    print('Each puzzle is relabelled, its rows/columns permuted within bands/stacks, bands/stacks permuted and possibly transposed '
          '(a validity-preserving transformation; the golden answer is transformed with it). A solver tuned to the orientation or '
          'clue order of the benchmark files would lose here.')
    print(report.matrix(permuted, None, None, main))
if rest:
    print('\n## The remaining comparison solvers (tuned build, capped samples)\n')
    print(report.matrix(rest, None, None, None))

print('\n## Correctness: differential test\n')
print('Every puzzle of all nine datasets, `mixed` and `props`, in both modes, compared with the golden answers '
      '(count, and the grid where one is returned); `bench/scripts/differential.sh`.\n')
print(differential())

t = include(f'{R}/tdoku_bench_summary.md')
if t:
    print("\n## Cross-check: the same solvers in tdoku's own harness\n")
    print("tdoku's `run_benchmark` on the same machine (different sampling: 250,000 puzzles drawn with replacement and randomly "
          'permuted; no validation in the timed run). It is here to show that our harness and tdoku\'s agree on the order of the '
          'solvers; full tables are in [`bench/results/tdoku_bench_summary.md`](bench/results/tdoku_bench_summary.md).\n')
    keep, on = [], False
    for line in t.split('\n'):
        if line.startswith('### 1. Overview'):
            on = True
            continue
        if on and line.startswith('### '):
            break
        if on:
            keep.append(line)
    print('\n'.join(keep).strip())

w = include('bench/web/RESULTS_PRELIM.md')
print('\n## Browser standings\n')
if w:
    print(w)
else:
    print('The browser matrix (Chromium, Firefox, WebKitGTK, Node; wasm builds of tdoku and of our engines; 26 npm packages) is '
          'produced by `bench/web/run_matrix.mjs` and `bench/web/report.mjs`; see `bench/web/TOOLCHAIN.md` and '
          '`bench/web/COMPETITORS.md`. No table has been generated yet.')
