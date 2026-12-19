#!/usr/bin/env python3
"""Assemble BENCHMARK.md from the result files. Run from the repository root:

    python3 bench/scripts/make_benchmark_md.py [--profile quick|full] > BENCHMARK.md

Inputs (all optional except the tuned native file):
  bench/results/native_<profile>_tuned.jsonl            native matrix, tuned build
  bench/results/native_<profile>_tuned_r2|_r3.jsonl     repeat rounds of the leaders (pooled)
  bench/results/native_<profile>_portable.jsonl         native matrix, portable build
  bench/results/native_<profile>_tuned_permuted.jsonl   same, puzzles randomly transformed
  bench/results/native_<profile>_tuned_rest.jsonl       the remaining comparison solvers
  bench/results/differential.jsonl                      differential test, baselines and rivals
  bench/results/differential_apex.jsonl                 differential test, final engine
  bench/results/tdoku_bench_summary.md                  tdoku's own run_benchmark, same machine
Nothing is typed in by hand: every number in the output comes from one of these files.
"""
import collections, json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import report

profile = 'quick'
if '--profile' in sys.argv:
    profile = sys.argv[sys.argv.index('--profile') + 1]
R = 'bench/results'
OURS = [s for s in os.environ.get('OURS', 'apex,tdoku_port,faithful').split(',') if s]
OWN = set(OURS) | {'tdoku_volume', 'faithful'}


def rows_of(*names):
    ps = [f'{R}/{n}' for n in names if os.path.exists(f'{R}/{n}')]
    return report.load(ps) if ps else []


def ffi_text(e):
    fl = e.get('ffi_flavour')
    if not fl:
        return 'not linked'
    import subprocess
    try:
        cv = subprocess.run(['clang', '--version'], capture_output=True, text=True).stdout.split('\n')[0].strip()
    except OSError:
        cv = 'clang'
    return f"{cv}, `-O3 -march={'x86-64-v3' if fl == 'v3' else 'native'}` (`bench/scripts/build_tdoku.sh`)"


def env_lines(rows):
    seen, out = set(), []
    for r in rows:
        e = r.get('env') or {}
        k = (e.get('build_tag'), e.get('rustflags'))
        if k in seen or not e.get('ffi_flavour'):
            continue
        seen.add(k)
        commits = sorted({c[:10] for x in rows if (x.get('env') or {}).get('build_tag') == e.get('build_tag')
                          for c in (x.get('commits') or [(x.get('env') or {}).get('commit', '?')])})
        out.append(f"- build `{e.get('build_tag')}`: {e.get('rustc')}, RUSTFLAGS=`{e.get('rustflags')}`, profile `{e.get('profile')}`; "
                   f"C/C++ solvers: {ffi_text(e)}; repository `HEAD` while its rows were measured: {', '.join(commits)} "
                   f"(the sources of everything timed were compared across them: see `RESULTS.md`, Environment)")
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
        out.append('| dataset | fastest rival | its floor µs/puzzle | ' + ' | '.join(f'{o} µs | {o} ÷ rival' for o in ours) + ' |')
        out.append('|---|---|---:|' + '---:|---:|' * len(ours))
        dsets = list(collections.OrderedDict((r['dataset'], None) for r in rows))
        for ds in dsets:
            cell = {r['solver']: r for r in rows if r['dataset'] == ds and r.get('limit') == limit and r['status'] == 'ok'}
            rivals = {k: v for k, v in cell.items() if k not in OWN}
            if not rivals:
                continue
            lead = min(rivals, key=lambda k: rivals[k]['best_us'])
            star = '' if rivals[lead].get('returns_solution') else '*'
            line = f"| {ds} | {lead}{star} | {report.sig(rivals[lead]['best_us'])} |"
            for o in ours:
                if o in cell:
                    line += f" {report.sig(cell[o]['best_us'])} | {cell[o]['best_us'] / rivals[lead]['best_us']:.2f} |"
                else:
                    line += ' — | — |'
            out.append(line)
    return '\n'.join(out)


