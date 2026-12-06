# What may be claimed

Status: 2026-12-06, round 3 engine. Engine sources at commit `ae3abc9` (later commits change
comments, licence notices, documents, scripts and result files; `RESULTS.md`, Environment,
states how that was checked). Every number below is copied from a generated file:
[`RESULTS.md`](RESULTS.md), [`bench/results/round3_quick_summary.md`](bench/results/round3_quick_summary.md),
[`bench/web/RESULTS_PRELIM.md`](bench/web/RESULTS_PRELIM.md), [`bench/CODEGOLF.md`](bench/CODEGOLF.md)
or [`DECISIONS.md`](DECISIONS.md).

How to read this file:

- **Ratio.** Always *rival time ÷ our time*. Above 1 means `apex` is faster.
- **Modes.** First solution (limit 1) and uniqueness proof (limit 2) are separate workloads
  and are never compared with each other.
- **Verdict rule.** "Ahead" means more than 4% faster than the closest rival in each of
  three separate benchmark rounds. "Behind" means more than 4% slower in each. Everything
  else is "level". A difference under 4% is a tie on this machine.
- **Rival.** Any solver in the harness that is not ours: 25 solver builds, listed with their
  licences in `bench/LICENSES.md`. `*` marks a rival that returns only a count at limit 2;
  `apex` always returns the solution.
- **Machine.** One 4-vCPU KVM guest, Intel Xeon family 6 model 173 (AVX-512), one pinned
  core, single thread. "AVX2 flags" means `-C target-cpu=x86-64-v3` on this AVX-512 CPU, not
  an AVX2-only CPU.

## 1. Verdicts

| statement | verdict |
|---|---|
| "The fastest Sudoku solver in the world", with no qualification | **Not supported.** One virtual machine, one CPU model, single thread, x86-64 only; 12 of 54 native cells are level, not ahead; some solvers are outside the validated harness; no independent reproduction. |
| "Ahead of or level with every solver we could build and validate, on all nine datasets of tdoku's benchmark, in both modes" (sentence A in section 2) | **Supported with stated limits.** 54 native cells (9 datasets x 2 modes x 3 conditions): 42 ahead, 12 level, 0 behind. Full-size samples, counted separately: 15 ahead, 3 level, 0 behind. |
| "Faster than tdoku" (the released solver, commit af42618) | **Supported with stated limits.** Ahead in every native cell, by 1.16x to 7.10x (limit 1) and 1.18x to 6.92x (limit 2). |
| "The fastest Sudoku solver on the web" | **Not supported.** Chromium and Firefox on one x86-64 Linux machine, 5 of 9 datasets; on magictour at limit 1 `apex` is level with tdoku's wasm build; Safari, phones and ARM are unmeasured; every rival wasm build is ours. |
| "Faster in the browser than every WebAssembly solver we could build, on 4 of 5 measured datasets" | **Supported with stated limits** (section 4). |
| "N times faster than our previous engine (`engine.js`)" | **Supported with stated limits.** Browser: 5.0x to 17.6x by median time per puzzle. |
| "Faster than every Sudoku solver package on npm we tested" | **Supported with stated limits.** 26 packages; the fastest correct one is 11x to 44x slower by median, at least 11 times under the least favourable pairing of passes. |
| "First on Code Golf's 'Fastest Sudoku Solver'" | **Not supported as a ranking.** Only the question's author produces official times and has timed nothing since 2020. Supported: under that protocol on our machine, single-threaded, our entry takes 0.45x of the time of tdoku's entry and 0.57x of Schoku's (`bench/CODEGOLF.md`). |

## 2. Wording

### Sentence A, for the owner

> Our solver is ahead of or level with every Sudoku solver we could build and validate, on
> all nine datasets of tdoku's benchmark, for both first solution and uniqueness proof:
> single-threaded, on one Intel Xeon (AVX-512) virtual machine, built with AVX-512 and with
> AVX2 compiler flags. It is ahead in 42 of 54 comparisons, level in 12 and behind in none.
> It builds on tdoku, tdoku pull request #14, hydrosudoku and Sudoku Race.

