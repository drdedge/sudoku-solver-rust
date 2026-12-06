# apex: the fastest\* Sudoku solver

**Status:** active

<sub>\* **What "fastest" means here.** Ahead of or level with every solver timed in our benchmark harness (25 solvers, 28 builds), on 20,000-puzzle samples of all nine datasets of tdoku's benchmark, for both first solution and uniqueness proof: single-threaded, on one Intel Xeon (AVX-512) virtual machine, built with AVX-512 and with AVX2 compiler flags (AVX2 code run on that same CPU, not on an AVX2-only CPU). Counted against the closest rival in each of 54 comparisons (9 datasets x 2 modes x 3 conditions: AVX-512 flags, the same on randomly transformed puzzles, AVX2 flags): **42 ahead, 12 level, 0 behind** over three rounds, and 41 / 13 / 0 when a fourth round with the solver order reversed is added. "Ahead" means more than 4% faster in every round, "behind" means more than 4% slower in every round, and everything else is "level". The seven builds of tdoku, tdoku + PR #14, hydrosudoku, fastdoku and the single-threaded kernel of Sudoku Race were timed in three rounds in every condition; the other 21 builds were timed in one round, where each took at least 1.39 times our time. gss (built, not timed) and Schoku (timed only under the Code Golf protocol) are not in that field. This result has not been reproduced by a third party, was not measured on ARM, in Safari or on phones, and covers a single thread only. Benchmark of 2026-12-06, native engine sources at commit `ae3abc9`. Exact wording, per-dataset tables and every caveat: [CLAIM.md](CLAIM.md).</sub>

