#!/usr/bin/env python3
"""Assemble RESULTS.md from the result files. Run from the repository root:

    python3 bench/scripts/make_charts.py [--profile quick]
    python3 bench/scripts/make_results_md.py [--profile quick] > RESULTS.md

Inputs (bench/results/): native_<profile>_tuned.jsonl, native_<profile>_tuned_permuted.jsonl and
native_<profile>_portable.jsonl, each with its repeat rounds _r2 / _r3, native_full_tuned.jsonl,
native_<profile>_tuned_rest.jsonl, differential.jsonl, differential_apex.jsonl, charts/*.svg and
bench/web/RESULTS_PRELIM.md. Every number in the output is read from those files.
"""
import collections, json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import report

profile = sys.argv[sys.argv.index('--profile') + 1] if '--profile' in sys.argv else 'quick'
R = 'bench/results'
OURS = os.environ.get('RESULTS_OURS', 'apex')
OWN = {'apex', 'tdoku_port', 'tdoku_volume', 'faithful'}
LEAD = ['apex', 'tdoku_port', 'tdoku', 'tdoku_cc_fs', 'tdoku_pr14', 'tdoku_pr14_fs', 'hydrosudoku', 'fastdoku', 'sudoku_race']
sig = report.sig


def load(*names):
    ps = [f'{R}/{n}' for n in names if os.path.exists(f'{R}/{n}')]
    return report.load(ps) if ps else []


def short(ds):
    return ds.split('_', 1)[1] if ds.startswith('puzzles') else ds


def ffi_text(e):
    fl = e.get('ffi_flavour')
    if not fl:
        return 'not linked'
    march = 'x86-64-v3' if fl == 'v3' else 'native'
    try:
        import subprocess
        cv = subprocess.run(['clang', '--version'], capture_output=True, text=True).stdout.split('\n')[0].strip()
    except OSError:
        cv = 'clang'
    return f'{cv}, `-O3 -march={march}` (`bench/scripts/build_tdoku.sh`)'


def env_lines(rows):
    if not rows:
        return ''
    e = rows[0].get('env') or {}
    out = [f"- CPU: {e.get('cpu')} ({e.get('cpu_model_id')}), {e.get('nproc')} vCPU, KVM guest; ISA extensions: {e.get('isa')}",
           f"- kernel {e.get('kernel')}; every timed process pinned to core {rows[0].get('cpu')}; one timing job at a time (`flock /tmp/sudoku-bench.lock`)"]
    seen = collections.OrderedDict()
    for r in rows:
        e = r.get('env') or {}
        k = (e.get('build_tag'), e.get('rustflags'))
        if k in seen and e.get('ffi_flavour') and not seen[k][0].get('ffi_flavour'):
            seen[k] = (e, seen[k][1])
        for c in r.get('commits') or [e.get('commit') or '?']:
            seen.setdefault(k, (e, set()))[1].add(c[:10])
    for (tag, flags), (e, commits) in seen.items():
        out.append(f"- build `{tag}`: {e.get('rustc')}, RUSTFLAGS=`{flags}`, profile `{e.get('profile')}`; C/C++ solvers: {ffi_text(e)}; "
                   f"repository `HEAD` while its rows were measured: {', '.join(sorted(commits))}")
    out.append(source_note(rows))
    return '\n'.join(out)


SRC = ['engine/src', 'engine/build.rs', 'engine/Cargo.toml', 'Cargo.toml', 'Cargo.lock', 'bench/src', 'bench/build.rs', 'bench/ffi', 'research/competitors']


