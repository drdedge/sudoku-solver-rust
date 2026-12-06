# What may be claimed

Status: 2026-12-06, round 3 engine. Engine sources at commit `ae3abc9` (later commits change
comments, licence notices, documents, scripts and result files; `RESULTS.md`, Environment,
states how that was checked). Where the numbers come from:

- per-round times and verdicts: [`RESULTS.md`](RESULTS.md),
  [`bench/results/round3_quick_summary.md`](bench/results/round3_quick_summary.md) and
  [`bench/web/RESULTS_PRELIM.md`](bench/web/RESULTS_PRELIM.md), all generated;
- every range, count and per-set ratio below:
  [`bench/results/round3_claim_facts.md`](bench/results/round3_claim_facts.md), generated
  from the raw result files by `bench/scripts/claim_facts.py`;
- figures quoted with a decision number (D17, D38, ...): [`DECISIONS.md`](DECISIONS.md),
  written by hand at the time of each measurement;
- Schoku and gss, timed on 2026-12-06 after the audit of section 8:
  [`bench/results/gss_schoku_facts.md`](bench/results/gss_schoku_facts.md), generated from
  the raw result files by `bench/scripts/gss_schoku_facts.py` (decision D50).

An independent reviewer recomputed these numbers from the raw files; section 8 has the
result and what was changed because of it.

How to read this file:

- **Ratio.** Always *rival time ÷ our time*. Above 1 means `apex` is faster.
- **Modes.** First solution (limit 1) and uniqueness proof (limit 2) are separate workloads
  and are never compared with each other.
- **Round.** One run of the benchmark matrix. A round is represented by its fastest pass.
- **Verdict rule.** "Ahead" means more than 4% faster than the closest rival in each of
  three rounds. "Behind" means more than 4% slower in each. Everything else is "level". A
  difference under 4% is a tie on this machine.