**Built on** [tdoku](https://github.com/t-dillon/tdoku) (T. Dillon), [tdoku pull request #14](https://github.com/t-dillon/tdoku/pull/14) (TonyCongqianWang), [hydrosudoku](https://github.com/tassiovirginio/hydrosudoku) and [Sudoku Race](https://github.com/jaykobdetar/sudoku-race). Three of the engine's stages are ports of those projects, under their BSD-2-Clause and MIT licences. Ours are the packed round front end, the hand-overs between stages, the gates that decide which stage runs, template elimination at the search root, and the benchmark. The lead over each of those projects comes from combining them. Details: [Built on](#built-on).

`apex` is a 9x9 Sudoku solver written in Rust. It finds the first solution of a puzzle (limit 1) or proves that the solution is unique (limit 2), and returns the solution in both modes. It builds natively for x86-64 with AVX2 or AVX-512, and as a WebAssembly module with a SIMD build and a scalar fallback.

## Results on one Intel Xeon (AVX-512) virtual machine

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

<sub>Conditions: AVX-512 flags (`RUSTFLAGS="-C target-cpu=native"`), rustc 1.97.0, release, fat LTO, one codegen unit, `panic=abort`; Intel Xeon family 6 model 173, 4-vCPU KVM guest, one pinned core, single thread; 81-character string in, solution out; 20,000-puzzle stride samples (whole file for magictour 1,465, forum_hardest_1106 375 and serg 10,000). Rivals built by us without profile-guided optimisation (C and C++ code with clang 18.1.3 `-O3 -march=native`): tdoku `af42618`, tdoku + PR #14 `e1098a5`, hydrosudoku `567ac27`, fastdoku `93250e4`, Sudoku Race `aeb16ba`. "Sudoku Race" always means its single-threaded kernel; its two-core race mode was not measured. † = that rival build only counts solutions at limit 2 and returns no grid; `apex` returns the solution. Source: [CLAIM.md](CLAIM.md) and [`bench/results/round3_claim_facts.md`](bench/results/round3_claim_facts.md), section 1.</sub>

- **Other conditions.** The same build on randomly transformed puzzles: 15 ahead, 3 level. AVX2 flags (`-C target-cpu=x86-64-v3`, same CPU; rivals with `-march=x86-64-v3`): 13 ahead, 5 level. Full-size samples (up to 250,000 puzzles per dataset, counted separately): 15 ahead, 3 level. No cell is behind.
- **Where it is only level.** magictour at limit 2 in every condition (0.95 to 1.01 over all rounds), 17_clue at limit 1 (1.01 to 1.13), and kaggle at limit 2 against a rival that only counts (1.01 to 1.06). Also magictour at limit 1 with AVX-512 flags, serg at limit 1 and gen_puzzles at limit 2 with AVX2 flags, and unbiased at limit 1 on full-size samples.
- **Against the released tdoku** (commit `af42618`, without the unmerged PR #14): ahead in every native cell. Limit 1: 1.16x to 7.10x (fastest pass with AVX-512 flags: kaggle 0.114 vs 0.777 µs, 17_clue 0.886 vs 2.212 µs, forum_hardest_1106 14.37 vs 30.34 µs). Limit 2: 1.18x to 6.92x against a tdoku build patched by us to return the solution, and 1.20x to 6.52x against the unpatched build, which only counts.
- **Solvers timed in one round.** JCZSolve, fsss2 (two builds), SK_BFORCE2 and the `sudoku` crate 0.7 each take at least 1.48 times `apex`'s time with AVX-512 flags and 1.39 times with AVX2 flags (their fastest pass ÷ the slowest of `apex`'s three rounds). The 16 other comparison solvers of tdoku's benchmark, on 5,000-puzzle samples with AVX-512 flags only: at least 1.79 times.
- **Correctness.** 0 wrong answers in 7,734,954 validated solves per build: native with AVX-512 flags, native with AVX2 flags, the same on transformed puzzles, and the WebAssembly package in Node.

These measurements come from one shared virtual machine and do not establish a ranking on other CPUs.

## In the browser (WebAssembly)

The same engine ships as a WebAssembly module: a simd128 build that runs `apex`, and a scalar fallback that runs our tdoku port. Measured in Chrome for Testing 158 and Firefox 161 (both headless) on one x86-64 Linux machine, on five of the nine datasets (the first 2,000 puzzles of kaggle, 17_clue and forum_hardest_1905_11+, and all of magictour_top1465 and forum_hardest_1106), with one JavaScript call per puzzle and six same-session rounds per browser. Ratios are their median ÷ our median.

- **Against WebAssembly builds of tdoku, hydrosudoku and fastdoku.** We compiled these ourselves (their authors publish none), and hydrosudoku and fastdoku run their scalar engines there because they have no WebAssembly SIMD back end. By the verdict rule above, applied to all twelve rounds: 15 ahead, 10 level, 0 behind of 25 comparisons. On forum_hardest_1905_11+ and forum_hardest_1106, in both modes, and on kaggle at limit 1: ahead of every rival build in every round, by 1.12 to 3.70. On kaggle at limit 2, 17_clue and magictour_top1465 at least one comparison is level; the ratios of single rounds there run from 0.69 (magictour, limit 1) to 3.07. This series was measured while the machine carried other work and its ranges are wide ([CLAIM.md](CLAIM.md), section 4).
- **Against the JavaScript solver it was written to replace** (`engine.js`; its plain Rust port is the `faithful` engine): 4.4x to 18.8x faster by median time per puzzle (4.2x under the least favourable pairing of passes).
- **Against Sudoku solver packages on npm** (26 packages found by registry search on 2026-12-05, 2 of which returned wrong answers): the fastest correct one is 7.5x to 47x slower by median (7.3x under the least favourable pairing).

Not measured: Safari, phones, ARM devices, and the other four datasets. No general ranking of browser solvers is claimed, and no native ratio applies to the browser.

## Code Golf protocol (unofficial)

Under the protocol of Code Golf Stack Exchange's "The Fastest Sudoku Solver" (whole process timed, file in and file out, 49,151 puzzles with 17 clues), on our machine, one thread, lower minimum of two sets of 15 interleaved runs: our entry 61.7 ms with AVX2 flags (54.5 ms with AVX-512 flags), Schoku v1.0.2 107.5 ms (AVX2, as in its answer), tdoku's entry 136.0 ms (AVX2 flags). Inside each set our time is 0.45 to 0.46 of tdoku's and 0.57 to 0.59 of Schoku's. This is not a rank: only the question's author produces official times, and none since 2020. Our entry is `apex`, so tdoku's entry is one of its sources. Details: [`bench/CODEGOLF.md`](bench/CODEGOLF.md).

## Quick start

Rust, from a clone of this repository (x86-64 with AVX2; measured with rustc 1.97.0):

```bash
RUSTFLAGS="-C target-cpu=native" cargo run --release -p sudoku-engine --example solve -- \
  ..............3.85..1.2.......5.7.....4...1...9.......5......73..2.1........4...9 2
# engine apex: 1 solution(s) up to limit 2; branch nodes 0, candidates tried 0
# 987654321246173985351928746128537694634892157795461832519286473472319568863745219

RUSTFLAGS="-C target-cpu=x86-64-v3" cargo test --release -p sudoku-engine   # golden, property and hand-over tests
```

```rust
use sudoku_engine::{by_name, BEST};

let mut solver = by_name(BEST).unwrap();              // "apex" where the SIMD tier exists
let puzzle: &[u8; 81] = b"..............3.85..1.2.......5.7.....4...1...9.......5......73..2.1........4...9";
let mut solution = [0u8; 81];
let count = solver.solve(puzzle, 2, &mut solution);   // limit 2 = uniqueness proof; 1 = first solution
assert_eq!(count, 1);                                 // solution holds 81 ASCII digits
```

- `apex` needs AVX2 at compile time (`-C target-cpu=x86-64-v3` for a portable AVX2 build, `-C target-cpu=native` for a tuned one). A build without those flags contains only `tdoku_port` (our plain port of tdoku) and `faithful`.
- `solve` allocates nothing on the heap and keeps no state from one puzzle to the next. `solve_batch` takes n puzzles back to back.
- The crate (`sudoku-engine`) is not on crates.io yet; use it as a path dependency. More in [`engine/README.md`](engine/README.md).

WebAssembly, in browsers, workers and Node (ES module, no dependencies):

```js
import { init, solve } from './engine/npm/index.mjs';

await init();                                  // once: loads and compiles the module, SIMD or scalar by feature detection
const r = solve(puzzle81, { limit: 2 });       // -> { solution, count, nodes, guesses }
```

```bash
engine/build_wasm.sh                 # rebuilds engine/npm/*.wasm (simd128 and scalar; needs the wasm32-unknown-unknown target)
cd engine/npm && node test.mjs       # every engine of both builds against the golden files
```

The package (`sudoku-engine-wasm`) is not on npm yet. Its API is in [`engine/npm/README.md`](engine/npm/README.md).

## How it works

Three stages, each handing its state to the next instead of starting again from the clues:

1. **SIMD front end.** Whole-board rounds of singles and locked candidates on band bitboards, packed into 4 registers of 256 bits on x86-64 and 8 of 128 bits in WebAssembly (ours). On x86-64, puzzles with 30 or more clues go through cell-major naked-single sweeps instead (port of Sudoku Race). Every kaggle puzzle is solved here, without search.
2. **Band-word search.** A short incremental search on the state where the front end got stuck (port of hydrosudoku).
3. **Triad search.** tdoku's DPLL search on its triad representation, started from the front end's candidates (port of tdoku), with the branch-volume rule of tdoku PR #14 where it pays (native builds; the WebAssembly build branches by tdoku's rule) and a template-elimination step at the search root (the kernel is re-implemented after Sudoku Race; using it at the search root is ours).

On forum_hardest_1106 at limit 2 (AVX-512 flags) the search branches at 39 nodes per puzzle, against 55 for tdoku + PR #14 and 110 for our plain port of tdoku. The language is not where the time comes from: that plain Rust port of tdoku takes 0.944 to 1.049 times the time of the C++ original over the nine datasets and both modes (AVX-512 flags). Why each part is there, and what was tried and rejected: [DECISIONS.md](DECISIONS.md) and [RESEARCH.md](RESEARCH.md).

## Benchmark and how to reproduce it

- **One timing boundary for every solver.** One call `solve(puzzle, limit)` on an 81-character string; parsing the string and writing the solution are inside the timed region.
- **Correctness gates timing.** Every answer of every pass is checked against golden answers; a row with a wrong answer, a timeout or a crash is excluded from every table.
- **Rounds.** A round is one process per solver, dataset and mode on one pinned core, represented by its fastest pass. On this shared machine 17% to 28% of process runs are 6% to 64% slow, which is why a claim needs every round and why differences under 4% count as ties.
- **Transformed puzzles.** A random validity-preserving transformation of every puzzle checks that no solver is tuned to the orientation of the benchmark files.
- **Audit.** An independent reviewer recomputed 585 typed values of the claim documents from the raw result files with 0 mismatches and raised 27 points of wording and disclosure, all applied ([CLAIM.md](CLAIM.md), section 8). That checks the arithmetic; it is not a reproduction on another machine.

From a clone of this repository:

```bash
bench/scripts/reproduce.sh     # fetches tdoku and the rivals at pinned commits, builds, validates, times; a few hours on an idle machine
```

The single steps, the browser runs (`bench/scripts/setup_web.sh`, `bench/web/run_matrix.mjs`) and the row format are in [`bench/README.md`](bench/README.md). Every result row records CPU, compiler, flags and commit. A run on a second CPU is the most useful missing measurement; if you make one, please open an issue with the result files.

## What is not claimed

- **No unqualified world ranking.** One virtual machine, one CPU model, x86-64 only, a single thread, 12 of 54 comparisons level, no independent reproduction.
- **No AVX2-only CPU.** "AVX2 flags" means code built for AVX2 and run on the AVX-512 CPU.
- **No multi-threaded comparison.** Sudoku Race's two-core race mode and Schoku's multi-threaded mode are a different category and were not measured against `apex` in the harness.
- **No ARM, Safari or phone result.** There is no ARM back end; `apex` needs x86-64 with AVX2 (the cell-major front end also BMI2) or WebAssembly SIMD.
- **Solvers outside the field.** gss was built and not timed, Schoku was timed only under the Code Golf protocol, RKCR7 and ZSolver were not built.
- **Rival builds are ours.** We built every rival ourselves, without profile-guided optimisation; hydrosudoku and fastdoku pay a string conversion in our harness that their own benchmark programs do not.
- **Thresholds were chosen on the benchmark.** The gate thresholds were fitted on the nine benchmark datasets. On held-out inputs with several solutions the template step costs 4% to 13% and the front-end switch 5% to 17%.

## Built on

| project | what `apex` takes from it | files | licence |
|---|---|---|---|
| [tdoku](https://github.com/t-dillon/tdoku), T. Dillon | Stage 3 is a Rust port of its DPLL triad SIMD solver. The nine datasets and the benchmark conventions are tdoku's too. | `engine/src/tdoku/` | BSD-2-Clause |
| [tdoku pull request #14](https://github.com/t-dillon/tdoku/pull/14), TonyCongqianWang | The branch-volume branching rule of stage 3. | `engine/src/tdoku/volume.rs` | BSD-2-Clause |
| [hydrosudoku](https://github.com/tassiovirginio/hydrosudoku) | Stage 2 is a port of its band-word search. | `engine/src/apex/jcz.rs` | BSD-2-Clause |
| [Sudoku Race](https://github.com/jaykobdetar/sudoku-race) | Stage 1 for puzzles with 30 or more clues is a port of its cell-major kernel; the template kernel of stage 3 is re-implemented after it. | `engine/src/apex/cells.rs`, `engine/src/tdoku/template.rs` | MIT + BSD-2-Clause |
| [fastdoku](https://github.com/rocketbombs/fastdoku) | Nothing ported directly. It reaches the engine through hydrosudoku and Sudoku Race, which build on it, and its copyright line is in both licence files. | | BSD-2-Clause |

The lead over each of these projects comes from combining them. hydrosudoku, fastdoku and Sudoku Race in turn credit tdoku and the JCZSolve algorithm family, and their notices travel with the code. JCZSolve, fsss2, SK_BFORCE2, the `sudoku` crate, Schoku and the other comparison solvers of tdoku's benchmark were benchmarked only; nothing from them is in the engine. Licences of everything: [`bench/LICENSES.md`](bench/LICENSES.md).

## Licence

- **Licence of our own code: to be decided by the owner before publication.** The crate and package manifests name `MIT AND BSD-2-Clause` as a placeholder, and no licence text for our own code is committed.
- **Ported parts** carry BSD-2-Clause and MIT notices in their file headers. The texts are `engine/LICENSE-tdoku`, `engine/LICENSE-hydrosudoku` and `engine/LICENSE-sudoku-race`; they must accompany source and binary distributions, including the `.wasm` files ([`engine/README.md`](engine/README.md)).
- **Benchmark-only code.** The comparison solvers include GPL, AGPL, non-commercial and unlicensed code. They are fetched into `third_party/`, linked into local benchmark binaries only, and never committed or distributed.

## Documents

| file | content |
|---|---|
| [CLAIM.md](CLAIM.md) | what may be claimed, the audited wording, caveats, per-dataset standing |
| [RESULTS.md](RESULTS.md) | every result table and figure, generated from the raw files |
| [BENCHMARK.md](BENCHMARK.md) | the benchmark and the standing of every solver of the field |
| [STATUS.md](STATUS.md) | plain-language status: engines, weak spots, next steps |
| [DECISIONS.md](DECISIONS.md) | the decision log (D1 to D49), each entry with its measurement |
| [RESEARCH.md](RESEARCH.md) | every idea tried, with verdicts |
| [SUMMARY.md](SUMMARY.md) | one-page summary |
| [`bench/README.md`](bench/README.md), [`bench/CODEGOLF.md`](bench/CODEGOLF.md) | benchmark method and reproduction; the Code Golf protocol |
| [`engine/README.md`](engine/README.md), [`engine/npm/README.md`](engine/npm/README.md) | the crate and the WebAssembly package |
