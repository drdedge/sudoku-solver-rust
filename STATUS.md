# STATUS

Plain-language status of the solver project, 2026-12-06, round 3 engine. The numbers come
from the generated files `RESULTS.md`, `bench/results/round3_quick_summary.md`,
`bench/results/round3_claim_facts.md` and `bench/web/RESULTS_PRELIM.md`, and, where a
decision number is given, from `DECISIONS.md`; this file adds no new measurement. An
independent reviewer recomputed them from the raw files (`research/red_team/ROUND3.md`).

How to read the numbers: time per puzzle in microseconds (µs), fastest pass of 3 rounds,
one pinned core of a 4-vCPU cloud VM (Intel Xeon with AVX-512), rustc 1.97.0 with
`-C target-cpu=native`, engine sources at commit `ae3abc9`, 20,000-puzzle samples of the
nine datasets of tdoku's benchmark (whole file for magictour, 1106 and serg). The two modes
(first solution; uniqueness proof) are separate workloads and are never compared with each
other. Ratios are rival time ÷ our time (above 1 = we are faster). A difference under 4% is
a tie on this machine; "ahead" means more than 4% faster in each of three rounds.

## 1. The engines we now have

| engine | what it is | role |
|---|---|---|
| `faithful` | straight Rust port of the app's `engine.js` solver | baseline: "what a plain port buys" |
| `tdoku_port` | Rust port of tdoku (the reference C++ solver, BSD-2-Clause) | strong baseline; fallback where there is no SIMD |
| `apex` | three stages: a SIMD front end, a short band-word search, a tdoku-style triad search with template elimination at the root | what the wasm package ships |

`apex` is built on other people's work, under their licences. The front end for puzzles
with 30 or more clues is a port of Sudoku Race. The band-word search is a port of
hydrosudoku. The triad search is a port of tdoku with the branching rule of tdoku pull
request #14. Ours are the packed round front end, the hand-overs between the stages, the
gates that decide which stage runs, and the template step at the search root.

Correctness, checked against golden solutions (0 wrong answers in every run):

| engine | AVX-512 flags | AVX2 flags | transformed puzzles | wasm in Node |
|---|---|---|---|---|
| `apex` | 7,734,954 solves | 7,734,954 | 7,734,954 | 7,734,954 |
| `tdoku_port` | 7,734,954 | 7,734,954 | not run | 7,734,954 with SIMD, 7,734,954 without |
| `faithful` | 1,864,212 | not run | not run | not run |

## 2. How the port went

First solution (limit 1), µs per puzzle:

| dataset | `faithful` (plain port of engine.js) | `tdoku_port` (Rust) | tdoku (C++ original) | `apex` | `apex` vs plain port |
|---|---:|---:|---:|---:|---:|
| kaggle (easy) | 5.384 | 0.734 | 0.777 | 0.114 | 47x |
| unbiased | 7.627 | 1.967 | 2.019 | 0.889 | 8.6x |
| 17_clue | 6.777 | 2.178 | 2.212 | 0.886 | 7.7x |
| magictour_top1465 | 22.51 | 4.370 | 4.241 | 3.506 | 6.4x |
| forum_hardest_1905 | 93.64 | 16.21 | 16.05 | 8.619 | 10.9x |
| forum_hardest_1905_11+ | 110.8 | 19.20 | 18.92 | 11.18 | 9.9x |
| forum_hardest_1106 (hardest) | 185.4 | 30.93 | 30.34 | 14.37 | 12.9x |
| serg (many solutions) | 6.730 | 1.355 | 1.333 | 0.987 | 6.8x |
| gen_puzzles (mostly invalid) | 1.857 | 0.219 | 0.223 | 0.104 | 17.9x |

(`faithful` was timed in one round, the others in three.)

Uniqueness proof (limit 2) gives the same picture: `apex` is 6.7x to 47x faster than the
plain port (kaggle 5.376 vs 0.114; 1106 417.9 vs 28.44; serg 7.780 vs 1.169).

In the browser, against the JavaScript engine the app ships today (`engine.js`), the wasm
package is 4.4x to 18.8x faster by median time per puzzle, and 4.2x when its fastest pass
is set against our slowest round (Chrome for Testing 158 and Firefox 161, both headless,
five datasets).

## 3. Holes in the current engine's design (why a plain Rust port is not enough)

Porting `engine.js` to Rust line by line keeps its algorithm, and the algorithm is where the
time goes:

1. **Cost of deduction, even with no guessing.** No engine needs a single guess on kaggle,
   yet the plain port takes 5.38 µs and `apex` 0.114 µs. The plain port keeps one 16-bit
   candidate mask per cell and loops: 20 peers per assignment, then all 27 units x 9 cells
   for hidden singles, then 54 box-line intersections, repeated until nothing changes.
   `apex` keeps the same kind of per-cell masks for easy puzzles, but 16 of them per SIMD
   register, and sweeps naked singles band by band (1,649 instructions per kaggle puzzle
   in the AVX2 build; our port of tdoku needs 7,056, D17).
2. **Weaker deduction means more guessing.** On the hardest set (1106, uniqueness proof)
   the plain port makes 347 guesses per puzzle, the tdoku port 110, tdoku + PR #14 55,
   `apex` 39. On forum_hardest_1905: 142 / 53 / 26 / 17. tdoku's "triad" representation
   finds contradictions the cell-mask rules miss; the PR #14 branching rule halves the
   nodes; template elimination at the root removes another 29% to 35%.
3. **Choice of where to guess.** The plain port guesses on the cell with fewest candidates.
   On hard puzzles, choosing the split with the smallest estimated search volume is worth
   about 2x in nodes.
4. **Per-node cost.** Each guess in the plain port copies an 81-cell grid and re-runs the
   scalar loops; the tdoku-style state is a handful of SIMD registers.

So "rewrite it in Rust" on its own is the left-hand column of the table above; the 6x to 47x
comes from the algorithm and data layout.

## 4. Optimisations: kept and rejected

Kept (decision log number in brackets):

| optimisation | measured effect |
|---|---|
| SIMD front end for singles and locked candidates, all digits at once (D11) | all of kaggle solved without search |
| Packed 4-register layout of that front end (D32) | AVX2 flags, limit 1: kaggle 0.236 -> 0.173 µs, 17_clue 1.353 -> 1.042 µs |
| Cell-major front end ported from Sudoku Race, for puzzles with 30 or more clues (D36, D37) | kaggle 18% to 23% less time; 1% to 6% more elsewhere, hence the clue-count switch |
| Hand the front end's state to the search instead of starting from the clues (D13, D40, D42) | saves the search's initialisation; D40 and D42 cut the hand-over itself (kaggle -6.5% instructions, stage-3 entry 1,700 -> 490 instructions) |
| Band-word search ported from hydrosudoku as stage 2 (D21) | serg 26% less time (AVX-512 flags), 31% to 33% (AVX2 flags); unbiased 12% to 23% |
| Branch-volume rule of tdoku PR #14, only where it pays: root weight >= 120 or after a failed branch (D7, D9, D15) | about half the nodes on hard puzzles, no loss on serg |
| Try the smaller-volume arm first (D16) | 4.0% to 6.7% fewer instructions at limit 1 on hard sets |
| Template elimination at the search root (D25) | forum_hardest_1106 20.34 -> 14.73 µs (limit 1), 40.56 -> 28.95 µs (limit 2) |
| Range hints that remove Rust's leftover bounds checks (D17) | tdoku port: -2.5% to -8.6% time |
| wasm: simd128 template kernel and packed 8-register front end (D44) | Node: kaggle -11% to -14%, hard sets -5% to -13% |
| JS boundary via `TextEncoder.encodeInto` / `TextDecoder` (D8) | cheaper string conversion per call in the browser |

Tried and rejected, with the measurement that killed each: naive lookahead branching (D4),
worklist propagation (D5), learned nogoods on top of volume branching (D10),
profile-guided optimisation (D6, D19: 0.963x to 1.010x, inside the noise), a wider stage-2
gate (D22), a second solution by digit-pair swap (D24), other template gates (D26),
re-propagation after the hand-over (D27), cheaper choosers (D28, D43: a tie in time),
AVX-512 kernels for the template step and the cell-major front end (D45: fewer
instructions, same or slower), BOLT, alignment and other build flags, OS and kernel-level
settings (the solve loop makes 0 system calls and takes 0 page faults), and the SAT/CP,
combinatorics and recent-mathematics tracks (`RESEARCH.md`).

## 5. Where we overperform and underperform

