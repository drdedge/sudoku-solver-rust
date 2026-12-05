# CLAIM audit: evidence section (red team, 2026-12-05, HEAD c7ab8a5)

"Fastest in the world" and "fastest on the web" are not supportable as worded. A bounded native statement (fastest or tied on 8 of 9 datasets at limit 1 and 6 of 9 at limit 2 on AVX-512), the engine.js comparison and the npm comparison survive with stated limits.

Method: I recomputed every headline cell from the raw jsonl and browser JSON with my own scripts (in `/tmp/claude-0/s/643369357025/scratchpad/audit/`, no import of `report.py`). Ratios are apex ÷ rival, so below 1 means apex is faster. I ran no timing, did not take the lock, and changed no tracked file. The memory store was empty; nothing here comes from it.

## 1. Findings

### Blockers for the claims as worded

**F1. BLOCKER. apex is not the fastest on every dataset natively.**
- serg_benchmark: behind fastdoku at 1.08 (limit 1) and 1.10 (limit 2) on the tuned build (RESULTS.md:59, :75), in all three files (original, permuted, full).
- On serg, apex is also behind upstream tdoku (1.441 vs 1.403 µs) and its own tdoku_port (1.409).
- Limit 2 hard sets: magictour 1.06 (RESULTS.md:71; 1.08 in full, :173); forum_hardest_1905 1.04 (:72).
- AVX2 build: behind on serg 1.25 / 1.30, gen_puzzles 1.06 / 1.10, unbiased limit 2 1.11, magictour limit 2 1.05 (RESULTS.md:127-128, :137, :139, :143-144).

**F2. BLOCKER. The browser tables contradict "fastest on the web".**
- magictour_top1465: apex wasm is slower than the project's own tdoku_port wasm in both browsers, both modes and both boundaries. Their time ÷ ours is 0.85-0.94 by best pass (RESULTS_PRELIM.md:171, :173, :204-208).
- magictour against Emscripten tdoku: level (0.93-1.07 by best pass).
- 17_clue per call against hydrosudoku/fastdoku wasm: not established. Chromium limit 1 is 1.02 / 1.08 with rounds 0.71-1.49; Firefox limit 1 is 0.87-0.89 by lowest round median and 1.05 by best pass.

**F3. BLOCKER. Browser coverage is too narrow for "on the web".**
- Only 5 of 9 datasets were measured. The four omitted (unbiased, forum_hardest_1905, serg, gen_puzzles) include the three where apex loses natively without AVX-512.
- No Safari/WebKit timings, no ARM, no mobile.
- Every wasm rival was built by us. hydrosudoku and fastdoku run only their scalar engines on wasm32, and tdoku PR #14 has no browser build at all.
- Emerentius `sudoku_web` and the jamesacres tdoku wasm were not measured.
- Samples are the first n puzzles, not stride samples. The whole browser is pinned to one core.

**F4. BLOCKER. One machine, never reproduced by anyone else.**
- A shared 4-vCPU KVM guest, one CPU model (Intel family 6 model 173).
- The "AVX2" numbers are x86-64-v3 builds run on that AVX-512 CPU, not on an AVX2-only CPU.
- apex has no aarch64 back end (`engine/build.rs`: x86-64 with AVX2, or wasm simd128, only).

### Major

**F5. MAJOR. The "by median" column in RESULTS.md section 1 is misleading.**
All 72 cells agree with my recomputation arithmetically (0 disagreements). But the generator divides by the median of the floor-leader, not by the fastest rival's median (`make_results_md.py`, `headline()`).

| RESULTS.md line | cell | printed | against best-median rival |
|---|---|---:|---:|
| :109 | permuted serg limit 2 | 0.88 | 1.05 (sign flips) |
| :54 | tuned 17_clue limit 1 | 0.56 | 0.71 |
| :93 | permuted serg limit 1 | 0.91 | 0.99 |
| :124 | portable 1905 limit 1 | 0.95 | 0.99 |
| :70 | tuned 17_clue limit 2 | 0.70 | 0.75 |
| :71 | tuned magictour limit 2 | 1.01 | 1.03 |
| :138 | portable 17_clue limit 2 | 0.95 | 0.97 |
| :143 | portable serg limit 2 | 1.45 | 1.47 |
| :144 | portable gen limit 2 | 1.05 | 1.08 |