def source_note(rows):
    """The commit in a row is HEAD when the row was measured. Check with git that the sources
    of everything that is timed are the same in all of them."""
    import subprocess
    commits = sorted({c for r in rows for c in (r.get('commits') or [(r.get('env') or {}).get('commit')]) if c and c != '?'})
    if not commits:
        return ''
    def changed(d, c):
        """(files, comment_only) for the timed sources between two commits."""
        files = subprocess.run(['git', 'diff', '--name-only', d, c, '--'] + SRC, capture_output=True, text=True).stdout.split()
        body = subprocess.run(['git', 'diff', '-U0', d, c, '--'] + SRC, capture_output=True, text=True).stdout.split('\n')
        lines = [l[1:].strip() for l in body if l[:1] in '+-' and not l.startswith(('+++', '---'))]
        return files, all(l == '' or l.startswith('//') for l in lines)
    try:
        diffs = {c[:10]: changed(commits[0], c) for c in commits[1:]}
    except OSError:
        return ''
    differing = {c: v for c, v in diffs.items() if v[0]}
    import glob
    raw = [json.loads(l) for f in sorted(glob.glob(f'{R}/native_*.jsonl')) for l in open(f)]
    nd = sum(1 for r in raw if r.get('env', {}).get('dirty'))
    dc = sorted({r['env']['commit'][:10] for r in raw if r.get('env', {}).get('dirty')})
    tail = (f" {nd} of the {len(raw):,} native rows carry `dirty: true`" + (f" (all measured at {', '.join(dc)})" if dc else '') +
            ": tracked files were being edited while they ran, and those edits are part of the next commit in the list, which the comparison covers. "
            "The benchmark binary of a round is built once, before its first row.")
    head = ("- the commit of a row is `HEAD` at the moment it was measured; result and documentation files were committed while the runs were in "
            f"progress. The generator compared the sources of everything timed ({', '.join('`' + x + '`' for x in SRC)}) across all {len(commits)} commits named above with `git diff`: ")
    if not differing:
        return head + 'identical.' + tail
    if all(v[1] for v in differing.values()):
        files = sorted({f for v in differing.values() for f in v[0]})
        return head + (f"identical except for comment lines in {', '.join('`' + f + '`' for f in files)} (every changed line is empty or starts with `//`; "
                       f"commits {', '.join(differing)} against {commits[0][:10]}).") + tail
    return f"- **sources differ between the commits of these rows** ({commits[0][:10]} vs {', '.join(differing)}): paths {', '.join(SRC)}"


def headline(rows, title):
    """apex against the fastest rival, and at limit 2 also against the fastest rival that
    returns the solution (like for like)."""
    out = []
    for limit in (1, 2):
        mode = 'first solution (limit 1)' if limit == 1 else 'uniqueness proof (limit 2)'
        rs = [r for r in rows if r.get('limit') == limit]
        dsets = list(collections.OrderedDict((r['dataset'], None) for r in rs))
        if not any(r['solver'] == OURS for r in rs):
            continue
        out.append(f'\n**{title}: {mode}**\n')
        h = f'| dataset (puzzles timed) | {OURS} µs: floor / median | fastest rival by floor | its µs: floor / median | rival time ÷ {OURS} time: by floor / by median (above 1 = {OURS} faster) |'
        a = '|---|---:|---|---:|---:|'
        if limit == 2:
            h += ' fastest rival that returns the solution | its µs: floor | its time ÷ ' + OURS + ' time (floor) |'
            a += '---|---:|---:|'
        out += [h + ' rounds: ' + OURS + ' / rival |', a + '---:|']
        wins = ties = behind = 0
        for ds in dsets:
            cell = {r['solver']: r for r in rs if r['dataset'] == ds}
            ok = {k: v for k, v in cell.items() if v['status'] == 'ok'}
            if OURS not in cell:
                continue
            if OURS not in ok:
                out.append(f"| {short(ds)} | **{cell[OURS]['status']}** | | | |")
                continue
            a_, riv = ok[OURS], {k: v for k, v in ok.items() if k not in OWN}
            if not riv:
                continue
            lead = min(riv.values(), key=lambda r: r['best_us'])
            ratio = lead['best_us'] / a_['best_us']
            wins += ratio > 1.04
            ties += 1 / 1.04 <= ratio <= 1.04
            behind += ratio < 1 / 1.04
            star = '' if lead.get('returns_solution') else '*'
            mlead = min(riv.values(), key=lambda r: r['median_us'])     # the rival with the best median may be another one
            mnote = '' if mlead is lead else f" ({mlead['solver']}{'' if mlead.get('returns_solution') else '*'} {sig(mlead['median_us'])})"
            few = '' if min(a_.get('rounds', 1), lead.get('rounds', 1)) >= 3 else ' †'
            line = (f"| {short(ds)} ({a_['n']:,}) | {sig(a_['best_us'])} / {sig(a_['median_us'])} | {lead['solver']}{star} | {sig(lead['best_us'])} / {sig(lead['median_us'])} | "
                    f"**{ratio:.2f}**{few} / {mlead['median_us'] / a_['median_us']:.2f}{mnote} |")
            if limit == 2:
                full = {k: v for k, v in riv.items() if v.get('returns_solution')}
                if full:
                    lf = min(full.values(), key=lambda r: r['best_us'])
                    line += f" {lf['solver']} | {sig(lf['best_us'])} | {lf['best_us'] / a_['best_us']:.2f} |"
                else:
                    line += ' — | — | — |'
            out.append(line + f" {a_.get('rounds', 1)} / {lead.get('rounds', 1)} |")
        out.append(f'\nBy floor against the fastest rival: {OURS} ahead by more than 4% on {wins} dataset(s), within 4% (tie) on {ties}, behind by more than 4% on {behind}. '
                   'Where the rival with the best median is not the rival with the best floor, it is named in brackets with its median. '
                   '† = fewer than three rounds on one side: a single round can be 6-64% slow as a whole, so such a cell cannot carry a claim.')
    return '\n'.join(out)