The field is 27 solvers in 45 builds. Seven builds were timed in three rounds: tdoku and
tdoku + PR #14 (each as released and patched by us to keep the solution at limit 2),
hydrosudoku, fastdoku and the single-threaded kernel of Sudoku Race. The closest rival of a
cell is the one of these seven with the lowest fastest pass. The other 21 builds (JCZSolve,
fsss2, SK_BFORCE2, the `sudoku` crate and the 16 other solvers of tdoku's benchmark) were
timed in one round, and each took at least 1.39 times `apex`'s time. Schoku (one source
compiled with g++, with and without the distribution's hardening, and with clang; three
rounds in every condition) and gss (nine configurations, one round) were timed later on a
second machine with another CPU model, beside `apex`: `apex` is ahead of Schoku's fastest
build in all 54 comparisons, single-round ratios 1.10 to 5.04 and 1.28 to 4.16 by the fastest
pass of three rounds; the fastest gss configuration takes 13.5 to 125.8 times `apex`'s
time. The seven three-round builds were timed again on that machine, where timings vary
more between rounds (11% in the median comparison for `apex`, against 3% on the first): the
count there is 31 ahead, 23 level, 0 behind, and in two level comparisons the closest rival
was faster in each of three rounds (Sudoku Race on 17_clue at limit 1 with AVX-512 flags,
0.86 to 0.99 of our time; count-only tdoku + PR #14 on magictour at limit 2 with AVX2
flags, 0.98). Only 29 comparisons are ahead on both machines, and by the fastest pass of
all four rounds one comparison there is more than 4% against `apex` (magictour at limit 2
with AVX-512 flags, 0.91) (`bench/results/cpu207_facts.md`)
(`bench/results/gss_schoku_facts.md`).

The same builds and Schoku were timed again on a third machine, a Google Cloud VM with an
AMD EPYC 9B45 (Zen 5, AVX-512). It is steadier than either Xeon VM: `apex`'s fastest pass
differs between rounds by at most 2%.
- The first run, before decision D53, counted 49 ahead, 4 level and 1 behind: Sudoku Race
  on magictour at limit 1 with AVX2 flags, 0.95 to 0.96 of our time.
- D53 changed the default of AVX2-only builds to `apex_cm_cv1_b32_l55`. The second run,
  after D53, counts 50 ahead, 4 level, 0 behind, the same over four rounds. In no round is
  the closest rival faster.
- The four level comparisons are all with AVX2 flags, at 1.02 to 1.04.
- D53 cost 15% on forum_hardest_1905 at limit 1 with AVX2 flags, which went from ahead to
  level.

The AVX2 numbers of this file predate D53 (`bench/results/zen5_facts.md`).

Lowest to highest ratio of three rounds, AVX-512 flags. `*` = that build only counts at
limit 2; `apex` also returns the solution.

| dataset | first solution | closest rival | uniqueness proof | closest rival | standing |
|---|---:|---|---:|---|---|
| forum_hardest_1106 | 1.43 to 1.51 | Sudoku Race | 1.33 to 1.38 | tdoku + PR #14* | ahead / ahead |
| forum_hardest_1905 | 1.27 to 1.35 | tdoku + PR #14 | 1.35 to 1.37 | tdoku + PR #14 | ahead / ahead |
| forum_hardest_1905_11+ | 1.27 to 1.28 | tdoku + PR #14 | 1.30 to 1.36 | tdoku + PR #14* | ahead / ahead |
| unbiased | 1.08 to 1.10 | Sudoku Race | 1.41 to 1.45 | Sudoku Race* | ahead / ahead |
| gen_puzzles | 1.13 to 1.16 | Sudoku Race | 1.12 to 1.19 | Sudoku Race* | ahead / ahead |
| serg | 1.05 to 1.12 | Sudoku Race | 1.21 to 1.29 | fastdoku* | ahead / ahead |
| kaggle | 1.14 to 1.17 | Sudoku Race | 1.04 to 1.05 | Sudoku Race* | ahead / level |
| 17_clue | 1.01 to 1.03 | Sudoku Race | 1.13 to 1.19 | Sudoku Race* | level / ahead |
| magictour_top1465 | 1.03 to 1.08 | tdoku + PR #14 | 1.00 to 1.01 | tdoku + PR #14 | level / level |

Over all three native conditions (AVX-512 flags, the same with randomly transformed puzzles,
AVX2 flags): 42 cells ahead, 12 level, 0 behind. Without the transformed puzzles: 27 ahead,
9 level, 0 behind. On full-size samples: 15 ahead, 3 level, 0 behind.

