# Literature scout: who could undercut a "fastest Sudoku solver" claim

Date of search: 2026-12-05. Scope: classic 9x9, native and browser (WebAssembly/JS).
Reference point: tdoku (Tom Dillon), https://github.com/t-dillon/tdoku, pinned here at
`af426180` (last upstream commit 2023-05-24; benchmark tables last updated 2021-06-01).

Conventions used below:

- "limit 1" = time to first solution. "limit 2" = uniqueness mode (search for up to two
  solutions). tdoku's published tables are limit 2.
- "original order" = puzzles as they appear in the dataset file. "permuted" = each puzzle
  put through a random validity-preserving transform. tdoku's harness permutes by default.
- Every number measured by me is marked PRELIMINARY and carries dataset, mode and flags.
  The machine was shared with other agents; identical binaries differed by up to 7% between
  runs (section c.0), so differences below roughly 10% are not evidence of anything.
- No fact in this report comes from stored memory (the memory index was empty).

---

## (a) Verdict summary

### Is "fastest native" open?

No, not as an unqualified claim. It is contested. Between 2026-03 and 2026-12 four
self-published projects claim to beat tdoku, and one open pull request on tdoku itself
claims 1.45x to 1.63x on hard puzzles. None of the five has been independently verified,
and none publishes results in tdoku's own protocol (limit 2, permuted, best compiler per
solver) on all nine datasets. A claim is still available, but only if it is stated per
dataset class and per mode, and is measured against these five, not against tdoku alone.

Strongest known competitors, by dataset class:

| Class | Strongest competitor | Basis |
|---|---|---|
| Easy / mostly-singles (kaggle, unbiased, 17-clue, serg, gen_puzzles) | **hydrosudoku** (2026-12-02) and **fastdoku** (2026-08-26), both Rust, BSD-2-Clause | Own claims: 1.5x to 1.8x over clang-built tdoku, limit 1, original order. My preliminary runs on an AVX-512 Xeon (Table 2): hydrosudoku over tdoku 1.69x to 1.80x on kaggle, 1.33x to 1.51x on unbiased and 17-clue, 1.34x to 1.35x on gen_puzzles, 1.07x to 1.15x on serg, in both modes, original and permuted. |
| Hard / search-heavy (magictour, forum_hardest_1905, 1905_11+, 1106) | **tdoku + PR #14** (2026-11-28), C++, BSD-2-Clause | Own claim: 1.19x (magictour) to 1.63x (hardest_1905) over upstream tdoku, limit 1. My preliminary runs (Table 2): 1.13x to 1.50x at limit 1 and 1.24x to 1.48x at limit 2 over upstream tdoku on magictour, 1905_11+ and 1106, with guesses per puzzle roughly halved. It also needs 33% to 35% more time per puzzle than upstream on serg (multi-solution puzzles). fastdoku and hydrosudoku claim only 1.00x to 1.09x on the hard sets; in my runs they were between 10% faster and 16% slower than upstream tdoku there, and 1.1x to 1.5x slower than PR #14. |
| Trivial puzzles (kaggle); 17-clue multi-threaded including I/O | **Schoku** (v1.0.2, 2026-10-09), C++, GPL-3.0 | Own claim: 49,151 puzzles in 0.021 s on 8 threads, 0.113 s single-threaded (code-golf protocol). On my machine, single-threaded and in-memory (Table 2), it was 1.57x to 1.67x faster than tdoku on kaggle (level with fastdoku), level with tdoku on 17-clue, 1.1x to 1.3x slower on unbiased and gen_puzzles, and 1.3x to 1.9x slower than tdoku on magictour, 1905_11+, 1106 and serg. |

Nobody has combined the hybrid easy-puzzle front end (fastdoku/hydrosudoku) with the
PR #14 branching heuristic. Both are BSD-2-Clause. A solver that does so, or beats both,
has no published competitor on any dataset class that I could find.

### Is "fastest on the web" open?

Yes. I found no browser benchmark of any top native solver, no WebAssembly SIMD port of
tdoku, fastdoku or hydrosudoku with published numbers, and no npm package that publishes a
throughput above 49,237 puzzles/s.

Strongest known competitors:

- **Emerentius `sudoku_web`** (https://emerentius.github.io/sudoku_web/, repo commits
  2018-07-26/27, AGPL-3.0): the Rust JCZSolve port compiled to wasm. Claims "roughly 50% of
  the native speed" and "most likely the fastest web sudoku solver to date". The only
  number on the page is a sample run, "87 Sudokus in 0.146 seconds". No dataset results.
- **SudokuBlitz / sudoku-dlx** (JS): 49,236.67 and 42,064.66 puzzles/s in the sudoku-dlx
  README benchmark (generated 2026-07-18, Node v24.18.0, AMD EPYC 4 vCPU, a 64-puzzle
  set, string to first solution). That is about 20 us per puzzle.
