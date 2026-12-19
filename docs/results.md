# Results in detail

The per-dataset numbers behind the charts of [`README.md`](../README.md), in the audited
wording of [`CLAIM.md`](../CLAIM.md). Generated tables: [`RESULTS.md`](../RESULTS.md) and
[`bench/results/round3_claim_facts.md`](../bench/results/round3_claim_facts.md).

## Results on the first of two Intel Xeon (AVX-512) virtual machines

Time per puzzle in µs (fastest pass of three rounds) and ratio against the closest rival of each cell. Ratio = rival time ÷ `apex` time, lowest to highest of the three rounds; above 1 means `apex` is faster. Bold = ahead (more than 4% faster in every round). First solution and uniqueness proof are separate workloads and are never compared with each other.

| dataset | limit 1: `apex` | closest rival | ratio | limit 2: `apex` | closest rival | ratio |
|---|--:|---|---|--:|---|---|
| kaggle (easy) | 0.114 | Sudoku Race 0.130 | **1.14 to 1.17** | 0.114 | Sudoku Race† 0.119 | 1.04 to 1.05 (level) |
| unbiased | 0.889 | Sudoku Race 0.963 | **1.08 to 1.10** | 1.121 | Sudoku Race† 1.622 | **1.41 to 1.45** |
| 17_clue | 0.886 | Sudoku Race 0.911 | 1.01 to 1.03 (level) | 0.971 | Sudoku Race† 1.112 | **1.13 to 1.19** |
| magictour_top1465 (hard) | 3.506 | tdoku + PR #14 3.788 | 1.03 to 1.08 (level) | 5.095 | tdoku + PR #14 5.103 | 1.00 to 1.01 (level) |
| forum_hardest_1905 (hard) | 8.619 | tdoku + PR #14 11.33 | **1.27 to 1.35** | 14.59 | tdoku + PR #14 19.89 | **1.35 to 1.37** |
| forum_hardest_1905_11+ (hardest part of 1905) | 11.18 | tdoku + PR #14 14.35 | **1.27 to 1.28** | 19.73 | tdoku + PR #14† 25.71 | **1.30 to 1.36** |
| forum_hardest_1106 (hardest) | 14.37 | Sudoku Race 20.62 | **1.43 to 1.51** | 28.44 | tdoku + PR #14† 38.64 | **1.33 to 1.38** |
| serg_benchmark (several solutions) | 0.987 | Sudoku Race 1.073 | **1.05 to 1.12** | 1.169 | fastdoku† 1.462 | **1.21 to 1.29** |
| gen_puzzles (mostly no solution) | 0.104 | Sudoku Race 0.118 | **1.13 to 1.16** | 0.106 | Sudoku Race† 0.122 | **1.12 to 1.19** |

<sub>Conditions: AVX-512 flags (`RUSTFLAGS="-C target-cpu=native"`), rustc 1.97.0, release, fat LTO, one codegen unit, `panic=abort`; Intel Xeon family 6 model 173, 4-vCPU KVM guest, one pinned core, single thread; 81-character string in, solution out; 20,000-puzzle stride samples (whole file for magictour 1,465, forum_hardest_1106 375 and serg 10,000). Rivals built by us without profile-guided optimisation (C and C++ code with clang 18.1.3 `-O3 -march=native`): tdoku `af42618`, tdoku + PR #14 `e1098a5`, hydrosudoku `567ac27`, fastdoku `93250e4`, Sudoku Race `aeb16ba`. "Sudoku Race" always means its single-threaded kernel; its two-core race mode was not measured. † = that rival build only counts solutions at limit 2 and returns no grid; `apex` returns the solution. Source: [CLAIM.md](../CLAIM.md) and [`bench/results/round3_claim_facts.md`](../bench/results/round3_claim_facts.md), section 1.</sub>

- **Other conditions.** The same build on randomly transformed puzzles: 15 ahead, 3 level. AVX2 flags (`-C target-cpu=x86-64-v3`, same CPU; rivals with `-march=x86-64-v3`): 13 ahead, 5 level. Full-size samples (up to 250,000 puzzles per dataset, counted separately): 15 ahead, 3 level. No cell is behind.
- **Where it is only level.** magictour at limit 2 in every condition (0.95 to 1.01 over all rounds), 17_clue at limit 1 (1.01 to 1.13), and kaggle at limit 2 against a rival that only counts (1.01 to 1.06). Also magictour at limit 1 with AVX-512 flags, serg at limit 1 and gen_puzzles at limit 2 with AVX2 flags, and unbiased at limit 1 on full-size samples.
- **Against the released tdoku** (commit `af42618`, without the unmerged PR #14): ahead in every native cell. Limit 1: 1.16x to 7.10x (fastest pass with AVX-512 flags: kaggle 0.114 vs 0.777 µs, 17_clue 0.886 vs 2.212 µs, forum_hardest_1106 14.37 vs 30.34 µs). Limit 2: 1.18x to 6.92x against a tdoku build patched by us to return the solution, and 1.20x to 6.52x against the unpatched build, which only counts.
- **Solvers timed in one round.** JCZSolve, fsss2 (two builds), SK_BFORCE2 and the `sudoku` crate 0.7 each take at least 1.48 times `apex`'s time with AVX-512 flags and 1.39 times with AVX2 flags (their fastest pass ÷ the slowest of `apex`'s three rounds). The 16 other comparison solvers of tdoku's benchmark, on 5,000-puzzle samples with AVX-512 flags only: at least 1.79 times.
- **Correctness.** 0 wrong answers in 7,734,954 validated solves per build: native with AVX-512 flags, native with AVX2 flags, the same on transformed puzzles, and the WebAssembly package in Node.