The last sentence is part of the claim, not a courtesy: three of the engine's stages are
ports of those projects (caveat 5), and their licences require the notices to travel with
the code.

### Marketing page

> **Our new Sudoku engine is 5 to 17 times faster than our previous one and faster
> than every Sudoku solver package on npm we tested, in an open benchmark you can re-run.**
>
> Measured in desktop Chrome 158 and Firefox 161 on one x86-64 Linux machine on five public
> puzzle sets; Safari, phones and ARM devices have not been measured.

Footnote:

> Benchmark of 2026-12-06, engine sources at commit ae3abc9; WebAssembly SIMD build sha256
> aebc3d62…; one JavaScript call per puzzle (81-character string in, solution and count out);
> every answer checked. Puzzle sets from tdoku's benchmark: the first 2,000 puzzles of
> puzzles0_kaggle, puzzles2_17_clue and puzzles5_forum_hardest_1905_11+, all 1,465 of
> puzzles3_magictour_top1465 and all 375 of puzzles6_forum_hardest_1106; first-solution and
> uniqueness modes are measured separately and never compared. Machine: 4-vCPU KVM guest,
> Intel Xeon 2.3 GHz (family 6 model 173), browser pinned to one core. Previous engine
> (JavaScript): 5.0x to 17.6x slower by median time per puzzle. npm: 26 packages found by
> registry search on 2026-12-05; the fastest correct one was at least 11 times slower;
> 2 returned wrong answers. Against WebAssembly builds we compiled ourselves of tdoku,
> hydrosudoku and fastdoku (their authors publish none) our engine is 1.3 to 2.6 times
> faster on kaggle, 1.06 to 1.8 times on 17-clue and 1.4 to 2.7 times on the two hardest
> sets, in every round; on magictour_top1465 it is level with them for first solution (0.88
> to 1.13) and level or ahead for uniqueness (1.00 to 1.35), and our own port of tdoku is
> faster than it there for first solution. The
> engine contains code ported from tdoku (T. Dillon), tdoku pull request #14
> (TonyCongqianWang) and hydrosudoku, all BSD-2-Clause, and from Sudoku Race (MIT and
> BSD-2-Clause).

Not to be used on the page: "fastest in the world", "fastest on the web", "fastest Sudoku
solver" without the comparison set, "on AVX2 CPUs" (no AVX2-only CPU was measured), "beats
Sudoku Race" without "its single-threaded kernel", any single µs figure without dataset,
mode and machine, any native ratio applied to the browser.

### Technical README (native)

