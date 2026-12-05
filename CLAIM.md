# CLAIM — what can be said, in which words, and on what evidence

> **Notice, 2026-12-05, later the same day: the claims below are out of date.** A new solver, Sudoku Race (github.com/jaykobdetar/sudoku-race, commit `aeb16ba`, first published 2026-12-05, BSD-2-Clause + MIT), was added to the benchmark after this document was written. Under our protocol, on our machine, its single-threaded kernel is faster than `apex` for first solution (limit 1) on kaggle, unbiased, 17_clue, serg and gen_puzzles in every invocation (its time is 0.70 to 0.89 of ours with AVX-512 flags, 0.66 to 0.89 with AVX2 flags). `apex` stays ahead of it on magictour and the three forum_hardest sets with AVX-512 flags (4% to 24%). With AVX2 flags `apex` is ahead on magictour (8% to 10%) and level with it (within 4%) on the three forum_hardest sets. For the uniqueness proof (limit 2) it returns a count without a solution; it is ahead of `apex` on kaggle and gen_puzzles (both builds) and on 17_clue (3% to 7%, AVX-512 flags; 16% to 18%, AVX2 flags), and behind or level on the other sets. Raw rows: `bench/results/native_sudoku_race_*.jsonl` (392 rows, all validated). Every statement below that says "fastest or tied" against the whole field must be read with this in mind until the tables are regenerated.

Status: 2026-12-05. Engine sources frozen at commit `8143eb1` (later commits change only
documents, scripts and result files; `RESULTS.md`, Environment, states how that was
checked). Every number below is copied from `RESULTS.md` or `bench/web/RESULTS_PRELIM.md`,
which are generated from the raw result files. The wording and the verdicts are those of an
independent red-team audit that recomputed the tables from the raw files
([`research/red_team/REPORT.md`](research/red_team/REPORT.md), reproduced in full there);
section 6 lists what was changed in response to it.

Ratios are *our time ÷ rival time* natively (below 1 = `apex` faster) and, in the browser
section, *their time ÷ ours* (above 1 = `apex` faster), as in the source tables. The two
modes, first solution (limit 1) and uniqueness proof (limit 2), are never compared with each
other. A difference under 4% is a tie on this machine.

## 1. Verdicts

| statement | verdict |
|---|---|
| "The fastest Sudoku solver in the world" | **Not supported.** Behind on one of nine datasets in both modes on the best build, behind on four on AVX2-only flags, one machine, no ARM build, known fast solvers not in the harness. |
| "The fastest Sudoku solver on the web, by an open benchmark" | **Not supported.** In the browser `apex` is level with or slower than tdoku's wasm build on one of five measured datasets and 6-18% slower there than our own port of tdoku; four datasets, Safari, phones and ARM are unmeasured; every rival wasm build is ours. |
| "Fastest or tied on N of the 9 datasets of tdoku's benchmark, against the solvers in our harness" | **Supported with stated limits.** AVX-512 build: 8 of 9 (first solution), 6 of 9 (uniqueness proof). AVX2 flags: 7 of 9 and 5 of 9. |
| Per-dataset statements | **Supported with stated limits** (section 3). |
| "N times faster than our previous engine (`engine.js`)" | **Supported with stated limits.** Browser: 4.4 to 12.4 times by median time per puzzle. |
| "Faster than every Sudoku solver package on npm we tested" | **Supported with stated limits.** 26 packages; the fastest correct one is 10 to 31 times slower by median, at least 8 times under the least favourable pairing of passes. |

## 2. Wording

### Marketing page

> **Our new Sudoku engine is 4 to 12 times faster than our previous one and faster than
> every Sudoku solver package on npm we tested, in an open benchmark you can re-run.**
>
> Measured in desktop Chrome 158 and Firefox 161 on one x86-64 Linux machine on five public
> puzzle sets; Safari, phones and ARM devices have not been measured.

Footnote:

> Benchmark of 2026-12-05, engine sources at commit 8143eb1; WebAssembly SIMD build sha256
> 36b87460…; one JavaScript call per puzzle (81-character string in, solution and count out);
> every answer checked. Puzzle sets from tdoku's benchmark: the first 2,000 puzzles of
> puzzles0_kaggle, puzzles2_17_clue and puzzles5_forum_hardest_1905_11+, all 1,465 of
> puzzles3_magictour_top1465 and all 375 of puzzles6_forum_hardest_1106; first-solution and
> uniqueness modes are measured separately and never compared. Machine: 4-vCPU KVM guest,
> Intel Xeon 2.3 GHz (family 6 model 173), browser pinned to one core. Previous engine
> (JavaScript): 4.4 to 12.4 times slower by median time per puzzle. npm: 26 packages found by
> registry search on 2026-12-05; the fastest correct one was at least 8 times slower; 2
> returned wrong answers. Against WebAssembly builds we compiled ourselves of tdoku,
> hydrosudoku and fastdoku (their authors publish none) our engine is 1.3 to 3.5 times faster
> on kaggle and 1.2 to 1.9 times on the two hardest sets, level per call on 17-clue, and on
> magictour_top1465 level with tdoku and 6-18% slower than our own port of tdoku. Hard-puzzle
> search uses tdoku (T. Dillon) and tdoku pull request #14 (TonyCongqianWang), BSD-2-Clause.

Not to be used on the page: "fastest in the world", "fastest on the web", "fastest Sudoku
solver" without the comparison set, any single µs figure without dataset, mode and machine.

### Technical README (native)

> `apex`, engine sources at 8143eb1; rustc 1.97.0, `RUSTFLAGS="-C target-cpu=native"`,
> release, fat LTO, one codegen unit, `panic=abort`; Intel Xeon family 6 model 173
> (AVX-512), 4-vCPU KVM guest, one pinned core, single thread; 81-character string in,
> solution out; fastest pass of 3 rounds; 20,000-puzzle stride samples of tdoku's nine
> datasets (whole file for magictour, 1106 and serg). Compared in the same harness with tdoku
> af42618, tdoku + PR #14 e1098a5, hydrosudoku 567ac27, fastdoku 93250e4, JCZSolve, fsss2,
> SK_BFORCE2 and `sudoku` 0.7 (C/C++: clang 18.1.3 `-O3 -march=native`). Differences under 4%
> are ties.
>
> - **First solution (limit 1).** Fastest on four datasets: kaggle 0.196 µs (fastdoku 0.521),
>   unbiased 1.133 (1.445), 17_clue 1.122 (1.492), gen_puzzles 0.164 (hydrosudoku 0.182).
>   Level with tdoku + PR #14 on magictour (3.826 vs 3.981), forum_hardest_1905 (11.61 vs
>   11.93), 1905_11+ (14.44 vs 15.15) and 1106 (20.63 vs 21.33). 8% slower than fastdoku on
>   serg (1.441 vs 1.332).
> - **Uniqueness proof (limit 2)**; `apex` returns the solution, the fastest rivals only
>   count. Fastest on kaggle 0.195 (0.480), unbiased 1.444 (1.703), 17_clue 1.245 (1.661),
>   gen_puzzles 0.168 (0.182). Level with tdoku + PR #14 on forum_hardest_1905 (21.43 vs
>   20.54), 1905_11+ (27.22 vs 26.98) and 1106 (39.04 vs 40.57). 6% slower on magictour (5.539
>   vs 5.242). 10% slower than fastdoku on serg (1.654 vs 1.505).
> - **AVX2 flags** (`-C target-cpu=x86-64-v3`, same CPU). Fastest on kaggle (0.251 vs 0.501;
>   0.250 vs 0.473) and on 1106 at limit 1 (23.67 vs 25.84). Slower than hydrosudoku on serg
>   (1.25x / 1.30x), gen_puzzles (1.06x / 1.10x) and unbiased at limit 2 (1.11x); 5% slower
>   than tdoku + PR #14 on magictour at limit 2; level elsewhere.
> - **Against the released tdoku** (af42618, without the unmerged PR #14): faster on eight
>   datasets in both modes, by 1.2x to 4.1x at limit 1 and 1.2x to 4.0x at limit 2; on serg
>   level at limit 1 (1.441 vs 1.403) and 6% slower at limit 2 (1.654 vs 1.562).

### Caveats that go with either wording

1. One shared virtual machine, one CPU model, no independent reproduction; ±4% is a tie.
2. Single thread only.
3. Rivals were built by us, without profile-guided optimisation; hydrosudoku and fastdoku
   pay a string conversion in our harness that their own benchmark programs do not. With
   that removed the gen_puzzles lead may shrink to a tie and the serg deficit grows to about
   13%; no other verdict moves (audit finding F9).
4. All nine datasets were used while tuning `apex` (branching threshold, stage-2 gate, value
   order): there is no held-out timing set.
5. The search stage is a port of tdoku plus the branching rule of tdoku PR #14 (BSD-2-Clause,
   attribution required). On the hardest sets `apex` explores the same number of nodes as
   PR #14; parity there is by construction, not a lead of our own.