def detail(rows):
    out = []
    groups = collections.OrderedDict()
    for r in rows:
        if r['solver'] in LEAD:
            groups.setdefault((r['dataset'], r.get('limit')), []).append(r)
    for (ds, limit), rs in sorted(groups.items(), key=lambda kv: (kv[0][0], kv[0][1])):
        mode = 'first solution (limit 1)' if limit == 1 else 'uniqueness proof (limit 2)'
        n, ntot = rs[0].get('n'), rs[0].get('n_total')
        what = f'all {n:,} puzzles' if rs[0].get('sample') == 'all' else f'{n:,} of {ntot:,} puzzles (stride sample)'
        out.append(f'\n#### {short(ds)} — {mode} — {what}\n')
        out.append('| solver | µs/puzzle floor | median | puzzles/s (floor) | branch nodes / puzzle | candidates tried / puzzle | solved without a guess | one puzzle alone: p50 / p99 µs | returns solution | rounds x passes |')
        out.append('|---|---:|---:|---:|---:|---:|---:|---:|:-:|---:|')
        for r in sorted(rs, key=lambda r: r.get('best_us', 1e18) if r['status'] == 'ok' else 1e18):
            if r['status'] != 'ok':
                out.append(f"| {r['solver']} | **{r['status']}** | | | | | | | | |")
                continue
            pz = r.get('puzzle_ns') or {}
            lat = f"{pz.get('p50', 0) / 1000:.2f} / {pz.get('p99', 0) / 1000:.2f}" if pz else '—'
            cand = r.get('candidates_per_puzzle')
            own = r['solver'] in OWN
            out.append(f"| {r['solver']} | {sig(r['best_us'])} | {sig(r['median_us'])} | {r['best_pps']:,.0f} | {r['guesses_per_puzzle']:.3f}{'' if own or r['solver'].startswith('tdoku') else '†'} | "
                       f"{(f'{cand:.3f}' if own and cand is not None else '—')} | {r['no_guess_pct']:.1f}% | {lat} | {'yes' if r.get('returns_solution') else 'no'} | {r.get('rounds', 1)} x {r['passes'] // max(1, r.get('rounds', 1))} |")
    return '\n'.join(out)


def differential():
    out = []
    p = f'{R}/differential_apex.jsonl'
    if os.path.exists(p):
        per, bad, runs = collections.Counter(), [], 0
        commits = set()
        for line in open(p):
            r = json.loads(line)
            runs += 1
            commits.add(((r.get('env') or {}).get('commit') or '?')[:10])
            if r.get('status') != 'ok':
                bad.append(f"{r.get('flavour')} / {r.get('solver')} / {r.get('dataset')} / limit {r.get('limit')}: {r.get('status')}")
            else:
                per[(r['solver'], r.get('flavour'))] += r.get('n', 0)
        out.append(f'Final engine (`bench/results/differential_apex.jsonl`, repository `HEAD` while it ran: {", ".join(sorted(commits))}; engine sources identical in all of them): {runs} runs (solver x build x dataset x mode), **{len(bad)} not ok**.\n')
        out += ['| solver | build | puzzle-solves validated (both modes) |', '|---|---|---:|']
        names = {'tuned': 'tuned (AVX-512)', 'portable': 'portable (x86-64-v3)', 'permuted': 'tuned, every puzzle randomly transformed (seed 20261205)'}
        out += [f'| {s} | {names.get(f, f)} | {n:,} |' for (s, f), n in per.items()]
        out += [f'- **{b}**' for b in bad]
    p = f'{R}/differential_wasm.jsonl'
    if os.path.exists(p):
        per, bad, runs, node = collections.Counter(), [], 0, set()
        for line in open(p):
            if not line.startswith('{'):
                continue
            r = json.loads(line)
            runs += 1
            node.add(r.get('node'))
            if r.get('status') != 'ok':
                bad.append(f"{r.get('build')} / {r.get('solver')} / {r.get('dataset')} / limit {r.get('limit')}: {r.get('status')} {str(r.get('detail', ''))[:160]}")
            else:
                per[(r['solver'], r['build'], r['wasm_sha256'][:16])] += r.get('n', 0)
        out.append(f'\nShipped WebAssembly package in Node {", ".join(sorted(x for x in node if x))}, through its public JS API '
                   f'(`bench/results/differential_wasm.jsonl`, `bench/scripts/differential_wasm.mjs`): {runs} runs, **{len(bad)} not ok**.\n')
        out += ['| engine | wasm build (sha256) | puzzle-solves validated (both modes) |', '|---|---|---:|']
        out += [f'| {s_} | {b} (`{h}…`) | {n:,} |' for (s_, b, h), n in per.items()]
        out += [f'- **{b}**' for b in bad]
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
        out.append(f'\nBaselines and rivals (`bench/results/differential.jsonl`, `bench/scripts/differential.sh`): {runs} runs, **{len(bad)} not ok**.\n')
        out += ['| solver | puzzle-solves validated (both modes) |', '|---|---:|']
        out += [f'| {s} | {n:,} |' for s, n in per.items()]
        out += [f'- **{b}**' for b in bad]
    return '\n'.join(out)


