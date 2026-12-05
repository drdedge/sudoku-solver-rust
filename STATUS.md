# Status write-up (interim, 2026-12-05)

> **Notice, 2026-12-05, later the same day: the claims below are out of date.** A new solver, Sudoku Race (github.com/jaykobdetar/sudoku-race, commit `aeb16ba`, first published 2026-12-05, BSD-2-Clause + MIT), was added to the benchmark after this document was written. Under our protocol, on our machine, its single-threaded kernel is faster than `apex` for first solution (limit 1) on kaggle, unbiased, 17_clue, serg and gen_puzzles in every invocation (its time is 0.70 to 0.89 of ours with AVX-512 flags, 0.66 to 0.89 with AVX2 flags). `apex` stays ahead of it on magictour and the three forum_hardest sets with AVX-512 flags (4% to 24%). With AVX2 flags `apex` is ahead on magictour (8% to 10%) and level with it (within 4%) on the three forum_hardest sets. For the uniqueness proof (limit 2) it returns a count without a solution; it is ahead of `apex` on kaggle and gen_puzzles (both builds) and on 17_clue (3% to 7%, AVX-512 flags; 16% to 18%, AVX2 flags), and behind or level on the other sets. Raw rows: `bench/results/native_sudoku_race_*.jsonl` (392 rows, all validated). Every statement below that says "fastest or tied" against the whole field must be read with this in mind until the tables are regenerated.

Plain-language status of the solver project. Every number comes from `RESULTS.md`,
`DECISIONS.md` or `RESEARCH.md`; this file adds no new measurement.

How to read the numbers: time per puzzle in microseconds (µs), fastest pass of 3 rounds,
one pinned core of a 4-vCPU cloud VM (Intel Xeon with AVX-512), rustc 1.97.0 with
`-C target-cpu=native`, engine sources at commit `8143eb1`, 20,000-puzzle samples of the
nine datasets of tdoku's benchmark (whole file for magictour, 1106 and serg). The two modes
(first solution; uniqueness proof) are separate workloads and are never compared with each
other. A difference under 4% is a tie on this machine.

## 1. The three engines we now have

| engine | what it is | role |
|---|---|---|
| `faithful` | straight Rust port of the app's `engine.js` solver | baseline: "what a plain port buys" |
| `tdoku_port` | Rust port of tdoku (the reference C++ solver, BSD-2-Clause) | strong baseline; fallback where there is no SIMD |
| `apex` | our engine: SIMD front end + short search on its state + tdoku-style search with the branching rule of tdoku PR #14 | what the wasm package ships |

All three give 0 wrong answers in 7,734,954 validated solves per build (native AVX-512,
native AVX2 flags, randomly transformed puzzles, and the shipped wasm package in Node).

## 2. How the port went

First solution (limit 1), µs per puzzle:

| dataset | `faithful` (plain port of engine.js) | `tdoku_port` (Rust) | tdoku (C++ original) | `apex` | `apex` vs plain port |
|---|---:|---:|---:|---:|---:|
| kaggle (easy) | 5.278 | 0.761 | 0.804 | 0.196 | 27x |
| unbiased | 7.564 | 2.014 | 2.154 | 1.133 | 6.7x |
| 17_clue | 7.138 | 2.260 | 2.350 | 1.122 | 6.4x |
| magictour_top1465 | 23.34 | 4.423 | 4.484 | 3.826 | 6.1x |
| forum_hardest_1905 | 102.0 | 16.87 | 17.00 | 11.61 | 8.8x |
| forum_hardest_1905_11+ | 116.2 | 20.10 | 20.19 | 14.44 | 8.0x |
| forum_hardest_1106 (hardest) | 193.0 | 32.01 | 32.16 | 20.63 | 9.4x |
| serg (many solutions) | 7.192 | 1.409 | 1.403 | 1.441 | 5.0x |
| gen_puzzles (mostly invalid) | 1.867 | 0.224 | 0.235 | 0.164 | 11x |

Uniqueness proof (limit 2) gives the same picture: `apex` is 4.8x to 27x faster than the
plain port (kaggle 5.286 vs 0.195; 1106 433.2 vs 39.04; serg 7.864 vs 1.654).

In the browser, against the JavaScript engine the app ships today (`engine.js`), the wasm
package is 4.4x to 12.4x faster by median time per puzzle (Chromium 158 and Firefox 161,
five datasets).

## 3. Holes in the current engine's design (why a plain Rust port is not enough)

Porting `engine.js` to Rust line by line keeps its algorithm, and the algorithm is where the
time goes:

1. **Cost of deduction, even with no guessing.** No engine needs a single guess on kaggle,
   yet the plain port takes 5.28 µs and `apex` 0.196 µs. The plain port keeps one 16-bit
   candidate mask per cell and loops: 20 peers per assignment, then all 27 units x 9 cells
   for hidden singles, then 54 box-line intersections, repeated until nothing changes.
   `apex` holds all candidates of a digit as bitboards in SIMD registers and applies singles
   and locked candidates to every digit at once, in about 2 rounds per puzzle (2,228
   instructions per kaggle puzzle; tdoku's port needs 7,792).
2. **Weaker deduction means more guessing.** On the hardest set (1106, uniqueness proof)
   the plain port makes 347 guesses per puzzle, the tdoku port 110, `apex` 55. On
   forum_hardest_1905: 142 / 53 / 26. tdoku's "triad" representation finds contradictions
   the cell-mask rules miss; the PR #14 branching rule halves the nodes again.
3. **Choice of where to guess.** The plain port guesses on the cell with fewest candidates.
   On hard puzzles, choosing the split with the smallest estimated search volume is worth
   about 2x in nodes.
4. **Per-node cost.** Each guess in the plain port copies an 81-cell grid and re-runs the
   scalar loops; the tdoku-style state is a handful of SIMD registers.

So "rewrite it in Rust" on its own is the left-hand column of the table above; the 5x to 27x
comes from the algorithm and data layout.

## 4. Optimisations: kept and rejected

Kept (decision log number in brackets):

| optimisation | measured effect |
|---|---|
| SIMD front end for singles and locked candidates, all digits at once (D11) | kaggle 7,792 -> 2,228 instructions per puzzle; all of kaggle solved without search |
| 256-bit front end even on AVX-512 machines (D12) | 512-bit was 8-12% faster alone but made the search behind it 6-24% slower |
| Hand the front end's state to the search instead of starting from the clues (D13) | saves the search's initialisation; costs 0.1-9.6% more nodes, net faster on every dataset |
| A few guesses on the front-end state before the full search (D14) | 17_clue limit 1: 1.494 -> 1.322 µs; unbiased limit 1: 1.570 -> 1.241 µs |
| Branch-volume rule of tdoku PR #14 (D7, D9) | about half the nodes on hard puzzles |
| Use that rule only where it pays: root weight >= 120 or after a failed branch (D15) | keeps the hard-set gain (1106: 450,543 -> 355,031 instructions), removes the loss on serg (26,762 -> 17,495) |
| Try the smaller-volume arm first (D16) | 4.0-6.7% fewer instructions at limit 1 on hard sets |
| Range hints that remove Rust's leftover bounds checks (D17) | tdoku port: -4.6% to -17.5% instructions; -2.5% to -8.6% time |
| JS boundary via `TextEncoder.encodeInto` / `TextDecoder` (D8) | cheaper string conversion per call in the browser |

Tried and rejected, with the measurement that killed each: naive lookahead branching (D4:
up to 23.6x fewer nodes but 1.46x-5.2x more propagation work), worklist propagation (D5),
learned nogoods on top of volume branching (D10), profile-guided optimisation (D6, D19:
0.963-1.010x, inside the noise), BOLT, alignment and other build flags, OS and kernel-level
settings (the solve loop makes 0 system calls and takes 0 page faults, so there is nothing
for the kernel to remove), and the SAT/CP, combinatorics and recent-mathematics tracks
(`RESEARCH.md` sections 1, 2 and 6).

## 5. Where we overperform and underperform

Against the fastest rival per dataset (tdoku, tdoku + PR #14, hydrosudoku, fastdoku,
JCZSolve, fsss2, SK_BFORCE2, the `sudoku` crate). Ratio = our time ÷ theirs; below 1 = we
are faster.

| dataset | first solution | uniqueness proof | fastest rival | standing |
|---|---:|---:|---|---|
| kaggle | 0.38 | 0.41 | fastdoku | ahead, 2.4x to 2.7x |
| 17_clue | 0.75 | 0.75 | fastdoku / hydrosudoku | ahead, 25% |
| unbiased | 0.78 | 0.85 | fastdoku | ahead, 15-22% |
| gen_puzzles | 0.90 | 0.92 | hydrosudoku | ahead, 8-10% (fragile, see below) |
| forum_hardest_1905_11+ | 0.95 | 1.01 | tdoku + PR #14 | 5% ahead / tie |
| forum_hardest_1106 | 0.97 | 0.96 | tdoku + PR #14 | tie |
| forum_hardest_1905 | 0.97 | 1.04 | tdoku + PR #14 | tie |
| magictour_top1465 | 0.96 | 1.06 | tdoku + PR #14 | tie / 6% behind |
| serg | 1.08 | 1.10 | fastdoku | behind, 8-10% |

Other weak spots:

- **AVX2-only build** (`-C target-cpu=x86-64-v3`): ahead only on kaggle (2x) and on 1106 at
  limit 1 (8%); behind hydrosudoku on serg (25-30%), gen_puzzles (6-10%) and unbiased
  uniqueness proof (11%).
- **Browser:** ahead of every wasm rival in every round only on kaggle (1.3x-3.5x); ahead by
  best pass on 17_clue and the two hardest sets (1.2x-1.4x); on magictour level with tdoku
  and 6-18% slower than our own tdoku port.
- **Not built or measured:** ARM (no back end), Safari, phones, bare metal, any second CPU.
- **Fragile lead:** hydrosudoku and fastdoku pay a string conversion in our harness that
  their own benchmarks do not; with it removed the gen_puzzles lead may become a tie and the
  serg deficit about 13%.
- **Honest origin of the hard-set result:** the search is a port of tdoku plus PR #14's
  rule; on the hardest sets `apex` explores the same number of nodes as PR #14. Parity there
  is by construction. Our own contribution is the front end, the hand-over and the gating.

## 6. "Why is a C++ solver faster than our Rust one?"

It mostly is not, and where it is, the language is not the reason.

- Same algorithm, both languages: our Rust port of tdoku against the C++ original (clang
  18) is 0.948x to 1.022x over 8 datasets and both modes. The compilers emit the same SIMD
  work (108.0M Rust / 111.8M clang / 117.5M gcc instructions on 1106).
- Rust, C++, C and Zig all compile to the same machine code through the same or similar
  back ends (rustc and clang both use LLVM). None is "the fastest language"; they are a tie
  class. The one Rust-specific cost we found was leftover bounds checks, removed in D17.
- Where C++ rivals beat `apex`, the cause is algorithmic. On serg (many-solution puzzles)
  our front end and hand-over are overhead that fastdoku does not pay: `apex` is no faster
  there than our plain tdoku port (1.441 vs 1.409 µs). On magictour uniqueness proof the
  handed-over state costs 13% more nodes than PR #14's own start.

## 7. How to improve, in order of expected value

1. **serg / many-solution puzzles** (need 10%; 30% on AVX2): bypass the front end by clue
   count, or add a cheap guess step on the front-end state.
2. **AVX2-only CPUs** (need up to 30%): the front end leans on AVX-512 instructions; it
   needs hand-written AVX2 paths, measured on a real AVX2-only CPU. This matters most for
   real users, since most desktop CPUs have no AVX-512.
3. **Uniqueness proof on hard sets** (need 1-6%): a cheaper volume chooser (about a third
   of a node's instructions), and re-propagating the handed-over state on magictour.
4. **Browser magictour** (need about 15%): skip the front end for puzzles that all need
   search; revisit the volume rule in wasm, where a decision costs about what it saves.
5. **ARM NEON back end**: required before any claim that includes phones and Apple Silicon.
6. **Measurement, not code:** idle bare-metal runs on named Intel, AMD and AVX2-only CPUs;
   Safari, Android; a third-party reproduction. This is what turns ties into results.

## 8. Can we say "fastest Sudoku solver in the world"?

No. An independent audit of this evidence (`research/red_team/REPORT.md`) gave:

| statement | verdict |
|---|---|
| "Fastest Sudoku solver in the world" | not supported: behind on serg in both modes, behind on four datasets with AVX2 flags, one machine, no ARM, some fast solvers (Schoku, RKCR7, ZSolver) not in the validated harness |
| "Fastest Sudoku solver on the web" | not supported: not ahead on magictour in the browser; Safari, phones and four datasets unmeasured |
| "Fastest or tied on 8 of 9 datasets (first solution) and 6 of 9 (uniqueness proof) of tdoku's benchmark, against the solvers in our harness, on x86-64 with AVX-512" | supported with stated limits |
| "4 to 12 times faster than our previous engine" | supported (browser) |
| "Faster than every Sudoku solver package on npm we tested" (26 packages; fastest correct one 10x-31x slower) | supported |

Exact wording, footnote and caveats: `CLAIM.md`.

## 9. Where to publish

Prerequisites: the GitHub repository is private today; choose a licence for our own code
(none is committed; tdoku-derived parts must keep their BSD-2-Clause notice).

| venue | why | note |
|---|---|---|
| GitHub (public) with `bench/scripts/reproduce.sh` | makes the "open benchmark" claim true | first step for everything below |
| npm and crates.io | where the web app and other developers would consume it; no crate or npm package found claims to beat tdoku | needs the licence decision |
| Enjoy Sudoku Players' Forum, Software section (forum.enjoysudoku.com) | where solver authors post (JCZSolve, fsss2, SK_BFORCE2, ZSolver in 2026) and where members re-measure on their own machines | closest thing to a third-party reproduction; they will test serg-style and invalid puzzles first |
| tdoku repository (t-dillon/tdoku): issue or pull request adding the solver to its benchmark | tdoku's benchmark is the reference everyone cites | PR #14 has sat unmerged, so expect a slow answer |
| Code Golf Stack Exchange, "The Fastest Sudoku Solver" (question 190727) | a public ranking; tdoku's official entry is 0.201 s for the 49,151-puzzle 17-clue file | different protocol (start-up and file I/O included, threads allowed): needs a small file-to-file program and its own numbers |
| Show HN, r/rust, This Week in Rust, r/sudoku, a blog post on the method | reach; nothing about beating tdoku has appeared on Hacker News since 2019 | lead with the benchmark and the bounded claim, not "fastest in the world": readers will re-run it |

A journal or arXiv paper is not the natural format: the search core is tdoku plus PR #14,
and what is new here is engineering (front end, hand-over, gating) plus a benchmark
protocol. A technical write-up with the reproducible benchmark fits better.