- **Rival.** Any solver in the harness that is not ours: 27 solvers in 41 builds, listed
  with their licences in `bench/LICENSES.md`. Schoku (4 builds) and gss (9 configurations)
  are counted as one solver each; the 25 solvers of the first field were counted per
  benchmark entry, so the four MiniSat encodings and the four development variants of
  tdoku are eight of them.
  - Seven builds were timed in three rounds in every condition: tdoku and tdoku + PR #14
    (each as released, and patched by us to keep the first solution at limit 2),
    hydrosudoku, fastdoku and the single-threaded kernel of Sudoku Race.
  - Five builds were timed in one round with both flag sets (JCZSolve, fsss2 in two builds,
    SK_BFORCE2, the `sudoku` crate), and 16 in one round on 5,000-puzzle samples with
    AVX-512 flags only (the other comparison solvers of tdoku's benchmark).
  - Schoku (four builds) was timed in three rounds in every condition, and gss (nine
    configurations) in one round on 5,000-puzzle samples with AVX-512 flags only. Both were
    added later, on a second CPU model, and are compared with `apex` inside their own runs
    (section 3, "Schoku and gss").
- **Closest rival.** Of the seven three-round builds, the one with the lowest fastest pass
  over the three rounds of that cell. No one-round build comes near: the nearest takes 1.39
  times `apex`'s time even when its fastest pass is set against `apex`'s slowest round.
  Schoku is not the closest rival of any cell: in each of the 54 comparisons its lowest
  per-round ratio is above the highest per-round ratio of that cell's closest rival. The
  two sides of that comparison were measured on two CPU models; the smallest margin is
  1.454 against 1.435.
- **`*`** marks a rival build that returns only a count at limit 2; `apex` always returns
  the solution.
- **Conditions.** A = AVX-512 flags (`-C target-cpu=native`). T = the same build on
  randomly transformed puzzles. 2 = AVX2 flags (`-C target-cpu=x86-64-v3`). F = AVX-512
  flags on full-size samples (up to 250,000 puzzles per dataset), counted separately.
- **Samples.** 20,000 puzzles per dataset in A, T and 2 (the whole file where it is
  smaller: magictour 1,465, forum_hardest_1106 375, serg 10,000).
- **Machine.** One 4-vCPU KVM guest, Intel Xeon family 6 model 173 (AVX-512), one pinned
  core, single thread. "AVX2 flags" means code built for AVX2 and run on this AVX-512 CPU,
  not an AVX2-only CPU. Schoku and gss were timed on a guest of the same kind with another
  CPU model (Intel Xeon family 6 model 207, AVX-512).

## 1. Verdicts

| statement | verdict |
|---|---|
| "The fastest Sudoku solver in the world", with no qualification | **Not supported.** One virtual machine, one CPU model, single thread, x86-64 only; 12 of 54 native cells are level, not ahead; some solvers are outside the harness; no independent reproduction. |
| "Ahead of or level with every solver timed in our benchmark harness, on all nine datasets of tdoku's benchmark, in both modes" (sentence A in section 2) | **Supported with stated limits.** 54 native cells (9 datasets x 2 modes x conditions A, T, 2): 42 ahead, 12 level, 0 behind over the three rounds of the rule; 41, 13, 0 when a fourth round with the solver order reversed is added (caveat 12). Without the transformed puzzles (36 cells): 27 ahead, 9 level, 0 behind. Full-size samples, counted separately: 15 ahead, 3 level, 0 behind. |
| "Faster than tdoku" (the released solver, commit af42618) | **Supported with stated limits.** Ahead in every native cell. Limit 1: 1.16x to 7.10x. Limit 2: 1.18x to 6.92x against the tdoku build we patched to return the solution, 1.20x to 6.52x against the unpatched build, which only counts. |
| "The fastest Sudoku solver on the web" | **Not supported.** Headless Chromium and Firefox on one x86-64 Linux machine, 5 of 9 datasets; 10 of 25 comparisons with rival wasm builds are level (section 4); Safari, phones and ARM are unmeasured; every rival wasm build is ours. |
| "Faster in the browser than every WebAssembly solver we could build, on 4 of 5 measured datasets" | **Not supported by the verdict rule** in the series measured with the shipped module: 15 of 25 comparisons ahead, 10 level, 0 behind (section 4). Supported: "ahead of or level with every WebAssembly solver we could build, on the five measured datasets". |
| "N times faster than our previous engine (`engine.js`)" | **Supported with stated limits.** Browser: 4.4x to 18.8x by median time per puzzle; 4.2x under the least favourable pairing of passes. |
| "Faster than every Sudoku solver package on npm we tested" | **Supported with stated limits.** 26 packages; the fastest correct one is 7.5x to 47x slower by median, 7.3x under the least favourable pairing of passes. |
| "First on Code Golf's 'Fastest Sudoku Solver'" | **Not supported as a ranking.** Only the question's author produces official times and has timed nothing since 2020. Supported: under that protocol on our machine, single-threaded, our entry takes 0.45 to 0.46 of the time of tdoku's entry and 0.57 to 0.59 of Schoku's (`bench/CODEGOLF.md`). |

## 2. Wording

### Sentence A, for the owner

> Our solver is ahead of or level with every solver timed in our benchmark harness (27
> solvers, 41 builds; Schoku and gss counted once each), on samples of up to 20,000 puzzles
> of all nine datasets of tdoku's benchmark, for both first solution and uniqueness proof:
> single-threaded, on Intel Xeon (AVX-512) virtual machines, built with AVX-512 and with
> AVX2 compiler flags. On the first machine, against the closest
> rival of each of 54 comparisons (9 datasets x 2 modes x 3 conditions: AVX-512 flags, the
> same on randomly transformed puzzles, AVX2 flags) it is more than 4% faster in every one
> of three rounds in 42, more than 4% slower in every round in none, and in between
> ("level") in 12; a fourth round with the solver order reversed moves one comparison from
> the 42 to the 12. The seven builds of tdoku, tdoku + PR #14, hydrosudoku, fastdoku and
> Sudoku Race were timed in three rounds in every condition; 21 other builds in one
> round, where each took at least 1.39 times our time. Schoku (four builds, compiled by us
> with g++) was timed in three rounds in every condition on a second, noisier virtual
> machine with another Xeon model: our solver was more than 4% faster than its fastest
> build in every round of all 54 comparisons (single-round ratios 1.12 to 6.02; 1.33 to
> 4.59 by the fastest pass of three rounds). Clang builds of Schoku have not been timed
> yet. gss (nine configurations) was timed there in one round on 5,000-puzzle samples and
> took at least 13.5 times our time. The count of 42, 12 and 0 has not been repeated on
> the second machine. Our solver builds on tdoku, tdoku pull request #14, hydrosudoku and
> Sudoku Race.

This is the wording the independent reviewer said it would sign (section 8), with one
change made on 2026-12-06: its sentence "gss (built, not timed) and Schoku (timed only
under the Code Golf protocol) are not included" is replaced by the two sentences on Schoku
and gss, now that both are timed in the harness, and the size of the field is updated.
A separate reviewer then recomputed the new numbers and gave the wording of that part
it would sign, which is the wording above (section 8, "Review of the Schoku and gss
addition"). The shorter sentence of an
earlier version of this file ("every solver we could build and validate ... ahead in 42 of
54 comparisons") stays withdrawn: when it was written gss and Schoku were built and not
timed in the harness, and it named two conditions for a count over three.

A short form, for a headline that links to the long one:

> Ahead of or level with every solver in our benchmark (27 solvers) on all nine datasets of
> tdoku's benchmark, single-threaded on AVX-512 Xeon virtual machines: on the first, against
> the closest rival, more than 4% faster in every round in 42 of 54 comparisons (41 with a
> fourth round), level in the rest, slower in none. Built on tdoku, tdoku pull
> request #14, hydrosudoku and Sudoku Race.

The last sentence is part of the claim, not a courtesy: three of the engine's stages are
ports of those projects (caveat 5), and their licences require the notices to travel with
the code.

### Marketing page

> **Our new Sudoku engine is 4 to 18 times faster than our previous one and faster
> than every Sudoku solver package on npm we tested, in an open benchmark you can re-run.**
>
> Measured in Chrome 158 and Firefox 161 (headless) on one x86-64 Linux machine on five
> public puzzle sets; Safari, phones and ARM devices have not been measured.

**"in an open benchmark you can re-run" may be used only once the repository is public.**
It is private today; until then the sentence ends at "we tested".

Footnote:

> Benchmark of 2026-12-06, native engine sources at commit ae3abc9; WebAssembly SIMD build
> sha256 26645bec… (commit 0ea7f66; it branches by tdoku's rule, decision D49); one JavaScript call per puzzle (81-character string in, solution and count out);
> every answer checked. Puzzle sets from tdoku's benchmark: the first 2,000 puzzles of
> puzzles0_kaggle, puzzles2_17_clue and puzzles5_forum_hardest_1905_11+, all 1,465 of
> puzzles3_magictour_top1465 and all 375 of puzzles6_forum_hardest_1106; first-solution and
> uniqueness modes are measured separately and never compared. Machine: 4-vCPU KVM guest,
> Intel Xeon 2.3 GHz (family 6 model 173); Chrome for Testing 158 and Firefox 161, both
> headless, pinned to one core. Previous engine (JavaScript): 4.4x to 18.8x slower by
> median time per puzzle, 4.2x when its fastest pass is set against our slowest round. npm:
> 26 packages found by registry search on 2026-12-05; the fastest correct one was at least
> 7 times slower; 2 returned wrong answers. Against WebAssembly builds we compiled
> ourselves of tdoku, hydrosudoku and fastdoku (their authors publish none; hydrosudoku and
> fastdoku run their scalar engines there, having no WebAssembly SIMD back end) our engine
> is more than 4% faster in every one of twelve rounds in 15 of 25 comparisons, level in
> 10 and slower in none; the ratios run from 1.02 to 3.07 on kaggle, 0.88 to 2.22 on
> 17-clue, 0.69 to 1.80 on magictour_top1465 and 1.12 to 3.70 on the two hardest sets. The engine contains code
> ported from tdoku (T. Dillon), tdoku pull request #14 (TonyCongqianWang) and hydrosudoku,
> all BSD-2-Clause, and from Sudoku Race (MIT and BSD-2-Clause).

Not to be used on the page: "fastest in the world", "fastest on the web", "fastest Sudoku
solver" without the comparison set, "on AVX2 CPUs" (no AVX2-only CPU was measured), "beats
Sudoku Race" without "its single-threaded kernel", any single µs figure without dataset,
mode and machine, any native ratio applied to the browser.

### Headline with an asterisk (owner's decision, 2026-12-06)

The owner chose the headline "the fastest\* Sudoku solver" for `README.md`. It is not one of
the sentences this document supports on its own: it may be used only with its small print
on the same page, and the small print is the claim. By the owner's second decision of the
same day the small print is the last section of `README.md`, and the asterisk of the
headline links to it. Under the headline stand the attribution sentence and a chart of the
count (42 ahead, 12 level, 0 behind), and the weak spots have their own section ("Limits").
The small print must carry all of the following:

- "ahead of or level with every solver timed in our benchmark harness", with the field (27
  solvers, 41 builds), the nine datasets, both modes, single-threaded;
- the machine (one Intel Xeon AVX-512 virtual machine for the 25 solvers of the first
  field and the count, a second one for Schoku and gss) and both flag sets, with the note
  that AVX2 code was run on those same CPUs;
- the count and the rule: 42 ahead, 12 level, 0 behind of 54 comparisons, 41 / 13 / 0 with
  the fourth round; "ahead" = more than 4% faster in every round;
- what is outside it: no third-party reproduction, no ARM, Safari or phones, a single
  thread; and that Schoku and gss were timed in a later session on a second CPU model;
- the attribution (tdoku, tdoku pull request #14, hydrosudoku, Sudoku Race), which also
  stands as a sentence directly under the headline, and a link to this file;
- the conditions of every chart of the page, since the charts carry no captions.

Without the asterisk and that small print the "Not to be used" list above applies. The
headline covers the native engine only; the browser results have their own section in
`README.md` (15 ahead, 10 level, 0 behind of 25 comparisons). The per-dataset tables that
stood in `README.md` are in `docs/results.md`; the charts are drawn from the raw result
files by `bench/scripts/make_readme_charts.py`, which stops if its totals differ from
those above.

### Technical README (native)

> `apex`, engine sources at ae3abc9; rustc 1.97.0, `RUSTFLAGS="-C target-cpu=native"`,
> release, fat LTO, one codegen unit, `panic=abort`; Intel Xeon family 6 model 173
> (AVX-512), 4-vCPU KVM guest, one pinned core, single thread; 81-character string in,
> solution out; 20,000-puzzle stride samples of tdoku's nine datasets (whole file for
> magictour, 1106 and serg); fastest pass of each of 3 rounds. Timed in the same harness in
> three rounds: tdoku af42618, tdoku + PR #14 e1098a5, hydrosudoku 567ac27, fastdoku 93250e4
> and the single-threaded kernel of Sudoku Race aeb16ba (C/C++: clang 18.1.3 `-O3
> -march=native`). The closest rival of a cell is the one of these with the lowest fastest
> pass over the three rounds. Ratios are rival time ÷ `apex` time, lowest and highest of
> the three rounds. Differences under 4% are ties.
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
> - **AVX2 flags** (`-C target-cpu=x86-64-v3`, same CPU; rivals built with
>   `-march=x86-64-v3`). Ahead in 13 of 18 cells. Level: kaggle limit 2 (1.01 to 1.04),
>   17_clue limit 1 (1.03 to 1.13), magictour limit 2 (0.98 to 1.01), serg limit 1 (1.03 to
>   1.08), gen_puzzles limit 2 (1.02 to 1.05).
> - **Solvers timed in one round.** JCZSolve, fsss2 (two builds), SK_BFORCE2 and `sudoku`
>   0.7 on the same samples with both flag sets: each takes at least 1.48 times `apex`'s
>   time with AVX-512 flags and 1.39 times with AVX2 flags (their fastest pass ÷ the slowest
>   of `apex`'s three rounds). The 16 other comparison solvers of tdoku's benchmark, on
>   5,000-puzzle samples with AVX-512 flags only: at least 1.79 times.
> - **Schoku and gss**, timed later on an Intel Xeon family 6 model 207, ratios taken inside
>   those runs. Schoku v1.0.2 56a4bab (g++ 13.3 `-O3` and its Makefile's flags, one call
>   per puzzle), three rounds in every condition: `apex` ahead in all 54 comparisons,
>   single-round ratios 1.12 to 6.02, 1.33 to 4.59 by the fastest pass of three rounds. gss bf82150, nine configurations, one round on
>   5,000-puzzle samples with AVX-512 flags: its fastest configuration takes 13.5 to 125.8
>   times `apex`'s time.
> - **Against the released tdoku** (af42618, without the unmerged PR #14): ahead in every
>   native cell, by 1.16x (magictour) to 7.10x (kaggle) at limit 1. At limit 2 by 1.18x to
>   6.92x against a tdoku build patched by us to return the solution (full-size samples
>   included; 1.20x to 6.92x without them), and by 1.20x to 6.52x against the unpatched
>   build, which only counts.
> - **Built on:** tdoku and tdoku PR #14 (search), hydrosudoku (band-word search), Sudoku
>   Race (cell-major front end, template kernel). Licences: `engine/README.md`.

### Caveats that go with any wording

1. **One machine.** One shared virtual machine and one CPU model for the main tables, no
   independent reproduction. Schoku and gss were timed on a second CPU model (caveat 7),
   and that machine is much noisier: there `apex`'s fastest pass differs between the three rounds by 16% in the median cell and by up to 82% (34 of 54 cells above 10%); on model 173 it is 3% in the median cell and at most 7%.
   The 4% tie threshold was set on model 173.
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
   Checks on puzzles the thresholds were not fitted on:
   - Template step, held-out hard puzzles with one solution (D38): 18% to 26% faster on one
     set (forum_hardest_1106 plus one clue); on the other (forum_hardest_1905_11+ plus two
     clues) 3% to 6% faster at limit 2 and level at limit 1.
   - Template step, held-out puzzles with several solutions: 4% to 13% slower (D38).
   - Front-end switch: crossover at 30 clues on fresh one-solution puzzles; 5% to 17%
     slower on inputs with several solutions and 30 to 40 clues (D39).
   - Those held-out sets were timed against our own variants only, not against rivals. The
     randomly transformed benchmark puzzles are the one out-of-sample comparison with
     rivals (18 cells: 15 ahead, 3 level).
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
7. **Solvers that are not in the comparison, or only partly.**
   - Schoku and gss were added on 2026-12-06, on a different CPU model from the main
     tables (section 3, "Schoku and gss"). They are compared with `apex` timed in the same
     runs, not with the times of the other tables.
   - Schoku was called once per puzzle, through an adapter of ours around its unmodified
     source. Three of its four builds honour the limit and carry the verdicts. The fourth
     uses its default rules (`-rr`, the mode of the Code Golf timing), which take the
     puzzle to have one solution: it is timed at limit 1 only, returns wrong answers on
     serg and gen_puzzles (no time there), and takes 1.13 to 5.86 times `apex`'s time on
     the other seven datasets.
   - Schoku was built by us with Ubuntu's g++ 13.3, the compiler it is written for, which
     adds hardening by default (stack protector, `_FORTIFY_SOURCE`); the other C/C++ rivals
     are clang builds without it. A clang build of Schoku was 5% to 10% faster than the
     g++ build on one hard dataset in a rough check. A gain of that size would leave the
     ratios by fastest pass (1.33 and up) above the threshold, but not the lowest single
     round (1.12), so "ahead in every round of all 54" is open in that one comparison
     until clang rows and a g++ build without hardening are timed; that run is under way.
   - Set against the slowest of `apex`'s three rounds, the pairing used for the one-round
     builds, Schoku's fastest pass is 1.037 times `apex`'s time at the lowest (magictour,
     limit 1, AVX-512 flags).
   - Schoku has no round with the solver order reversed; `apex` was timed first in every
     run. Its default-rules build is the fastest of its four builds in 8 of the 21 limit 1
     cells where it has a time, and is outside the 54 comparisons.
   - gss has one round, on 5,000-puzzle samples, with AVX-512 flags only. Its guess counter
     does not work, so no guess figure is reported for it. In that single round the
     released tdoku, which only counts there, is level with `apex` on serg at limit 2
     (tdoku ÷ `apex` 0.99).
   - RKCR7 and ZSolver were not built. A variant "H2+PR" described in Sudoku Race's
     documents has no published source. Two development variants of tdoku (`_tdev_basic`,
     `_tdev_basic_heuristic`) are not in our harness.
   - npm: `sudoku-wasm-engine` (C++ compiled to wasm with threads) was found and not
     evaluated (`bench/web/COMPETITORS.md`).
   - 30 of the 41 builds have one round (21 of the first field and the nine gss
     configurations), none of them on transformed puzzles, 25 of them without an
     AVX2-flags row and on 5,000-puzzle samples.
   - 14 cells of those one-round files have no time: SK_BFORCE2 does not support limit 1
     (9 cells) and returns a wrong answer on gen_puzzles at limit 2; fast_solv_9r2 and
     zerodoku return wrong answers on gen_puzzles at both limits.
8. **Platforms.** `apex` needs x86-64 with AVX2 (the cell-major front end also BMI2) or
   WebAssembly SIMD. There is no ARM back end and no Safari or phone measurement. Without
   WebAssembly SIMD the package falls back to the tdoku port.
9. **Browser.** Five of nine datasets, first-n samples, headless builds of both browsers,
   the whole browser on one core. The rival wasm builds were compiled by us (their authors
   publish none); hydrosudoku and fastdoku run their scalar engines in wasm because they
   have no WebAssembly SIMD back end (D18). Correctness of the shipped wasm package is
   covered by a full differential in Node (66 runs, 0 not ok, 7,734,954 validated solves
   per engine and build), not inside the browsers. On two held-out sets of puzzles with
   several solutions, tdoku's wasm build was faster than `apex` in Node (by 12% and 47%,
   D44, measured with the previous module). The WebAssembly build searches a different
   tree from the native build (D49): node counts differ, and for an input with several
   solutions at limit 1 the two builds can return different valid solutions.
10. **Level cells** (12 of 54). A: kaggle limit 2, 17_clue limit 1, magictour limit 1 and
    limit 2. T: kaggle limit 2, 17_clue limit 1, magictour limit 2. 2: kaggle limit 2,
    17_clue limit 1, magictour limit 2, serg limit 1, gen_puzzles limit 2.
    - magictour limit 2: in one round of three the count-only build of tdoku + PR #14 was
      5% faster than `apex`, on transformed puzzles (0.95) and again on full-size samples
      (0.95). Against the build that returns the solution the lowest round is 0.96.
    - In two of these cells the rival has the lower fastest pass over all three rounds:
      magictour limit 2 with AVX2 flags (0.98) and on full-size samples (0.98), both
      against the count-only build.
11. **Thin margins.** Four "ahead" cells have a round within one point of the 4% line:
    serg limit 1 A (1.048), unbiased limit 1 T (1.048), gen_puzzles limit 1 with AVX2 flags
    (1.048) and kaggle limit 2 on full-size samples (1.042). With a 5% line the count would
    be 39 ahead and 15 level; with 3%, 44 and 10 (section 8). No variant has a cell behind.
    The third of these is the cell that a fourth round turned to level (caveat 12).
12. **Weak points of the native protocol.**
    - A row of the 20,000-puzzle matrix is a timed window of 0.25 s, so about 0.75 s per
      solver and cell over three rounds.
    - Rows carry no timestamp, so the interleaving of solvers cannot be checked afterwards.
    - In the same time budget the faster solver completes more passes (unbiased limit 2:
      `apex` 11, the rival 8), a small bias of "fastest pass" in its favour.
    - 17% to 28% of process runs on this machine are 6% to 64% slow (`RESULTS.md`); three
      rounds is a small number against that.
    - In rounds 1 to 3 `apex` was the first solver timed in every hold of the benchmark
      lock. After the audit a fourth round was run with the order reversed, `apex` last
      (section 8 of `bench/results/round3_claim_facts.md`). The position shows no
      systematic effect: per cell, `apex`'s slowdown against its own fastest round ÷ its
      rival's is 0.952 to 1.069, median 0.998. In that round alone the ratio is above 1.04
      in 47 of 54 cells. Requiring more than 4% in all four rounds gives 41 ahead, 13 level,
      0 behind: gen_puzzles limit 1 with AVX2 flags becomes level (0.99 in round 4).

## 3. Per-dataset standing (native)

Each cell: lowest to highest per-round ratio (rival time ÷ `apex` time, fastest pass of each
round) against the closest rival of that cell. Columns A, T, 2, F as defined at the top.
Where the closest rival differs between conditions, the conditions are named in brackets;
`*` belongs to the build named before it. Source: section 1 of
`bench/results/round3_claim_facts.md`.

| dataset | limit | A | T | 2 | F | closest rival (conditions) | verdict |
|---|--:|---|---|---|---|---|---|
| kaggle | 1 | 1.14 to 1.17 | 1.14 to 1.17 | 1.11 to 1.15 | 1.05 to 1.14 | Sudoku Race | ahead in all four |
| kaggle | 2 | 1.04 to 1.05 | 1.02 to 1.06 | 1.01 to 1.04 | 1.04 to 1.06 | Sudoku Race* | level: A, T, 2; ahead: F |
| unbiased | 1 | 1.08 to 1.10 | 1.05 to 1.07 | 1.08 to 1.11 | 1.04 to 1.09 | Sudoku Race | ahead: A, T, 2; level: F |
| unbiased | 2 | 1.41 to 1.45 | 1.36 to 1.43 | 1.34 to 1.39 | 1.42 to 1.49 | Sudoku Race* (A, T, F); hydrosudoku* (2) | ahead in all four |
| 17_clue | 1 | 1.01 to 1.03 | 1.01 to 1.04 | 1.03 to 1.13 | 1.01 to 1.06 | Sudoku Race | level in all four |
| 17_clue | 2 | 1.13 to 1.19 | 1.14 to 1.19 | 1.19 to 1.23 | 1.14 to 1.16 | Sudoku Race* | ahead in all four |
| magictour_top1465 | 1 | 1.03 to 1.08 | 1.08 to 1.12 | 1.11 to 1.17 | 1.08 to 1.09 | tdoku + PR #14 | level: A; ahead: T, 2, F |
| magictour_top1465 | 2 | 1.00 to 1.01 | 0.95 to 1.01 | 0.98 to 1.01 | 0.95 to 1.00 | tdoku + PR #14 (A); tdoku + PR #14* (T, 2, F) | level in all four |
| forum_hardest_1905 | 1 | 1.27 to 1.35 | 1.28 to 1.33 | 1.29 to 1.37 | 1.32 to 1.37 | tdoku + PR #14 (A, T, F); Sudoku Race (2) | ahead in all four |
| forum_hardest_1905 | 2 | 1.35 to 1.37 | 1.31 to 1.35 | 1.35 to 1.37 | 1.34 to 1.38 | tdoku + PR #14 (A, T, F); tdoku + PR #14* (2) | ahead in all four |
| forum_hardest_1905_11+ | 1 | 1.27 to 1.28 | 1.27 to 1.29 | 1.23 to 1.28 | 1.26 to 1.36 | tdoku + PR #14 (A, T, F); Sudoku Race (2) | ahead in all four |
| forum_hardest_1905_11+ | 2 | 1.30 to 1.36 | 1.24 to 1.37 | 1.31 to 1.36 | 1.29 to 1.30 | tdoku + PR #14* (A, T, 2); tdoku + PR #14 (F) | ahead in all four |
| forum_hardest_1106 | 1 | 1.43 to 1.51 | 1.38 to 1.48 | 1.30 to 1.35 | 1.39 to 1.45 | Sudoku Race (A, 2, F); tdoku + PR #14 (T) | ahead in all four |
| forum_hardest_1106 | 2 | 1.33 to 1.38 | 1.36 to 1.38 | 1.41 to 1.43 | 1.35 to 1.43 | tdoku + PR #14* (A, 2); tdoku + PR #14 (T, F) | ahead in all four |
| serg_benchmark | 1 | 1.05 to 1.12 | 1.10 to 1.12 | 1.03 to 1.08 | 1.07 to 1.12 | Sudoku Race | ahead: A, T, F; level: 2 |
| serg_benchmark | 2 | 1.21 to 1.29 | 1.23 to 1.26 | 1.17 to 1.22 | 1.23 to 1.26 | fastdoku* (A, T, F); hydrosudoku* (2) | ahead in all four |
| gen_puzzles | 1 | 1.13 to 1.16 | 1.14 to 1.18 | 1.05 to 1.09 | 1.18 to 1.24 | Sudoku Race | ahead in all four |
| gen_puzzles | 2 | 1.12 to 1.19 | 1.13 to 1.18 | 1.02 to 1.05 | 1.17 to 1.26 | Sudoku Race* | ahead: A, T, F; level: 2 |

Counts by the verdict rule: A 14 ahead and 4 level; T 15 and 3; 2 13 and 5; F 15 and 3. No
cell is behind.

### Schoku and gss (added 2026-12-06)

Both were timed after the tables above, in a session that ran on another CPU model (Intel
Xeon family 6 model 207 instead of model 173). `apex` and tdoku were therefore timed again
beside them, and every ratio is taken inside one run. Source and method:
[`bench/results/gss_schoku_facts.md`](bench/results/gss_schoku_facts.md), decision D50.

**Schoku** v1.0.2 (GPL-3.0), called once per puzzle, three rounds, 20,000-puzzle samples.
Each cell: lowest to highest per-round ratio of the fastest of the three Schoku builds that
honour the limit.

| dataset | limit | A | T | 2 | fastest Schoku row (A, T, 2) | verdict (A, T, 2) |
|---|--:|---|---|---|---|---|
| kaggle | 1 | 4.20 to 4.99 | 2.70 to 4.59 | 3.18 to 3.78 | schoku, schoku_md, schoku_md | ahead, ahead, ahead |
| kaggle | 2 | 4.04 to 4.29 | 3.91 to 6.02 | 2.62 to 4.96 | schoku_lib, schoku_lib, schoku | ahead, ahead, ahead |
| unbiased | 1 | 1.97 to 2.27 | 1.66 to 2.09 | 2.01 to 2.49 | schoku, schoku, schoku | ahead, ahead, ahead |
| unbiased | 2 | 1.78 to 2.01 | 1.45 to 1.98 | 1.57 to 2.27 | schoku, schoku, schoku | ahead, ahead, ahead |
| 17_clue | 1 | 2.01 to 2.45 | 2.09 to 2.86 | 1.94 to 2.07 | schoku, schoku, schoku | ahead, ahead, ahead |
| 17_clue | 2 | 2.10 to 2.74 | 2.12 to 2.66 | 1.60 to 1.76 | schoku, schoku, schoku | ahead, ahead, ahead |
| magictour_top1465 | 1 | 1.39 to 1.51 | 1.30 to 1.42 | 1.31 to 1.44 | schoku, schoku, schoku | ahead, ahead, ahead |
| magictour_top1465 | 2 | 1.29 to 1.49 | 1.50 to 1.62 | 1.12 to 1.43 | schoku, schoku, schoku | ahead, ahead, ahead |
| forum_hardest_1905 | 1 | 2.57 to 2.78 | 2.39 to 2.63 | 2.07 to 2.40 | schoku, schoku, schoku_md | ahead, ahead, ahead |
| forum_hardest_1905 | 2 | 2.58 to 2.88 | 2.66 to 3.04 | 2.44 to 2.85 | schoku_lib, schoku_lib, schoku_lib | ahead, ahead, ahead |
| forum_hardest_1905_11+ | 1 | 2.39 to 2.60 | 2.30 to 2.62 | 2.22 to 2.41 | schoku, schoku, schoku | ahead, ahead, ahead |
| forum_hardest_1905_11+ | 2 | 2.42 to 2.97 | 2.64 to 2.84 | 2.20 to 2.66 | schoku, schoku_lib, schoku | ahead, ahead, ahead |
| forum_hardest_1106 | 1 | 2.80 to 3.64 | 2.46 to 2.94 | 2.08 to 2.60 | schoku_md, schoku_lib, schoku_md | ahead, ahead, ahead |
| forum_hardest_1106 | 2 | 2.73 to 3.64 | 2.62 to 2.99 | 1.84 to 2.49 | schoku_lib, schoku_lib, schoku_lib | ahead, ahead, ahead |
| serg_benchmark | 1 | 1.52 to 2.04 | 2.10 to 2.29 | 2.06 to 2.53 | schoku_lib, schoku_lib, schoku_lib | ahead, ahead, ahead |
| serg_benchmark | 2 | 1.69 to 2.02 | 1.66 to 2.50 | 1.50 to 2.09 | schoku_lib, schoku_lib, schoku_lib | ahead, ahead, ahead |
| gen_puzzles | 1 | 2.43 to 2.46 | 2.21 to 3.63 | 2.02 to 2.09 | schoku, schoku, schoku_lib | ahead, ahead, ahead |
| gen_puzzles | 2 | 2.09 to 2.60 | 1.88 to 2.51 | 1.82 to 2.77 | schoku, schoku, schoku_lib | ahead, ahead, ahead |

`apex` is ahead in all 54 comparisons; the per-round ratios run from 1.12 to 6.02, and by
the fastest pass over the three rounds from 1.33 to 4.59. Schoku is
not the closest rival of any cell. Its fourth build, with the default rules that assume one
solution, takes 1.13 to 5.86 times `apex`'s time at limit 1 on the seven datasets where its
answers are right.

**gss** (GPL-3.0-or-later), nine configurations, one round, 5,000-puzzle samples, AVX-512
flags, µs per puzzle by fastest pass:

| dataset | limit | apex | tdoku | fastest gss configuration | its time | ratio to apex | slowest gss configuration | its time |
|---|--:|--:|--:|---|--:|--:|---|--:|
| kaggle | 1 | 0.150 | 1.167 | gss7 | 18.79 | 124.9 | gss4 | 24.48 |
| kaggle | 2 | 0.152 | 1.414 | gss2 | 19.19 | 125.8 | gss5 | 24.58 |
| unbiased | 1 | 1.437 | 3.630 | gss1 | 30.12 | 21.0 | gss | 212 |
| unbiased | 2 | 1.633 | 3.465 | gss1 | 29.44 | 18.0 | gss5 | 193 |
| 17_clue | 1 | 1.419 | 4.324 | gss1 | 41.58 | 29.3 | gss8 | 83.80 |
| 17_clue | 2 | 1.387 | 3.567 | gss1 | 47.85 | 34.5 | gss7 | 81.50 |
| magictour_top1465 | 1 | 5.201 | 6.448 | gss1 | 172 | 33.0 | gss8 | 1037 |
| magictour_top1465 | 2 | 8.399 | 10.19 | gss1 | 179 | 21.3 | gss | 977 |
| forum_hardest_1905 | 1 | 11.99 | 25.87 | gss1 | 492 | 41.1 | gss8 | 7560 |
| forum_hardest_1905 | 2 | 21.21 | 43.49 | gss1 | 489 | 23.1 | gss | 7722 |
| forum_hardest_1905_11+ | 1 | 16.09 | 26.62 | gss1 | 641 | 39.8 | gss | 9312 |
| forum_hardest_1905_11+ | 2 | 26.84 | 47.32 | gss1 | 604 | 22.5 | gss | 8929 |
| forum_hardest_1106 | 1 | 19.82 | 42.09 | gss1 | 978 | 49.3 | gss | 14401 |
| forum_hardest_1106 | 2 | 36.78 | 75.17 | gss1 | 921 | 25.0 | gss | 14956 |
| serg_benchmark | 1 | 1.309 | 1.736 | gss1 | 21.46 | 16.4 | gss8 | 590 |
| serg_benchmark | 2 | 2.061 | 2.041 | gss1 | 27.79 | 13.5 | gss | 624 |
| gen_puzzles | 1 | 0.152 | 0.260 | gss1 | 5.881 | 38.6 | gss8 | 30.50 |
| gen_puzzles | 2 | 0.155 | 0.289 | gss1 | 6.113 | 39.4 | gss8 | 30.57 |

The fastest gss configuration takes 13.5 times `apex`'s time at the least (gss1 on serg_benchmark, limit
2) and 125.8 times at the most (gss2 on kaggle, limit 2).

**The second CPU model.** Fastest pass here ÷ fastest pass in the tables above, and tdoku ÷
`apex` on each machine:

| condition | apex | tdoku | tdoku_cc_fs | tdoku / apex here | tdoku / apex earlier |
|---|---|---|---|---|---|
| AVX-512 flags | 1.21 to 1.47 | 1.21 to 1.53 | 1.24 to 1.51 | 1.10 to 8.13 | 1.21 to 6.79 |
| AVX-512 flags, transformed puzzles | 1.21 to 1.44 | 1.28 to 1.89 | 1.26 to 1.50 | 1.23 to 7.83 | 1.21 to 6.74 |
| AVX2 flags | 1.23 to 1.61 | 1.33 to 1.61 | 1.31 to 1.55 | 1.28 to 7.10 | 1.19 to 6.19 |

On this machine the rounds spread far more widely: `apex`'s fastest pass differs between the three rounds by 16% in the median cell and by up to 82% (34 of 54 cells above 10%); on model 173 it is 3% in the median cell and at most 7%.
The 4% tie threshold was set on model 173. Against tdoku, by the verdict rule over the
same 54 comparisons, `apex` is ahead in 50, level in 4 and behind in 0 with the released
build, and ahead in 52, level in 2 and behind in 0 with the build patched to return the
solution (per-round ratios 0.95 to 9.95). The comparisons that are not "ahead": magictour_top1465 limit 2, A, tdoku: 0.95 to 1.20 (level); magictour_top1465 limit 2, A, tdoku_cc_fs: 1.03 to 1.16 (level); serg_benchmark limit 1, A, tdoku: 1.04 to 1.63 (level); serg_benchmark limit 2, A, tdoku: 1.02 to 1.64 (level); magictour_top1465 limit 2, 2, tdoku: 0.99 to 1.35 (level); magictour_top1465 limit 2, 2, tdoku_cc_fs: 0.99 to 1.32 (level).
On model 173 every comparison with tdoku is ahead (section 1). In the single gss round,
tdoku ÷ `apex` is 0.99 on serg at limit 2. The seven leading builds are being timed in
three rounds on model 207; until those tables exist, the verdicts of this file stand for
model 173 only.


## 4. Browser standing

Each cell: lowest to highest ratio (their median ÷ our median, inside one browser session)
over six rounds in each of Chrome for Testing 158 and Firefox 161 (both headless), one
JavaScript call per puzzle, with the number of ratios in brackets; the largest sample of
each dataset (first 2,000 puzzles, or the whole file for magictour and 1106). hydrosudoku
and fastdoku run their scalar engines in wasm (caveat 9). Source: section 6 of
`bench/results/round3_claim_facts.md`; every round is listed in the "Facts" section of
`bench/web/RESULTS_PRELIM.md`.

| dataset | mode | tdoku wasm (counts only at limit 2) | tdoku wasm that returns the grid | hydrosudoku, fastdoku wasm | our own tdoku port (same module) | rounds: Chromium / Firefox |
|---|---|---|---|---|---|---|
| kaggle | limit1 | 1.41 to 2.82 (24) |  | 1.16 to 2.39 (24) | 1.70 to 2.43 (12) | 6 / 6 |
| kaggle | limit2 | 1.02 to 2.92 (24) | 1.65 to 3.07 (12) | 1.02 to 1.86 (24) | 1.33 to 2.40 (12) | 6 / 6 |
| 17_clue | limit1 | 1.35 to 2.22 (24) |  | 1.03 to 1.77 (24) | 1.25 to 1.60 (12) | 6 / 6 |
| 17_clue | limit2 | 0.88 to 2.00 (24) | 1.02 to 2.09 (12) | 0.96 to 2.16 (24) | 0.97 to 1.55 (12) | 6 / 6 |
| magictour_top1465 | limit1 | 0.69 to 1.68 (24) |  | 0.73 to 1.59 (24) | 0.70 to 1.07 (12) | 6 / 6 |
| magictour_top1465 | limit2 | 0.96 to 1.27 (24) | 0.96 to 1.65 (12) | 1.11 to 1.80 (24) | 0.87 to 1.04 (12) | 6 / 6 |
| forum_hardest_1905_11+ | limit1 | 1.12 to 2.45 (24) |  | 1.27 to 2.28 (24) | 1.03 to 1.72 (12) | 6 / 6 |
| forum_hardest_1905_11+ | limit2 | 1.54 to 2.69 (24) | 1.57 to 2.40 (12) | 1.85 to 2.61 (24) | 1.42 to 2.04 (12) | 6 / 6 |
| forum_hardest_1106 | limit1 | 1.57 to 2.52 (24) |  | 1.43 to 2.22 (24) | 1.35 to 1.97 (12) | 6 / 6 |
| forum_hardest_1106 | limit2 | 1.53 to 2.84 (24) | 1.53 to 2.15 (12) | 2.24 to 3.70 (24) | 1.34 to 2.10 (12) | 6 / 6 |

By the verdict rule (more than 4% faster in every round of both browsers), over the 25
comparisons with rival builds in this table: 15 ahead, 10 level, 0 behind.

This series was measured with the WebAssembly module of decision D49 (sha256 26645bec…) while the
machine carried other work: the median pass-to-pass spread of a timed cell was 15% in
Chromium and 21% in Firefox. The series with the previous module (aebc3d62…, commit
`417dd01` of this file) had 8% and 14% and counted 22 ahead, 3 level, 0 behind. The two
modules were compared back to back in D49: in Node the new one takes 0.856 to 1.006 of the
old one's time over five datasets and both modes.

- **Ahead of every rival wasm build** on forum_hardest_1905_11+ and forum_hardest_1106 in
  both modes (1.12 to 3.70) and on kaggle at limit 1 (1.16 to 2.82).
- **Level in at least one comparison** on kaggle at limit 2 (1.02 to 3.07), 17_clue at
  limit 1 (1.03 to 2.22; level against hydrosudoku and fastdoku only) and limit 2 (0.88 to
  2.16), and magictour in both modes (limit 1: 0.69 to 1.68; limit 2: 0.96 to 1.80, ahead
  of hydrosudoku and fastdoku there, 1.11 to 1.80).
- **Our own tdoku port**, compiled into the same module, is not a rival: on magictour
  `apex` is level with it at limit 1 (0.70 to 1.07) and at limit 2 (0.87 to 1.04); with the
  previous module `apex` took 5% to 25% longer than the port at limit 1 in every round. On
  the other four datasets the range is 0.97 to 2.43.
- **One call per batch** instead of one call per puzzle: 23 ahead, 2 level (magictour limit
  2 against the two tdoku builds, 0.88 to 1.19 and 0.92 to 1.19), 0 behind.

Against what the app ships and what npm offers (one call per puzzle). Range: their median
(one session) ÷ each of our six round medians. Least favourable: their fastest pass ÷ our
slowest round median.

| dataset | engine.js ÷ ours | least favourable | fastest npm package ÷ ours | least favourable | package | engine.js measured |
|---|---|--:|---|--:|---|---|
| kaggle | 6.5 to 13.0 | 6.32 | 7.5 to 17.6 | 7.3 | `rustoku-wasm`, `sudokublitz` | 2026-12-06 |
| 17_clue | 4.4 to 8.0 | 4.27 | 22.6 to 40.3 | 19.6 | `algorithm-ts-sudoku`, `sudoku-dlx` | 2026-12-06 |
| magictour_top1465 | 4.5 to 10.8 | 4.23 | 16.6 to 28.5 | 14.3 | `sudoku-dlx` | 2026-12-06 |
| forum_hardest_1905_11+ | 8.4 to 14.8 | 8.00 | 21.3 to 33.1 | 16.6 | `sudoku-dlx` | 2026-12-06 |
| forum_hardest_1106 | 11.3 to 18.8 | 11.07 | 23.8 to 46.6 | 23.4 | `sudoku-dlx` | 2026-12-06 |

`engine.js` was measured on 2026-12-06 in separate sessions of the same browsers; the npm
packages on 2026-12-05 (26 packages, 2 with wrong answers). Over all datasets and both
browsers: `engine.js` 4.4x to 18.8x (least favourable 4.2x); the fastest correct npm
package 7.5x to 46.6x (least favourable 7.3x).

## 5. Code Golf Stack Exchange

A different protocol (whole process, file in and file out, 49,151 puzzles with 17 clues);
its numbers must not be mixed with the tables above. Details and the list of entries:
`bench/CODEGOLF.md`. Raw outputs: `bench/results/raw/codegolf/`.

Measured on our machine, engine `ae3abc9`, two sets of 15 interleaved runs, whole process,
output checked against the published SHA-256. The table shows the lower minimum of the two
sets:

| program | flags | threads | ms |
|---|---|--:|--:|
| ours | AVX2 (`x86-64-v3`) | 1 | 61.7 |
| ours | AVX-512 (`native`) | 1 | 54.5 |
| Schoku v1.0.2 | AVX2, as in its answer | 1 | 107.5 |
| tdoku's entry | AVX2 (`x86-64-v3`) | 1 | 136.0 |
| tdoku's entry | `native` | 1 | 124.7 |
| ours | AVX2 | 4 | 22.5 |
| Schoku v1.0.2 | AVX2 | 4 | 30.1 |

- The official machine has AVX2 and no AVX-512, so the AVX2 rows are the ones that predict
  an official run. Inside each set, by minimum, our time is 0.45 to 0.46 of tdoku's and
  0.57 to 0.59 of Schoku's, single-threaded (by median: 0.44 to 0.45 and 0.57).
- tdoku's official score is 0.201 s; scaled by 0.45 that is about 0.09 s, an estimate and
  not a score.
- Four threads: 0.73 to 0.75 of Schoku's time by minimum, 0.76 to 0.78 by median. These
  rows are upper bounds on time (the machine may not have been idle).
- tdoku's program reads a file prepared outside the timed run (dots for empty cells, no
  count line), as its own answer does; ours and Schoku read the published file.
- Our entry is `apex`, so it contains the code ported from tdoku, tdoku PR #14, hydrosudoku
  and Sudoku Race; an answer posted there must say so.
- Two unofficial entries (Mirage, Dokumacı) were not built here.

## 6. What would upgrade each statement

Measurements, in order of value:

1. Idle bare-metal runs on named CPUs (the owner's Zen 5 machine is prepared; an Intel CPU
   with AVX-512; a real AVX2-only CPU), at least 5 interleaved rounds with the solver order
   rotated and a timestamp in every row, ideally by a third party. This resolves the 12
   level cells and removes "one virtual machine" from sentence A.
2. Safari on Apple Silicon and Chrome on Android, all nine datasets, stride samples, at
   least 5 same-session rounds. Required for any "on the web" sentence.
3. Rivals timed on the held-out sets of D38 and D39, natively and in wasm.
4. RKCR7 in the harness; three rounds for the 30 one-round builds; `apex` inside tdoku's
   own `run_benchmark`; PGO builds of the rivals. (Schoku and gss: done on 2026-12-06,
   section 3.)
5. For "world": an ARM NEON back end and a multi-threaded protocol.

Engineering, where `apex` is level or weak:

- **magictour** (limit 2 everywhere; limit 1 in the browser): the puzzles all need search
  and most are too light for the template step (gate: root weight 150), so `apex` runs the
  search rule of tdoku + PR #14 from its handed-over state, which costs 13% more nodes at
  limit 2 (5.72 against 5.05 per puzzle; re-propagating that state was measured and
  rejected, D27). In the browser the volume rule cost more than it saved (its chooser
  takes 0.49 to 0.56 µs per call in V8, 30% of the time on this set), so the WebAssembly
  build now branches by tdoku's rule (D49); `apex` is level with our own tdoku port there.
- **17_clue limit 1** (level with Sudoku Race, 1% to 6% ahead per round with AVX-512
  flags): needs cycle counters to find where the remaining time goes; this machine has
  none.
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
cell. The round 3 claim documents were then audited again (section 8).

## 8. Audit of the round 3 claims

An independent reviewer, with no part in the engine work or in these documents, recomputed
every number of `CLAIM.md`, `STATUS.md`, `SUMMARY.md` and `bench/CODEGOLF.md` at commit
`3da7057` from the raw result files with its own scripts. Report:
[`research/red_team/ROUND3.md`](research/red_team/ROUND3.md); scripts and outputs:
`research/red_team/round3/`.

Result:

- 585 typed values compared with the raw data, 0 mismatches.
- Native verdicts recompute: 42 / 12 / 0 and, on full-size samples, 15 / 3 / 0. Browser
  verdicts recompute: 22 / 3 / 0 and 24 / 1 / 0.
- No `apex` row is anything but `ok` (728 native rows, 260 browser rows); all 418
  differential runs are `ok`.
- No solver in any raw file is faster than `apex` in any cell, so restricting the closest
  rival to the three-round builds excludes none.
- Engine sources are the same for all native rows; the rival checkouts are at the stated
  commits; the browser rows use the committed wasm file.
- 27 findings: 4 wrong numbers, 7 unsupported statements, 5 undisclosed choices, 5 on
  wording, 6 notes. None changes a verdict count.
- The reviewer would not sign sentence A as it stood, and gave the wording it would sign.
  That wording is now sentence A.

Sensitivity of the native verdicts to the rule (ahead / level / behind), from the report:

| statistic | 54 cells (A, T, 2) | full-size (18 cells) |
|---|---|---|
| documented rule (fastest pass per round, 4%) | 42 / 12 / 0 | 15 / 3 / 0 |
| same, 3% | 44 / 10 / 0 | 16 / 2 / 0 |
| same, 5% | 39 / 15 / 0 | 14 / 4 / 0 |
| median per round, 4% | 43 / 11 / 0 | 13 / 5 / 0 |
| median per round, 3% | 45 / 9 / 0 | 15 / 3 / 0 |
| median per round, 5% | 41 / 13 / 0 | 13 / 5 / 0 |
| fastest pass of all three rounds, 4% | 48 / 6 / 0 | 16 / 2 / 0 |
| same, 3% | 49 / 5 / 0 | 17 / 1 / 0 |
| same, 5% | 45 / 9 / 0 | 16 / 2 / 0 |
| median of all passes of the three rounds, 4% | 47 / 7 / 0 | 16 / 2 / 0 |
| fastest rival of each round, 4% | 42 / 12 / 0 | 15 / 3 / 0 |
| all 9 pairings of rounds, 4% | 41 / 13 / 0 | 14 / 4 / 0 |
| only rivals that return the solution, 4% | 46 / 8 / 0 | 15 / 3 / 0 |

Browser, 25 comparisons: 22 / 3 / 0 by median and by fastest pass, at 3%, 4% and 5%.
Chromium alone 23 / 2 / 0, Firefox alone 22 / 3 / 0.

What was done about the findings (numbers as in the report):

| finding | what it said | what changed |
|---|---|---|
| F1 | "25 solver builds" is 25 solvers in 28 builds | corrected here and in `SUMMARY.md` |
| F2 | "0 wrong answers per build" was stated for all three engines; true for `apex` only | `STATUS.md` states it per engine |
| F3 | instruction count of the tdoku port was the figure from before D17 | 7,056 in `STATUS.md` |
| F4 | `SUMMARY.md` listed 11 of the 12 level cells | magictour limit 1 (A) added |
| F5, F6, F13 | "every solver we could build and validate"; 42 of 54 beside two named conditions; closest rival undefined | sentence A replaced; definitions at the top of this file; one-round builds stated in the technical README |
| F7 | derived ranges were in no generated file | `bench/scripts/claim_facts.py` generates them |
| F8 | held-out gain of the template step quoted for one of two sets | caveat 4 gives both |
| F9 | this section was announced before it existed | written |
| F10 | "open benchmark you can re-run" while the repository is private | marked as usable only after publication |
| F11 | Code Golf timings had no raw file in the repository | `bench/results/raw/codegolf/`, including the hash checks for 1, 3 and 4 threads |
| F12 | which tdoku build at limit 2 | both builds and both ranges stated |
| F14 | hydrosudoku and fastdoku are scalar in wasm | stated in section 4, caveat 9 and the footnote |
| F15 | `engine.js` range used the more favourable pairing only | least favourable added (4.9x then; 4.2x with the module of D49) |
| F16 | Code Golf ratios paired minima of different sets; tdoku's prepared input | per-set ratios; input note in section 5 |
| F17 | `*` marks wrong in 7 of 72 cells of section 3 | table generated, one mark per build and condition; caveat 10 names the count-only build |
| F18 | `bench/CODEGOLF.md` did not attribute the ported code | added there |
| F19 | "desktop Chrome" | "Chrome for Testing 158 and Firefox 161, headless" |
| F20, F21 | D46 and D32 quoted without "or up to 5% more" and without the mode | corrected in `STATUS.md` |
| F22 | thin margins | caveats 10 and 11 |
| F23 | weak points of the native protocol | caveat 12; a fourth round with the solver order reversed was run: 41 / 13 / 0 over four rounds |
| F24 | `RESULTS.md` said every row carries `dirty: true` | generator corrected: 20 of 2,448 rows |
| F25, F26 | `sudoku-wasm-engine`, gss, cells without a time | caveat 7 |
| F27 | checks that hold (no runtime CPU dispatch, rival flags, wasm hash) | nothing to change |

### Review of the Schoku and gss addition

A second reviewer, with no part in the timing or in these documents and without access to
Schoku's source, checked commit `84e78e9` on 2026-12-06. Report:
[`research/red_team/SCHOKU_GSS.md`](research/red_team/SCHOKU_GSS.md); scripts:
`research/red_team/schoku_gss/`.

- 510 values of `bench/results/gss_schoku_facts.md` recomputed from the raw files with its
  own script, 0 mismatches. The 54 Schoku verdicts, the range 1.12 to 6.02, the gss range
  and "Schoku is the closest rival of no cell" all recompute.
- All 1,332 rows are from CPU model 207; no ratio mixes the two modes; the rows without a
  time are the ones the documents name.
- It would not sign sentence A as first amended, for wording and disclosure, and gave the
  wording it would sign. That wording is in sentence A now.

| finding | what | what was done |
|---|---|---|
| 1 | the clang rows said to be "being timed" were crashing: the rebuild of the benchmark binary had failed at link time and the run used the old binary | run stopped; archive fixed (`build_schoku.sh`, COMDAT groups); run restarted with clang rows and a g++ build without hardening |
| 2 | "1.12 to 6.02" are single-round extremes on a much noisier machine | every copy now says "single-round" and gives 1.33 to 4.59 by fastest pass; spread figures in caveat 1 and section 3 |
| 3 | "one virtual machine" beside a field that spans two; "20,000-puzzle samples" beside solvers timed on 5,000 | sentence A, short form, small print, `README.md`, `STATUS.md`, `SUMMARY.md` |
| 4 | Schoku is the only rival built with g++, with the distribution's hardening; "ahead in every round" is not robust to a 10% compiler gain in one comparison | caveat 7; sentence A says "compiled by us with g++"; both other builds are being timed |
| 5 | "27 solvers" counts gss once but the MiniSat and tdoku development variants separately | stated in the definition of "rival" and in sentence A |
| 6 | in the gss file tdoku is level with `apex` on serg at limit 2 (0.99) | caveat 7, section 3, facts file section 5 |
| 7 | "not the closest rival of any cell" compares ratios from two CPU models, smallest margin 1.454 against 1.435 | stated in the definition of "closest rival" and in the facts file |
| 8 | header of the facts file: `dirty` explained wrongly, "nothing typed by hand" too strong, no hash of the binary in the rows | header corrected; the restarted run stores the hashes (`bench/results/cpu207/BINARIES.sha256`) |
| 9 | stale documents (`BENCHMARK.md`, `SUMMARY.md`, `bench/README.md`, `tdoku_bench_summary.md`, `docs/results.md`, one range in D50) | corrected |
| 10 | a bound printed as 1.04 that is 1.036 | ratios within 0.006 of a threshold are printed with three decimals |
| 11 | default-rules build fastest in 8 of 21 limit 1 cells; no reversed-order round for Schoku; gss round made of two jobs | caveat 7 and D50; the restarted run has a reversed-order round |

Licence (owner's decision, 2026-12-06): our own code is under the MIT licence (`LICENSE`);
the ported parts carry their own BSD-2-Clause and MIT notices (`engine/README.md`), so the
crate and the npm package are `MIT AND BSD-2-Clause`. `site/` and `baseline/` are excluded
and stay all rights reserved.