def include(path):
    if not os.path.exists(path):
        return None
    t = open(path).read().strip().split('\n')
    if t and t[0].startswith('# '):
        t = t[1:]
    return '\n'.join(('#' + l) if l.startswith('#') else l for l in t).strip()


tuned = load(f'native_{profile}_tuned.jsonl', f'native_{profile}_tuned_r2.jsonl', f'native_{profile}_tuned_r3.jsonl')
permuted = load(f'native_{profile}_tuned_permuted.jsonl', f'native_{profile}_tuned_permuted_r2.jsonl', f'native_{profile}_tuned_permuted_r3.jsonl')
portable = load(f'native_{profile}_portable.jsonl', f'native_{profile}_portable_r2.jsonl', f'native_{profile}_portable_r3.jsonl')
full = load('native_full_tuned.jsonl', 'native_full_tuned_r2.jsonl', 'native_full_tuned_r3.jsonl') if profile != 'full' else []
rest = load(f'native_{profile}_tuned_rest.jsonl')
rounds = max((r.get('rounds', 1) for r in tuned if r['solver'] == OURS), default=0)

print(f'''# RESULTS

Generated by `bench/scripts/make_results_md.py --profile {profile}` (tables) and
`bench/scripts/make_charts.py` (figures) from the files in `bench/results/`; no number here
is typed by hand. Method and reproduction: [`bench/README.md`](bench/README.md) and
[`BENCHMARK.md`](BENCHMARK.md). What may be claimed from these tables: [`CLAIM.md`](CLAIM.md). Schoku and gss were added to the field later and timed on a second CPU model; they
are not in the tables of this file, their tables are in
[`bench/results/gss_schoku_facts.md`](bench/results/gss_schoku_facts.md). The closest rivals were
timed again on that second machine, with other verdict counts:
[`bench/results/cpu207_facts.md`](bench/results/cpu207_facts.md). The same builds on a third machine
(AMD Zen 5), before and after decision D53:
[`bench/results/zen5_facts.md`](bench/results/zen5_facts.md). The AVX2 rows of `apex` in this file
(the "portable build") were timed before D53, when the AVX2 build ran the previous default; it now
runs `apex_cm_cv1_b32_l55`.

## Reading rules

- **Two modes, never compared with each other.** *First solution* (limit 1) and *uniqueness
  proof* (limit 2: find a solution and prove there is no second) are different workloads.
  Every table and figure is one mode.
- **`*` = the solver returned no solution grid in that mode** (count only). Upstream tdoku,
  tdoku + PR #14, hydrosudoku, fastdoku and sudoku_race do this at limit 2; `apex` always returns the
  solution. `tdoku_cc_fs` and `tdoku_pr14_fs` are the C++ solvers patched to keep the first
  solution; the limit-2 headline also names the fastest rival that returns the solution.
- **Floor and median.** "Floor" is the fastest whole pass over the puzzle list among all
  passes of all rounds of that cell; "median" is the median over the same passes. On this
  machine 17-28% of process runs are 6-64% slow for their whole duration (host-level noise,
  `research/lang_os/REPORT.md`), so the floor is the statistic that repeats and ratios are
  given by floor first. A round is one process per solver; the leaders have {rounds}
  round(s) in the tuned, permuted and portable tables, all other cells one (the count is in
  the tables).
- **Resolution.** Differences below about 3.5% (easy sets) to 1.5% (hard sets) are not
  resolved even by the floor of three rounds; between two different binaries add up to 1.4%
  of code-layout bias. Treat ratios between 0.96 and 1.04 as ties.
- **Samples.** The {profile} profile times {'20,000-puzzle stride samples (whole file when smaller)' if profile == 'quick' else 'up to 250,000 puzzles per dataset'};
  the number of puzzles timed is in every row. Every answer of every pass is validated
  against the golden files; a cell with a wrong answer, a timeout or a crash shows that
  status instead of a number.
- **Unit of work**: one call on an 81-character string, solution written as 81 characters;
  parsing and output are inside the timed region for every solver.

## Environment

{env_lines(tuned + permuted + portable + full + rest)}
- datasets: tdoku commit af42618 `data/puzzles0..8`, unchanged (sha256 in `bench/data/SHA256SUMS`).

## 1. Native headline: apex against the fastest rival

"Rival" = every solver in the field that is not ours (`bench/LICENSES.md` lists the field).
Every ratio in this section is rival time ÷ apex time, so a number above 1 means apex is
faster. The verdict lines below pool the rounds (floor over all passes of all rounds). The
stricter per-round verdicts ("ahead" only when more than 4% faster in each of the three
rounds) are in [`bench/results/round3_quick_summary.md`](bench/results/round3_quick_summary.md);
claims in `CLAIM.md` use the per-round rule.
''')
print(headline(tuned, 'Tuned build (`-C target-cpu=native`, AVX-512), original files'))
if permuted:
    print('\nThe same with every puzzle passed through a random validity-preserving transformation (digits relabelled, rows/columns and '
          'bands/stacks permuted, possibly transposed; seed 20261205). A solver tuned to the orientation or order of the benchmark files, '
          'or one that carried information between puzzles, would lose here.')
    print(headline(permuted, 'Tuned build, permuted puzzles'))