6. Limit 1 and limit 2 are never compared; at limit 2 the fastest rivals return no grid.
   Against rivals that also return the grid, `apex` at limit 2 is ahead on kaggle (0.24),
   unbiased (0.63), 17_clue (0.52) and gen_puzzles (0.71) and within 2-6% elsewhere.
7. Schoku, RKCR7, ZSolver and others are not in the validated harness (Schoku was timed only
   outside it: 492 ns on kaggle and 2,291 ns on 17_clue on this machine, both slower than
   `apex`'s 196 and 1,122 ns, but not under the same protocol).
8. `apex` needs AVX2 or WebAssembly SIMD; there is no ARM back end and no Safari or mobile
   measurement. Without WebAssembly SIMD the package falls back to the tdoku port.
9. Browser: five of nine datasets, first-n samples, rivals' wasm builds are ours, the whole
   browser on one core; single cells vary by up to 1.5x between sessions. Correctness of the
   wasm package itself is covered by a full differential in Node, not in the browsers.
10. "AVX2" means AVX2-only compiler flags on the AVX-512 machine, not an AVX2-only CPU.

## 3. Per-dataset standing (native, `apex` ÷ fastest rival, by fastest pass)

AVX-512 cells: original files / randomly transformed puzzles / larger samples. AVX2 cells:
limit 1 / limit 2. Source: `RESULTS.md` section 1.

| dataset | limit 1, AVX-512 | limit 2, AVX-512 | AVX2 flags | fastest rival | statement allowed |
|---|---|---|---|---|---|
| kaggle | 0.38 / 0.38 / 0.37 | 0.41 / 0.39 / 0.40 | 0.50 / 0.53 | fastdoku, hydrosudoku | fastest, 1.9x to 2.7x |
| unbiased | 0.78 / 0.80 / 0.79 | 0.85 / 0.85 / 0.85 | 1.04 / 1.11 | fastdoku, hydrosudoku | fastest on AVX-512 (15-22%); AVX2: tie / behind |
| 17_clue | 0.75 / 0.65 / 0.73 | 0.75 / 0.69 / 0.76 | 0.99 / 0.99 | fastdoku, hydrosudoku | fastest on AVX-512 (24-35%); AVX2: tie |
| magictour | 0.96 / 0.99 / 0.96 | 1.06 / 1.01 / 1.05 | 1.00 / 1.05 | tdoku + PR #14 | limit 1 tie; limit 2 up to 6% behind |
| forum_hardest_1905 | 0.97 / 0.96 / 0.98 | 1.04 / 1.00 / 1.02 | 0.97 / 1.00 | tdoku + PR #14 | tie |
| forum_hardest_1905_11+ | 0.95 / 0.95 / 0.95 | 1.01 / 1.01 / 1.00 | 0.95 / 0.99 | tdoku + PR #14 | limit 1: 5% ahead; limit 2: tie |
| forum_hardest_1106 | 0.97 / 0.93 / 0.92 | 0.96 / 0.99 / 1.01 | 0.92 / 1.00 | tdoku + PR #14 | limit 1: 3-8% ahead; limit 2: tie |
| serg | 1.08 / 1.08 / 1.08 | 1.10 / 1.15 / 1.11 | 1.25 / 1.30 | fastdoku, hydrosudoku | behind |
| gen_puzzles | 0.90 / 0.91 / 0.93 | 0.92 / 0.95 / 0.96 | 1.06 / 1.10 | hydrosudoku | 4-10% ahead on AVX-512 (fragile, caveat 3); AVX2: behind |

The larger-sample column was one round when the audit read it; it is now the pool of three
rounds, like the other two (`RESULTS.md` marks any cell with fewer than three rounds; none
of these has).

## 4. Browser standing (their time ÷ ours, lowest round median and best pass)

Source: `bench/web/RESULTS_PRELIM.md`, "Facts". Chromium 158 and Firefox 161.

| dataset | vs tdoku (Emscripten build) | vs hydrosudoku / fastdoku wasm | vs our tdoku port wasm | vs `engine.js` (median) | vs fastest npm package (median) |
|---|---|---|---|---|---|
| kaggle | 1.4-3.5 | 1.3-1.9 | 1.75-2.67 | 9.2-10.8 | 10-16 |
| 17_clue, batch | 1.29-1.45 | 1.05-1.29 | 1.16-1.22 | | |
| 17_clue, per call | 0.99-1.36 | 0.87-1.24 | 0.98-1.20 | 4.4-4.9 | 17-31 |
| magictour | 0.77-1.12 | 0.80-1.28 | 0.68-0.94 | 5.9-9.1 | 16-26 |
| forum_hardest_1905_11+ | 1.16-1.34 | 1.32-1.57 | 1.04-1.11 | 8.2-9.1 | 17-23 |
| forum_hardest_1106 | 1.18-1.37 | 1.20-1.87 | 1.06-1.20 | 9.3-12.4 | 22-30 |

Established in every round: kaggle. Ahead by best pass but not in every round: 17_clue (per
call), 1905_11+, 1106. Not ahead: magictour.

## 5. What would upgrade each statement

Measurements, in order of value:

1. Idle bare-metal runs on named CPUs (Intel with AVX-512, AMD Zen 4/5, a real AVX2-only
   CPU), at least 5 interleaved rounds, ideally by a third party. Resolves the ties and
   upgrades the native statements.
2. Safari on Apple Silicon (macOS, iOS) and Chrome on Android, all nine datasets, stride
   samples, at least 5 same-session rounds. Required for any "on the web" sentence.
3. A rival-fair protocol: pre-parsed input and PGO for hydrosudoku and fastdoku; Schoku and
   RKCR7 in the harness; `apex` inside tdoku's own `run_benchmark`.
4. Held-out datasets never used for tuning.
5. Whole files (forum_hardest_1905 has 2.1 million puzzles), at least 3 rounds.
6. For "world": an ARM NEON back end and a multi-threaded protocol.

Engineering to win where `apex` is behind or tied:

- **serg** (needs 10% on AVX-512, 30% on AVX2): on puzzles with many solutions the front
  end and the state hand-over are pure overhead (`apex` is no faster than our tdoku port
  there). Needs a cheap guess step on the front-end state, or a bypass by clue count.
- **Uniqueness proof on the hard sets**: node counts already equal PR #14's on three of
  four, so only the cost per node is left: a cheaper volume chooser (about a third of the
  instructions of a node), possibly 512-bit. On magictour, re-propagating the injected
  state would remove a 13% node surplus, about the size of the 5-6% deficit.
- **AVX2-only build**: `apex` loses 28-36% from the AVX-512 build to AVX2 flags on the easy
  sets, hydrosudoku nothing. The front end leans on AVX-512VL, BITALG and GFNI and needs
  hand-written AVX2 paths, measured on an AVX2 CPU.
- **magictour in the browser** (needs about 15%): skip the front end and stage 2 for puzzles
  that all need search, re-propagate on injection, and revisit the volume rule in wasm, where
  one decision costs about what it saves.

## 6. Changes made after the audit

| finding | what was done |
|---|---|
| F5 median column divided by the wrong rival | `make_results_md.py` now divides by the rival with the best median and names it when it differs |
| F6 one-round artefact in the larger-sample table | two more rounds measured and pooled (the 0.77 the audit flagged on forum_hardest_1106 is 0.92 over three rounds); cells with fewer than three rounds are marked † |
| F9 README said rivals run as in their own benchmarks | `bench/README.md` now states the string conversion and the missing PGO |
| F13 wasm correctness thinner than native | full differential of the shipped wasm package in Node added (`bench/scripts/differential_wasm.mjs`): 66 runs, 0 not ok, 7,734,954 validated solves each for `apex` (simd128 build), the tdoku port (simd128 build) and the tdoku port (scalar build); `RESULTS.md` section 7 |
| F14 commit list incomplete | every commit of every pooled round is listed and checked |
| F15 BENCHMARK.md printed "not linked" | fixed; `CLAIM.md` (this file) added |
| F1-F4, F7, F8, F10-F12 | not fixable by editing: they are the caveats of section 2 |

Open, for the owner to decide: no licence file for our own code is committed (the crate
manifests name MIT as a placeholder; the tdoku-derived parts carry BSD-2-Clause in
`engine/LICENSE-tdoku`).
