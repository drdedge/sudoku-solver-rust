# apex: the fastest[\*](#small-print) Sudoku solver

**Status:** active

`apex` is a 9x9 Sudoku solver written in Rust. It finds the first solution of a puzzle or proves that the solution is unique, and returns the solution in both modes. It builds natively for x86-64 with AVX2 or AVX-512, and as a WebAssembly module.

It is built on [tdoku](https://github.com/t-dillon/tdoku), [tdoku pull request #14](https://github.com/t-dillon/tdoku/pull/14), [hydrosudoku](https://github.com/tassiovirginio/hydrosudoku) and [Sudoku Race](https://github.com/jaykobdetar/sudoku-race). Three of its stages are ports of those projects, and the lead over each of them comes from combining them: see [Built on](#built-on).

![Native, first machine: 42 comparisons ahead, 12 level, 0 behind of 54. Browser: 15 ahead, 10 level, 0 behind of 25.](docs/charts/summary.svg)

## Speed

![First solution, native, first machine, nine datasets. Rival time divided by apex time: closest rival 1.01 to 1.51, released tdoku 1.16 to 7.10.](docs/charts/native_limit1.svg)

![Uniqueness proof, native, first machine, nine datasets. Rival time divided by apex time: closest rival 0.95 to 1.45, released tdoku 1.21 to 6.52.](docs/charts/native_limit2.svg)

- `apex` is ahead of or level with every solver timed in our benchmark harness: 27 solvers in 45 builds, single-threaded, on two Intel Xeon (AVX-512) virtual machines.
- On a third machine, an AMD Zen 5 (AVX-512) virtual machine, the seven closest builds and Schoku were timed again: 50 of 54 comparisons ahead, 4 level, 0 behind ([`bench/results/zen5_facts.md`](bench/results/zen5_facts.md)).
- A first solution takes 0.114 µs per puzzle on kaggle, the easiest dataset, and 14.37 µs on forum_hardest_1106, the hardest, with AVX-512 flags.
- 0 wrong answers in 7,734,954 validated solves per build.
- Under the Code Golf Stack Exchange protocol, unofficially and on our machine: 61.7 ms for 49,151 puzzles, against 107.5 ms for Schoku and 136.0 ms for tdoku ([`bench/CODEGOLF.md`](bench/CODEGOLF.md)).
- Every number per dataset: [`docs/results.md`](docs/results.md).

## In the browser

![First solution, WebAssembly in Chromium and Firefox, five datasets. Their median time divided by ours: WebAssembly builds of tdoku, hydrosudoku and fastdoku 0.69 to 2.82, fastest correct npm package 9.70 to 40.28, engine.js 4.47 to 14.72.](docs/charts/browser_limit1.svg)

![Uniqueness proof, WebAssembly in Chromium and Firefox, five datasets. Their median time divided by ours: WebAssembly builds of tdoku, hydrosudoku and fastdoku 0.88 to 3.70, fastest correct npm package 7.47 to 46.57, engine.js 4.37 to 18.81.](docs/charts/browser_limit2.svg)

- Against WebAssembly builds of tdoku, hydrosudoku and fastdoku, compiled by us: 15 comparisons ahead, 10 level, 0 behind.
- Of 26 Sudoku solver packages on npm, the fastest correct one takes 7.5 to 47 times as long.
- `engine.js`, the JavaScript solver that `apex` was written to replace, takes 4.4 to 18.8 times as long.

## Quick start

Rust, from a clone of this repository, on x86-64 with AVX2:

```bash
RUSTFLAGS="-C target-cpu=native" cargo run --release -p sudoku-engine --example solve -- \
  ..............3.85..1.2.......5.7.....4...1...9.......5......73..2.1........4...9 2
# engine apex: 1 solution(s) up to limit 2; branch nodes 0, candidates tried 0
# 987654321246173985351928746128537694634892157795461832519286473472319568863745219
```

```rust
use sudoku_engine::{by_name, BEST};

let mut solver = by_name(BEST).unwrap();              // "apex" where the SIMD tier exists
let puzzle: &[u8; 81] = b"..............3.85..1.2.......5.7.....4...1...9.......5......73..2.1........4...9";
let mut solution = [0u8; 81];
let count = solver.solve(puzzle, 2, &mut solution);   // limit 2 = uniqueness proof; 1 = first solution
assert_eq!(count, 1);                                 // solution holds 81 ASCII digits
```

WebAssembly, in browsers, workers and Node:

```js
import { init, solve } from './engine/npm/index.mjs';

await init();                                  // once: loads and compiles the module, SIMD or scalar by feature detection
const r = solve(puzzle81, { limit: 2 });       // -> { solution, count, nodes, guesses }
```

Neither the crate (`sudoku-engine`) nor the package (`sudoku-engine-wasm`) is published yet; use the crate as a path dependency. Build flags, tests and the full API: [`engine/README.md`](engine/README.md) and [`engine/npm/README.md`](engine/npm/README.md).

## How it works

```mermaid
flowchart LR
  P["puzzle, 81 characters"] --> F["1. SIMD front end<br/>ours, and a port of Sudoku Race"]
  F -->|stuck| G{"gate"}
  G --> B["2. Band-word search<br/>port of hydrosudoku"]
  G --> T["3. Triad search<br/>port of tdoku and its pull request 14"]
  B -->|budget spent| T
  F & B & T --> S["solution and count"]
```

Each stage hands its state to the next instead of starting again from the clues. Every kaggle puzzle is solved in stage 1, without search. On forum_hardest_1106, uniqueness proof, the search branches at 39 nodes per puzzle, against 55 for tdoku + PR #14 and 110 for our plain port of tdoku. Why each part is there, and what was tried and rejected: [DECISIONS.md](DECISIONS.md) and [RESEARCH.md](RESEARCH.md).

## Limits

- On the first machine 12 of the 54 native comparisons are level: magictour for uniqueness proof in every condition, 17_clue for first solution, and kaggle for uniqueness proof among them.
- On a second machine, where timings vary more between rounds, 23 of the 54 are level. There "level" means the runs could not separate the two solvers, not a tie. In two of them the closest rival was faster in each of three rounds: Sudoku Race on 17_clue for first solution with AVX-512 flags (its time was 0.86 to 0.99 of ours) and tdoku + PR #14, which only counts, on magictour for uniqueness proof with AVX2 flags (0.98 of ours).
- On the third machine, AMD Zen 5, 4 of the 54 are level, all with AVX2 flags: 17_clue, magictour and forum_hardest_1905 for first solution, and magictour for uniqueness proof (the closest rival takes 1.02 to 1.04 times our time per round).
- Decision D53 changed the AVX2 build: its `apex` is now the variant `apex_cm_cv1_b32_l55`. The AVX2 rows of the two Intel machines were timed before that change and were not re-run. On the third machine the change moved the AVX2 count from 13 ahead, 4 level, 1 behind to 14, 4, 0.
- The browser series was measured while the machine carried other work. Its ranges are wide and 10 of its 25 comparisons are level.
- No third party has reproduced these results. They come from three shared virtual machines (two Intel Xeon models and one AMD Zen 5) and do not establish a ranking on other CPUs.
- Not measured: more than one thread, an AVX2-only CPU, ARM, Safari, phones.
- We built every rival ourselves, without profile-guided optimisation.
- The gate thresholds were fitted on the nine benchmark datasets. On held-out inputs with several solutions the template step costs 4% to 13% and the front-end switch 5% to 17%.

## Reproduce the benchmark

```bash
bench/scripts/reproduce.sh     # fetches tdoku and the rivals at pinned commits, builds, validates, times; a few hours on an idle machine
```

Every answer of every pass is checked against golden answers, and a row with a wrong answer, a timeout or a crash is excluded from every table. A run on bare metal, or on a CPU not measured yet, is the most useful missing measurement: if you make one, please open an issue with the result files. Method: [`bench/README.md`](bench/README.md).

## Built on

| project | what `apex` takes from it | licence |
|---|---|---|
| [tdoku](https://github.com/t-dillon/tdoku), T. Dillon | Stage 3 is a Rust port of its DPLL triad SIMD solver. The nine datasets and the benchmark conventions are tdoku's too. | BSD-2-Clause |
| [tdoku pull request #14](https://github.com/t-dillon/tdoku/pull/14), TonyCongqianWang | The branch-volume branching rule of stage 3. | BSD-2-Clause |
| [hydrosudoku](https://github.com/tassiovirginio/hydrosudoku) | Stage 2 is a port of its band-word search. | BSD-2-Clause |
| [Sudoku Race](https://github.com/jaykobdetar/sudoku-race) | Stage 1 for puzzles with 30 or more clues is a port of its cell-major kernel; the template kernel of stage 3 is re-implemented after it. | MIT + BSD-2-Clause |
| [fastdoku](https://github.com/rocketbombs/fastdoku) | Nothing ported directly. It reaches the engine through hydrosudoku and Sudoku Race, which build on it. | BSD-2-Clause |

Ours are the packed round front end, the hand-overs between stages, the gates that decide which stage runs, template elimination at the search root, and the benchmark. The other solvers of the benchmark were timed only; nothing from them is in the engine. Ported files and their notices: [`engine/README.md`](engine/README.md).

## Licence

- [MIT](LICENSE) for our own code.
- The ported parts keep their BSD-2-Clause and MIT notices: `engine/LICENSE-tdoku`, `engine/LICENSE-hydrosudoku` and `engine/LICENSE-sudoku-race` must accompany source and binary distributions, including the `.wasm` files.
- `site/` and `baseline/` are not open source: all rights reserved.
- The comparison solvers include GPL, AGPL, non-commercial and unlicensed code. They are fetched for local benchmark runs and never committed or distributed: [`bench/LICENSES.md`](bench/LICENSES.md).

## Documents

- [`docs/results.md`](docs/results.md): every number per dataset, the benchmark rules, what is not claimed
- [CLAIM.md](CLAIM.md): what may be claimed, the audited wording, every caveat
- [RESULTS.md](RESULTS.md) and [BENCHMARK.md](BENCHMARK.md): generated result tables; the standing of every solver of the field
- [`bench/README.md`](bench/README.md): benchmark method and the single steps of the reproduction
- [`engine/README.md`](engine/README.md) and [`engine/npm/README.md`](engine/npm/README.md): the Rust crate and the WebAssembly package
- [DECISIONS.md](DECISIONS.md) and [RESEARCH.md](RESEARCH.md): the decision log, each entry with its measurement; every idea tried
- [STATUS.md](STATUS.md) and [SUMMARY.md](SUMMARY.md): plain-language status; one-page summary
- [`site/README.md`](site/README.md): Sudoku Nudge, a coach for paper Sudoku that uses the engine

## Small print

\* "Fastest" covers the native engine and means the following.

- Ahead of or level with every solver timed in our benchmark harness (27 solvers, 45 builds; Schoku and gss counted once each), on samples of up to 20,000 puzzles of all nine datasets of tdoku's benchmark, for both first solution (limit 1) and uniqueness proof (limit 2), single-threaded. The two modes are separate workloads and are never compared with each other.
- On two Intel Xeon (AVX-512) virtual machines, built with AVX-512 and with AVX2 compiler flags: every solver but Schoku and gss on the first; the seven closest builds, Schoku and gss on the second. The AVX2 code was run on those same CPUs, not on an AVX2-only CPU.
- Counted on the first machine against the closest rival in each of 54 comparisons (9 datasets x 2 modes x 3 conditions: AVX-512 flags, the same on randomly transformed puzzles, AVX2 flags): 42 ahead, 12 level, 0 behind over three rounds, and 41 / 13 / 0 when a fourth round with the solver order reversed is added.
- On the second machine, another Xeon model whose timings vary more from round to round, the same count is 31 ahead, 23 level, 0 behind (29 / 25 / 0 with the fourth round); 29 comparisons are ahead on both machines. Our fastest pass differs between rounds by 11% in the median comparison there (3% on the first), and single-round ratios against the closest rival run from 0.73 to 1.97 (0.95 to 1.51 on the first), so "level" there is not a tie. In two of its level comparisons the closest rival was faster in each of the three rounds: Sudoku Race on the 17-clue puzzles for first solution with AVX-512 flags (its time was 0.86 to 0.99 of ours; in the fourth round ours was 0.88 of its time) and tdoku + PR #14, which only counts there, on magictour for uniqueness proof with AVX2 flags (0.98 of ours; 1.03 in the fourth round). By the fastest pass of all four rounds no rival is more than 4% faster than `apex` in 53 comparisons; in one (magictour, uniqueness proof, AVX-512 flags) count-only tdoku + PR #14 takes 0.91 of our time ([`bench/results/cpu207_facts.md`](bench/results/cpu207_facts.md)).
- On a third machine, a Google Cloud `c4d-standard-8` VM (AMD EPYC 9B45, Zen 5, AVX-512), the seven closest builds and Schoku were timed again after decision D53: 50 ahead, 4 level, 0 behind, the same with the fourth round. Single-round ratios against the closest rival are 1.02 to 1.45, so that rival is faster than `apex` in none of the rounds. Our fastest pass differs between rounds by at most 2% there. All 4 level comparisons are with AVX2 flags. `apex` is more than 4% faster than Schoku's fastest build in every round of all 54 comparisons ([`bench/results/zen5_facts.md`](bench/results/zen5_facts.md)).
- The AVX2 rows of the first two machines were timed before decision D53, which made the AVX2 build's `apex` the variant `apex_cm_cv1_b32_l55`; they were not re-run.
  - On the third machine the change moved the AVX2 count from 13 ahead, 4 level, 1 behind (Sudoku Race on magictour, first solution, 0.95 to 0.96 of our time) to 14, 4, 0. It also made forum_hardest_1905 15% slower for first solution, and that comparison went from ahead to level.
  - On an Intel VM of the first machine's model, a shorter sweep against the three closest AVX2 rivals gave 15 ahead, 3 level, 0 behind before the change and 16, 2, 0 after it ([DECISIONS.md](DECISIONS.md), D53).
- "Ahead" means more than 4% faster in every round, "behind" means more than 4% slower in every round, and everything else is "level".
- The seven builds of tdoku, tdoku + PR #14, hydrosudoku, fastdoku and the single-threaded kernel of Sudoku Race were timed in three rounds in every condition on both machines. Another 21 builds were timed in one round on the first, where each took at least 1.39 times our time.
- Schoku and gss (nine configurations) were timed on the second machine and are compared with `apex` inside those runs. Schoku, compiled by us with g++ (with and without the distribution's hardening) and with clang, three rounds in every condition: `apex` is more than 4% faster than its fastest build in every round of all 54 comparisons (single-round ratios 1.10 to 5.04; 1.28 to 4.16 by the fastest pass of three rounds). gss, one round on 5,000-puzzle samples with AVX-512 flags: at least 13.5 times our time ([`bench/results/gss_schoku_facts.md`](bench/results/gss_schoku_facts.md)).
- This result has not been reproduced by a third party, was not measured on ARM, in Safari or on phones, and covers a single thread only.
- `apex` is built on tdoku, tdoku pull request #14, hydrosudoku and Sudoku Race.
- Native charts: the first machine; rival time ÷ `apex` time, from the lowest to the highest single round over the three conditions, each round by its fastest pass. tdoku is commit `af42618`, without the unmerged PR #14. At limit 2 that build and several of the closest rivals only count solutions, while `apex` returns the solution; against a tdoku build patched by us to return it the range is 1.20 to 6.92.
- Browser charts: Chrome for Testing 158 and Firefox 161, both headless, on one x86-64 Linux machine; five of the nine datasets; one JavaScript call per puzzle; their median ÷ our median over six same-session rounds per browser. hydrosudoku and fastdoku run their scalar engines there. 2 of the 26 npm packages returned wrong answers. Under the least favourable pairing of passes the lower bounds are 7.3 for the npm package and 4.2 for `engine.js`. No native ratio applies to the browser.
- Code Golf protocol: whole process timed, file in and file out, 17-clue puzzles, one thread, AVX2 flags, the lower minimum of two sets of 15 interleaved runs. It was measured before decision D53 changed the AVX2 build, and was not re-run. It is not a rank: only the question's author produces official times, and none since 2020.
- Benchmark of 2026-12-06, native engine sources at commit `ae3abc9`; the third machine on 2026-12-18 and 19, at commits `863a1af` (before D53) and `b99fd94` (after). Exact wording and every caveat: [CLAIM.md](CLAIM.md).