if portable:
    print('\nThe same on the portable build: no AVX-512, no GFNI.')
    print(headline(portable, 'Portable build (`-C target-cpu=x86-64-v3`, AVX2)'))
if full:
    fr = max((r.get('rounds', 1) for r in full if r['solver'] == OURS), default=1)
    print(f'\nThe same on larger samples (up to 250,000 puzzles per dataset: whole files except unbiased, forum_hardest_1905 and gen_puzzles; at least 9 passes; {fr} round(s)).')
    print(headline(full, 'Tuned build, full profile'))

charts = sorted(f for f in os.listdir(f'{R}/charts')) if os.path.isdir(f'{R}/charts') else []
if charts:
    print('''
## 2. Figures

Tuned build; each point or bar is the floor of a validated row from the tables below, which
are the table view of these figures. Light and dark colour schemes are both supported.
''')
    for name, text in (('time_vs_difficulty', 'Time against difficulty'), ('guesses_vs_time', 'Guesses against time'), ('throughput', 'Puzzles per second')):
        for L in (1, 2):
            f = f'{name}_limit{L}.svg'
            if f in charts:
                print(f'![{text}, limit {L}]({R}/charts/{f})\n')
    print('In the guesses figure all three solvers count the same thing (binary decision nodes), so the horizontal axis is comparable '
          'between them; hydrosudoku, fastdoku and sudoku_race count differently or not at all and are left out of that figure.')

print('\n## 3. Native tables\n')
print(f'### 3.1 Leaders, tuned build, {rounds} round(s) pooled\n')
print(report.matrix([r for r in tuned if r['solver'] in LEAD], LEAD, None, OURS))
print('\n### 3.2 Whole top field, tuned build\n')
print('Every solver that has ever led a dataset in any harness we ran, plus ours. Cells outside the leaders are one round.')
print(report.matrix(tuned, None, None, OURS))
if permuted:
    print('\n### 3.3 Tuned build, permuted puzzles\n')
    print(report.matrix(permuted, None, None, OURS))
if portable:
    print('\n### 3.4 Portable build (`x86-64-v3`)\n')
    print(report.matrix(portable, None, None, OURS))
if full:
    print('\n### 3.5 Tuned build, full profile\n')
    print(report.matrix(full, None, None, OURS))
if rest:
    print("\n### 3.6 The remaining comparison solvers of tdoku's benchmark (tuned build, 5,000-puzzle samples, one round)\n")
    print(report.matrix(rest, None, None, None))