- **jamesacres/tdoku** (tdoku PR #9, 2024-07-14): tdoku compiled with emscripten
  `-msimd128 -msse2`, i.e. tdoku's SSE2 path. No numbers published.

The practical bar is higher than those claims. As a probe I compiled the scalar band
engines of fastdoku and hydrosudoku to `wasm32-unknown-unknown` unmodified and ran them in
Node 22: PRELIMINARY 424K puzzles/s on 17-clue and 1.32M puzzles/s on kaggle at limit 1,
about 0.5x to 0.7x of the same engines native (section c.0). A web claim has to beat
that, not the 49K puzzles/s of the JS packages.

### GPU

No GPU solver threatens a CPU claim. The published GPU figures are for easy boards, at
least two of the four come from coursework, and one is incomplete (it leaves 41 of
100,000 unsolved).
The highest is about 2.7M boards/s; fastdoku and hydrosudoku claim 21.43M and 23.06M
puzzles/s on kaggle with 16 CPU threads.

---

## (b) Candidate table

Native candidates that claim to beat tdoku, or that sit on tdoku's own tracker:

| # | Name | Author | Date | Licence (SPDX) | Language | Headline claim versus tdoku | Mode of the claim | Code | Credibility |
|---|---|---|---|---|---|---|---|---|---|
| 1 | [hydrosudoku](https://github.com/tassiovirginio/hydrosudoku) (HydroSudoku V9) + [Zenodo preprint](https://zenodo.org/records/24756696) | Tássio Virgínio | 2026-12-02 (repo and preprint) | BSD-2-Clause (preprint CC-BY-4.0, artifacts MIT) | Rust | 1.80x kaggle, 1.64x 17-clue, 1.57x unbiased, 1.08x 1106; 0.94x magictour; tie on hardest_1905 (i7-12700, no AVX-512) | limit 1, original order, own harness | Yes, builds with cargo | Lead reproduced on kaggle and 17-clue (1.4x to 1.8x) and serg (1.07x to 1.15x); hard-set lead not reproduced (between 10% faster and 16% slower than tdoku) |
| 2 | [fastdoku](https://github.com/rocketbombs/fastdoku) | rocketbombs | 2026-08-26 | BSD-2-Clause | Rust | "fastest on all eight corpora": 1.06x to 1.63x over the faster of tdoku and rust_sudoku (Ryzen 7 5700X, Windows 11, PGO for fastdoku) | limit 1, original order, own harness | Yes, builds with cargo | Lead reproduced on kaggle and 17-clue (1.3x to 1.7x) and serg (1.04x to 1.11x); hard-set lead not reproduced on AVX-512 hardware |
| 3 | [tdoku PR #14](https://github.com/t-dillon/tdoku/pull/14) | TonyCongqianWang | 2026-11-28, open | BSD-2-Clause (tdoku fork) | C++ (AVX2, GFNI) | 1.63x hardest_1905, 1.45x 1905_11+, 1.46x 1106, 1.19x magictour, 1.06x 17-clue, about 1.0x kaggle/unbiased (i5-1245U) | limit 1 throughput; guess counts at limit 2 | Yes, branch `branch-volume`, commit `e1098a5` | Reproduced in direction: 1.13x to 1.50x on three hard sets in my runs (claimed 1.19x to 1.46x on the same three); needs about 34% more time on serg and 7% to 41% more on gen_puzzles |
| 4 | [Schoku](https://github.com/Mart1nSchulz/Schoku) | Martin Schulz | v1.0.2, 2026-10-09 (repo since 2024-10-28) | GPL-3.0 | C++ (g++, AVX2+BMI2) | limit 2: 2.28x kaggle, 1.29x unbiased, 1.58x 17-clue, 1.19x hardest_1905 (Ryzen 7 4700U, tdoku built with gcc under Cygwin) | limit 1 and limit 2, tdoku harness | Yes, but standalone `make` fails on g++ 13 | Kaggle lead reproduced (1.6x); 17-clue and unbiased leads not reproduced (level, and 1.2x to 1.3x slower); slower than tdoku on every hard set here; stateful |
| 5 | [autoresearch-sudoku](https://github.com/Rkcr7/autoresearch-sudoku) (RKCR7) | Ritik (Rkcr7) | 2026-03-21 | MIT | Rust | "beats tdoku by 49%" on 1905_11+ (24.92 vs 37.10 us), 1.93x on 1106 (Ryzen 9 8940HX, Windows 11) | RKCR7 at limit 1 unpermuted versus tdoku at limit 2 permuted, gcc build | Yes, builds with cargo | Not reproduced: at limit 1 it was within 15% of tdoku on 17-clue and unbiased and 1.3x to 3x slower elsewhere; modes differ in its own comparison; cannot count solutions |
| 6 | [Infandoku](https://github.com/alphonseinfantine/Infandoku) (tdoku issue #11) | alphonseinfantine | 2026-05-08 | MIT | C++ (AVX2) | Issue title: "2.2x speedup on 17-clue"; its own README lists about 5.6 us versus tdoku about 2.0 us | per-puzzle timing CSV | Yes, single source file | Not a threat |
| 7 | [sudokumaci](https://github.com/mstdokumaci/sudokumaci) | Mustafa Dokumacı | Zig version 2026-08-15 | none stated | Zig | No claim against tdoku: about 148,000 puzzles/s single-threaded, 1.36M all threads on 17-clue (i9-9880H) | includes I/O | Yes (Zig) | Not a threat single-threaded; filed tdoku issue #12 (correctness) |
| 8 | [tdoku PR #13](https://github.com/t-dillon/tdoku/pull/13) (NEON) | semajyllek | 2026-09-29, draft | BSD-2-Clause | C++ (NEON) | No claim; M4 Max, limit 2: 17-clue 336,912 puzzles/s, 1905_11+ 21,120 | limit 2, tdoku harness | Yes | ARM reference only |
| 9 | ZSolver (JCZSolve successor) | zhouyundong | posted 2026-04-07, [forum t30470](http://forum.enjoysudoku.com/3-77us-solver-2-8g-cpu-testcase-17sodoku-t30470.html) | none stated | C/C++ | No claim against tdoku; champagne measured 5.02 us versus 5.20 us for the older DLL (Ryzen 7 7500G) | own test file | Forum-posted source | Not a threat |
| 10 | [gz_sudoku](https://github.com/shines77/gz_sudoku) | shines77 | pre-2023 | MIT | C++ | "3% to 5% faster than rust-sudoku"; states tdoku is fastest overall | 17-clue | Yes | Not a threat |

Web candidates:

| # | Name | Author | Date | Licence | Technique | Claim | Credibility |
|---|---|---|---|---|---|---|---|
| W1 | [sudoku_web](https://emerentius.github.io/sudoku_web/) | Emerentius | 2018-07-26; HN post 2024-03-03 | AGPL-3.0 | Rust JCZSolve port to wasm | "roughly 50% of the native speed", "most likely the fastest web sudoku solver to date"; "87 Sudokus in 0.146 seconds" | Plausible, never benchmarked on datasets |
| W2 | [jamesacres/tdoku](https://github.com/jamesacres/tdoku) (tdoku PR #9) | jamesacres | 2024-07-14 | BSD-2-Clause | tdoku SSE2 path via emscripten `-msimd128 -msse2`; prebuilt 64 KB `solve.wasm` | none | Baseline to measure |
| W3 | SudokuBlitz, [sudoku-dlx](https://github.com/TimBeyer/sudoku-dlx) | various, TimBeyer | README benchmark 2026-07-18 | sudoku-dlx MIT | JS backtracking / dancing links | 49,236.67 and 42,064.66 puzzles/s on a 64-puzzle set (Node v24.18.0, AMD EPYC 4 vCPU) | Self-published, small set |
| W4 | `@pyroth/sodo`, `rustoku-wasm`, `sudoku-wasm-engine`, `@edracoon/sudoku-solver-wasm` | various | 2024 to 2026 | MIT / Apache-2.0 where stated | generic solvers compiled to wasm | none above 1,225.98 puzzles/s (`@pyroth/sodo` in the sudoku-dlx table) | Not a threat |
| W5 | [kudoku.js](https://github.com/attractivechaos/kudoku) | attractivechaos | 2011 | MIT | exact cover | titled "Fastest Javascript Sudoku Solver" in 2011 | Obsolete |
| W6 | fastdoku / hydrosudoku scalar engines compiled to wasm32 (my probe, not published by anyone) | — | 2026-12-05 | BSD-2-Clause | scalar band engine, no wasm SIMD backend | PRELIMINARY Node 22: 17-clue 424K puzzles/s, kaggle 1.32M puzzles/s, limit 1 | This is the real bar |

---

## (c) Per-candidate detail

### c.0 Preliminary measurements made for this report

All PRELIMINARY. Machine: Intel Xeon (family 6 model 173, reported by LLVM as
`graniterapids`) at 2.30 GHz, KVM guest, 4 vCPU, AVX2 and AVX-512 (VL, BW, BITALG,
VPOPCNTDQ, VBMI2) and GFNI. clang 18.1.3, g++ 13.3.0, rustc 1.97.0, Node v22.23.5. Single
thread pinned to core 3 under `flock /tmp/sudoku-bench.lock`; the other three cores were
in use by other agents. Scratch area: `/tmp/claude-0/s/643369357025/scratchpad/scout/`.

**Files.** Raw output: `results/combined.txt` (Table 2), `results/sections.txt` and
`results/sections_rerun.txt` (Table 1), `results/fastdoku_cmp.txt` (Table 3),
`results/wasm.txt` (Table 4), all under the scratch area. Drivers and scripts:
`tools/tdoku_driver.cc`, `tools/schoku_driver.cc`, `fd-drv/`, `hy-drv/`,
`tools/section.sh`, `tools/permute.py`, `tools/wasm_bench.mjs`, `wasm-probe/`. In the
first session of Table 1 the binary labelled `tdoku_pr14` in `results/sections.txt` was
an accidental second build of upstream tdoku (the fork's `master` equals upstream); it
is used here only as the noise sample below. Every PR #14 figure in Tables 1 and 2
comes from the corrected build of commit `e1098a5`. The scratch area is temporary.

**Noise.** The same upstream tdoku source built twice with identical flags gave 2477.2 and
2309.9 ns/puzzle on 17-clue limit 2 in one session (7%). The same binary gave 2304.2 and
2273.2 ns (limit 1) and 2477.2 and 2306.9 ns (limit 2) in two sessions 4 minutes apart.

**Table 1. Common driver, 17-clue (49,158 puzzles), ns per puzzle, best of 10 passes.**
Puzzles preloaded in RAM, one untimed pass first, solutions written to a buffer and
summed. tdoku and PR #14: `clang++ -O3 -march=native -std=c++17 -DNDEBUG` (AVX-512 path
for upstream tdoku), calling `TdokuSolverDpllTriadSimd(puzzle, limit, 0, ...)`. fastdoku
and hydrosudoku: `-C target-cpu=native`, fat LTO, no PGO, calling the same
subband-then-triad dispatch their own binaries use, with a solution limit. Schoku: branch
`speed`, `g++ -O3 -DOPT_DGT -DLIB_ONLY -mavx2 -mbmi -mbmi2 -mlzcnt`, called through its
tdoku-harness entry point `OtherSolverSchoku`. RKCR7: its own `bench` binary, limit 1
only, single pass, best of 3. Guesses per puzzle in brackets where the solver reports them.

| Solver | original, limit 1 | original, limit 2 | permuted (seed 12345), limit 1 | permuted, limit 2 |
|---|---:|---:|---:|---:|
| tdoku af42618 | 2304.2 / 2273.2 (0.46) | 2477.2 / 2306.9 (0.57) | 2400.8 (0.49) | 2442.9 (0.61) |
| tdoku + PR #14 | 2246.7 (0.31) | 2258.4 (0.35) | 2382.9 (0.31) | 2578.2 (0.35) |
| fastdoku auto | 1510.2 / 1511.9 | 1646.2 / 1642.0 | 1691.7 | 1847.9 |
| hydrosudoku auto | 1477.7 / 1505.3 | 1595.7 / 1609.0 | 1638.3 | 1787.5 |
| Schoku speed | 2311.9 / 2291.4 (0.37) | 2412.2 / 2414.4 (0.51) | 2343.7 (0.37) | 2566.3 (0.49) |
| RKCR7 (limit 1 only) | 2530 / 2300 | not supported | 2550 | not supported |

Two values in a cell are two sessions. Readings: on 17-clue fastdoku and hydrosudoku are
1.3x to 1.6x faster than tdoku in all four cells; permutation costs them 11% to 12%,
while tdoku's change (-1% to +6%) is inside the noise; hydrosudoku versus fastdoku (0%
to 3%) is inside the noise; Schoku
and RKCR7 are level with tdoku; PR #14 cuts guesses by a third and does not change 17-clue
time by more than the noise.

**Table 2. Common driver, all datasets, time per puzzle (guesses per puzzle in
brackets).** Same builds and driver as Table 1; best of 10 passes (kaggle, 17-clue), 5
(unbiased, gen_puzzles), 3 (1905_11+), 20 (serg), 30 (magictour, 1106). "permuted" =
my own validity-preserving transform plus shuffle, seed 12345 (not tdoku's permuter).
unbiased is the first 250,000 puzzles of the file; forum_hardest_1905 (2.1M puzzles)
was not run in this table. RKCR7 is limit 1 only and its figure is a single pass
including parsing. The last column names the fastest non-tdoku entry and gives
upstream tdoku's time divided by its time. The 17-clue original row is the second
session of Table 1. All five solvers that count solutions returned identical 0/1/2+
solution counts on every dataset.

**limit 1**

| Dataset, order (puzzles; puzzles with 0/1/2+ solutions) | tdoku | tdoku+PR14 | fastdoku | hydrosudoku | schoku | RKCR7 | best other / tdoku |
|---|---:|---:|---:|---:|---:|---:|---:|
| 17_clue original (49158; 0/49158/0) | 2273 ns (0.46) | 2247 ns (0.31) | 1512 ns | 1505 ns | 2291 ns (0.37) | 2300 ns | hydrosudoku 1.51x |
| 17_clue permuted (49158; 0/49158/0) | 2401 ns (0.49) | 2383 ns (0.31) | 1692 ns | 1638 ns | 2344 ns (0.37) | 2550 ns | hydrosudoku 1.47x |
| forum_hardest_1905_11+ original (48766; 0/48766/0) | 20.10 us (34.17) | 17.73 us (19.89) | 20.50 us | 19.82 us | 32.46 us (24.28) | 37.74 us | tdoku+PR14 1.13x |
| forum_hardest_1905_11+ permuted (48766; 0/48766/0) | 20.96 us (35.67) | 15.47 us (19.69) | 22.04 us | 22.84 us | 32.97 us (24.42) | 41.68 us | tdoku+PR14 1.35x |
| kaggle original (100000; 0/100000/0) | 820 ns (0.00) | 814 ns (0.00) | 492 ns | 457 ns | 492 ns (0.00) | 1360 ns | hydrosudoku 1.80x |
| magictour_top1465 original (1465; 0/1465/0) | 4842 ns (6.07) | 4010 ns (3.84) | 4950 ns | 4780 ns | 8271 ns (5.55) | 7480 ns | tdoku+PR14 1.21x |
| magictour_top1465 permuted (1465; 0/1465/0) | 4566 ns (6.15) | 3903 ns (3.66) | 5054 ns | 4892 ns | 8060 ns (5.33) | 9580 ns | tdoku+PR14 1.17x |
| forum_hardest_1106 original (375; 0/375/0) | 32.36 us (59.76) | 22.30 us (30.48) | 30.55 us | 29.54 us | 42.67 us (35.28) | 43.03 us | tdoku+PR14 1.45x |
| forum_hardest_1106 permuted (375; 0/375/0) | 32.46 us (61.29) | 21.67 us (29.49) | 33.41 us | 32.03 us | 60.98 us (35.76) | 73.41 us | tdoku+PR14 1.50x |
| serg_benchmark original (10000; 0/0/10000) | 1419 ns (6.40) | 1904 ns (5.87) | 1325 ns | 1278 ns | 2046 ns (5.56) | 1870 ns | hydrosudoku 1.11x |
| serg_benchmark permuted (10000; 0/0/10000) | 1585 ns (6.44) | 2143 ns (5.84) | 1430 ns | 1381 ns | 2305 ns (5.77) | 3110 ns | hydrosudoku 1.15x |
| kaggle permuted (100000; 0/100000/0) | 822 ns (0.00) | 815 ns (0.00) | 492 ns | 458 ns | 495 ns (0.00) | 1420 ns | hydrosudoku 1.79x |
| unbiased first 250k original (250000; 0/250000/0) | 2156 ns (1.02) | 2328 ns (0.82) | 1430 ns | 1427 ns | 2640 ns (0.83) | 2370 ns | hydrosudoku 1.51x |
| unbiased first 250k permuted (250000; 0/250000/0) | 2118 ns (1.02) | 2135 ns (0.82) | 1509 ns | 1453 ns | 2678 ns (0.83) | 2430 ns | hydrosudoku 1.46x |
| gen_puzzles original (500000; 486451/763/12786) | 238 ns (0.28) | 336 ns (0.21) | 176 ns | 178 ns | 279 ns (0.28) | 710 ns | fastdoku 1.35x |

**limit 2**

| Dataset, order (puzzles; puzzles with 0/1/2+ solutions) | tdoku | tdoku+PR14 | fastdoku | hydrosudoku | schoku | best other / tdoku |
|---|---:|---:|---:|---:|---:|---:|
| 17_clue original (49158; 0/49158/0) | 2307 ns (0.57) | 2258 ns (0.35) | 1642 ns | 1609 ns | 2414 ns (0.51) | hydrosudoku 1.43x |
| 17_clue permuted (49158; 0/49158/0) | 2443 ns (0.61) | 2578 ns (0.35) | 1848 ns | 1788 ns | 2566 ns (0.49) | hydrosudoku 1.37x |
| forum_hardest_1905_11+ original (48766; 0/48766/0) | 37.41 us (61.67) | 27.46 us (34.06) | 40.35 us | 37.90 us | 58.55 us (43.42) | tdoku+PR14 1.36x |
| forum_hardest_1905_11+ permuted (48766; 0/48766/0) | 40.43 us (64.83) | 28.15 us (34.10) | 40.70 us | 41.44 us | 57.02 us (43.89) | tdoku+PR14 1.44x |
| kaggle original (100000; 0/100000/0) | 779 ns (0.00) | 777 ns (0.00) | 492 ns | 455 ns | 495 ns (0.00) | hydrosudoku 1.71x |
| magictour_top1465 original (1465; 0/1465/0) | 6.63 us (8.94) | 5.35 us (5.05) | 7.23 us | 7.03 us | 11.49 us (8.08) | tdoku+PR14 1.24x |
| magictour_top1465 permuted (1465; 0/1465/0) | 6.78 us (9.16) | 5.38 us (5.06) | 7.35 us | 7.84 us | 11.27 us (7.88) | tdoku+PR14 1.26x |
| forum_hardest_1106 original (375; 0/375/0) | 58.95 us (110.44) | 40.91 us (54.55) | 59.38 us | 57.23 us | 82.96 us (68.72) | tdoku+PR14 1.44x |
| forum_hardest_1106 permuted (375; 0/375/0) | 61.23 us (115.66) | 41.36 us (54.84) | 62.06 us | 60.55 us | 83.30 us (67.80) | tdoku+PR14 1.48x |
| serg_benchmark original (10000; 0/0/10000) | 1559 ns (7.04) | 2104 ns (6.45) | 1497 ns | 1460 ns | 2350 ns (6.28) | hydrosudoku 1.07x |
| serg_benchmark permuted (10000; 0/0/10000) | 1774 ns (7.13) | 2357 ns (6.48) | 1618 ns | 1583 ns | 2652 ns (6.43) | hydrosudoku 1.12x |
| kaggle permuted (100000; 0/100000/0) | 784 ns (0.00) | 772 ns (0.00) | 490 ns | 464 ns | 493 ns (0.00) | hydrosudoku 1.69x |
| unbiased first 250k original (250000; 0/250000/0) | 2291 ns (1.13) | 2281 ns (0.88) | 1710 ns | 1678 ns | 2988 ns (0.92) | hydrosudoku 1.37x |
| unbiased first 250k permuted (250000; 0/250000/0) | 2289 ns (1.13) | 2276 ns (0.88) | 1734 ns | 1718 ns | 2938 ns (0.92) | hydrosudoku 1.33x |
| gen_puzzles original (500000; 486451/763/12786) | 242 ns (0.29) | 258 ns (0.23) | 181 ns | 180 ns | 272 ns (0.29) | hydrosudoku 1.35x |

Readings from Table 2:

- Easy sets: hydrosudoku and fastdoku lead upstream tdoku by 1.58x to 1.80x on kaggle,
  1.32x to 1.51x on unbiased and 17-clue, 1.34x to 1.35x on gen_puzzles and 1.04x to
  1.15x on serg, in both modes and both orders. hydrosudoku versus fastdoku is 0% to 8%.
- Hard sets (magictour, 1905_11+, 1106): tdoku + PR #14 is fastest in all twelve cells,
  1.13x to 1.50x over upstream tdoku. hydrosudoku and fastdoku lie between 10% faster
  and 16% slower than upstream tdoku, and at limit 2 neither beats it by more than 3%.
- PR #14 is not free: it needs 33% to 35% more time than upstream on serg, and 41% more
  on gen_puzzles at limit 1 (336 versus 238 ns; 7% more at limit 2). Its 17-clue,
  kaggle and unbiased times are within 8% of upstream either way.
- Schoku: level with fastdoku on kaggle (492 to 495 ns), level with tdoku on 17-clue,
  1.12x to 1.30x slower than tdoku on unbiased and gen_puzzles, 1.3x to 1.9x slower on
  the hard sets and serg.
- RKCR7 (limit 1): level with tdoku on 17-clue and unbiased within 15%, and 1.3x to 3x
  slower everywhere else.
- Mode matters: going from limit 1 to limit 2 costs tdoku 1.8x to 1.9x on 1905_11+ and
  1106, 1.4x to 1.5x on magictour, and 12% or less on kaggle, unbiased, 17-clue and serg. A limit-1-only comparison says little
  about uniqueness checking on hard puzzles.

**Table 3. fastdoku's own harness, limit 1, original order, time per puzzle.** fastdoku
built with rustc 1.97, `-C target-cpu=native`, no PGO; tdoku built by fastdoku's
`bench/build_tdoku.sh` with `clang++ -O3 -march=native -flto` (clang 18). Best of 3 to 20
passes. Checksums of all solutions agree between fastdoku and tdoku on every
unique-solution dataset.

| Dataset (puzzles) | fastdoku auto | fastdoku jcz only | fastdoku triad only | tdoku | tdoku + fastpath | fastdoku auto / tdoku |
|---|---:|---:|---:|---:|---:|---:|
| kaggle (100,000) | 566.8 ns | 561.4 ns | 884.1 ns | 827.0 ns | 847.9 ns | 1.46x faster |
| serg (10,000) | 1.382 us | 1.383 us | 1.731 us | 1.679 us | 1.418 us | 1.21x faster |
| unbiased (first 250,000) | 1.532 us | 1.458 us | 1.938 us | 2.095 us | 2.480 us | 1.37x faster |
| 17_clue (49,158) | 1.618 us | 1.690 us | 2.096 us | 2.382 us | 2.253 us | 1.47x faster |
| magictour_top1465 (1,465) | 5.860 us | 5.340 us | 6.023 us | 5.554 us | 5.537 us | 0.95x (tdoku ahead) |
| forum_hardest_1905 (first 100,000) | 22.045 us | 30.221 us | 21.620 us | 19.490 us | 20.089 us | 0.88x (tdoku ahead) |
| forum_hardest_1905_11+ (48,766) | 20.894 us | 27.154 us | 24.452 us | 20.121 us | 20.428 us | 0.96x (tdoku ahead) |
| forum_hardest_1106 (375) | 30.617 us | 32.850 us | 30.265 us | 31.556 us | 32.204 us | 1.03x (inside noise) |
| gen_puzzles (first 500,000) | 223.5 ns | 175.6 ns | 312.4 ns | 320.8 ns | 325.2 ns | 1.44x faster |

Reading: fastdoku's claim reproduces on the easy datasets and does not reproduce on
magictour, hardest_1905 and 1905_11+ on this machine. The likely reason is that upstream
tdoku uses AVX-512 here, while fastdoku's triad engine is AVX2 only, and fastdoku's
published numbers come from a Zen 3 CPU without AVX-512. That needs an AVX2-only tdoku
build on the same machine to confirm.

**Table 4. WebAssembly probe, Node v22.23.5 (V8 12.4), ns per puzzle.** The scalar band
engines only (`fastdoku::jcz_count_solutions`, `hydrosudoku::subband_count_solutions`),
unmodified, built for `wasm32-unknown-unknown` (about 34 KB each), with and without
`+simd128,+bulk-memory`. Neither library contains a wasm SIMD backend, so `+simd128` only
enables autovectorisation. Puzzles preloaded into wasm memory; best of 10 passes (3 for
1905_11+, 20 for magictour). Native column: the same engine through each project's own
bench command, limit 1.

| Dataset, mode | fastdoku jcz wasm | fastdoku jcz wasm +simd128 | hydro subband wasm | hydro subband wasm +simd128 | fastdoku jcz native | hydro subband native |
|---|---:|---:|---:|---:|---:|---:|
| kaggle, limit 1 | 1215.3 | 871.0 | 758.2 | 799.1 | 573.1 | 521.5 |
| kaggle, limit 2 | 842.1 | 867.7 | 754.9 | 796.1 | — | — |
| 17_clue, limit 1 | 2428.9 | 2469.0 | 2358.9 | 2404.1 | 1663 | 1624 |
| 17_clue, limit 2 | 2819.4 | 2817.8 | 2751.0 | 2891.3 | — | — |
| magictour, limit 1 | 10864.4 | 10899.6 | 7801.1 | 7875.4 | 5291 | 5253 |
| magictour, limit 2 | 13244.3 | 13246.2 | 13215.5 | 13169.0 | — | — |
| 1905_11+, limit 1 | 40161.9 | 40884.0 | 44182.2 | 46060.0 | 27802 | 26853 |
| 1905_11+, limit 2 | 94725.4 | 87602.6 | 81391.8 | 81354.2 | — | — |

Readings: scalar wasm runs at 0.49x to 0.69x of the same engine native at limit 1.
`+simd128` autovectorisation changes nothing beyond noise (the 1215.3 in the first cell
is a single outlier). On 17-clue a scalar wasm band engine in Node (2359 ns) is level
with native AVX-512 tdoku on the same machine (2273 to 2304 ns). On hard puzzles in
uniqueness mode the scalar wasm engines need 81 to 95 us per puzzle; that is the regime
where a wasm SIMD triad engine would have no competitor. Node is not a browser; nothing
here was measured in Chromium, Firefox or Safari.

### c.1 hydrosudoku (HydroSudoku V9)

- Author: Tássio Virgínio ("Antunes.T" on the preprint). Repo
  https://github.com/tassiovirginio/hydrosudoku, 6 commits 2026-12-02 to 2026-12-03, 0
  stars at time of search, head `567ac27`. Preprint: "From a 9×9×9 Hydraulic-Magnetic
  Cube to Box-Major AVX2 Search: A Controlled Eight-Generation Ablation (V1–V8) Surpassing
  State-of-the-Art Exact Sudoku Solving", Zenodo, 2026-12-02,
  https://zenodo.org/records/24756696, DOI 10.5281/zenodo.24756696. Not peer reviewed.
- Licence: BSD-2-Clause (repo `LICENSE`; `NOTICE` credits tdoku, JCZSolve and fastdoku).
  Preprint CC-BY-4.0; Zenodo artifacts MIT.
- Language: Rust, no dependencies. Scalar plus AVX2 and NEON paths. No AVX-512, no wasm.
- Technique: the fastdoku architecture (a scalar JCZSolve-style engine over 27 subband
  masks runs propagation to a fixpoint, and puzzles that still need search are handed to
  a Rust port of tdoku's box/band triad DPLL engine), plus seven changes listed in its
  README: carry-save-adder digit counting for branch selection, a fused 256-bit
  band-elimination shuffle, a tail-recursive limit-1 search specialisation, 4-bit-slice
  solution extraction, zero-copy output, and a handoff that passes the subband engine's
  deductions to the triad engine.
- Claims, repo README (i7-12700, Alder Lake, no AVX-512; rustc 1.100.0 fat LTO
  `-C target-cpu=native`; tdoku with `clang++ 21.1.8 -O3 -march=native -flto`; no PGO;
  `taskset -c 0`; limit 1; original order; best-of-N in memory). Time per puzzle,
  hydro auto / hydro triad / fastdoku auto / tdoku:
  - kaggle 427.7 ns / 693.7 / 456.3 / 769.0
  - serg 1.110 us / 1.248 / 1.141 / 1.325
  - unbiased 1.237 us / 1.746 / 1.262 / 1.942
  - 17_clue 1.301 us / 1.906 / 1.338 / 2.130
  - magictour 4.356 us / 4.034 / 4.574 / 4.092
  - hardest_1905 15.241 us / 14.896 / 15.935 / 15.210
  - 1905_11+ 18.049 us / 17.696 / 18.787 / 18.178
  - 1106 27.126 us / 26.647 / 28.164 / 29.169
  - 16 threads: kaggle 23.06M puzzles/s, unbiased 8.44M, 17_clue 7.32M, hardest_1905
    458.9K, 1905_11+ 487.9K.
- Claims, preprint (V8, the generation before the repo's V9, inside tdoku's
  `run_benchmark` on the same i7-12700): limit 1, +2.4% to +10.8% over clang tdoku on 5
  of 5 suites (53,340 puzzles/s on hardest_11+); limit 2, +0.7% to +10.6% (28,311 versus
  27,853 puzzles/s on hardest_11+); +9.9% to +13.6% over gcc-built tdoku.
- Build and run: `cargo build --release`, then
  `target/release/hydrosudoku bench <file> --rounds N --engine auto|subband|triad|baseline`.
  Library entry points used by my driver: `subband::run_into(...)` then
  `triad::run_into_with_masks(...)`.
- Credibility: the easy-set advantage over tdoku is real on my machine (Table 2: kaggle
  1.69x to 1.80x, unbiased and 17-clue 1.33x to 1.51x, gen_puzzles 1.34x to 1.35x, serg
  1.07x to 1.15x). The advantage over
  fastdoku is 2% to 7% by its own numbers and 0% to 8% in mine on easy sets, and on the
  permuted hard sets fastdoku was ahead in three of six cells; that is noise. Against
  upstream tdoku on the hard sets my runs give between 10% faster (1106, limit 1,
  original) and 16% slower (magictour, limit 2, permuted), and against tdoku + PR #14
  hydrosudoku is 1.1x to 1.5x slower on all of them. On the four hard sets its own `auto` figures are within 8% of tdoku in
  either direction (magictour 6% slower, 1106 7.5% faster), and the preprint's limit-2 margin on hardest_11+ is 1.6%. The i7-12700
  has no AVX-512, so tdoku ran its AVX2 path. The project is three days old.
- To verify: limit 2 and permuted runs on all nine datasets; a machine with AVX-512
  (tdoku gains, hydrosudoku does not); a comparison against tdoku + PR #14 on the hard
  sets; multi-solution (serg) and invalid (gen_puzzles) inputs at limit 2.

### c.2 fastdoku

- Author: rocketbombs. https://github.com/rocketbombs/fastdoku, 15 commits 2026-08-26 to
  2026-08-28, 3 stars, head `93250e4`.
- Licence: BSD-2-Clause. `triad.rs` is a port of tdoku; `jcz.rs` is written from the
  JCZSolve description.
- Language: Rust, no dependencies; AVX2 and NEON triad engine; scalar JCZ engine.
- Technique: hybrid dispatch. A scalar JCZSolve-family engine propagates to a fixpoint;
  if the number of unsolved cells at the first guess exceeds a threshold, or a guess
  budget is exhausted, the puzzle is re-solved by the triad engine. Hot/cold function
  splitting; PGO in the published build.
- Claim (README): fastest on all eight tdoku corpora on x86-64, 1.06x to 1.63x over the
  faster of tdoku and rust_sudoku. Ryzen 7 5700X, Windows 11, rustc 1.98, clang 22, single
  thread, best-of-N, limit 1, original file order. Time per puzzle, fastdoku / tdoku /
  tdoku+fastpath / rust_sudoku:
  - kaggle 512 ns / 1100 / 989 / 834
  - serg 1.231 us / 1.876 / 1.622 / 1.458
  - unbiased 1.356 us / 2.811 / 2.532 / 1.575
  - 17_clue 1.405 us / 3.056 / 2.736 / 1.670
  - magictour 4.781 us / 5.796 / 5.257 / 5.350
  - hardest_1905 16.90 us / 21.24 / 19.53 / 21.38
  - 1905_11+ 19.79 us / 25.71 / 23.35 / 25.86
  - 1106 29.80 us / 40.88 / 37.61 / 31.64
  - 16 threads: kaggle 21.43M puzzles/s, unbiased 9.05M, 17_clue 8.05M, 1905_11+ 595K.
  - ARM: 0.92x to 1.30x versus rust_sudoku.
- Build and run: `cargo build --release`;
  `fastdoku bench <file> [--rounds N] [--threads N] [--limit N] [--engine auto|jcz|triad|baseline]`
  (`--limit` is a puzzle count, not a solution limit). Reference tdoku via
  `TDOKU_DIR=<path> bench/build_tdoku.sh`.
- Credibility: reproduced on easy sets, not on hard sets (Tables 2 and 3). At limit 2
  on 1905_11+ it took 40.4 us against tdoku's 37.4 us and PR #14's 27.5 us. Weaknesses of the
  published protocol: limit 1 only, although the library has `count_solutions(limit)`;
  no permutation; PGO for fastdoku only; Windows, where hydrosudoku's author reports that
  tdoku pays an ABI penalty for callee-saved XMM registers; a Zen 3 CPU, so no AVX-512
  for tdoku.
- To verify: limit 2; permuted; AVX-512 and AVX2-only tdoku builds; Linux.

### c.3 tdoku PR #14, "smallest estimated search volume" branching

- Author: TonyCongqianWang; the commit is co-authored by an AI coding assistant.
  https://github.com/t-dillon/tdoku/pull/14, opened 2026-11-28, open, unreviewed, one
  commit `e1098a5` on branch `branch-volume` of https://github.com/TonyCongqianWang/tdoku
  (that fork's `master` equals upstream).
- Licence: BSD-2-Clause (fork of tdoku).
- Technique: replaces tdoku's branching choice in AVX2 builds. For each candidate
  split {c} versus C\{c} it estimates the remaining search volume of both sides and picks
  the minimum, scored in 8-bit log arithmetic in AVX2 registers, with GFNI used when
  present. Digit counting uses a carry-save adder. The original heuristic stays available
  as solver configuration `1 << 8`.
- Claims (i5-1245U P-core, `run_benchmark`, limit 1 throughput ratios new/old): kaggle
  and unbiased about 1.0x, 17-clue 1.06x, magictour 1.19x, hardest_1905 1.63x, 1905_11+
  1.45x, 1106 1.46x, pencilmark sets 3.33x and 2.33x. Guesses per puzzle at limit 2:
  hardest_1905 52.3 to 26.1, 1905_11+ 60.8 to 34.3, 1106 106.8 to 56.6, magictour 8.2 to
  4.7, 17-clue 0.54 to 0.35, unbiased 1.06 to 0.86. Cost of one branching decision: about
  400 cycles with GFNI and 551 with AVX2 only, versus 72 for the original.
- Build and run: `git fetch https://github.com/TonyCongqianWang/tdoku branch-volume`,
  then tdoku's normal build, or compile `src/solver_dpll_triad_simd.cc` and `src/util.cc`
  directly as I did.
- Credibility: reproduced in direction and roughly in size (Table 2). Speed-up over
  upstream in my runs, limit 1 / limit 2: magictour 1.21x / 1.24x (permuted 1.17x /
  1.26x); 1905_11+ 1.13x / 1.36x (permuted 1.35x / 1.44x); 1106 1.45x / 1.44x (permuted
  1.50x / 1.48x). Guesses per puzzle at limit 2: 1106 110.44 to 54.55, 1905_11+ 61.67 to
  34.06, magictour 8.94 to 5.05, 17-clue 0.57 to 0.35. kaggle and 17-clue unchanged
  within noise. Not in the PR's description: on serg_benchmark (10,000 multi-solution
  puzzles) the PR build needed 33% to 35% more time per puzzle than upstream in both
  modes and both orders (1904 versus 1419 ns at limit 1), although guesses fell from 6.40 to 5.87,
  and on gen_puzzles (mostly invalid puzzles) 41% more at limit 1 and 7% more at limit 2.
  Of the five, this is the claim that holds best, and it is the one hard-set result a
  new solver has to beat.
- To verify: full hardest_1905; the cause of the serg and gen_puzzles regressions; the non-GFNI cost on AMD Zen 2 and older; whether the PR build still
  uses tdoku's AVX-512 code elsewhere (my build used `-march=native` for both).

### c.4 Schoku

- Author: Martin Schulz. https://github.com/Mart1nSchulz/Schoku, repo since 2024-10-28,
  branch `speed` at `56a4bab` (v1.0.2, 2026-10-09), `master` at `d367359` (2026-11-08).
- Licence: GPL-3.0. Nothing may be ported from it into permissively licensed code.
- Language: C++ with GCC vector extensions, g++ only, requires AVX2 and BMI2.
- Technique: descends from Mirage's code-golf solver. Cell-major candidate bitmasks with
  SIMD naked/hidden single detection, triad/locked-candidate eliminations, naked sets,
  BUG+1 detection, optional per-digit single search (`OPT_DGT`), guessing on bi-value
  cells with a "balanced" choice, OpenMP over puzzles. It tunes itself on the first 600
  puzzles of a file, so it carries state between puzzles.
- Claims, `benchmark.md` dated 09-10-2026 (Ryzen 7 4700U, Windows 11, Cygwin gcc 11.4,
  tdoku harness, puzzles/s, Schoku versus tdoku):
  - limit 2: kaggle 1,740,910 vs 765,052; unbiased 346,841 vs 267,935; 17_clue 389,201
    vs 246,468; hardest_1905 22,891 vs 19,267; serg 344,361 vs 318,625; gen_puzzles
    2,797,810 vs 2,801,407.
  - limit 1: kaggle 1,702,702 vs 720,875; unbiased 379,617 vs 289,055; 17_clue 410,374
    vs 252,933; hardest_1905 40,924 vs 35,744; serg 389,759 vs 335,385; gen_puzzles
    2,858,285 vs 2,870,701.
  - Code-golf answer (edited 2025-09-19): 49,151 17-clue puzzles in 0.021 s
    multi-threaded and 0.113 s single-threaded; 2,673,793 puzzles/s on 8 threads; the
    author calls it "the fastest Sudoku solver - period" with qualifications.
- Build and run: `make` with g++ (fails on g++ 13.3 for a missing `<cerrno>` include; I
  did not patch it). The tdoku-harness library builds with `-DLIB_ONLY` and exports
  `OtherSolverSchoku`.
- Credibility: tdoku was built with gcc, which costs tdoku about 8% to 12%; magictour,
  1905_11+ and 1106 are missing from the tables. On my machine, against clang-built
  AVX-512 tdoku (Table 2): kaggle 492 ns versus 820 ns (Schoku 1.67x faster, level with
  fastdoku); 17-clue level; magictour 8.27 us versus 4.84 us; 1905_11+ 32.5 us versus
  20.1 us; 1106 42.7 us versus 32.4 us (61.0 us when permuted); serg 2046 ns versus
  1419 ns; unbiased 2640 ns versus 2156 ns. The kaggle claim holds; the unbiased, 17-clue
  and hardest claims do not hold here. The
  self-tuning means results depend on puzzle order and on whether warm-up ran on the
  same file; my driver ran one untimed pass first, so Schoku was tuned on each file.
- To verify: all nine datasets; kaggle in particular (claimed 2.28x); its OpenMP mode
  against a multi-threaded tdoku or fastdoku on an equal number of threads.

### c.5 autoresearch-sudoku (RKCR7)

- Author: Ritik (Rkcr7). https://github.com/Rkcr7/autoresearch-sudoku, 2026-03-21, 7
  commits, 6 stars, head `6572d08`. Produced by an AI coding agent in an automated
  optimisation loop.
- Licence: MIT. Language: Rust, one file of about 709 lines.
- Technique: JCZSolve-style state of 27 u32 subband masks, lookup-table locked-candidate
  propagation with change detection, bi-value-cell-first guessing.
- Claim (Ryzen 9 8940HX, Windows 11, best of 5; us per puzzle, RKCR7 / tdoku /
  rust_sudoku): kaggle 0.81 / 0.80 / 1.11; 17-clue 1.60 / 2.30 / 1.85; magictour 5.14 /
  6.70 / 8.11; 1905_11+ 24.92 / 37.10 / 45.34; 1106 30.35 / 58.70 / 82.26; gen_puzzles
  0.32 / 0.20 / 0.59. Headline: "beats tdoku by 49%" on 1905_11+.
- Build and run: `cargo build --release`; `target/release/bench < puzzles.txt`.
- Credibility: low. RKCR7 was timed by its own harness at limit 1, unpermuted, in one
  pass. tdoku was built with MSYS2 gcc and timed by `run_benchmark` with defaults, i.e.
  limit 2 and permuted. The API is `solve(&mut grid) -> bool`; it cannot count solutions
  or prove uniqueness. On my machine at limit 1 (Table 2; its timing includes parsing and
  is a single pass) it took 2.30 to 2.55 us on 17-clue against tdoku's 2.27 to 2.40 us,
  37.7 us on 1905_11+ against 20.1 us, 43.0 us on 1106 against 32.4 us (73.4 us when
  permuted), and 1.36 us on kaggle against 0.82 us.
- To verify: nothing further until it supports limit 2.

### c.6 Infandoku

- Author: alphonseinfantine. https://github.com/alphonseinfantine/Infandoku, announced
  in tdoku issue #11 (2026-05-08, "2.2× speedup on 17-clue"), head `a419464`
  (2026-08-10). MIT. One C++ AVX2 source file (`Infandoku-v36`).
- Claim: the issue title. The repo README ranks the solver fourth or fifth at about
  5.6 us per 17-clue puzzle (an estimate; 16.75 us measured in a shared container)
  against tdoku at about 2.0 us. Its CSV compares per-puzzle timings (mean 19.7 us versus
  23.4 us labelled tdoku; 89.8% of puzzles faster), which measures timer overhead.
- Credibility: by its own README it is slower than tdoku. The "tdoku" time its program
  prints is not measured: the source computes it as Infandoku's own time divided by a
  fixed ratio (6.0 for puzzles of 17 clues or fewer, 4.5 up to 22 clues, 3.0 otherwise).
  Not a threat.
- Built here with `g++ -O3 -march=native -mavx2 -std=c++17`. Its file mode printed
  nothing in my one attempt on the 17-clue file; I did not investigate, so there is no
  timing.

### c.7 sudokumaci and tdoku issue #12

- Author: Mustafa Dokumacı. https://github.com/mstdokumaci/sudokumaci, repo since
  2022-02-27, Zig version head `b4c0663` (2026-08-15). Licence: none stated.
- Technique: u128 per-digit bitboards; search over the 162 valid placements of a digit
  within a band, with precomputed compatibility tables.
- Claim: about 150,000 puzzles/s single-threaded and about 1.3M on 16 logical CPUs on the
  49,151-puzzle 17-clue file (i9-9880H). Code-golf entries: C 0.045 s multi-threaded
  (i7-9750H), Zig 0.070 s, Rust about 0.150 s. No claim against tdoku. Single-threaded it
  is 2x to 3x slower than tdoku.
- Relevance: the author filed tdoku issue #12 (2026-08-12): tdoku `af42618` is reported
  to return invalid grids for some 17-clue puzzles on Linux (GitHub Actions, Xeon 8370C;
  gcc 13.3 and 9.4, clang 18.1.3; haswell and SSE2 builds; `run_benchmark -s tdoku -r 0
  -n 1 -v 1 -c 1 -w 1 -t 2`), with the failing puzzle varying between runs. I did not
  reproduce it: all 49,158 17-clue solutions from my tdoku build have the same checksum
  as fastdoku's and hydrosudoku's. It is open and unanswered. It matters because we use
  tdoku as the correctness oracle.
- Not built here (no Zig toolchain).

### c.8 Other native items

- **tdoku PR #13** (semajyllek, 2026-09-29, draft): NEON port. Apple M4 Max, limit 2:
  kaggle 1,121,762 puzzles/s, 17_clue 336,912, magictour 122,914, 1905_11+ 21,120, 1106
  13,446. No claim of beating x86. **ImSuperlative/tdoku** (2026-10-11): another NEON
  port, no numbers.
- **Other tdoku forks** (brki, shkamiya, game-aura-studio, hammerlink): build fixes, an
  Android arm64 port, a hook for a private Rust solver. No performance claims.
- **ZSolver** (zhouyundong, Enjoy Sudoku forum, 2026-04-07): write-up and code for the
  JCZSolve successor (27-integer band state, full loop unrolling). champagne's tests
  2026-04-24 to 2026-04-29 on a Ryzen 7 7500G: 5.02 us per puzzle versus 5.20 us for the
  older DLL on a 32,601-puzzle file, "3-5% potential improvement". No licence stated.
- **gz_sudoku** (shines77, MIT): JCZSolve derivative; claims 3% to 5% over rust-sudoku;
  says tdoku is fastest overall.
- **Rust crates**: `sudoku` 0.8.0 (Emerentius, 2023-12-04, AGPL-3.0; this is tdoku's
  `rust_sudoku`); `zero-alloc-sudoku` 1.0.0 (2026-04-08, MIT OR Apache-2.0; 350 to 600 ns
  on three named puzzles on an M2; no comparison); `rustoku-lib` 0.16.0 (MIT; "solves in
  microseconds"; no numbers); `sodo` (MIT/Apache-2.0; no numbers).
- **FastSudoku** (theargcoder, GPL-3.0, C++, README dated 2025-04-07): "under 9
  microseconds" for most boards and 1.7 to 1.9 ms for its three hardest, on 12 boards;
  no comparison. `msolve` 0.2.4 (mkb2091, 2020-06-27): "A WIP sudoku solving library", no
  numbers. Neither is a threat.
- **Code golf, "The Fastest Sudoku Solver"** (codegolf.stackexchange.com question
  190727): official tdoku entry 0.201 s for the 49,151-puzzle 17-clue file including
  start-up and I/O; Schoku and Mustafa's entries as above, unofficial and measured on the
  authors' machines. tdoku's author notes there that rust_sudoku is 5% to 25% faster than
  tdoku on 17-clue.

### c.9 Web detail

- **sudoku_web** (Emerentius): https://emerentius.github.io/sudoku_web/, source
  https://github.com/Emerentius/sudoku_web, two commits 2018-07-26 and 2018-07-27.
  Hacker News submission 2024-03-03, "Possibly the fastest online Sudoku solver", 3
  points. Rust `sudoku` crate (JCZSolve port) on wasm32, no SIMD. AGPL-3.0, so it cannot
  be ported from; it can be benchmarked against. It solves pasted puzzle lists in the
  page, which makes a like-for-like browser comparison straightforward.
- **jamesacres/tdoku**: head `475bbfb` (2024-07-15), PR #9 on tdoku (2024-07-14).
  Emscripten build with `-msimd128 -msse2`, so wasm SIMD is reached through tdoku's SSE2
  code path, the slowest of tdoku's three. Ships a prebuilt 64 KB `example/solve.wasm`.
  No timings. I had no emscripten toolchain, so it was not measured.
- **sudoku-dlx README benchmark** (TimBeyer/sudoku-dlx, MIT; generated 2026-07-18; Node
  v24.18.0; AMD EPYC 4 vCPU; `representative-64` set; string in, first solution out),
  puzzles/s: SudokuBlitz 49,236.67; sudoku-dlx 42,064.66; @reetesh/sudoku-engine
  25,997.77; @algorithm.ts/sudoku 21,516.9; fast-sudoku-solver 7,807.72; @pyroth/sodo
  (wasm) 1,225.98.
- **npm**: no package named `tdoku`. `sudoku-wasm-engine` (about 40 downloads a month),
  `@edracoon/sudoku-solver-wasm` and `rustoku-wasm` publish no numbers.
- **Other web solvers with "fast" in the pitch and no numbers**: "The Fastest Sudoku
  Solver" (Jack Le Hamster, https://jacklehamster.itch.io/sudoku-solver; wasm and
  workers; "solves entire Sudoku puzzles every few milliseconds"; no licence or source
  stated); WASudoku (h3nc4, https://github.com/h3nc4/WASudoku, Rust to wasm,
  AGPL-3.0-or-later, 2026, no speed claim); Scott Logic blog "WebAssembly Sudoku solver"
  (2020-01-03) and Eli Bendersky "Sudoku, Go and WebAssembly" (2022), both tutorials.
- **Open browser benchmarks of native-class solvers**: none found.

### c.10 GPU and batch solvers

| Project | Licence | Claim | Hardware | Dataset | Complete? |
|---|---|---|---|---|---|
| Evaan2001/GPU-Sudoku-Solver | MIT | 1,750,000 boards/s; 100,000 boards in 0.057 s | Quadro K1200 | 100,000 easy boards | No: propagation only, 99,959 of 100,000 solved |
| SergioMEV/sudoku_solver | none stated | about 2.7M boards/s | course lab GPU | easy boards | class project |
| Grinnell CSC213 GPU lab reference | — | about 2,000,000 boards/s (2023), 240,000 (2019) | lab GPU | easy boards | propagation only |
| nurdymuny/sudoky-energy | not checked | 260,042 puzzles/s, batch 65,536 | RTX 5070 Laptop | not stated | not stated |

No GPU result on 17-clue or the hard sets, and none from a complete solver with
uniqueness checking. CPU multi-thread claims are roughly 10x higher on kaggle.

### c.11 Papers

- arXiv 2610.37411 (Aled Williams, 2026-10-27): integer-programming and CP-SAT view of
  puzzle difficulty. No throughput claim.
- arXiv 2608.25536 (Syn2Logic, neuromorphic solving): cites tdoku as the fastest
  conventional solver.
- arXiv 2501.08569 (SAT/SMT encodings) and 1201.0749 (2012; the 16-clue search, about
  50,000 checks/s): no competing claim.
- Neural Sudoku solvers publish accuracy, not competitive throughput.
- The Zenodo preprint in c.1 is the only document styled as a paper that claims to beat
  tdoku.

---

## (d) Published tdoku numbers

Source: `third_party/tdoku/benchmarks/results_*/best_results.txt` and
`best_compilers.txt` at `af426180`; tables last updated 2021-06-01. Protocol (from
`benchmarks/bench.sh` and `src/run_benchmark.cc`): `run_benchmark -t15 -w5 -n250000 -e1
-v0`. That means: a test set of 250,000 puzzles built from each file by sampling and
replication, each puzzle randomly permuted, fixed seed 1; limit 2 (uniqueness mode) in
the timed phase; single thread; a 5 s warm-up (run at limit 1) and then whole passes
over the test set until 15 s have elapsed; validation switched off (`-v0`; when on, it
runs during warm-up only); each solution written to one reused 81-byte buffer that is
not read. bench.sh recommends `isolcpus`, `nohz_full`, `taskset` and disabling ASLR.
Each cell is the best of that solver's results across compiler configurations (clang 8
to 11 and gcc 7 to 10, the set varying by platform, each with and without PGO, `-O3
-march=native`). Of tdoku's 54 best cells, 42 are clang-8 `-O3 -march=native` (22 of
them with PGO), 8 are clang-8 `-O3` AVX (all on the Threadripper), and 4 are clang-9 or
clang-11. fsss2's best is usually gcc with PGO; jczsolve's clang-9 or clang-11;
rust_sudoku's clang-10 or clang-11 for the harness around the Rust library.

Units: puzzles per second. Columns: 0 kaggle, 1 unbiased, 2 17_clue, 3
magictour_top1465, 4 forum_hardest_1905, 5 forum_hardest_1905_11+, 6 forum_hardest_1106,
7 serg_benchmark, 8 gen_puzzles.

**GCE c2-standard-4 (Cascade Lake)**

| Solver | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| fsss2 | 1,278,139 | 310,793 | 200,147 | 38,785 | 12,647 | 10,312 | 5,588 | 324,591 | 2,332,406 |
| jczsolve | 529,565 | 253,263 | 259,445 | 67,997 | 14,075 | 10,871 | 5,678 | 264,057 | 1,548,317 |
| sk_bforce2 | 1,089,261 | 307,633 | 338,024 | 76,459 | 15,911 | 12,553 | 6,356 | 306,078 | 1,758,456 |
| rust_sudoku | 741,522 | 333,398 | 327,855 | 72,791 | 14,936 | 11,657 | 6,251 | 339,639 | 1,289,718 |
| tdoku | 1,023,387 | 358,377 | 330,353 | 124,170 | 26,179 | 21,747 | 13,907 | 457,070 | 3,249,326 |

**Oracle Optimized3 (Ice Lake Server)**

| Solver | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| fsss2 | 1,346,684 | 324,509 | 204,601 | 39,751 | 12,951 | 10,596 | 5,756 | 350,730 | 2,302,446 |
| jczsolve | 536,618 | 262,275 | 264,703 | 69,520 | 14,547 | 11,336 | 6,015 | 272,543 | 1,486,403 |
| sk_bforce2 | 1,125,224 | 311,874 | 338,866 | 76,592 | 15,979 | 12,668 | 6,456 | 326,425 | 1,785,172 |
| rust_sudoku | 798,412 | 360,865 | 359,272 | 78,569 | 16,167 | 12,615 | 6,798 | 371,803 | 1,348,786 |
| tdoku | 1,113,944 | 378,288 | 348,581 | 129,970 | 27,248 | 22,598 | 14,501 | 493,629 | 3,623,296 |

**Threadripper 2990WX (Zen+)** (tdoku's best here is clang-8 `-O3` with AVX, without AVX2)

| Solver | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| fsss2 | 1,346,330 | 319,036 | 201,857 | 38,414 | 12,463 | 10,201 | 5,476 | 339,638 | 2,482,920 |
| jczsolve | 615,166 | 287,698 | 285,418 | 71,886 | 14,854 | 11,552 | 6,056 | 293,108 | 1,777,605 |
| sk_bforce2 | 1,173,372 | 331,599 | 359,481 | 79,322 | 16,623 | 13,247 | 6,654 | 321,639 | 1,840,424 |
| rust_sudoku | 923,821 | 415,604 | 412,148 | 90,482 | 18,709 | 14,603 | 7,835 | 415,906 | 1,565,352 |
| tdoku | 1,040,790 | 362,514 | 332,082 | 123,489 | 25,767 | 21,447 | 13,663 | 439,829 | 3,132,011 |

**i5-8600K (Coffee Lake)**

| Solver | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| fsss2 | 1,443,478 | 350,188 | 227,636 | 44,012 | 14,261 | 11,727 | 6,331 | 367,228 | 2,671,222 |
| jczsolve | 592,709 | 287,630 | 292,655 | 76,622 | 15,946 | 12,353 | 6,462 | 307,596 | 1,780,799 |
| sk_bforce2 | 1,228,254 | 344,530 | 378,221 | 86,162 | 18,047 | 14,269 | 7,212 | 348,709 | 2,043,868 |
| rust_sudoku | 974,630 | 435,441 | 424,893 | 94,803 | 19,524 | 15,221 | 8,169 | 445,232 | 1,691,052 |
| tdoku | 1,161,534 | 399,707 | 375,098 | 135,276 | 28,231 | 23,433 | 14,978 | 488,745 | 3,597,405 |

**i7-1065G7 (Ice Lake client, AVX-512)**

| Solver | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| fsss2 | 1,447,745 | 354,739 | 220,109 | 42,437 | 13,884 | 11,365 | 6,158 | 379,308 | 2,535,363 |
| jczsolve | 572,642 | 279,942 | 281,424 | 74,472 | 15,616 | 12,163 | 6,404 | 295,112 | 1,594,773 |
| sk_bforce2 | 1,179,013 | 329,595 | 356,759 | 81,341 | 17,024 | 13,497 | 6,873 | 343,807 | 1,914,704 |
| rust_sudoku | 912,818 | 408,791 | 406,963 | 89,367 | 18,404 | 14,371 | 7,743 | 421,201 | 1,501,877 |
| tdoku | 1,186,500 | 407,353 | 374,668 | 140,435 | 29,462 | 24,461 | 15,689 | 524,731 | 3,771,834 |

**i7-4930K (Ivy Bridge, no AVX2)**

| Solver | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| fsss2 | 1,224,602 | 294,678 | 185,949 | 36,203 | 11,848 | 9,687 | 5,212 | 303,999 | 2,085,350 |
| jczsolve | 464,600 | 226,961 | 228,279 | 62,050 | 12,007 | 9,299 | 4,797 | 233,469 | 1,396,662 |
| sk_bforce2 | 933,009 | 272,646 | 294,617 | 69,953 | 13,795 | 10,947 | 5,459 | 270,306 | 1,566,388 |
| rust_sudoku | 695,232 | 320,100 | 314,697 | 72,579 | 14,050 | 10,973 | 5,830 | 306,296 | 1,229,979 |
| tdoku | 789,084 | 291,243 | 266,632 | 99,740 | 20,936 | 17,345 | 11,082 | 350,777 | 2,308,683 |

**tdoku top-level README (i7-1065G7, clang-11 `-O3 -march=native`, limit 2)**

| Dataset | tdoku | rust_sudoku | sk_bforce2 | jczsolve | fsss2 |
|---|---:|---:|---:|---:|---:|
| forum_hardest_1905_11+ | 24,001.7 (41.7 us; 64.98 guesses) | 14,353.8 | 13,454.2 | 12,162.5 | 11,272.3 |
| 17_clue | 364,354.6 (2.7 us; 78.7% no-guess; 0.61 guesses) | 400,162.5 | 355,984.3 | 281,424.2 | 274,000.0 (fsss2_locked) |

What tdoku's own tables show: fsss2 is fastest on kaggle on all six platforms; on
17-clue rust_sudoku or sk_bforce2 is ahead of tdoku on all six; on unbiased rust_sudoku
is ahead on three, level on one (i7-1065G7) and behind on the two Intel server
platforms. tdoku leads everywhere on magictour and the three forum_hardest sets, by
1.36x to 2.2x over the next solver, and on serg and gen_puzzles by 1.06x to 1.57x.
tdoku was therefore never "fastest on everything", and a new claim should not be phrased
as if it had been. The write-up (`docs/sudoku.md`) states its
tables were taken on the i5-8600K with clang++-8 `-O3 -march=native` (gcc-6 for fsss2)
and that "All benchmarks look for up to 2 solutions".

---

## (e) Methodology critiques and how our benchmark should pre-empt them

Sources: the Enjoy Sudoku thread "Tdoku: a speedy Sudoku solver"
(forum.enjoysudoku.com, topic t36197, 2019-06-15 to 2019-07-26, 35 replies; dobrichev,
champagne and Serg responding to the author), the thread "Benchmark data set" (t40109,
2022-06), tdoku's benchmark README, and the flaws found in the 2026 claims above.

| # | Critique (who, where) | What tdoku did | What we should do |
|---|---|---|---|
| 1 | First-solution timing "isn't OK. For practical purposes usually an answer 'no solutions' or 'single solution' or 'multiple solutions' is needed" (dobrichev, t36197). Early tdoku tables also ran fsss2 at limit 2 against others at limit 1. | Switched every solver to limit 2. | Report limit 1 and limit 2 for every solver and state the mode in every table. fastdoku, hydrosudoku's README, RKCR7 and PR #14 publish limit 1 only; that is the gap to exploit. Never compare across modes (RKCR7's error). |
| 2 | Benchmarks on valid puzzles alone "can be highly misleading"; real workloads (generation, enumeration) are mostly multi-solution or invalid (champagne, t36197). | Added serg_benchmark (multi-solution) and gen_puzzles (mostly invalid). | Include both sets, at limit 2, and report them. Add a pencilmark or multi-solution stress set if we claim generality. |
| 3 | Puzzle orientation matters: fsss2 and the JCZSolve family benefit from minlex or bottom-heavy ordering (dobrichev, t36197). | Random validity-preserving permutation by default (`-r 1`). | Report original order and permuted with a fixed, published seed. In Table 1 permutation cost the band-based hybrids 11% to 12% on 17-clue; tdoku's change (-1% to +6%) was inside the noise. |
| 4 | tdoku is compiler-sensitive: clang versus gcc about 1.12x, twice the gap of other solvers (Serg, t36197). | Best compiler configuration per solver per dataset. | Build tdoku with clang. Publish compiler versions and flags for every solver, and give each solver its best of clang and gcc. Schoku and RKCR7 compared against gcc-built tdoku. |
| 5 | Use `-march=native` (dobrichev). | Done; SSE2, AVX2 and AVX-512 paths. | Report at least two x86 configurations for tdoku: native with AVX-512 and AVX2-only. fastdoku's and hydrosudoku's published wins are on CPUs without AVX-512; Table 3 suggests the hard-set result flips with it. |
| 6 | A compiler could optimise away an unvalidated solve (dobrichev). | Optional validation during warm-up only, and bench.sh switches it off (`-v0`); solutions go to one reused buffer that is never read. | Keep every solution, checksum the lot after the timed region, and publish the checksums. Agreement with tdoku on unique-solution sets is a cheap and convincing check. |
| 7 | Guess counts are "academic" (dobrichev). | Reports them anyway. | Report time as the headline and guesses as a diagnostic. PR #14 shows guess counts can halve while easy-set time is unchanged. |
| 8 | PGO applied to one side (fastdoku). | Reports with and without PGO per solver. | Either no PGO for anyone, or best-of per solver, disclosed. |
| 9 | I/O and start-up included in some protocols (code golf; t40109 notes I/O dominates at these speeds). | In-memory, per-call timing. | In-memory headline. If an end-to-end file-to-file figure is published, label it separately. |
| 10 | Small datasets repeated in fixed order (magictour has 1,465 puzzles, 1106 has 375) let the branch predictor learn the sequence; best-of-N then understates real cost. | Permutes and samples 250,000 puzzles with replacement. | Use tdoku's sampling for small sets, or reshuffle between passes, and report a spread (median and min), not only the minimum. My Tables 1 to 4, fastdoku's and hydrosudoku's harnesses all repeat the file in fixed order and so share this weakness. |
| 11 | Stateful solvers (Schoku self-tunes on the first 600 puzzles). | Not addressed. | State whether the solver carries state between puzzles; ours should not, or should be reported both ways. |
| 12 | Single machine. tdoku's ranking against rust_sudoku flips between Zen+ and Ice Lake. | Six platforms. | At least: Intel with AVX-512, AMD Zen 3 or later, Apple or other ARM64 (NEON). State which claim holds on which. |
| 13 | Noise. On this shared VM identical binaries differ by up to 7%. hydrosudoku's hard-set margins (1% to 3%) and its 2% to 7% lead over fastdoku are of that size. | bench.sh recommends `isolcpus`, `nohz_full`, `taskset`, disabling ASLR. | Pin, isolate, repeat across sessions, publish variance, and do not claim wins smaller than the measured session-to-session spread. |
| 14 | Multi-threaded figures mixed with single-threaded ones (Schoku, code golf). | Single-threaded only. | Keep them in separate tables, with thread count and core topology. |
| 15 | Correctness of the reference itself (tdoku issue #12, 2026-08-12, unanswered). | — | Validate every solver's output independently (row/column/box check and agreement with clues), not only by agreement with tdoku. |
| 16 | Web: "Node is not a browser"; JIT tiering; wasm SIMD availability. | — | Measure in Chromium, Firefox and Safari, state versions, discard warm-up passes, report wasm with and without SIMD, and report the ratio to the same engine native on the same machine (Emerentius' "50% of native" is the only published ratio). |

---

## (f) Search log

All searches on 2026-12-05. "Nothing" means no result that claims to beat or match
tdoku, or no relevant result at all, as stated.

| Area | Where and what | Result |
|---|---|---|
| tdoku tracker | https://github.com/t-dillon/tdoku issues, pull requests, fork list (fetched as web pages; the GitHub API was not available to me) | PRs #9 (wasm), #13 (NEON), #14 (branching); issues #11 (Infandoku), #12 (invalid grids); forks TonyCongqianWang, jamesacres, ImSuperlative, brki, shkamiya, game-aura-studio, hammerlink, semajyllek |
| GitHub and web search | "faster than tdoku", "beats tdoku", "tdoku benchmark", "fastest sudoku solver" with 2024, 2025, 2026, "sudoku solver AVX-512", "sudoku solver SIMD rust", "tdoku NEON", "tdoku wasm" | fastdoku, hydrosudoku, autoresearch-sudoku, Schoku, Infandoku, sudokumaci, gz_sudoku |
| Zenodo / Scholar / arXiv | "sudoku solver" with tdoku, SIMD, "state of the art", 2020 onwards | Zenodo 10.5281/zenodo.24756696; arXiv 2610.37411, 2608.25536, 2501.08569, 1201.0749. Nothing else claims throughput against tdoku |
| Enjoy Sudoku forum | Software section (f18), 250 topic titles scanned; threads t36197, t30470, t40109, t47599 read (fetched with curl; the page fetcher got HTTP 503) | Methodology critiques (section e); ZSolver 2026-04; no thread since 2020 claims to beat tdoku |
| Code golf | codegolf.stackexchange.com question 190727, read through a mirror (hunaphu.github.io/g/q/190727.html) because the site could not be fetched directly | tdoku 0.201 s official; Schoku and Mustafa unofficial |
| Hacker News | Algolia search: tdoku; "fastest sudoku solver"; "sudoku wasm" | tdoku comments from 2019 only; "A fast sudoku solver explained" 2019-10-08 (3 points); sudoku_web 2024-03-03 (3 points). Nothing after 2019 about beating tdoku |
| Reddit | "tdoku", "fastest sudoku solver" restricted to r/rust, r/cpp, r/programming, r/sudoku | Nothing relevant returned |
| Rust crates | crates.io and lib.rs for "sudoku": sudoku, zero-alloc-sudoku, rustoku-lib, sodo | No crate claims to beat tdoku |
| npm | registry.npmjs.org search API: "tdoku", "sudoku solver", "sudoku wasm", "fastest sudoku" (npmjs.com pages returned HTTP 403) | No package named tdoku; packages in c.9 |
| Browser benchmarks | "sudoku solver benchmark browser", "wasm sudoku benchmark", "fastest javascript sudoku solver", "sudoku solver WebAssembly SIMD benchmark puzzles per second tdoku browser 2026" | sudoku-dlx README benchmark; sudoku_web; kudoku.js; jacklehamster itch.io page; WASudoku; two tutorials. No open browser benchmark of native-class solvers, and no wasm SIMD result for tdoku |
| GPU | "GPU sudoku solver puzzles per second", "CUDA sudoku batch", "sudoku solver million boards per second" | Four projects in c.10. Nothing on hard sets, nothing complete |
| tdoku's own documents | `README.md`, `benchmarks/README.md`, `benchmarks/results_*`, `benchmarks/bench.sh`, `src/run_benchmark.cc`, `docs/sudoku.md`, `other/README.md` in the pinned checkout | Section d |
| Licences | LICENSE files and source headers of each cloned repo; tdoku `other/` directory | Table below |

### Licences (we may port only from the permissive rows)

| Code | Licence | May port? |
|---|---|---|
| tdoku, tdoku PR #13, tdoku PR #14, jamesacres/tdoku | BSD-2-Clause | Yes |
| fastdoku | BSD-2-Clause | Yes |
| hydrosudoku | BSD-2-Clause (Zenodo artifacts MIT, preprint CC-BY-4.0) | Yes |
| autoresearch-sudoku (RKCR7) | MIT | Yes |
| Infandoku | MIT | Yes |
| gz_sudoku | MIT | Yes |
| JSolve | BSD-3-Clause | Yes |
| kudoku / kudoku.js | MIT | Yes |
| fast_solv_9r2 | BSD-style notice | Yes, with notice |
| sudoku-dlx | MIT | Yes |
| zero-alloc-sudoku, sodo | MIT OR Apache-2.0 | Yes |
| Evaan2001/GPU-Sudoku-Solver | MIT | Yes |
| Schoku | GPL-3.0 | No |
| rust_sudoku (Emerentius `sudoku` crate), sudoku_web | AGPL-3.0 | No |
| SK_BFORCE2 | GPL-3.0 (repo LICENSE; a header carries an older BSD-style notice — treat as GPL-3.0) | No |
| zerodoku, gss | GPL-3.0 | No |
| bb_sudoku | custom non-commercial notice | No |
| JCZSolve | none stated ("The copyright is not specified") | No |
| fsss2 | none stated | No |
| ZSolver (forum post) | none stated | No |
| sudokumaci | none stated | No |

fastdoku's and hydrosudoku's subband engines are written from the JCZSolve description
under BSD-2-Clause, so the band technique is available to us through them without
touching JCZSolve's unlicensed source.

### Not done

- No timing of sk_bforce2, fsss2, jczsolve or rust_sudoku by me; the published tables in
  section d are the only source here.
- No emscripten or Zig toolchain: jamesacres' wasm build and sudokumaci were not built.
- No browser measurement; the wasm probe ran in Node only.
- tdoku issue #12 was not reproduced with the reporter's exact command.
- No ARM measurement.