In those three rounds `apex` was always timed before its rivals. A fourth round with the
order reversed shows no effect of the position (median change of `apex` against its rival:
0.998) and, if all four rounds must agree, gives 41 ahead, 13 level, 0 behind: gen_puzzles
limit 1 with AVX2 flags becomes level.

Weak spots:

- **magictour.** Level with tdoku + PR #14 at limit 2 in every condition; in one round of
  three its count-only build was 5% faster (against the build that returns the solution the
  lowest round is 0.96). `apex` runs PR #14's rule from a handed-over state that costs 13%
  more nodes, and its triad search takes the same time or up to 5% more for 5% to 6% fewer
  instructions (D46): the reason needs cycle counters, which this VM does not have.
- **17_clue, first solution.** Level with Sudoku Race (1% to 6% ahead per round).
- **kaggle, uniqueness proof.** 1% to 6% ahead of Sudoku Race, which only counts.
- **AVX2 flags.** Level in 5 of 18 cells (those three plus serg limit 1 and gen_puzzles
  limit 2); measured on the AVX-512 CPU, not on an AVX2-only CPU, and before D53 changed
  the AVX2 build (on the Zen 5 machine: 14 ahead, 4 level, 0 behind after it).
- **Browser.** Against the rival wasm builds (compiled by us; hydrosudoku and fastdoku run
  their scalar engines in wasm), one call per puzzle, twelve rounds over both browsers: 15
  comparisons ahead, 10 level, 0 behind. Level: kaggle limit 2, 17_clue (both modes) and
  magictour (both modes). The series ran on a busier machine than the previous one, which
  counted 22, 3, 0 with the previous module; on magictour `apex` is now level with our own
  tdoku port (it was 5% to 25% slower at limit 1) after the wasm build switched to tdoku's
  branching rule (D49).
- **Thin margins.** Four "ahead" cells have a round within one point of the 4% line (serg
  limit 1; unbiased limit 1 on transformed puzzles; gen_puzzles limit 1 with AVX2 flags;
  kaggle limit 2 on full-size samples). With a 5% line the count would be 39 ahead and 15
  level; no variant of the rule puts a cell behind (`CLAIM.md`, section 8).
- **Inputs with several solutions.** The template step costs 4% to 13% and the front-end
  switch 5% to 17% on such inputs (D38, D39). In wasm, tdoku was faster than `apex` on two
  held-out sets of this kind (by 12% and 47%, D44).
- **Not built or measured:** ARM (no back end), Safari, phones, bare metal, any CPU without AVX-512 (two Intel Xeon models and one AMD Zen 5 were measured, all as VMs),
  more than one thread.
- **Thresholds chosen in sample.** The six gate constants were chosen on the nine benchmark
  datasets; the checks on other puzzles are D38 and D39.

## 6. "Why is a C++ solver faster than our Rust one?"

It is not, and where one was, the language was not the reason.

- Same algorithm, both languages: our Rust port of tdoku against the C++ original (clang
  18) is 0.944x to 1.049x of its time over nine datasets and both modes.
- Rust, C++, C and Zig all compile to the same machine code through the same or similar
  back ends (rustc and clang both use LLVM). None is "the fastest language"; they are a tie
  class. The one Rust-specific cost we found was leftover bounds checks, removed in D17.
- Where C++ rivals beat the round 1 engine, the cause was algorithmic: fastdoku and
  hydrosudoku had a cheaper search for many-solution puzzles (now stage 2, ported), and
  Sudoku Race had a cheaper front end for easy puzzles (now part of stage 1, ported).
- On this CPU, fewer instructions did not mean less time three times over (D32, D36, D45:
  512-bit and permute-heavy code ran slower with fewer instructions). Only timing decides.

## 7. How to improve, in order of expected value

1. **Measurement on a machine with cycle counters** (the owner's Zen 5 machine is
   prepared): settles magictour limit 2 and 17_clue limit 1, where the open questions are
   about cycles, not instructions. A Zen 5 VM has given a third CPU for the native claim
   (section 5 above); a bare-metal run has not been made.
2. **Browser series on an idle machine**: the series with the module of D49 was measured
   beside other work and its ranges are wide (15 ahead, 10 level, 0 behind); repeat it with
   nothing else running.
3. **Inputs with several solutions**: a gate that tells them from proper puzzles before the
   template step and the front-end switch; none tried so far works (D25, D38, D39).