def differential():
    out = []
    p = f'{R}/differential_apex.jsonl'
    if os.path.exists(p):
        per, bad, runs, commits = collections.Counter(), [], 0, set()
        for line in open(p):
            if not line.startswith('{'):
                continue
            r = json.loads(line)
            runs += 1
            commits.add(((r.get('env') or {}).get('commit') or '?')[:10])
            if r.get('status') != 'ok':
                bad.append(f"{r.get('flavour')} / {r.get('solver')} / {r.get('dataset')} / limit {r.get('limit')}: {r.get('status')}")
            else:
                per[(r['solver'], r.get('flavour'))] += r.get('n', 0)
        names = {'tuned': 'tuned (AVX-512)', 'portable': 'portable (x86-64-v3)', 'permuted': 'tuned, every puzzle randomly transformed'}
        out += [f'Final engine (`bench/results/differential_apex.jsonl`, repository `HEAD` while it ran: {", ".join(sorted(commits))}; engine sources identical in all of them): {runs} runs (solver x build x dataset x mode), **{len(bad)} not ok**.', '',
                '| solver | build | puzzle-solves validated (both modes) |', '|---|---|---:|']
        out += [f'| {s} | {names.get(f, f)} | {n:,} |' for (s, f), n in per.items()]
        out += [f'- **{b}**' for b in bad] + ['']
    p = f'{R}/differential.jsonl'
    if os.path.exists(p):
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
        out += [f'Baselines and rivals (`bench/results/differential.jsonl`): {runs} runs (solver x dataset x mode), **{len(bad)} not ok**.', '',
                '| solver | puzzle-solves validated (both modes) |', '|---|---:|']
        out += [f'| {s} | {n:,} |' for s, n in per.items()]
        out += [f'- **{b}**' for b in bad]
    return '\n'.join(out) if out else 'not run yet'


def include(path, skip_title=True):
    if not os.path.exists(path):
        return None
    t = open(path).read().strip().split('\n')
    if skip_title and t and t[0].startswith('# '):
        t = t[1:]
    return '\n'.join(('#' + l) if l.startswith('#') else l for l in t).strip()


tuned = rows_of(f'native_{profile}_tuned.jsonl', f'native_{profile}_tuned_r2.jsonl', f'native_{profile}_tuned_r3.jsonl')
portable = rows_of(f'native_{profile}_portable.jsonl', f'native_{profile}_portable_r2.jsonl', f'native_{profile}_portable_r3.jsonl')
permuted = rows_of(f'native_{profile}_tuned_permuted.jsonl', f'native_{profile}_tuned_permuted_r2.jsonl', f'native_{profile}_tuned_permuted_r3.jsonl')
rest = rows_of(f'native_{profile}_tuned_rest.jsonl')
ours = [o for o in OURS if any(r['solver'] == o for r in tuned)]
main = ours[0] if ours else None