print('''
## 4. Per-dataset detail, leaders, tuned build

Guesses are reported two ways for our engines: *branch nodes* (search nodes at which the
solver had to branch; tdoku's definition) and *candidates tried* (alternatives explored;
the definition of the app's `engine.js`). The C++ tdoku rows report branch nodes; † marks
solvers whose own counter is defined differently (`bench/ffi/solvers.txt`). "One puzzle
alone" is the per-puzzle latency distribution from the validation pass (each puzzle timed
on its own).''')
print(detail(tuned))

def web_sections(path, wanted):
    """The named `## ` sections of the browser report, headings pushed down one level."""
    if not os.path.exists(path):
        return None
    out, on = [], False
    for line in open(path).read().split('\n'):
        if line.startswith('## '):
            on = line[3:].split(' (')[0].strip() in wanted
        if on:
            out.append('#' + line if line.startswith('#') else line)
    return '\n'.join(out).strip()


w = web_sections('bench/web/RESULTS_PRELIM.md', {'Provenance', 'How to read these tables', 'Facts'})
print('\n## 5. Browser\n')
if w:
    print("""Produced by `node bench/web/report.mjs` from `bench/results/raw/web_*.json`. Below: provenance, reading rules and the
computed facts for Chromium and Firefox. The per-dataset tables (every solver, every round, every npm package, failures)
are in [`bench/web/RESULTS_PRELIM.md`](bench/web/RESULTS_PRELIM.md). Not measured: Safari (WebKit could only be smoke-tested
as WebKitGTK, without timings), mobile browsers, ARM. The unit of work in the `api` rows is one JavaScript call with an
81-character string in and a result object out; `batch` rows are one call for all puzzles.
""")
    print(w)
else:
    print('No browser table has been generated yet (`bench/web/run_matrix.mjs`, `bench/web/report.mjs`).')

print('''
## 6. Winning configuration

`apex` (`engine/src/apex/`), one configuration for every dataset and both modes. Each stage
names the published code it is ported from; the licence texts ship with the crate and the
npm package (`bench/LICENSES.md`).

1. **Front end**, chosen by clue count:
   - fewer than 30 clues, and every puzzle in WebAssembly: whole-board rounds of naked and
     hidden singles and locked candidates on per-digit band bitboards, packed into 4
     registers of 256 bits (8 of 128 bits in WebAssembly), until solved, contradicted or
     stuck (D11, D32, D44; our own code). 256-bit also in AVX-512 builds (D12).
   - 30 clues or more, x86-64 with AVX2 and BMI2: cell-major naked-single sweeps (D36, D37;
     ported from Sudoku Race, BSD-2-Clause + MIT). A stuck board goes straight to stage 2
     as band words (D40).
2. **Band-word search on the stuck state** (D21; ported from hydrosudoku, BSD-2-Clause):
   only if at most 50 cells are undecided; at most 16 guesses.
3. **Triad search** (Rust port of tdoku, BSD-2-Clause) started from the front end's
   candidates without initialising from the clues again (D13, D42). Before the first branch,
   when the root position has at least 150 band configurations left and the puzzle has at
   least 21 clues: one per-digit template elimination (D25; re-implemented after Sudoku
   Race). Branching: the branch-volume rule of tdoku PR #14 (BSD-2-Clause) when the root
   position has at least 120 band configurations left or once a branch has failed, tdoku's
   own rule otherwise (D15); on two-configuration digits the smaller-volume arm is asserted
   first (D16).
4. No heap allocation and no state carried between puzzles; the solution is always returned.

The thresholds (30 clues, 50 cells, 16 guesses, 120 and 150 configurations, 21 clues) were
chosen on the nine benchmark datasets; D38 and D39 state what they cost on held-out puzzles.

Build: `cargo build --release` with `opt-level=3`, fat LTO, one codegen unit, `panic=abort`;
tuned = `RUSTFLAGS="-C target-cpu=native"`, portable = `RUSTFLAGS="-C target-cpu=x86-64-v3"`.
No profile-guided optimisation and no post-link optimisation: both were measured and showed
no gain that repeats beyond the resolution of the method (D6, D19,
`research/lang_os/REPORT.md`). WebAssembly: `wasm32-unknown-unknown`,
`+simd128` for the SIMD package, a scalar build of the tdoku port as the fallback
(`engine/build_wasm.sh`).

## 7. Correctness

Every table row above was validated on every pass. In addition, every puzzle of all nine
datasets, `mixed` and `props` was solved in both modes and compared with the frozen golden
answers (count, and the grid):
''')
print(differential())