4. **A count-only entry point** for callers that need no solution at limit 2 (kaggle).
5. **ARM NEON back end**: required before any claim that includes phones and Apple Silicon.
6. **Third-party reproduction** and Safari / Android measurements.

## 8. Can we say "fastest Sudoku solver in the world"?

Not as a bare sentence. What the evidence supports (`CLAIM.md` has the exact wording,
footnotes and caveats):

| statement | verdict |
|---|---|
| "Fastest Sudoku solver in the world", unqualified | not supported: three virtual machines (two Intel Xeon models, one AMD Zen 5), single thread, x86-64 only, 12 of 54 cells level on the first, 23 on the second and 4 on the third, no independent reproduction |
| "Ahead of or level with every solver timed in our benchmark harness (27 solvers, 45 builds), on all nine datasets of tdoku's benchmark, both modes, single-threaded, on two Intel Xeon (AVX-512) VMs, with AVX-512 and AVX2 flags; built on tdoku, tdoku PR #14, hydrosudoku and Sudoku Race" | supported with stated limits: over AVX-512 flags, the same on transformed puzzles, and AVX2 flags, 42 cells ahead, 12 level, 0 behind (41, 13, 0 with a fourth, reversed-order round). The count is from the first machine; on the second, where timings vary more between rounds, it is 31, 23, 0 (29, 25, 0 with the fourth round), with the closest rival faster in every one of three rounds in two level comparisons; 29 comparisons are ahead on both; "level" there means not decided (single-round ratios 0.73 to 1.97). Schoku (g++ with and without hardening, clang) and gss were timed on the second machine: ahead of Schoku's fastest build in all 54 comparisons (single-round ratios 1.10 to 5.04, 1.28 to 4.16 by fastest pass of three rounds), gss at least 13.5 times slower. On a third machine (AMD Zen 5 VM), after D53 changed the AVX2 build, the seven builds and Schoku give 50, 4, 0, with the closest rival faster in none of the rounds; the AVX2 counts of the first two machines predate D53 |
| "Faster than the released tdoku on all nine datasets, both modes" | supported: 1.16x to 7.10x at limit 1; at limit 2, 1.18x to 6.92x against the build patched by us to return the solution and 1.20x to 6.52x against the unpatched, count-only build |
| "Fastest Sudoku solver on the web" | not supported: 10 of 25 comparisons with rival wasm builds are level; Safari, phones and four datasets unmeasured |
| "4 to 18 times faster than our previous engine" | supported (browser, by median: 4.4x to 18.8x; 4.2x under the least favourable pairing) |
| "Faster than every Sudoku solver package on npm we tested" (26 packages; fastest correct one 7.5x to 47x slower) | supported |

## 9. Where to publish

Prerequisite: the GitHub repository is private today. Our own code is under the MIT licence
(`LICENSE`, owner's decision of 2026-12-06; `site/` and `baseline/` are excluded and stay all
rights reserved); the ported parts keep their BSD-2-Clause and MIT notices.

| venue | why | note |
|---|---|---|
| GitHub (public) with `bench/scripts/reproduce.sh` | makes the "open benchmark" claim true | first step for everything below |
| npm and crates.io | where the web app and other developers would consume it | licence decided (MIT); not published yet |
| Enjoy Sudoku Players' Forum, Software section (forum.enjoysudoku.com) | where solver authors post and where members re-measure on their own machines | closest thing to a third-party reproduction; they will test many-solution and invalid puzzles first |
| tdoku repository (t-dillon/tdoku): issue or pull request adding the solver to its benchmark | tdoku's benchmark is the reference everyone cites | PR #14 has sat unmerged, so expect a slow answer |
| Sudoku Race repository (jaykobdetar/sudoku-race) | we ported its kernel (published 2026-12-05); telling its author, with the measurements, is a courtesy | its two-core mode is a category we have not measured |
| Code Golf Stack Exchange, "The Fastest Sudoku Solver" (question 190727) | a public ranking; tdoku's official entry is 0.201 s for the 49,151-puzzle 17-clue file | different protocol; our entry and its timings are in `bench/CODEGOLF.md`; an official time needs the question's author |
| Show HN, r/rust, This Week in Rust, r/sudoku, a blog post on the method | reach | lead with the benchmark and sentence A of `CLAIM.md`, not "fastest in the world": readers will re-run it |

A journal or arXiv paper is not the natural format: the stages are ports of existing
solvers, and what is new here is their combination, the gates and a benchmark protocol. A
technical write-up with the reproducible benchmark fits better.
