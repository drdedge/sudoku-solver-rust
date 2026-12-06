# Red-team audit of the round 3 (`apex`) claims

Audited state: repository commit `3da7057` (2026-12-06). The audit was done by an independent
reviewer that had no part in the engine work or in writing the claim documents. It recomputed
every number of `CLAIM.md`, `STATUS.md`, `SUMMARY.md` and `bench/CODEGOLF.md` from the raw result
files with its own scripts. It changed no file, ran no timing and did not take the benchmark lock.

The text below is the reviewer's report as delivered. Two things were changed when it was stored
here: the scratch paths of its scripts now point to `research/red_team/round3/`, where the scripts
and their outputs are committed, and `s30_checklist.py` reads `CLAIM.md` from commit `3da7057`
(the documents were edited afterwards in response to the findings). What was done about each
finding is listed in `CLAIM.md`, section 8.

## 0. Result in short

- **585 typed values were compared with the raw data by my own script: 0 mismatches** (`s30_checklist.py`). One value sits on a rounding half-way point (tdoku_port gen_puzzles 0.21945, printed 0.219).
- Native verdicts recompute exactly: 42 / 12 / 0 (14/4, 15/3, 13/5) and full-size 15 / 3 / 0.
- Browser verdicts recompute exactly: 22 / 3 / 0 and 24 / 1 / 0.
- **No cell is "behind" under any of 14 alternative statistics.** The "ahead" count moves between 39 and 49 of 54.
- No non-ok `apex` row exists: 728 native `apex` rows, 260 `rust-wasm-apex-simd` browser rows and 88 differential runs are all `ok`.
- No solver in any raw file is faster than `apex` in any cell, so the three-round rule excludes none. The nearest one-round solver is 1.39 times slower.
- Engine sources are the same for all native rows. The five `env.commit` values (3be2cdc, 497c117, f2934a7, 6539d92, 2ac5702) differ from ae3abc9, over the nine source paths, only by comment lines in `engine/src/tdoku/template.rs` (4 insertions, 2 deletions, all `//!`).
- Rival checkouts are at the stated commits (tdoku af42618, PR #14 e1098a5, hydrosudoku 567ac27, fastdoku 93250e4, Sudoku Race aeb16ba).
- **Findings: 4 wrong numbers, 7 unsupported statements, 5 undisclosed choices, 5 wording, 6 notes (27).** None changes a verdict count.

## 1. Verdict on sentence A (`CLAIM.md` lines 42-46)

**I would not sign it as written. I would sign it with the three changes below.**

| words | evidence | holds? |
|---|---|---|
| "ahead of or level with" | 0 behind in 54 + 18 cells, and under every alternative statistic | yes |
| "every Sudoku solver we could build and validate" | gss (9 configurations) was built and passes tests but has 0 timing rows (`bench/results/tdoku_bench_summary.md` line 47). Schoku was built and hash-validated but timed only under the Code Golf protocol. Of 28 rival builds, 7 have three rounds in all conditions; 5 have one round (both flag sets, no transformed puzzles); 16 have one round, AVX-512 flags only, on samples of at most 5,000 puzzles | **no** |
| "all nine datasets ... both first solution and uniqueness proof" | 9 x 2 cells per condition, all present, all `ok` | yes (20,000-puzzle samples, not stated) |
| "single-threaded, one Intel Xeon (AVX-512) virtual machine" | `env`: family 6 model 173, hypervisor, core 3 in every row | yes |
| "built with AVX-512 and with AVX2 compiler flags" | `-C target-cpu=native` and `-C target-cpu=x86-64-v3`; no runtime dispatch in `engine/src` | yes |
| "42 of 54 comparisons, level in 12 and behind in none" | 42 / 12 / 0 recomputes. The sentence names two conditions, which give 36 comparisons (**27 ahead, 9 level, 0 behind**); the other 18 are the transformed-puzzle cells, which it does not name | numbers yes, wording **no** |
| "level" | not defined in the sentence | add |
| "builds on tdoku, tdoku pull request #14, hydrosudoku and Sudoku Race" | `bench/LICENSES.md`, file headers | yes |

The three changes:
1. Replace "every Sudoku solver we could build and validate" with the solvers actually timed, and say which had three rounds.
2. Name the third condition behind the 54, or use 27 / 9 / 0 of 36.
3. Define "level" and state the sample size.

Text I would sign:

> Our solver is ahead of or level with every solver timed in our benchmark harness (25 solvers, 28 builds), on 20,000-puzzle samples of all nine datasets of tdoku's benchmark, for both first solution and uniqueness proof: single-threaded, on one Intel Xeon (AVX-512) virtual machine, built with AVX-512 and with AVX2 compiler flags. Against the closest rival of each of 54 comparisons (9 datasets x 2 modes x 3 conditions: AVX-512 flags, the same on randomly transformed puzzles, AVX2 flags) it is more than 4% faster in every one of three rounds in 42, within 4% in at least one round in 12, and more than 4% slower in every round in none. The seven builds of tdoku, tdoku + PR #14, hydrosudoku, fastdoku and Sudoku Race were timed in three rounds in every condition; the other 21 builds in one round and were at least 1.39 times slower. gss (built, not timed) and Schoku (timed only under the Code Golf protocol) are not included. It builds on tdoku, tdoku pull request #14, hydrosudoku and Sudoku Race.

## 2. Findings

### Wrong numbers (4)

**F1. "25 solver builds"** (`CLAIM.md` line 18, `SUMMARY.md` item 2).
- The raw files hold **28** non-own solver ids: 7 in three rounds, 5 in one round with both flag sets, 16 in one round with AVX-512 flags only.
- 25 is the count of distinct solvers when tdoku_cc_fs, tdoku_pr14_fs and fsss2_locked are not counted.
- Fix: "25 solvers (28 builds)".

**F2. "All three engines give 0 wrong answers in 7,734,954 validated solves per build (AVX-512, AVX2, wasm) and on randomly transformed puzzles"** (`STATUS.md` lines 29-31). This is true for `apex` only:

| engine | AVX-512 flags | AVX2 flags | transformed | wasm in Node |
|---|---|---|---|---|
| `apex` | 22 runs, 7,734,954 | 22 runs, 7,734,954 | 22 runs, 7,734,954 | 22 runs, 7,734,954 |
| `tdoku_port` | 22 runs, 7,734,954 | 22 runs, 7,734,954 | none | simd and nosimd, 7,734,954 each |
| `faithful` | 22 runs, **1,864,212** | none | none | none |

- All 418 differential runs are `ok`. `SUMMARY.md` item 1 and `CLAIM.md` caveat 9 speak of `apex` and are correct.
- Fix: state it per engine, as in the table.

**F3. "our port of tdoku needs 7,792 [instructions per kaggle puzzle]"** (`STATUS.md` line 69).
- `DECISIONS.md` line 274 (D17, kept): 7,792 -> **7,056**. The sentence sets the pre-D17 port figure beside a later `apex` figure (1,649).
- Fix: 7,056, or "before D17".

**F4. `SUMMARY.md` item 5 lists 11 of the 12 level cells.**
- Missing: **magictour limit 1 with AVX-512 flags** (rounds 1.084 / 1.028 / 1.075). `CLAIM.md` caveat 10 and the `STATUS.md` table have it.
- Fix: add it.

### Unsupported statements (7)

**F5. "every Sudoku solver we could build and validate"** (`CLAIM.md` lines 30 and 42, `STATUS.md` line 193, `SUMMARY.md` item 9).
- gss: built, passes tests, 0 rows. Schoku: built, hash-validated, not in the harness.
- 21 of 28 builds have one round; 16 of those have no AVX2-flag row and n of at most 5,000 against `apex`'s 20,000; 21 have no transformed-puzzle row.
- Fix: the wording in section 1; add gss to caveat 7.

**F6. "ahead in 42 of 54 comparisons" in a sentence that names two conditions** (`CLAIM.md` lines 44-45, `STATUS.md` line 193).
- The two named conditions give 36 comparisons: **27 / 9 / 0**.
- Fix: name the third condition (transformed puzzles) or use 27 / 9 / 0 of 36; define "level".

**F7. "Every number below is copied from a generated file"** (`CLAIM.md` line 5; `STATUS.md` line 3).
- These appear in none of `RESULTS.md`, `bench/results/round3_quick_summary.md`, `bench/web/RESULTS_PRELIM.md` (0 grep hits): 1.16x-7.10x, 1.18x-6.92x, 1.25x-6.77x, 0.96-1.03, 0.944x-1.049x, the pooled browser ranges, 22/3/0, 24/1/0, 5.0x-17.6x, 11.1.
- `bench/CODEGOLF.md` and `DECISIONS.md` are hand-written. The values themselves all recompute.
- Fix: have the generators print them, or write "derived from the raw files by <script>".

**F8. "the template step keeps its gain on held-out hard puzzles with one solution (18% to 26% faster)"** (`CLAIM.md` caveat 4, lines 137-138).
- D38 (`DECISIONS.md` lines 565-575) has two such sets. h1106p1: -18.0% to -26.1%. **h1905p2: +0.6% to -5.8%** (4.054 vs 4.030, 5.810 vs 6.005, 4.468 vs 4.595, 6.577 vs 6.985).
- Fix: "18% to 26% faster on one held-out set, 0% to 6% on the other".

**F9. "The round 3 claims in this file were audited again against the raw files"** (`CLAIM.md` line 322).
- Section 8, line 327, of the same commit says "Not yet done at this commit".
- Fix: keep one of the two.

**F10. "in an open benchmark you can re-run"** (`CLAIM.md` line 55, marketing sentence).
- `STATUS.md` section 9 says the GitHub repository is private.
- Fix: mark the sentence as usable only after publication.

**F11. Code Golf timings are not traceable inside the repository** (`bench/CODEGOLF.md` lines 70-90, `CLAIM.md` section 5).
- The five raw outputs exist only in a scratch directory of the session (now committed as `bench/results/raw/codegolf/`), and no file is cited.
- "With several threads" and "MD5" have no log; the build log checks one thread and SHA-256 only.
- I checked them without timing, on cores 0-2: both builds with 1, 3 and 4 threads give SHA-256 `0bc8dda3...2f05` and MD5 `41704fd7...a488` (6 of 6).
- Fix: commit the five files under `bench/results/raw/` and cite them.

### Undisclosed choices (5)

**F12. Released tdoku at limit 2: which build, which cells** (`CLAIM.md` line 31, `SUMMARY.md` item 3, `STATUS.md` line 194).

| comparison | cells | per-round range |
|---|---|---|
| limit 1, upstream `tdoku` | 36 (4 conditions) | 1.1572-7.1022 = 1.16x-7.10x, as claimed |
| limit 2, `tdoku_cc_fs` (patched by the project) | 36 | 1.1814-6.9180 = 1.18x-6.92x, as claimed |
| limit 2, `tdoku_cc_fs`, quick conditions only | 27 | **1.20x**-6.92x (the 1.18 is a full-size round) |
| limit 2, unpatched `tdoku` (counts only) | 36 | **1.20x-6.52x** (1.1995-6.5203) |
| limit 1, `tdoku_cc_fs` | 36 | 1.15x-7.12x |

- "Ahead in every native cell" holds for both builds, both limits, all 72 cells (lowest single round 1.149).
- Fix: add "limit 2 against a tdoku build patched by us to return the solution, full-size samples included; against the unpatched count-only build 1.20x to 6.52x".

**F13. The closest rival is chosen among 7 builds; the other 21 have one round.**
- `CLAIM.md` never defines "closest rival". Technical README lines 91-95 read as if all solvers ran on 20,000-puzzle samples in 3 rounds.
- `native_quick_tuned_rest.jsonl` has n = 5,000 (1,465 and 375 for the two small files), 3 passes, AVX-512 flags only.
- Worst case for an excluded solver (its fastest pass ÷ `apex`'s slowest round): **1.395** (rust_sudoku, serg limit 2, AVX2 flags); 1.482 (fsss2, serg limit 1, AVX-512 flags); 1.791 in the rest file (lhl_sudoku, serg limit 2). No verdict changes.
- Fix: state the rule and "the other 21 builds: one round, at least 1.39 times slower; 16 of them on 5,000-puzzle samples with AVX-512 flags only".

**F14. hydrosudoku and fastdoku run their scalar engines in WebAssembly.**
- Source: `DECISIONS.md` D18 and `bench/web/adapters/_rivalwasm.js` line 4.
- `CLAIM.md` section 4, the marketing footnote and `SUMMARY.md` item 6 say only "compiled by us".
- Fix: add "which run their scalar engines there (no WebAssembly SIMD back end)".

**F15. engine.js "5.0x to 17.6x" uses the more favourable pairing** (`CLAIM.md` lines 34, 54, 69, 249-252; `STATUS.md` line 55; `SUMMARY.md` item 7).
- Recomputed 5.01-17.64: engine.js median from a separate session ÷ each of our six round medians.
- The least favourable pairing, which the text applies to npm, gives **4.86x** (Firefox, 17_clue, limit 1: 17.44 ÷ 3.59). Fastest ÷ fastest gives 6.5x-17.3x.
- Fix: add "4.9 times under the least favourable pairing".

**F16. Code Golf ratios pair minima of different sets; tdoku's entry gets a prepared input** (`bench/CODEGOLF.md` lines 116-127, `CLAIM.md` lines 278-281).
- 0.45 = 61.7 (set 2) ÷ 136.0 (set 1); 0.57 = 61.7 (set 2) ÷ 107.5 (set 1).
- Within one set: 0.446 and 0.464 against tdoku, 0.568 and 0.587 against Schoku. By median: 0.439 and 0.452, 0.566 and 0.569.
- Four threads: 0.731 and 0.748 by minimum, **0.755 and 0.776 by median** (claimed 0.75).
- `bench/scripts/codegolf_rivals.sh` feeds tdoku's program a pre-converted file (dots, no count line) made outside the timed run. The "solution-returning" tdoku is patched by the project.
- Fix: "0.45 to 0.46 of tdoku's time, 0.57 to 0.59 of Schoku's (per set, by minimum)", plus one line on the prepared input.

### Wording (5)

**F17. Count-only marks.**
- `CLAIM.md` section 3, limit 2 rows without `*` although the column's rival is count-only tdoku_pr14: magictour (transformed, AVX2, full-size) and forum_hardest_1905 (AVX2).
- Rows with `*` although the column's rival returns the solution (tdoku_pr14_fs): forum_hardest_1905_11+ (full-size) and forum_hardest_1106 (transformed, full-size). That is 7 of 72 cells.
- `STATUS.md` section 5: 5 of 9 limit 2 rows lack `*` (unbiased, gen_puzzles, kaggle, 17_clue against Sudoku Race; forum_hardest_1905_11+ against tdoku + PR #14).
- Caveat 10 and `STATUS.md` line 138: the "rival 5% ahead" (0.9525, 0.9527) is the count-only build both times. Against the solution-returning build the worst round is 0.9644.
- Fix: one rival and one mark per column.

**F18. `bench/CODEGOLF.md` does not attribute the ported code.**
- It never says the entry contains ports of tdoku, tdoku PR #14, hydrosudoku and Sudoku Race, while comparing "ours" with tdoku's entry and planning a public answer.
- Fix: one sentence under "Our entry" and in step 2 of "How to get ranked".

**F19. "desktop Chrome 158"** (`CLAIM.md` line 57, `SUMMARY.md` item 6).
- Raw: "Google Chrome for Testing 158.0.8127.88" with `--headless=new`; Firefox 161.0.1 headless.
- Fix: "headless Chrome for Testing 158 and headless Firefox 161".

**F20. "takes the same time for 5% fewer instructions (D46)"** (`STATUS.md` line 139).
- D46: 4.9% to 5.9% fewer instructions, same time or up to 5% more.
- Fix: add "or up to 5% more".

**F21. `STATUS.md` line 91 (D32: 0.236 -> 0.173, 1.353 -> 1.042) names no mode.**
- D32 is limit 1.
- Fix: add "(limit 1)".

### Notes (6)

**F22. Thin margins.**
- "Ahead" cells with a round within one point of the threshold: serg limit 1 AVX-512 (1.048), unbiased limit 1 transformed (1.048), gen_puzzles limit 1 AVX2 (1.048), full-size kaggle limit 2 (1.042).
- Level cells where the rival has the lower pooled floor: magictour limit 2 with AVX2 flags (0.9815) and full-size (0.9822), rival count-only tdoku_pr14. The text discloses the 0.95 rounds, not these.

**F23. What an unfriendly expert attacks first** (from `bench/scripts/run_native.sh`):
- (a) A quick row is a 0.25 s timed window, so about 0.75 s per solver and cell over three rounds.
- (b) Solver order is fixed, `apex` always before its rivals inside a lock hold. Browser rounds rotate the order; native ones do not.
- (c) Rows carry no timestamp, so interleaving cannot be audited.
- (d) The faster solver gets more passes in the same budget (unbiased limit 2: `apex` 11, rival 8), a small bias of "fastest pass" in its favour.
- (e) `RESULTS.md` line 19 says 17-28% of process runs are 6-64% slow; three rounds is small against that.
- (f) One VM, one CPU model, rivals built without PGO (disclosed).

**F24. `dirty: true` is on 20 of 2,448 native rows, not on every row.**
- All 20 are in `native_quick_tuned.jsonl` at commit 497c117, including `apex` magictour limit 1 round 1.
- `RESULTS.md` line 40 says "Every row also carries `dirty: true`". That file also mixes three commits.
- Fix: correct the sentence in the generator.

**F25. npm field.**
- 26 packages, 27 adapters, 2 wrong (js-sudoku-solver, lulek1410-sudokudlx): recomputed.
- `sudoku-wasm-engine` (C++ to wasm with threads, advertises high performance) was not evaluated per `bench/web/COMPETITORS.md`, and `CLAIM.md` does not mention it.
- Fix: name it in caveat 7.

**F26. 14 solver-cells have no time in the one-round files.**
- sk_bforce2: `unsupported` at limit 1 (9 cells) and `wrong` on gen_puzzles limit 2. fast_solv_9r2 and zerodoku: `wrong` on gen_puzzles at both limits.
- The two tdoku_dev basic variants are not in the harness. None of this is in `CLAIM.md`.
- Fix: one line in caveat 7.

**F27. Checked and holding.**
- No runtime CPU dispatch in `engine/src`; rivals are built with `-march=x86-64-v3` in the AVX2 build.
- All `apex` browser rows use wasm `aebc3d62...`, equal to the committed `engine/npm/sudoku_engine.simd.wasm`.
- The three other tdoku wasm builds (sse2, sse42, avx2; one session) are not faster than the two used.
- No unqualified "fastest"; limit 1 and limit 2 are never compared; "AVX2" is always described as flags on an AVX-512 CPU.
- Against our own tdoku port, `apex` is behind by the rule on browser magictour limit 1 (0.80-0.95, 12 of 12 rounds), and the text says so.

## 3. What recomputes exactly

| item | claimed | recomputed |
|---|---|---|
| native verdicts, 54 cells | 42 / 12 / 0 (14/4, 15/3, 13/5) | equal |
| full-size | 15 / 3 / 0 | equal |
| `CLAIM.md` section 3 | 144 bounds, 18 verdict texts, 18 rival sets | all equal |
| caveat 10 level list | 0.95 and 0.95 | 0.9525, 0.9527 |
| Technical README | 72 figures; AVX2 block 13 of 18 | all equal |
| caveat 3 | 1.17-1.29; 1.34-1.39 | 1.1673-1.2858; 1.3376-1.3946 |
| caveat 6 | 1.25x-6.77x; magictour 0.96-1.03 | 1.2461-6.7712; 0.9644-1.0272 |
| `STATUS.md` section 2 | 45 values; limit 2 6.7x-47x | equal; 6.66-46.99 |
| `STATUS.md` section 5 | 36 bounds | equal |
| node counts | 347/110/55/39; 142/53/26/17; 5.72 vs 5.05 (13%); 29%-35% | 347.0/110.4/54.6/38.6; 141.7/53.0/26.4/17.1; 5.715 vs 5.047 (13.2%); 29.2%, 35.4% |
| Rust port ÷ tdoku | 0.944x-1.049x | equal |
| browser table | 35 cells x (low, high, count) | all equal |
| browser verdicts | 22 / 3 / 0; batch 24 / 1 / 0 (0.98-1.08) | equal |
| engine.js | 9.5-13.1, 5.0-8.4, 6.5-10.4, 9.8-14.4, 12.4-17.6 | equal (5.01-17.64) |
| npm | 11.3-19.6, 20.1-42.2, 18.5-28.5, 21.1-32.5, 28.7-43.7; 11.1 | equal (11.29-43.68; 11.08) |
| Code Golf | 16 table values; 0.45, 0.57, 0.51, 0.75, 0.09 s | equal (pairing: F16) |
| differential | 0 wrong in 7,734,954 per `apex` build | equal (198 + 154 + 66 runs, all ok) |
| decision-log figures cited | D6/D19, D16, D17, D21, D25, D32, D36/37, D39, D40, D42-D45 | equal, except F3, F8, F20 |

## 4. Sensitivity of the native verdicts (ahead / level / behind)

| statistic | 54 cells | full-size |
|---|---|---|
| documented rule (fastest pass per round, 4%) | 42 / 12 / 0 | 15 / 3 / 0 |
| same, 3% | 44 / 10 / 0 | 16 / 2 / 0 |
| same, 5% | 39 / 15 / 0 | 14 / 4 / 0 |
| median per round, 4% | 43 / 11 / 0 | 13 / 5 / 0 |
| median per round, 3% | 45 / 9 / 0 | 15 / 3 / 0 |
| median per round, 5% | 41 / 13 / 0 | 13 / 5 / 0 |
| pooled floor, 4% | 48 / 6 / 0 | 16 / 2 / 0 |
| pooled floor, 3% | 49 / 5 / 0 | 17 / 1 / 0 |
| pooled floor, 5% | 45 / 9 / 0 | 16 / 2 / 0 |
| pooled median of all passes, 4% | 47 / 7 / 0 | 16 / 2 / 0 |
| fastest rival of each round, 4% | 42 / 12 / 0 | 15 / 3 / 0 |
| all 9 pairings of rounds, 4% | 41 / 13 / 0 | 14 / 4 / 0 |
| only rivals returning the solution, 4% | 46 / 8 / 0 | 15 / 3 / 0 |

Cells that flip:
- **At 5%, to level:** serg limit 1 AVX-512, unbiased limit 1 transformed, gen_puzzles limit 1 AVX2; full-size kaggle limit 2.
- **At 3%, to ahead:** kaggle limit 2 AVX-512, 17_clue limit 1 AVX2; full-size unbiased limit 1.
- **By median:** unbiased limit 1 transformed becomes level (one round 0.935).

The documented per-round rule is stricter than the pooled-floor and median variants; only the 5% threshold and the 9-pairing rule give fewer "ahead".

Browser, 25 comparisons:
- 22 / 3 / 0 by median and by fastest pass, at 3%, 4% and 5%; batch 24 / 1 / 0.
- Per rival build (45 comparisons): 39 / 6 / 0 by median, 40 / 5 / 0 by fastest pass.
- Chromium alone 23 / 2 / 0; Firefox alone 22 / 3 / 0.

## 5. Files

Everything is in `research/red_team/round3/`; each `out_<script>.txt` is that script's output.

- `lib.py`, `weblib.py`: loaders
- `s01_inventory.py`: solvers, commits, flags, non-ok rows
- `s02_verdicts.py`: the documented rule
- `s03_dirty.py`: dirty rows, commits, sample sizes
- `s04_oneround.py`: one-round solvers against `apex`
- `s05_sensitivity.py`: the variants of section 4
- `s06_tdoku.py`: released-tdoku ranges and caveat 6
- `s07_status.py`: `STATUS.md` tables and node counts
- `s08_passes.py`: pass counts, order, thin margins
- `s09_below1.py`: rounds where any solver beats `apex`; `apex` non-ok rows
- `s12_web_rounds.py` to `s17_web_sens.py`: browser tables, npm, engine.js, sensitivity
- `s20_diff.py`, `s21_diff.py`: differential runs
- `s30_checklist.py`: the 585-value comparison