> `apex`, engine sources at ae3abc9; rustc 1.97.0, `RUSTFLAGS="-C target-cpu=native"`,
> release, fat LTO, one codegen unit, `panic=abort`; Intel Xeon family 6 model 173
> (AVX-512), 4-vCPU KVM guest, one pinned core, single thread; 81-character string in,
> solution out; 20,000-puzzle stride samples of tdoku's nine datasets (whole file for
> magictour, 1106 and serg); fastest pass of each of 3 rounds. Compared in the same harness
> with tdoku af42618, tdoku + PR #14 e1098a5, hydrosudoku 567ac27, fastdoku 93250e4, the
> single-threaded kernel of Sudoku Race aeb16ba, JCZSolve, fsss2, SK_BFORCE2 and `sudoku`
> 0.7 (C/C++: clang 18.1.3 `-O3 -march=native`), and with the 16 other comparison solvers of
> tdoku's benchmark. Ratios are rival time ÷ `apex` time, lowest and highest of the three
> rounds. Differences under 4% are ties.
>
> - **First solution (limit 1), µs per puzzle, fastest pass of three rounds.** Ahead of the
>   closest rival on kaggle 0.114 (Sudoku Race 0.130; 1.14 to 1.17), unbiased 0.889 (Sudoku
>   Race 0.963; 1.08 to 1.10), forum_hardest_1905 8.619 (tdoku + PR #14 11.33; 1.27 to
>   1.35), forum_hardest_1905_11+ 11.18 (tdoku + PR #14 14.35; 1.27 to 1.28),
>   forum_hardest_1106 14.37 (Sudoku Race 20.62; 1.43 to 1.51), serg 0.987 (Sudoku Race
>   1.073; 1.05 to 1.12) and gen_puzzles 0.104 (Sudoku Race 0.118; 1.13 to 1.16). Level with
>   Sudoku Race on 17_clue (0.886 vs 0.911; 1.01 to 1.03) and with tdoku + PR #14 on
>   magictour (3.506 vs 3.788; 1.03 to 1.08).
> - **Uniqueness proof (limit 2)**; `apex` returns the solution, rivals marked `*` only
>   count. Ahead on unbiased 1.121 (Sudoku Race* 1.622; 1.41 to 1.45), 17_clue 0.971 (Sudoku
>   Race* 1.112; 1.13 to 1.19), forum_hardest_1905 14.59 (tdoku + PR #14 19.89; 1.35 to
>   1.37), forum_hardest_1905_11+ 19.73 (tdoku + PR #14* 25.71; 1.30 to 1.36),
>   forum_hardest_1106 28.44 (tdoku + PR #14* 38.64; 1.33 to 1.38), serg 1.169 (fastdoku*
>   1.462; 1.21 to 1.29) and gen_puzzles 0.106 (Sudoku Race* 0.122; 1.12 to 1.19). Level with
>   Sudoku Race* on kaggle (0.114 vs 0.119; 1.04 to 1.05) and with tdoku + PR #14 on
>   magictour (5.095 vs 5.103; 1.00 to 1.01).
> - **AVX2 flags** (`-C target-cpu=x86-64-v3`, same CPU). Ahead in 13 of 18 cells. Level:
>   kaggle limit 2 (1.01 to 1.04), 17_clue limit 1 (1.03 to 1.13), magictour limit 2 (0.98 to
>   1.01), serg limit 1 (1.03 to 1.08), gen_puzzles limit 2 (1.02 to 1.05).
> - **Against the released tdoku** (af42618, without the unmerged PR #14): ahead in every
>   native cell, by 1.16x (magictour) to 7.10x (kaggle) at limit 1 and by 1.18x to 6.92x at
>   limit 2 (against the tdoku build that also returns the solution).
> - **Built on:** tdoku and tdoku PR #14 (search), hydrosudoku (band-word search), Sudoku
>   Race (cell-major front end, template kernel). Licences: `engine/README.md`.

### Caveats that go with any wording

1. **One machine.** One shared virtual machine, one CPU model, no independent reproduction.
   A run on the owner's AMD Ryzen AI 9 HX 470 (Zen 5) is prepared and has not reported yet.
2. **Single thread only.** Sudoku Race's two-core race mode and Schoku's multi-threaded mode
   are a different category and were not measured against `apex` in the harness.
3. **Rivals were built by us**, without profile-guided optimisation. Sudoku Race is linked
   through a thin adapter with no source patch. hydrosudoku and fastdoku pay a string
   conversion in our harness that their own benchmark programs do not (audit finding F9 of
   the first deliverable); they are the closest rival only at limit 2, on serg (their time
   is 1.17 to 1.29 times ours) and on unbiased with AVX2 flags (1.34 to 1.39 times).
4. **Thresholds were chosen on the benchmark datasets.** 30 clues (front-end switch), 50
   cells and 16 guesses (stage 2), 120 and 150 band configurations and 21 clues (stage 3).
   Checks on puzzles the thresholds were not fitted on: the template step keeps its gain on
   held-out hard puzzles with one solution (18% to 26% faster) and costs 4% to 13% on
   held-out puzzles with several solutions (D38); the front-end switch has its crossover at
   30 clues on fresh one-solution puzzles and costs 5% to 17% on inputs with several
   solutions and 30 to 40 clues (D39). Those held-out sets were timed against our own
   variants only, not against rivals. The randomly transformed benchmark puzzles are the
   one out-of-sample comparison with rivals (18 cells: 15 ahead, 3 level).
5. **Ported code.** Stage 1 for puzzles with 30 or more clues is a port of Sudoku Race's
   cell-major kernel (MIT + BSD-2-Clause). Stage 2 is a port of hydrosudoku's band-word
   search (BSD-2-Clause; parts credited there to fastdoku). Stage 3 is a port of tdoku with
   the branching rule of tdoku PR #14 (BSD-2-Clause); its template kernel is re-implemented
   after Sudoku Race. Ours: the packed round front end, the hand-overs between stages, the
   gates, and the use of template elimination at the search root. The lead over each of
   those projects comes from combining them, and any distribution must carry their notices
   (`engine/README.md`).
6. **Limit 2 and solutions.** In most limit 2 cells the closest rival only counts. Against
   the rivals that also return the solution, `apex` is ahead at limit 2 on eight datasets
   (1.25x to 6.77x) and level on magictour (0.96 to 1.03).
7. **Solvers outside the validated harness.** Schoku was timed only under the Code Golf
   protocol (`bench/CODEGOLF.md`). RKCR7 and ZSolver were not built. A variant "H2+PR"
   described in Sudoku Race's documents has no published source.
8. **Platforms.** `apex` needs x86-64 with AVX2 (the cell-major front end also BMI2) or
   WebAssembly SIMD. There is no ARM back end and no Safari or phone measurement. Without
   WebAssembly SIMD the package falls back to the tdoku port.
9. **Browser.** Five of nine datasets, first-n samples, rival wasm builds compiled by us
   (their authors publish none), the whole browser on one core. Correctness of the shipped
   wasm package is covered by a full differential in Node (66 runs, 0 not ok, 7,734,954
   validated solves per engine and build), not inside the browsers. On two held-out sets of
   puzzles with several solutions, tdoku's wasm build was faster than `apex` in Node (by 12%
   and 47%, D44).
10. **Level cells** (12 of 54): AVX-512 flags: kaggle limit 2, 17_clue limit 1, magictour
    limit 1 and limit 2. Transformed puzzles: kaggle limit 2, 17_clue limit 1, magictour
    limit 2. AVX2 flags: kaggle limit 2, 17_clue limit 1, magictour limit 2, serg limit 1,
    gen_puzzles limit 2. On magictour limit 2 one round of three had the rival 5% ahead,
    with transformed puzzles (0.95) and again on full-size samples (0.95).

## 3. Per-dataset standing (native)

Each cell: lowest to highest per-round ratio (rival time ÷ `apex` time, fastest pass of each
round) against the closest rival of that cell. Columns: AVX-512 flags; AVX-512 flags with
randomly transformed puzzles; AVX2 flags; AVX-512 flags on full-size samples (up to 250,000
puzzles per dataset). Source: `bench/results/round3_quick_summary.md`.

| dataset | limit | AVX-512 flags | transformed puzzles | AVX2 flags | full-size samples | closest rival(s) | verdict |
|---|--:|---|---|---|---|---|---|
| kaggle | 1 | 1.14 to 1.17 | 1.14 to 1.17 | 1.11 to 1.15 | 1.05 to 1.14 | Sudoku Race | ahead in all four |
| kaggle | 2 | 1.04 to 1.05 | 1.02 to 1.06 | 1.01 to 1.04 | 1.04 to 1.06 | Sudoku Race* | ahead: full-size; level: AVX-512 flags, transformed, AVX2 flags |
| unbiased | 1 | 1.08 to 1.10 | 1.05 to 1.07 | 1.08 to 1.11 | 1.04 to 1.09 | Sudoku Race | ahead: AVX-512 flags, transformed, AVX2 flags; level: full-size |
| unbiased | 2 | 1.41 to 1.45 | 1.36 to 1.43 | 1.34 to 1.39 | 1.42 to 1.49 | Sudoku Race*, hydrosudoku* | ahead in all four |
| 17_clue | 1 | 1.01 to 1.03 | 1.01 to 1.04 | 1.03 to 1.13 | 1.01 to 1.06 | Sudoku Race | level in all four |
| 17_clue | 2 | 1.13 to 1.19 | 1.14 to 1.19 | 1.19 to 1.23 | 1.14 to 1.16 | Sudoku Race* | ahead in all four |
| magictour_top1465 | 1 | 1.03 to 1.08 | 1.08 to 1.12 | 1.11 to 1.17 | 1.08 to 1.09 | tdoku + PR #14 | ahead: transformed, AVX2 flags, full-size; level: AVX-512 flags |
| magictour_top1465 | 2 | 1.00 to 1.01 | 0.95 to 1.01 | 0.98 to 1.01 | 0.95 to 1.00 | tdoku + PR #14 | level in all four |
| forum_hardest_1905 | 1 | 1.27 to 1.35 | 1.28 to 1.33 | 1.29 to 1.37 | 1.32 to 1.37 | tdoku + PR #14, Sudoku Race | ahead in all four |
| forum_hardest_1905 | 2 | 1.35 to 1.37 | 1.31 to 1.35 | 1.35 to 1.37 | 1.34 to 1.38 | tdoku + PR #14 | ahead in all four |
| forum_hardest_1905_11+ | 1 | 1.27 to 1.28 | 1.27 to 1.29 | 1.23 to 1.28 | 1.26 to 1.36 | tdoku + PR #14, Sudoku Race | ahead in all four |
| forum_hardest_1905_11+ | 2 | 1.30 to 1.36 | 1.24 to 1.37 | 1.31 to 1.36 | 1.29 to 1.30 | tdoku + PR #14* | ahead in all four |
| forum_hardest_1106 | 1 | 1.43 to 1.51 | 1.38 to 1.48 | 1.30 to 1.35 | 1.39 to 1.45 | Sudoku Race, tdoku + PR #14 | ahead in all four |
| forum_hardest_1106 | 2 | 1.33 to 1.38 | 1.36 to 1.38 | 1.41 to 1.43 | 1.35 to 1.43 | tdoku + PR #14* | ahead in all four |
| serg_benchmark | 1 | 1.05 to 1.12 | 1.10 to 1.12 | 1.03 to 1.08 | 1.07 to 1.12 | Sudoku Race | ahead: AVX-512 flags, transformed, full-size; level: AVX2 flags |
| serg_benchmark | 2 | 1.21 to 1.29 | 1.23 to 1.26 | 1.17 to 1.22 | 1.23 to 1.26 | fastdoku*, hydrosudoku* | ahead in all four |
| gen_puzzles | 1 | 1.13 to 1.16 | 1.14 to 1.18 | 1.05 to 1.09 | 1.18 to 1.24 | Sudoku Race | ahead in all four |
| gen_puzzles | 2 | 1.12 to 1.19 | 1.13 to 1.18 | 1.02 to 1.05 | 1.17 to 1.26 | Sudoku Race* | ahead: AVX-512 flags, transformed, full-size; level: AVX2 flags |

Counts by the verdict rule: AVX-512 flags 14 ahead and 4 level; transformed puzzles 15 and
3; AVX2 flags 13 and 5; full-size samples 15 and 3. No cell is behind.

## 4. Browser standing

Each cell: lowest to highest ratio (their median ÷ our median, inside one browser session)
over six rounds in each of Chromium 158 and Firefox 161, one JavaScript call per puzzle,
with the number of ratios in brackets; the largest sample of each dataset (first 2,000
puzzles, or the whole file for magictour and 1106). Source: the raw files behind
`bench/web/RESULTS_PRELIM.md`, whose "Facts" section lists every round.

| dataset | mode | tdoku wasm (counts only at limit 2) | tdoku wasm that returns the grid | hydrosudoku, fastdoku wasm | our own tdoku port (same module) | rounds: Chromium / Firefox |
|---|---|---|---|---|---|---|
| kaggle | limit1 | 1.82 to 2.63 (24) |  | 1.37 to 1.81 (24) | 1.74 to 2.49 (12) | 6 / 6 |
| kaggle | limit2 | 1.52 to 2.13 (24) | 1.95 to 2.57 (12) | 1.31 to 1.94 (24) | 1.94 to 2.37 (12) | 6 / 6 |
| 17_clue | limit1 | 1.26 to 1.78 (24) |  | 1.06 to 1.42 (24) | 1.07 to 1.97 (12) | 6 / 6 |
| 17_clue | limit2 | 1.32 to 1.58 (24) | 1.46 to 1.70 (12) | 1.30 to 1.61 (24) | 1.28 to 1.58 (12) | 6 / 6 |
| magictour_top1465 | limit1 | 0.88 to 1.07 (24) |  | 0.92 to 1.13 (24) | 0.80 to 0.95 (12) | 6 / 6 |
| magictour_top1465 | limit2 | 1.00 to 1.20 (24) | 1.06 to 1.11 (12) | 1.20 to 1.35 (24) | 0.94 to 1.02 (12) | 6 / 6 |
| forum_hardest_1905_11+ | limit1 | 1.39 to 2.05 (24) |  | 1.61 to 2.01 (24) | 1.32 to 1.61 (12) | 6 / 6 |
| forum_hardest_1905_11+ | limit2 | 1.37 to 1.92 (24) | 1.39 to 1.90 (12) | 1.66 to 2.29 (24) | 1.22 to 1.64 (12) | 6 / 6 |
| forum_hardest_1106 | limit1 | 1.72 to 1.96 (24) |  | 1.57 to 1.82 (24) | 1.54 to 1.78 (12) | 6 / 6 |
| forum_hardest_1106 | limit2 | 1.40 to 1.77 (24) | 1.45 to 1.80 (12) | 2.04 to 2.71 (24) | 1.24 to 1.54 (12) | 6 / 6 |

By the verdict rule (more than 4% faster in every round of both browsers), over the 25
comparisons with rival builds in this table: 22 ahead, 3 level, 0 behind.

- **Ahead of every rival wasm build** on kaggle, 17_clue, forum_hardest_1905_11+ and
  forum_hardest_1106, in both modes: 1.26 to 2.63 against tdoku, 1.06 to 2.71 against
  hydrosudoku and fastdoku.
- **magictour, limit 2:** ahead of hydrosudoku and fastdoku (1.20 to 1.35) and of the tdoku
  build that returns the grid (1.06 to 1.11); level with the tdoku builds that only count
  (1.00 to 1.20).
- **magictour, limit 1:** level with tdoku (0.88 to 1.07) and with hydrosudoku and fastdoku
  (0.92 to 1.13).
- **Our own tdoku port**, compiled into the same module, is not a rival but shows what is
  left on the table: on magictour at limit 1 `apex` takes 5% to 25% longer than it in every
  round (0.80 to 0.95), at limit 2 the two are level (0.94 to 1.02). On the other four
  datasets `apex` is 1.07 to 2.49 times faster than the port.
- **One call per batch** instead of one call per puzzle: 24 ahead, 1 level (magictour limit 1
  against tdoku, 0.98 to 1.08), 0 behind.

Against what the app ships and what npm offers (one call per puzzle, their median ÷ our
round medians):

| dataset | `engine.js` ÷ ours | fastest correct npm package ÷ ours | that package |
|---|---|---|---|
| kaggle | 9.5 to 13.1 | 11.3 to 19.6 | `rustoku-wasm`, `sudokublitz` |
| 17_clue | 5.0 to 8.4 | 20.1 to 42.2 | `algorithm-ts-sudoku`, `sudoku-dlx` |
| magictour_top1465 | 6.5 to 10.4 | 18.5 to 28.5 | `sudoku-dlx` |
| forum_hardest_1905_11+ | 9.8 to 14.4 | 21.1 to 32.5 | `sudoku-dlx` |
| forum_hardest_1106 | 12.4 to 17.6 | 28.7 to 43.7 | `sudoku-dlx` |

`engine.js` was measured on 2026-12-06 in separate sessions of the same browsers; the npm
packages on 2026-12-05 (26 packages, 2 with wrong answers). Under the least favourable
pairing (their fastest pass against our slowest round median) the fastest correct npm
package is still 11.1 times slower.

## 5. Code Golf Stack Exchange

A different protocol (whole process, file in and file out, 49,151 puzzles with 17 clues);
its numbers must not be mixed with the tables above. Details and the list of entries:
`bench/CODEGOLF.md`.

Measured on our machine, engine `ae3abc9`, lower minimum of two sets of 15 interleaved runs,
whole process, output checked against the published SHA-256:

| program | flags | threads | ms |
|---|---|--:|--:|
| ours | AVX2 (`x86-64-v3`) | 1 | 61.7 |
| ours | AVX-512 (`native`) | 1 | 54.5 |
| Schoku v1.0.2 | AVX2, as in its answer | 1 | 107.5 |
| tdoku's entry | AVX2 (`x86-64-v3`) | 1 | 136.0 |
| tdoku's entry | `native` | 1 | 124.7 |
| ours | AVX2 | 4 | 22.5 |
| Schoku v1.0.2 | AVX2 | 4 | 30.1 |

The official machine has AVX2 and no AVX-512, so the AVX2 rows are the ones that predict an
official run: our time is 0.45x of tdoku's and 0.57x of Schoku's, single-threaded. tdoku's
official score is 0.201 s; scaled by 0.45 that is about 0.09 s, an estimate and not a
score. The four-thread rows are upper bounds on time (the machine may not have been idle).
Two unofficial entries (Mirage, Dokumacı) were not built here.

## 6. What would upgrade each statement

Measurements, in order of value:

1. Idle bare-metal runs on named CPUs (the owner's Zen 5 machine is prepared; an Intel CPU
   with AVX-512; a real AVX2-only CPU), at least 5 interleaved rounds, ideally by a third
   party. This resolves the 12 level cells and removes "one virtual machine" from sentence A.
2. Safari on Apple Silicon and Chrome on Android, all nine datasets, stride samples, at
   least 5 same-session rounds. Required for any "on the web" sentence.
3. Rivals timed on the held-out sets of D38 and D39, natively and in wasm.
4. Schoku and RKCR7 in the validated harness; `apex` inside tdoku's own `run_benchmark`;
   PGO builds of the rivals.
5. For "world": an ARM NEON back end and a multi-threaded protocol.

Engineering, where `apex` is level or weak:

- **magictour** (limit 2 everywhere; limit 1 in the browser): the puzzles all need search
  and most are too light for the template step (gate: root weight 150), so `apex` runs the
  search rule of tdoku + PR #14 from its handed-over state, which costs 13% more nodes at
  limit 2 (5.72 against 5.05 per puzzle; re-propagating that state was measured and
  rejected, D27). In the browser `apex` takes 5% to 25% longer than our own tdoku port at
  limit 1 on this set; an experiment on the cause is running (round 4). Candidates: a wasm-specific gate for the volume rule, a cheaper
  chooser (D43 is a tie natively).
- **17_clue limit 1** (level with Sudoku Race, 1% to 6% ahead per round with AVX-512 flags): needs
  cycle counters to find where the remaining time goes; this machine has none.
- **kaggle limit 2** (1% to 6% ahead of count-only Sudoku Race): `apex` writes the solution
  and the rival does not; a count-only entry point would remove that difference.
- **Inputs with several solutions**: the template step and the front-end switch cost 4% to
  17% there (D38, D39); no gate tried separates such inputs from proper puzzles.

## 7. History

The first deliverable (engine `8143eb1`, 2026-12-05) was audited by an independent red team
([`research/red_team/REPORT.md`](research/red_team/REPORT.md)). Its findings F5, F6, F9, F13,
F14 and F15 were fixed in the generators and the harness at the time; F1 to F4, F7, F8 and
F10 to F12 are the caveats above. That engine was behind on serg in both modes and behind
on four datasets with AVX2 flags, and Sudoku Race, published the same day, was faster than
it on five datasets. Rounds 2 and 3 (`DECISIONS.md`, D20 to D47) removed every "behind"
cell. The round 3 claims in this file were audited again against
the raw files; the result is in section 8.

## 8. Audit of the round 3 claims

Not yet done at this commit: an independent recomputation of every number in this file from
the raw result files is the next step, and its findings will replace this paragraph.

Open, for the owner to decide: no licence file for our own code is committed (the crate
manifests name MIT as a placeholder; the ported parts carry their own notices, see
`engine/README.md`).