The measurements above come from the first of three shared virtual machines (for the second and third, see the limits below) and do not establish a ranking on other CPUs.

## In the browser (WebAssembly)

The same engine ships as a WebAssembly module: a simd128 build that runs `apex`, and a scalar fallback that runs our tdoku port. Measured in Chrome for Testing 158 and Firefox 161 (both headless) on one x86-64 Linux machine, on five of the nine datasets (the first 2,000 puzzles of kaggle, 17_clue and forum_hardest_1905_11+, and all of magictour_top1465 and forum_hardest_1106), with one JavaScript call per puzzle and six same-session rounds per browser. Ratios are their median ÷ our median.

- **Against WebAssembly builds of tdoku, hydrosudoku and fastdoku.** We compiled these ourselves (their authors publish none), and hydrosudoku and fastdoku run their scalar engines there because they have no WebAssembly SIMD back end. By the verdict rule above, applied to all twelve rounds: 15 ahead, 10 level, 0 behind of 25 comparisons. On forum_hardest_1905_11+ and forum_hardest_1106, in both modes, and on kaggle at limit 1: ahead of every rival build in every round, by 1.12 to 3.70. On kaggle at limit 2, 17_clue and magictour_top1465 at least one comparison is level; the ratios of single rounds there run from 0.69 (magictour, limit 1) to 3.07. This series was measured while the machine carried other work and its ranges are wide ([CLAIM.md](../CLAIM.md), section 4).
- **Against the JavaScript solver it was written to replace** (`engine.js`; its plain Rust port is the `faithful` engine): 4.4x to 18.8x faster by median time per puzzle (4.2x under the least favourable pairing of passes).
- **Against Sudoku solver packages on npm** (26 packages found by registry search on 2026-12-05, 2 of which returned wrong answers): the fastest correct one is 7.5x to 47x slower by median (7.3x under the least favourable pairing).

Not measured: Safari, phones, ARM devices, and the other four datasets. No general ranking of browser solvers is claimed, and no native ratio applies to the browser.

## Code Golf protocol (unofficial)

Under the protocol of Code Golf Stack Exchange's "The Fastest Sudoku Solver" (whole process timed, file in and file out, 49,151 puzzles with 17 clues), on our machine, one thread, lower minimum of two sets of 15 interleaved runs: our entry 61.7 ms with AVX2 flags, measured before decision D53 changed the AVX2 build (54.5 ms with AVX-512 flags), Schoku v1.0.2 107.5 ms (AVX2, as in its answer), tdoku's entry 136.0 ms (AVX2 flags). Inside each set our time is 0.45 to 0.46 of tdoku's and 0.57 to 0.59 of Schoku's. This is not a rank: only the question's author produces official times, and none since 2020. Our entry is `apex`, so tdoku's entry is one of its sources. Details: [`bench/CODEGOLF.md`](../bench/CODEGOLF.md).

## Benchmark and how to reproduce it

- **One timing boundary for every solver.** One call `solve(puzzle, limit)` on an 81-character string; parsing the string and writing the solution are inside the timed region.
- **Correctness gates timing.** Every answer of every pass is checked against golden answers; a row with a wrong answer, a timeout or a crash is excluded from every table.
- **Rounds.** A round is one process per solver, dataset and mode on one pinned core, represented by its fastest pass. On this shared machine 17% to 28% of process runs are 6% to 64% slow, which is why a claim needs every round and why differences under 4% count as ties.
- **Transformed puzzles.** A random validity-preserving transformation of every puzzle checks that no solver is tuned to the orientation of the benchmark files.
- **Audit.** An independent reviewer recomputed 585 typed values of the claim documents from the raw result files with 0 mismatches and raised 27 points of wording and disclosure, all applied ([CLAIM.md](../CLAIM.md), section 8). That checks the arithmetic; it is not a reproduction on another machine.

From a clone of this repository:

```bash
bench/scripts/reproduce.sh     # fetches tdoku and the rivals at pinned commits, builds, validates, times; a few hours on an idle machine
```

The single steps, the browser runs (`bench/scripts/setup_web.sh`, `bench/web/run_matrix.mjs`) and the row format are in [`bench/README.md`](../bench/README.md). Every result row records CPU, compiler, flags and commit. A run on bare metal, or on a CPU not measured yet, is the most useful missing measurement; if you make one, please open an issue with the result files.

## What is not claimed

- **No unqualified world ranking.** Three virtual machines (two Intel Xeon models, one AMD Zen 5), x86-64 only, a single thread, 12 of 54 comparisons level on the first machine, 23 on the second and 4 on the third, no independent reproduction.
- **No AVX2-only CPU.** "AVX2 flags" means code built for AVX2 and run on an AVX-512 CPU.
- **The AVX2 rows above predate decision D53.** D53 made `apex_cm_cv1_b32_l55` the default of AVX2-only builds; the AVX2 rows of the first two machines were not re-run with it. On an Intel VM of the first machine's model, a sweep against the three closest AVX2 rivals gave 15 ahead, 3 level, 0 behind before the change and 16, 2, 0 after it ([DECISIONS.md](../DECISIONS.md), D53).
- **No multi-threaded comparison.** Sudoku Race's two-core race mode and Schoku's multi-threaded mode are a different category and were not measured against `apex` in the harness.
- **No ARM, Safari or phone result.** There is no ARM back end; `apex` needs x86-64 with AVX2 (the cell-major front end also BMI2) or WebAssembly SIMD.
- **Solvers outside the field.** RKCR7 and ZSolver were not built.
- **The second machine gives fewer "ahead" verdicts.** On another Xeon model (family 6 model 207), where `apex`'s timings differ between rounds by 11% in the median comparison against 3% on the first machine, the seven closest builds timed again give 31 ahead, 23 level, 0 behind over the same 54 comparisons (29, 25, 0 with a reversed-order round). In two level comparisons the closest rival was faster in each of three rounds: Sudoku Race on 17_clue at limit 1 with AVX-512 flags (0.86 to 0.99 of our time) and count-only tdoku + PR #14 on magictour at limit 2 with AVX2 flags (0.98). "Level" there means the runs could not separate the two solvers: single-round ratios against the closest rival run from 0.73 to 1.97 (0.95 to 1.51 on the first machine), and 29 comparisons are ahead on both machines. By the fastest pass over three rounds `apex` is more than 4% faster in 42 comparisons there and 48 on the first machine, and more than 4% slower in none; over all four rounds it is more than 4% slower in one there (magictour, uniqueness proof, AVX-512 flags: count-only tdoku + PR #14 takes 0.91 of our time) ([`bench/results/cpu207_facts.md`](../bench/results/cpu207_facts.md)).
- **A third machine, AMD Zen 5.** On a Google Cloud `c4d-standard-8` VM (AMD EPYC 9B45, AVX-512), the seven closest builds and Schoku were timed twice. Over the same 54 comparisons:
  - Before D53: 49 ahead, 4 level, 1 behind. The one behind was Sudoku Race on magictour at limit 1 with AVX2 flags, at 0.95 to 0.96 of our time.
  - After D53: 50 ahead, 4 level, 0 behind, the same with a reversed-order round. The closest rival is faster in none of the rounds; single-round ratios run from 1.02 to 1.45.
  - All 4 level comparisons are with AVX2 flags: 17_clue, magictour and forum_hardest_1905 at limit 1, and magictour at limit 2. D53 made forum_hardest_1905 at limit 1 15% slower with AVX2 flags, which moved it from ahead to level.
  - `apex`'s fastest pass differs between rounds by at most 2% there.
  - `apex` is more than 4% faster than Schoku's fastest build in every round of all 54 comparisons ([`bench/results/zen5_facts.md`](../bench/results/zen5_facts.md)).
- **Schoku and gss were not timed on the first machine.** gss was timed on the second only, Schoku on the second and the third. They are in the field since 2026-12-06, timed beside `apex`: Schoku's fastest build (g++ with and without the distribution's hardening, and clang) takes 1.10 to 5.04 times `apex`'s time in single rounds over 54 comparisons (1.28 to 4.16 by the fastest pass of three rounds), the fastest gss configuration 13.5 to 125.8 times ([`bench/results/gss_schoku_facts.md`](../bench/results/gss_schoku_facts.md)).
- **Rival builds are ours.** We built every rival ourselves, without profile-guided optimisation; hydrosudoku and fastdoku pay a string conversion in our harness that their own benchmark programs do not.
- **Thresholds were chosen on the benchmark.** The gate thresholds were fitted on the nine benchmark datasets. On held-out inputs with several solutions the template step costs 4% to 13% and the front-end switch 5% to 17%.