print(f'''# BENCHMARK — the benchmark and the standings of the field

Generated by `bench/scripts/make_benchmark_md.py --profile {profile}` from the files in
`bench/results/`; no number here is typed by hand. This file describes the benchmark and
shows where the solvers of the field stand on it. Method in full and reproduction:
[`bench/README.md`](bench/README.md). Result tables in full (rounds, permuted puzzles,
portable build, larger samples, per-dataset detail, figures, browser):
[`RESULTS.md`](RESULTS.md). Decisions: [`DECISIONS.md`](DECISIONS.md). What may be claimed:
[`CLAIM.md`](CLAIM.md). Schoku and gss were added to the field later and timed on a second CPU model; they
are not in the tables of this file, their tables are in
[`bench/results/gss_schoku_facts.md`](bench/results/gss_schoku_facts.md). The closest rivals were
timed again on that second machine, with other verdict counts:
[`bench/results/cpu207_facts.md`](bench/results/cpu207_facts.md). The same builds on a third machine
(AMD Zen 5), before and after decision D53:
[`bench/results/zen5_facts.md`](bench/results/zen5_facts.md). The AVX2 rows of `apex` in this file
were timed before D53, when the AVX2 build ran the previous default; it now runs
`apex_cm_cv1_b32_l55`.

Reading rules:

- **Two modes, never compared with each other.** *First solution* (`limit 1`) and *uniqueness
  proof* (`limit 2`: find a solution and prove there is no second) are different workloads.
- A `*` after a number means the solver **returned no solution grid** in that mode (count
  only). Upstream tdoku, hydrosudoku, fastdoku and Sudoku Race do this at limit 2; our engines always
  return the solution. `tdoku_cc_fs` and `tdoku_pr14_fs` are the C++ solvers patched to keep
  the first solution, so that the comparison can also be made like for like.
- Every answer of every pass is validated against the golden files; a row with a wrong
  answer, a timeout or a crash shows that status instead of a number and is excluded.
- Numbers are µs/puzzle over whole passes on one pinned core, parsing and solution output
  included. Cells show the **floor**: the fastest pass among all passes of all rounds of
  that cell (a round is one process per solver, dataset and mode).
- **Noise.** The machine is a shared 4-vCPU cloud guest. In repeated identical runs 17-28%
  of processes were 6-64% slow for their whole duration (`research/lang_os/REPORT.md`), so
  a median of one process can be off by tens of percent while the floor repeats. With three
  rounds the floor still leaves about 3.5% (easy datasets) to 1.5% (hard datasets)
  unresolved, plus up to 1.4% of code-layout bias between two different binaries: ratios
  between 0.96 and 1.04 are ties. Leaders have up to three rounds; every other cell has one.

## What the benchmark is

- **Unit of work**: one call on an 81-character puzzle string, returning the number of
  solutions up to the limit and the first solution as 81 characters; parsing and output are
  inside the timed region for every solver, as in tdoku's `run_benchmark`.
- **Datasets**: the nine files of tdoku's benchmark, unchanged, in file order (stride sample
  when capped), and again with every puzzle randomly transformed (`--permute`).
- **Per row**: a fresh process pinned to one core; a qualification pass that validates every
  answer against golden files and times every puzzle on its own; warm-up passes; timed
  passes (`quick` profile: at least 5 and 250 ms; `full`: at least 9 and 1 s; the count is in
  every row); every pass validated again; a 2 s per-puzzle watchdog. A wrong answer, timeout
  or crash is printed in place of the number.
- **Recorded with every row**: every pass time, per-puzzle p50/p90/p99/max, guesses two ways
  (branch nodes; candidates tried), whether a solution was returned, CPU model and flags,
  kernel, compiler, flags, cargo profile, git commit.
- **One timing job at a time** on the machine (`flock`), builds and other work kept off the
  timing core.
- **Checks on the harness itself**: the same solvers in tdoku's own harness (below); golden
  files produced by two independent solvers and frozen by hash; differential test of every
  puzzle in both modes (below).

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
| `sudoku_race` | Sudoku Race aeb16ba (2026), its single-threaded solo Challenger kernel (the two-core race is not measured) | BSD-2-Clause + MIT | C++/Rust kernel, linked |
| `jczsolve` | JCZSolve 1.0 (zhouyundong_2012, champagne, JasonLion) | none stated | C, linked |
| `sk_bforce2` | SK_BFORCE2 (G. Penet) | GPL-3.0 | C++, linked |
| `fsss2`, `fsss2_locked` | fsss2 (M. Dobrichev) | none stated | C++, linked |
| `rust_sudoku` | crate `sudoku` 0.7 (Emerentius) | AGPL-3.0 | cdylib |
| others (`jsolve`, `fsss`, `bb_sudoku`, `kudoku`, `fast_solv_9r2`, `zerodoku`, `norvig`, `lhl_sudoku`, `minisat_*`, `tdev_*`) | tdoku's remaining comparison solvers | see licence file | C/C++, linked |
| `faithful` | Rust port of the app's `engine.js` (baseline) | ours | Rust |
| `tdoku_port` | our Rust port of tdoku (strong baseline) | ours, BSD-2 attribution | Rust |
| `tdoku_volume` | `tdoku_port` with the branching rule of PR #14 ported | ours, BSD-2 attribution | Rust |
| `apex` | our engine: SIMD front end, short search, triad search from the injected state | ours; triad search and volume rule ported from tdoku and PR #14 with BSD-2 attribution | Rust |

The comparison archives contain GPL, AGPL, non-commercial and unlicensed code: they are
fetched and built locally by the scripts, never committed and never distributed.
''')

if main:
    print('## Where we stand against the fastest rival, per dataset\n')
    print(f'Build `tuned`, {profile} profile, floor µs/puzzle. "Rival" = every solver that is not ours. '
          'The same comparison with medians, rounds, permuted puzzles, the portable build and larger samples is in `RESULTS.md` section 1.')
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
if os.path.exists(f'{R}/differential_wasm.jsonl'):
    wr = [json.loads(l) for l in open(f'{R}/differential_wasm.jsonl') if l.startswith('{')]
    print(f"The shipped WebAssembly package was put through the same test in Node (`bench/scripts/differential_wasm.mjs`): "
          f"{len(wr)} runs, **{sum(1 for r in wr if r.get('status') != 'ok')} not ok**, {sum(r.get('n', 0) for r in wr if r.get('status') == 'ok'):,} validated solves "
          f"(table in `RESULTS.md` section 7).\n")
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

print("""
## Browser benchmark

Same unit of work and the same golden validation, in a page: wasm builds of our engines
(SIMD and scalar), tdoku compiled with Emscripten (SSE4.1 and AVX2 emulation paths, and the
first-solution patch), hydrosudoku and fastdoku compiled to wasm32 by us, the app's
`engine.js`, and npm solver packages at pinned versions, each in a fresh browser pinned to
one core. npm packages run only inside the browser sandbox, in a worker, with no network.
Browsers, versions, toolchain: `bench/web/TOOLCHAIN.md`; packages, versions and licences:
`bench/web/COMPETITORS.md`; tables: `RESULTS.md` section 5.""")