**F6. MAJOR. The full-profile limit 1 cell for forum_hardest_1106 is an artefact.**
- RESULTS.md:160 prints 0.77. The rival floor there is 26.64 µs, against 21.33-22.12 in the three quick rounds on the same 375 puzzles. The honest ratio is 0.97.
- "Ahead on 6" at RESULTS.md:164 should read 5.
- Identical-code control in the same file: tdoku vs tdoku_cc_fs differ by 15.5%. One-round tables (full, rest) cannot carry a claim.

**F7. MAJOR. Noise: 30 of 72 cells change sign between rounds or statistics.**
- Per file and mode: tuned 6 / 3, permuted 6 / 5, portable 5 / 4, full 0 / 1 (limit 1 / limit 2).
- Single rounds swing far: tuned limit 1 1905_11+ is 0.94, 1.26, 0.95; serg limit 1 is 1.09, 0.93, 1.08.
- Sign depends on floor vs pooled median in eight cells. Seven are inside the tie band:

| file, cell | by floor | by median |
|---|---:|---:|
| tuned limit 2, 1106 | 0.962 | 1.008 |
| permuted limit 1, serg | 1.082 | 0.993 |
| permuted limit 2, 1905 | 1.000 | 0.975 |
| permuted limit 2, 1106 | 0.993 | 1.004 |
| portable limit 1, 17_clue | 0.989 | 1.042 |
| portable limit 1, magictour | 1.000 | 0.982 |
| portable limit 2, 1905_11+ | 0.990 | 1.031 |
| full limit 2, 1106 | 0.992 | 1.008 |

- Identical-code control (tdoku_pr14 vs tdoku_pr14_fs at limit 1): floors differ by up to 2.3% over three rounds; pooled medians by up to 32.6%.
- So the floor is the only usable statistic and ±4% is the right tie band. The limit 1 hard-set leads of 3-5% sit at that edge.

**F8. MAJOR. The floor is not biased toward apex.**
Win / tie / loss counts by statistic:

| build, mode | floor | median | 25th percentile | median of round floors |
|---|---|---|---|---|
| tuned, limit 1 | 5/3/1 | 6/2/1 | 7/1/1 | 7/1/1 |
| tuned, limit 2 | 4/2/3 | 4/3/2 | 4/4/1 | 4/4/1 |
| portable, limit 1 | 3/4/2 | 2/4/3 | 3/4/2 | 3/4/2 |
| portable, limit 2 | 1/4/4 | 1/3/5 | 1/4/4 | 2/3/4 |

The floor is the least favourable of these on the tuned build. Pass counts are equal (5) on the hard sets; apex has more passes only where its margin is 2.5x.

**F9. MAJOR. hydrosudoku and fastdoku are not run "the way their own benchmark binaries run them" (bench/README.md:58).**
- Their binaries time pre-parsed digit arrays (`fastdoku/src/main.rs:110-118`, `:230-236`). Our adapter adds ASCII-to-digit and digit-to-ASCII loops inside the timed region (`research/competitors/src/main.rs:17-30`, `:44`, `:64`, `:117`).
- fastdoku's author builds with PGO ("worth 1.5-4%", `build.ps1`); ours has none.
- The scout's driver on this machine gave the rivals better times:

| dataset | scout's driver | this harness |
|---|---|---|
| kaggle, hydrosudoku | 457 ns | 501-582 ns |
| gen_puzzles | 176-180 ns | 182-188 ns |
| serg | 1278 ns | 1322-1362 ns |

- Effect: the gen_puzzles lead of 8-10% may shrink to 3-7% (a tie), and the serg deficit grows to about 13%. No other verdict moves.

**F10. MAJOR. Everything timed is tuning data.**
- The rw120 threshold (D15), the stage-2 gate 50/6/16 (D14, the same constants as the rivals' `HYBRID_*`) and smaller-arm-first (D16) were all chosen on these nine files.
- D16 is worth 4.0-6.7% at limit 1 on the hard sets, which is the whole limit 1 lead over PR #14.
- There is no held-out timing set. The permuted run is not out of sample.

**F11. MAJOR. The field is narrower than "every solver we could build".**
- Schoku and RKCR7 were built and timed only by the scout (Schoku 492 ns on kaggle, 2291 ns on 17_clue) and are not in the validated harness, despite D3.
- Also absent: ZSolver, gz_sudoku, sudokumaci, `sudoku` 0.8, and any NEON or multi-threaded protocol.
- apex was never run inside tdoku's `run_benchmark`.
- The harness holds 11 builds of 8 rival solvers with three rounds or one, plus 16 slow ones (one round, n = 5,000, all at least 3x slower than apex).

**F12. MAJOR. Hard-set parity is structural.**
- Stage 3 is a port of tdoku plus the PR #14 volume rule.
- Limit 2 nodes per puzzle match the PR #14 port within 0.1% on 1905, 1905_11+ and 1106 (26.4027 vs 26.4047; 54.608 vs 54.555).
- magictour needs 13% more nodes (5.708 vs 5.047).
- Attribution is mandatory, and the hard-set speed is not a lead of our own.

**F13. MAJOR. Wasm correctness is thinner than native.**
- "0 not ok" covers the native builds: 154 runs, 7,734,954 solves per build, sample = all (recounted).
- wasm apex is validated only on props + mixed (my run of `node test.mjs`: 268,104 checks passed) and on the browser samples of up to 2,000 puzzles.
- The no-SIMD package contains no apex.

### Minor

**F14. MINOR. Provenance holds, but the generator's commit list is incomplete.**
- RESULTS.md names 6 commits; the rows carry 10 (1ad2e64, edc2b1d, 1549625 and c7ab8a5 are missing).
- My `git diff` over all 10, plus the 4 differential commits, against HEAD for the timed source paths is empty.
- The field binaries (15:21:42 and 15:21:50) are newer than the newest source file (14:53:45).
- 114 whole-file timed rows have guess counts identical to the differential rows.
- The published wasm sha (36b87460…, b6b3bf7e…) equals the committed `engine/npm` files.
- `dirty` is true in every row and proves nothing by itself.

**F15. MINOR. Smaller items.**
- BENCHMARK.md:56-57 prints "C/C++ solvers: not linked" (`ffi_build` is empty in every row), contradicting RESULTS.md:39-40.
- hydrosudoku is faster in the v3 build than the native one on kaggle (0.501 vs 0.582). Giving rivals their best build moves kaggle to 0.39 / 0.41 and serg to 1.09 / 1.11.
- sk_bforce2 returns a wrong count on gen_puzzles limit 2 (puzzle 615: 0, expected 2) and has no limit 1 mode.
- "Full" is at most 250,000 puzzles (12% of forum_hardest_1905).
- The wasm package was rebuilt mid-run; only the newest build is counted.
- engine.js and the npm packages were measured once.
- There is no LICENSE at the repository root, and CLAIM.md is linked but absent.
- `cargo test` (x86-64-v3, cores 0-2): 9 passed, 0 failed.

## 2. Verdicts

| | statement | verdict | deciding rows |
|---|---|---|---|
| a | "fastest Sudoku solver in the world" | **NOT SUPPORTED** | F1, F4, F11; RESULTS.md:59, :75, :127-128, :143-144 |
| b | "fastest Sudoku solver on the web, by an open benchmark" | **NOT SUPPORTED** | F2, F3; RESULTS_PRELIM.md:171, :173, :198, :204-208 |
| c | "fastest or tied on N of 9, each mode, AVX-512 and AVX2" | **SUPPORTED WITH STATED LIMITS** | AVX-512: 8 (limit 1), 6 (limit 2). AVX2 flags: 7 (limit 1), 5 (limit 2). Say "against the solvers in our harness", one VM, tie = ±4% |
| d | per-dataset statements | **SUPPORTED WITH STATED LIMITS** | table below |
| e | versus engine.js | **SUPPORTED WITH STATED LIMITS** | Browser, same page and puzzles: 4.4-12.3x by median (Chromium 4.6-10.8, Firefox 4.4-12.3); at least 3.0x pairing engine.js's best pass with apex's worst round. Native: 4.8-27x tuned and 4.4-22.6x AVX2 against `faithful`, a Rust port of engine.js, one round |
| f | versus npm packages in the browser | **SUPPORTED WITH STATED LIMITS** | 26 packages (registry search 2026-12-05). The fastest correct package's best pass is 8.1-23x apex's worst round median, and 13-16x on kaggle by lowest median. 2 packages wrong, up to 7 did not finish, 1-6 finished on the hard sets. engine.js itself beats all of them by 1.1-5.8x |

Limit 2 like-for-like (against rivals that also return the solution): ahead on kaggle 0.24, unbiased 0.63, 17_clue 0.52, gen 0.71; tied on 1905, 1905_11+, 1106 and serg (1.02-1.04); magictour 1.00-1.06.

**(d) apex ÷ fastest rival, by floor.** AVX-512 cells are original / permuted / full; AVX2 cells are limit 1 / limit 2.

| dataset | limit 1, AVX-512 | limit 2, AVX-512 | AVX2 | rival | statement allowed |
|---|---|---|---|---|---|
| kaggle | 0.38 / 0.38 / 0.39 | 0.41 / 0.39 / 0.41 | 0.50 / 0.53 | fastdoku, hydrosudoku | fastest, about 2-2.6x |
| unbiased | 0.78 / 0.80 / 0.81 | 0.85 / 0.85 / 0.84 | 1.04 / 1.11 | fastdoku, hydrosudoku | fastest on AVX-512 (15-22%); AVX2: tie / behind |
| 17_clue | 0.75 / 0.65 / 0.71 | 0.75 / 0.69 / 0.76 | 0.99 / 0.99 | fastdoku, hydrosudoku | fastest on AVX-512 (24-35%); AVX2: tie |
| magictour | 0.96 / 0.99 / 0.96 | 1.06 / 1.01 / 1.08 | 1.00 / 1.05 | tdoku + PR #14 | limit 1 tie; limit 2 up to 8% behind |
| forum_hardest_1905 | 0.97 / 0.96 / 0.98 | 1.04 / 1.00 / 1.01 | 0.97 / 1.00 | tdoku + PR #14 | tie |
| 1905_11+ | 0.95 / 0.95 / 0.97 | 1.01 / 1.01 / 1.01 | 0.95 / 0.99 | tdoku + PR #14 | tie (limit 1: 3-5% ahead) |
| 1106 | 0.97 / 0.93 / artefact | 0.96 / 0.99 / 0.99 | 0.92 / 1.00 | tdoku + PR #14 | tie; AVX2 limit 1: 8% ahead |
| serg | 1.08 / 1.08 / 1.06 | 1.10 / 1.15 / 1.10 | 1.25 / 1.30 | fastdoku, hydrosudoku | behind |
| gen_puzzles | 0.90 / 0.91 / 0.91 | 0.92 / 0.95 / 0.94 | 1.06 / 1.10 | hydrosudoku | 5-10% ahead on AVX-512 (fragile, F9); AVX2: behind |

**Browser, apex wasm against wasm builds we compiled** (their time ÷ ours, by lowest round median and best pass):

| dataset | vs Emscripten tdoku | vs hydrosudoku / fastdoku wasm | vs our tdoku_port wasm |
|---|---|---|---|
| kaggle | 1.4-3.5 | 1.3-1.9 | 1.75-2.67 |
| 17_clue, batch | 1.29-1.45 | 1.05-1.29 | 1.16-1.22 |
| 17_clue, per call | 0.99-1.36 | 0.87-1.24 | 0.98-1.20 |
| magictour | 0.77-1.12 | 0.80-1.28 | 0.68-0.94 |
| 1905_11+ | 1.16-1.34 | 1.32-1.57 | 1.04-1.11 |
| 1106 | 1.18-1.37 | 1.20-1.87 | 1.06-1.20 |

## 3. Wording that survives

**Marketing headline:**
"Our new Sudoku engine is 4 to 12 times faster than our previous one and faster than every Sudoku solver package on npm we tested, in an open benchmark you can re-run."

**Qualification:**
"Measured in desktop Chrome 158 and Firefox 161 on one x86-64 Linux machine on five public puzzle sets; Safari, phones and ARM devices have not been measured."

**Footnote:**
"Benchmark of 2026-12-05, repository commit c7ab8a5 (engine sources unchanged since 8143eb1); WebAssembly SIMD build sha256 36b87460…; one JavaScript call per puzzle (81-character string in, solution and count out); every answer checked. Puzzle sets from tdoku's benchmark: the first 2,000 puzzles of puzzles0_kaggle, puzzles2_17_clue and puzzles5_forum_hardest_1905_11+, all 1,465 of puzzles3_magictour_top1465 and all 375 of puzzles6_forum_hardest_1106; first-solution and uniqueness modes are measured separately and never compared. Machine: 4-vCPU KVM guest, Intel Xeon 2.3 GHz (family 6 model 173), browser pinned to one core. Previous engine (JavaScript): 4.4-12.3x slower by median time per puzzle. npm: 26 packages found by registry search on 2026-12-05; the fastest correct one was at least 8x slower; 2 returned wrong answers. Against WebAssembly builds we compiled ourselves of tdoku, hydrosudoku and fastdoku (their authors publish none) our engine is 1.3-3.5x faster on kaggle and 1.2-1.9x on the two hardest sets, level per call on 17-clue, and on magictour_top1465 level with tdoku and 6-18% slower than our own port of tdoku. Hard-puzzle search uses tdoku (T. Dillon) and tdoku pull request #14, BSD-2-Clause."

**Technical README (stricter):**
"apex at c7ab8a5; rustc 1.97.0, `RUSTFLAGS=-C target-cpu=native`, release, fat LTO, codegen-units=1, panic=abort; Intel Xeon family 6 model 173 (AVX-512), 4-vCPU KVM guest, one pinned core, single thread; 81-character string in, solution out; fastest pass of 3 rounds; 20,000-puzzle stride samples of tdoku's nine datasets (whole file for magictour, 1106, serg). Compared in the same harness with tdoku af42618, tdoku + PR #14 e1098a5, hydrosudoku 567ac27, fastdoku 93250e4, JCZSolve, fsss2, SK_BFORCE2 and `sudoku` 0.7 (C/C++: clang 18.1.3 `-O3 -march=native`). Differences under 4% are ties.

- First solution (limit 1). Fastest on four datasets: kaggle 0.196 µs (fastdoku 0.521), unbiased 1.133 (1.445), 17_clue 1.122 (1.492), gen_puzzles 0.164 (hydrosudoku 0.182). Level with tdoku + PR #14 on magictour (3.826 vs 3.981), 1905 (11.61 vs 11.93), 1905_11+ (14.44 vs 15.15) and 1106 (20.63 vs 21.33). 8% slower than fastdoku on serg (1.441 vs 1.332).
- Uniqueness (limit 2); apex returns the solution, the fastest rivals only count. Fastest on kaggle 0.195 (0.480), unbiased 1.444 (1.703), 17_clue 1.245 (1.661), gen_puzzles 0.168 (0.182). Level with tdoku + PR #14 on 1905 (21.43 vs 20.54), 1905_11+ (27.22 vs 26.98) and 1106 (39.04 vs 40.57). 6% slower on magictour (5.539 vs 5.242). 10% slower than fastdoku on serg (1.654 vs 1.505).
- AVX2 flags (`-C target-cpu=x86-64-v3`, same CPU). Fastest on kaggle (0.251 vs 0.501; 0.250 vs 0.473) and on 1106 at limit 1 (23.67 vs 25.84). Slower than hydrosudoku on serg (1.25x / 1.30x), gen_puzzles (1.06x / 1.10x) and unbiased at limit 2 (1.11x); 5% slower than tdoku + PR #14 on magictour at limit 2; level elsewhere."

**Caveats that must accompany either wording:**
1. One shared virtual machine, one CPU model, no independent reproduction; ±4% is a tie.
2. Single thread only.
3. Rivals were built by us (no PGO); hydrosudoku and fastdoku pay a string conversion their own benchmarks do not (F9).
4. All nine datasets were used to tune apex (F10).
5. Stage 3 is tdoku plus PR #14 (BSD-2 attribution).
6. Limit 1 and limit 2 are never compared; at limit 2 the fastest rivals return no grid.
7. Schoku and others are not in the harness (F11).
8. apex needs AVX2 or wasm SIMD; there are no ARM, Safari or mobile data.
9. Browser: five datasets, first-n samples, rivals' wasm builds are ours.
10. The full differential is native only (F13).

## 4. What would upgrade each statement

**Measurements, in order of value:**
1. **Idle bare-metal runs on named CPUs**: Intel with AVX-512, AMD Zen 4/5, and a real AVX2-only CPU with `-march=native`; at least 5 interleaved rounds; ideally run by a third party. Upgrades (c) and (d) and resolves the ties.
2. **Safari on Apple Silicon (macOS and iOS) and Chrome on Android**, all nine datasets, stride samples, at least 5 same-session rounds. Required for any "on the web" sentence.
3. **A rival-fair protocol**: pre-parsed input and PGO for hydrosudoku and fastdoku; Schoku and RKCR7 in the harness; apex inside tdoku's `run_benchmark` (`-t15 -w5`).
4. **Held-out datasets** never used for tuning.
5. **Whole files** (forum_hardest_1905 has 2.1M puzzles), at least 3 rounds.
6. **Full differential of both wasm builds** in Node.
7. **Fix the generator** (F5, F6, F14, F15); add a root LICENSE and a tagged public commit.
8. **For "world"**: a NEON back end and a multi-threaded protocol.

**Engineering to win where apex is behind or tied:**
- **serg** (needs at least 10% on AVX-512, 30% on AVX2). The front end plus injection is pure overhead on multi-solution puzzles: apex is no faster than tdoku_port and needs 9% more nodes than the PR #14 port. It needs a cheap guess step on the band-bitboard state, or a clue-count bypass. D14 showed the current stage 2 costs 21% more instructions when opened to these puzzles.
- **Limit 2 hard sets.** Node counts already equal PR #14's on three of four, so only per-node cost is left: a cheaper volume chooser (about 1,965 of roughly 6,100 instructions per node, D9), possibly 512-bit. On magictour, re-propagating the injected state (D13) would remove the 13% node surplus, which is about the size of the 6-8% deficit.
- **AVX2 build.** apex loses 28-36% going from native to v3 on the easy sets (kaggle 0.196 to 0.251, unbiased 1.133 to 1.502, 17_clue 1.122 to 1.529); hydrosudoku loses nothing. The 256-bit front end depends on AVX-512VL, BITALG and GFNI and needs hand-written AVX2 paths. It needs 10% on unbiased limit 2, 6-10% on gen_puzzles, and must be measured on an AVX2 CPU.
- **magictour in the browser** (needs about 15%). Gate the front end and stage 2 off for puzzles that all require search (only 4% finish without a guess), re-propagate on injection, and revisit the volume rule in wasm, where D7 found a decision costs about what it saves.
