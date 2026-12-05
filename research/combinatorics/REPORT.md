# Combinatorics: can Sudoku's structure beat generic propagation?

Researcher: combinatorics topic, Phase C. Date 2026-12-05. Everything here was measured on this machine through the shared harness unless a line says otherwise.

**Bottom line.** One variant beat `tdoku_port` in time, on one dataset at one limit, by 4%: `tmple` (elimination of band configurations that lie on no live single-digit template) runs forum_hardest_1106 at limit 2 in 57.4-57.6 µs against 59.8-60.4 µs (best of passes, 5 of 5 invocations). It is slower on every other dataset and at limit 1. Put on top of the project's PR #14 port, which is the real bar on the hard sets (42-50 µs on 1106), it removes a further 32%-36% of the nodes but is 1.04x-1.58x slower in every timed comparison. Everything else is a kill, with evidence.

## Conventions

- Binary: `research/combinatorics`, own target dir. Tuned build (all timings):
`cd research/combinatorics && RUSTFLAGS="-C target-cpu=native" taskset -c 0-2 cargo build --release --target-dir /home/user/sudoku-solver-rust/target/research-combinatorics`
-> `B=target/research-combinatorics/release/combinatorics`.
Portable build (all instruction counts; valgrind has no AVX-512): the same with `-C target-cpu=x86-64-v3` and `--target-dir .../target/research-combinatorics/v3` (add `debug = 1` under `[profile.release]` for line-level callgrind output).
- `D=third_party/tdoku/data`. Samples are the harness's stride samples: kaggle `--n 20000`, 17_clue `--n 5000`, forum_hardest_1905_11+ `--n 3000`, gen_puzzles `--n 50000`; magictour (1465), forum_hardest_1106 (375) and serg (10000) whole, unless a table says otherwise.
- Node counts: `$B solve --solver X --dataset $D/<file> --limit L --quiet [--n N]` (deterministic). `branch_nodes` = binary decision nodes; `candidates_tried` = branch arms propagated, except where an engine's header says it also counts probes. `TMPL_WORK=1` prints closure/elimination counters.
- Timing: `flock /tmp/sudoku-bench.lock <binary> run --solvers ... --limits ... --n <cap> --passes 5 --min-time-ms 300 --out <file>` with `tdoku_port` in the same invocation. The lock had 10-18 waiters throughout and timings were bimodal: the same solver moved by up to 18% in best-of-passes between two invocations (`volr0` on 1106: 50.0 and 42.4 µs) and by up to 40% in median. I quote median / best, repeat the decisive comparison in several invocations, and back timings with callgrind instruction counts, which do not move.
- Instruction counts: `valgrind --tool=callgrind --callgrind-out-file=<f> <v3 binary> solve --solver X --dataset <absolute path> --limit 2 --quiet [--n N]`; totals in `results/instructions_tmple.txt`.
- Raw outputs: `research/combinatorics/results/`.
- Citations of papers and forum material are from memory and were not re-fetched; the code sources I read are in the repository and are named exactly.

Reference node counts of `tdoku_port` (branch nodes per puzzle; limit 1 / limit 2): kaggle 0 / 0; 17_clue 0.456 / 0.541; magictour 6.07 / 8.95; 1905_11+ 34.2 / 62.1; 1106 59.8 / 110.4; serg 6.40 / 7.05; gen_puzzles 0.285 / 0.298.

---

## Idea 1. Band and template precomputation

### 1.1 Core idea and sources

A *template* is a placement of one digit in all nine rows, columns and boxes; there are 46,656. Template solving (the "pattern overlay method", sudoku players' forum, about 2005-2006; Sudopedia "Templates") keeps the live templates of each digit and intersects them. Band counting (Felgenhauer and Jarvis 2005: 948,109,639,680 fillings of a band = 9! x 2,612,736; 44 classes of the top band; Russell and Jarvis 2006: 416 band classes, 3,359,232 x 9! symmetries, 5,472,730,538 essentially different grids) suggests tables indexed by band.

The observation that organises this section: 46,656 = 6^6. A template is exactly one row permutation for each of the 3 horizontal bands and one column permutation for each of the 3 stacks, and every combination of six is a template. tdoku's band state (per digit, 6 configuration bits for each of 6 bands; `engine/src/tdoku/mod.rs`, BSD-2) is therefore the *product-form relaxation* of the digit's template set, in 36 bits instead of 46,656. The "162 placements per digit per band" (6 x 27) factor the same way. So tdoku already holds the band-level precomputation. What a full template set adds is the correlation *between* the six bands of one digit (all single-digit fish and chain patterns) and, one level up, disjointness between templates of different digits.

Code read:
- the tdoku port in this repository (BSD-2);
- tdoku PR #14, `third_party/competitors/tdoku-pr14/src/solver_dpll_triad_simd.cc`, namespace `branch_volume` (BSD-2);
- the project's own port of it, `engine/src/tdoku/volume.rs`, which appeared during the session. I vendored it unchanged for the composition timing.

### 1.2 Why it might win

Stronger propagation per node on hard puzzles, where tdoku spends about 4,100 instructions per node. Because of the product structure the closure needs no 46,656-bit sets: fix the three row permutations (at most 216 triples) and the three stacks become independent, each an AND of three 6-bit sets.

Wasm: the closure is scalar byte arithmetic plus one `pshufb` (`i8x16.swizzle` in simd128), so it survives. The prototype's per-digit mask extraction uses BMI2 `pext` and would need a multiply or shuffle bit-gather there.

### 1.3 Prototypes

All in `research/combinatorics/src/`:

| engine | file | what it is |
|---|---|---|
| `tmpl1` | `tmpl.rs` | cell-level closure (delete every candidate on no live template of its digit) by enumerating templates, every node |
| `tmpl1r` | `tmpl.rs` | the same at the root only |
| `tmpl2` | `tmpl.rs` | `tmpl1` + pairwise test: a template survives only if every other digit (with at most 256 live templates) has a disjoint one |
| `tmplp` | `tmplp.rs` | `tmpl1`'s closure through the product structure, skipping digits unchanged since the parent |
| `tmplq` | `tq.rs` + `tdk/` | integrated version on a vendored copy of the engine's tdoku port (`src/tdk`, accessors added in `tdk/lab.rs`) |
| `tmplq120` | `tq.rs` | `tmplq`, closure only at nodes with at least 120 band configurations left |
| `tmplqs` | `tq.rs` | `tmplq`, skipping digits whose band network has no cycle |
| `tmplc` | `tq.rs` | closure reduced to "does every digit still have a template" (prune only) |
| `tmple` | `te.rs` | band-level form: no cell is touched; band configurations with no live template are handed to tdoku's own band elimination |
| `vol`, `volt`, `volts` | `tq.rs` | PR #14's branching rule in f64, without / with the cell closure (node counts only) |
| `volx`, `volxe`, `vole` | `vx.rs` | PR #14's formula with exact template counts in place of its local estimate; + elimination; PR #14's own score + elimination (node counts only) |
| `tdk_volume`, `volr0`, `tmplevr` | `tdk/volume.rs`, `te.rs` | the project's SIMD port of PR #14, vendored unchanged; the same choice driven through `LabState`; the same + `tmple`'s elimination (timed) |
| `tevol0`, `tmplev` | `te.rs` | as `volr0` / `tmplevr` with the f64 rule (cross-check of node counts) |
| `la1`, `la1t`, `la2`, `la2t` | `tmplp.rs` | the engine's lookahead rules `lab_la1a` / `lab_la2a`, without / with the closure |

`tmplstats` subcommand: live templates per digit after tdoku's initial propagation.

The vendored copy exists because the brief forbids editing `engine/`. `tq_base` (vendored copy, no closure) reproduces `tdoku_port`'s node counts exactly; `volr0` reproduces `tdk_volume` exactly and gives 54.55 nodes per puzzle on 1106, the figure the scout measured for PR #14.

### 1.4 Numbers

**Templates per digit at the root** (`$B tmplstats --dataset ... --n ...`):

| dataset | mean | median | p90 | p99 | max | puzzles changed by the closure at the root | solved at root before -> after |
|---|---:|---:|---:|---:|---:|---:|---:|
| kaggle (20000) | 1.0 | 1 | 1 | 1 | 1 | 0 | 20000 -> 20000 |
| 17_clue (5000) | 8.4 | 1 | 4 | 118 | 5140 | 633 | 3922 -> 4291 |
| magictour (1465) | 48.9 | 16 | 74 | 493 | 4916 | 752 | 116 -> 153 |
| 1905_11+ (3000) | 48.8 | 34 | 113 | 240 | 709 | 232 | 0 -> 0 |
| 1106 (375) | 59.8 | 45 | 134 | 296 | 576 | 16 | 0 -> 0 |
| serg (10000) | 17.6 | 12 | 48 | 64 | 64 | 0 | 0 -> 0 |

**Branch nodes, limit 2, tdoku's branching rule** (totals over the sample; ratio to `tdoku_port` in brackets):

| dataset | tdoku_port | tmpl1r (root only) | tmpl1 = tmplp = tmplq (cell closure) | tmple (band-level) | tmpl2 (pairs) | tmplc (prune only) |
|---|---:|---:|---:|---:|---:|---:|
| 17_clue (5000) | 2,706 | 2,090 (0.77) | 2,049 (0.76) | 2,064 (0.76) | 1,585 (0.59) | - |
| magictour | 13,104 | 11,946 (0.91) | 11,109 (0.85) | 11,452 (0.87) | 9,474 (0.72) | - |
| 1905_11+ (3000) | 186,409 | 186,198 (1.00) | 93,741 (0.50) | 94,563 (0.51) | 81,943 (0.44) | - |
| 1106 | 41,416 | 41,300 (1.00) | 18,094 (0.44) | 18,452 (0.45) | 16,652 (0.40) | 40,665 (0.98) |
| serg | 70,449 | 70,449 | 70,448 (1.00) | 70,448 (1.00) | 70,400 (1.00) | - |
| gen_puzzles (50000) | 14,922 | 14,891 | 14,865 (1.00) | 14,874 (1.00) | 14,808 (0.99) | - |
| kaggle (20000) | 0 | 0 | 0 | 0 | 0 | - |

Limit 1, `tmpl1`: 17_clue 2,278 -> 1,688 (0.74); magictour 8,896 -> 7,697 (0.87); 1905_11+ 102,715 -> 55,709 (0.54); 1106 22,410 -> 10,356 (0.46).

Four facts from this table:
- The gain is on the two hardest sets only.
- It comes from the deletions, not from earlier detection of dead ends (`tmplc`: 0.98x).
- The band-level form keeps almost all of it (0.45x against 0.44x) with 7,230 configuration eliminations where the cell form deletes 33,023 candidates.
- The pairwise level adds little (0.40x against 0.44x on 1106) at 932 million pair tests for 375 puzzles.

**Composition with better branching** (limit 2, branch nodes; "props" = arms and probes propagated):

| dataset | rule | without | with cell closure | with band-level elimination |
|---|---|---:|---:|---:|
| 1106 | tdoku | 41,416 | 18,094 (0.44) | 18,452 (0.45) |
| 1106 | PR #14, f64 (`vol` / `volt` / `vole` = `tmplev`) | 20,412 | 13,306 (0.65) | 13,851 (0.68) |
| 1106 | PR #14, SIMD port (`volr0` / `tmplevr`) | 20,458 | - | 13,887 (0.68) |
| 1106 | lookahead scope 1 (`la1` / `la1t`) | 11,141 (121,262 props) | 5,744 (60,858 props) (0.52) | - |
| 1106 | lookahead scope 2 (`la2` / `la2t`) | 2,835 (246,056 props) | 2,373 (186,696 props) (0.84) | - |
| 1905_11+ (3000) | tdoku | 186,409 | 93,741 (0.50) | 94,563 (0.51) |
| 1905_11+ (3000) | PR #14, f64 | 100,844 | 64,680 (0.64) | 64,171 (0.64) |
| 1905_11+ (3000) | PR #14, SIMD port | 101,015 | - | 64,448 (0.64) |
| 1905_11+ (3000) | lookahead scope 1 | 51,162 | 32,279 (0.63) | - |
| 1905_11+ (3000) | lookahead scope 2 | 15,372 | 13,681 (0.89) | - |
| magictour | PR #14, f64 / SIMD port | 7,445 / 7,394 | 6,642 (0.89) | 6,871 / 6,836 (0.92) |
| 17_clue (5000) | PR #14, f64 / SIMD port | 1,662 / 1,653 | 1,188 (0.71) | 1,197 / 1,198 (0.72) |
| serg | PR #14, f64 | 64,228 | 64,212 (1.00) | 64,228 (1.00) |
| gen_puzzles (50000) | PR #14, f64 | 12,148 | 12,110 (1.00) | - |

Two independent implementations of the band-level elimination (`vole` through exact template counts in `vx.rs`, `tmplev` through the triple test in `te.rs`) give identical node counts on all four datasets. The closure is worth less the more the branching rule already probes.

**Exact template counts as the branching score** (the "untested use" of the closure: it knows the exact number of live templates behind each band configuration, which PR #14's volume estimate approximates locally). Limit 2 nodes:

| dataset | PR #14 rule (`vol`) | exact counts (`volx`) | exact counts + elimination (`volxe`) |
|---|---:|---:|---:|
| 1106 | 20,412 | 67,277 | 28,542 |
| 1905_11+ (3000) | 100,844 | 287,414 | 148,211 |
| magictour | 7,445 | 17,115 | 15,505 |
| 17_clue (5000) | 1,662 | 4,032 | 2,977 |

Scanning the exponent `al` over 0.5 / 0.8 / 1.5 / 2.0 / 3.0 on 1106 gives 36,709 / 44,246 / 66,123 / 72,875 / 80,793 nodes: never below the PR's fitted local estimate. The exact single-digit count is a worse predictor of search volume than the fitted local one. KILL.

**Time, tuned build, same invocation** (µs per puzzle, median / best of passes).

`tmple` against `tdoku_port` on forum_hardest_1106, limit 2, five invocations (`results/time_tmple_hard`, `time_tmple_rep1..3`, `time_volr_hard`):

| invocation | tdoku_port | tmple | ratio by best | ratio by median |
|---|---:|---:|---:|---:|
| 1 | 60.71 / 60.22 | 59.96 / 57.60 | 0.956 | 0.988 |
| 2 | 61.58 / 60.31 | 75.19 / 57.56 | 0.954 | 1.221 |
| 3 | 65.02 / 59.87 | 58.34 / 57.45 | 0.960 | 0.897 |
| 4 | 64.23 / 60.39 | 61.32 / 57.64 | 0.954 | 0.955 |
| 5 | 62.40 / 59.91 | 57.61 / 57.40 | 0.958 | 0.923 |

The undisturbed passes of each solver sit in a 0.5 µs range (`tdoku_port` 59.8-60.4, `tmple` 57.4-57.6), and the disturbed ones go up to 79 µs for either. So the best-of-passes ratio, 0.954-0.960, is the measurement and the medians are load.

`tmple` on the other datasets and at limit 1 (`results/time_tmple_hard`, `time_tmple_rest`, `time_volr_hard`):

| dataset, limit | tdoku_port | tmple | ratio (best) |
|---|---:|---:|---:|
| 1106, limit 1 | 32.73 / 32.66; 32.88 / 32.31 | 33.78 / 33.69; 37.80 / 33.59 | 1.03; 1.04 |
| 1905_11+ (3000), limit 2 | 39.46 / 38.11; 37.75 / 37.69 | 43.28 / 42.00; 43.50 / 42.29 | 1.10; 1.12 |
| 1905_11+ (3000), limit 1 | 23.48 / 23.02; 20.50 / 20.38 | 31.21 / 31.10; 32.07 / 29.64 | 1.35; 1.45 |
| magictour, limit 2 | 6.81 / 6.77 | 10.49 / 10.46 | 1.54 |
| 17_clue (5000), limit 2 | 2.44 / 2.43 | 2.69 / 2.67 | 1.10 |
| serg (5000), limit 2 | 1.66 / 1.65 | 2.78 / 2.18 | 1.32 |
| kaggle (5000), limit 2 | 0.805 / 0.794 | 1.019 / 0.828 | 1.04 |
| gen_puzzles (5000), limit 2 | 0.344 / 0.253 | 0.468 / 0.332 | 1.31 (both disturbed) |

The cell-closure version `tmplq`, limit 2 (`results/time_l12_v4`, a quiet run): 1106 59.81 / 59.64 against 68.42 / 68.26 (1.14); 1905_11+ 39.80 / 37.87 against 51.29 / 51.06 (1.29); magictour 7.06 / 6.75 against 11.95 / 11.72 (1.69); 17_clue (3000) 2.98 / 2.93 against 3.63 / 3.56 (1.22). Limit 1: 1106 1.11, 1905_11+ 1.56 by best, magictour 1.93, 17_clue 1.21. Easy sets, limit 2 (`results/time_easy_v4`): kaggle 0.836 against 0.861; serg 1.98 / 1.67 against 6.01 / 5.99 (3.0); gen_puzzles 0.344 against 0.395.

Earlier generations: `tmpl1` 431 µs and `tmplp` 103.5 µs on 1106 against 60.4 (`results/time_tmpl_l2`). `tmplq120` was timed only in a disturbed invocation and no ratio is claimed from it.

**Composition with the PR #14 port, timed** (tuned build; `results/time_volr_hard`, `time_volr_rep1`, `time_volr_rest`):

| dataset, limit | tdoku_port | PR #14 port (`volr0`) | + elimination (`tmplevr`) | tmplevr / volr0 (best) |
|---|---:|---:|---:|---:|
| 1106, limit 2, invocation A | 62.40 / 59.91 | 51.34 / 50.04 (`tdk_volume` 49.61 / 41.81) | 52.58 / 52.11 | 1.04 |
| 1106, limit 2, invocation B | 59.96 / 59.82 | 43.26 / 42.39 | 61.81 / 58.67 | 1.38 |
| 1106, limit 1 | 32.88 / 32.31 | 23.25 / 23.12 | 30.18 / 29.96 | 1.30 |
| 1905_11+ (3000), limit 2 | 37.75 / 37.69 | 28.17 / 28.13 | 39.71 / 36.95 | 1.31 |
| 1905_11+ (3000), limit 1 | 20.50 / 20.38 | 15.72 / 15.58 | 23.15 / 22.01 | 1.41 |
| magictour, limit 2 | 7.50 / 6.77 | 5.59 / 5.55 | 8.80 / 8.78 | 1.58 |
| 17_clue (5000), limit 2 | 2.41 / 2.40 | 3.20 / 3.20 | 3.47 / 3.46 | 1.08 |
| serg (5000), limit 2 | 1.64 / 1.64 | 2.35 / 2.34 | 3.15 / 3.13 | 1.34 |

The PR #14 port's own time on 1106 at limit 2 was bimodal between processes: all 16 passes at 50.0-51.7 in invocation A, all 19 at 42.4-44.7 in B. So its absolute figure is uncertain by 18%. In no comparison is the version with the elimination faster. Against that bar `tmple` (57.4 µs) is 1.15x-1.37x slower on the one dataset where it beats `tdoku_port`.

**Instructions, portable AVX2 build, limit 2, whole run** (callgrind, millions; ratio to `tdoku_port` in brackets):

| dataset | tdoku_port | tmplq | tmplqs | tmplq120 | tmple | PR #14 port `volr0` | `tmplevr` |
|---|---:|---:|---:|---:|---:|---:|---:|
| 1106 | 170.2 | 206.6 (1.21) | 188.1 (1.11) | 182.3 (1.07) | 151.9 (0.89) | 137.2 (0.81) | 147.0 (0.86) |
| 1905_11+ (3000) | 862.2 | 1,168.2 (1.35) | 1,057.7 (1.23) | 1,003.0 (1.16) | 864.2 (1.00) | 733.0 (0.85) | 775.7 (0.90) |
| magictour | 75.4 | 132.3 (1.76) | 116.6 (1.55) | 98.7 (1.31) | 106.5 (1.41) | 69.6 (0.92) | 93.8 (1.24) |
| 17_clue (5000) | 123.7 | 138.4 (1.12) | 134.1 (1.08) | 129.2 (1.04) | 131.0 (1.06) | - | - |
| serg | 175.8 | 461.8 (2.63) | 301.4 (1.71) | 189.8 (1.08) | 243.3 (1.38) | - | - |
| kaggle (20000) | 213.6 | - | - | - | 220.9 (1.03) | - | - |
| gen_puzzles (50000) | 450.7 | - | - | - | 481.5 (1.07) | - | - |

`tmple` is the only variant below 1.00 against `tdoku_port`, on 1106 only. `tmplevr` over `volr0` is 1.072 on 1106, 1.058 on 1905_11+ and 1.348 on magictour. The tuned AVX-512/GFNI build is harder on the elimination than these counts suggest (0.96x in time where instructions say 0.89x; 1.04x-1.38x where they say 1.07x): the engine's node gets cheaper there, while the elimination is scalar code with data-dependent branches.

**Where the cost goes** (1106, limit 2, AVX2 build).
- `tdoku_port`: 41,416 nodes x 4,107 instructions = 170M.
- Cell closure (`tmplq`): 18,094 nodes = 74M, plus about 46M to propagate 33,023 deletions (about 1,400 each), plus about 86M for 21,461 closure calls (4,000 per call).
- Band-level (`tmple`): 18,452 nodes = 76M, plus 76M for 19,275 calls (3,950 per call, including the propagation of 7,230 eliminations; 55,251 digits examined at about 1,000 instructions each; `te.rs` alone is 27% of the profile). Break-even against tdoku is 4,900 per call.
- On top of the PR #14 port (6,704 instructions per node on this build): 14,415 calls cost 53.9M (3,740 per call); break-even is 3,060 per call, and 0.90x needs 2,110.
- In tuned time on 1905_11+ at limit 2 the elimination takes 19.0 of `tmplevr`'s 36.95 µs per puzzle; break-even needs it at 10.2 µs (1.9x cheaper), and a 10% gain needs 7.4 µs (2.6x cheaper).
- Thresholding does not escape this. Restricting the cell closure to nodes with at least 100 / 110 / 120 / 140 band configurations gives 19,786 / 22,581 / 26,289 / 34,251 nodes for 19,300 / 15,714 / 11,113 / 4,408 calls, a nearly flat trade.

Not built, with reasons:
- *Full 46,656-bit template sets with compatibility tables.* 729 words per digit; applying the clues of one puzzle is about 9 x 25 x 729 word operations, more than the 15,100 instructions `tdoku_port` needs for a whole kaggle puzzle. The product form computes the same closure exactly.
- *A pure template search (branch on the digit with the fewest templates).* Hard puzzles start with a median of 34-45 and a 99th percentile of 240-296 templates per digit, an order of magnitude above tdoku's branching factor of 2, and the pairwise intersection such a solver relies on bought only 0.40x against 0.44x nodes.
- *Whole-band filling tables (2,612,736 fillings per band up to relabelling, 416 classes).* A kaggle puzzle is solved in 0.8 µs, the time of roughly eight L2 cache misses; a table of millions of entries cannot be consulted inside that budget, and nothing above suggests that enumerating band fillings prunes more than the per-digit closure on hard puzzles.

### 1.5 Verdict: KILL, with one narrow measured win

- **Against `tdoku_port`:** `tmple` wins on forum_hardest_1106 at limit 2 by 4% (0.954-0.960 by best of passes, 5 of 5 invocations; 0.89x instructions). It loses at limit 1 on the same file (1.03x-1.04x) and on every other dataset (1.04x-1.54x).
- **Composition with the easy-puzzle front end:** it only runs when a search is needed, but it costs 1.10x-1.54x on the datasets that need a few nodes (17_clue, magictour, serg, gen_puzzles), and no gate I tried (weight thresholds) changes the trade.
- **Composition with PR #14:** yes in node count (0.64x-0.68x on the hard sets, measured with the project's SIMD port); no in time (1.04x-1.58x slower than the port alone in 8 of 8 comparisons; 1.06x-1.07x in instructions on the hard sets).
- **What would reopen it:** an elimination call about 2x cheaper than my scalar 216-triple test (3,740 instructions and about 0.5-0.8 µs per call now). The route I can see is to share the per-digit row and column sets that PR #14's choice already builds in a digit-per-byte layout, making the triple test byte-parallel across the nine digits. Not attempted.

---

## Idea 2. Exact cover (DLX, dancing cells, bitset exact cover)

1. **Idea and sources.** Sudoku as exact cover with 324 items and 729 options; Knuth's Algorithm X with dancing links (TAOCP 4B, 7.2.2.1, 2022) and its sparse-set successor "dancing cells" (Knuth's SSXCC programs). No code read.
2. **Why it might win.** Only on node rate: its propagation is naked plus hidden singles, strictly weaker than tdoku's triad encoding, which is itself an exact-cover formulation with extra items (the triads) solved by bit-parallel unit propagation.
3. **Prototype.** `xc` (`src/xc.rs`): Algorithm X over all 324 items with the minimum-remaining-options rule, in bitset form; node counts only. `$B solve --solver xc --dataset $D/<file> --limit 2 --quiet [--n N]`.
4. **Numbers.**
 - Branch nodes per puzzle, limit 2, `xc` against `tdoku_port`: 17_clue 4.99 against 0.541 (9.2x); magictour 44.5 against 8.95 (5.0x); 1905_11+ 168.0 against 62.1 (2.7x); 1106 366.4 against 110.4 (3.3x); kaggle 0 against 0. (jczsolve reports 366.21 guesses per puzzle on 1106 in tdoku's harness: the same tree.)
 - Measured times of real exact-cover solvers on this machine, tdoku's harness, uniqueness mode (`bench/results/tdoku_bench_summary.md`): kudoku 12.40 / 17.71 / 23.23 µs and fast_solv_9r2 (DLX) 13.27 / 22.14 / 31.85 µs on kaggle / unbiased / 17_clue, against tdoku 0.917 / 2.451 / 2.687: 7x to 14x slower.
 - The bit-parallel members of the family (jczsolve, fsss2, rust_sudoku) reach 152.1, 171.8 and 127.7 µs on 1106 against tdoku's 66.8.
5. **Verdict: KILL.** An exact-cover search needs 2.7x to 9x more nodes than tdoku, so it would need a node that much cheaper than tdoku's 0.55 µs; pointer- or sparse-set-based implementations are 7x-14x slower in total. On puzzles that need no search this family *is* the known winner (the hydrosudoku / fastdoku front end), which is the brief's existing bar, not a new idea. Wasm: not relevant after the kill.

---

## Idea 3. Symmetry: choosing an orientation before solving

1. **Idea.** Apply one of the 3,359,232 x 9! validity-preserving transformations (`engine/src/grid.rs::Transform`) before solving, chosen to minimise work.
2. **Why it might win.** If node counts vary a lot between orientations and the good one is predictable, the gain is free.
3. **Prototype.** `orient` subcommand (`src/orient.rs`): node counts of `tdoku_port` for identity, transpose, digits reversed, rows reversed, columns reversed, rotation by 180 degrees and 8 random group elements per puzzle. `$B orient --dataset $D/<file> --n N --k 8 --limit L --dump out.txt`. Output in `results/orient.txt`.
4. **Numbers** (branch nodes per puzzle).

 Limit 2:

 | dataset | identity | random (mean of 8) | best of 8 / mean | worst of 8 / mean | per-puzzle (worst+1)/(best+1): median, p90, p99, max | best of {identity, transpose} / identity | racing 2 / single |
 |---|---:|---:|---:|---:|---|---:|---:|
 | 17_clue (5000) | 0.541 | 0.575 | 0.78 | 1.27 | 1.00, 1.00, 2.50, 12.5 | 0.94 | 1.78 |
 | magictour | 8.945 | 9.195 | 0.77 | 1.25 | 1.40, 2.33, 6.83, 27.0 | 0.96 | 1.78 |
 | 1905_11+ (3000) | 62.14 | 65.23 | 0.83 | 1.19 | 1.35, 1.85, 3.00, 6.87 | 0.96 | 1.85 |
 | 1106 | 110.44 | 114.92 | 0.81 | 1.21 | 1.40, 2.03, 3.69, 9.29 | 0.96 | 1.84 |
 | serg | 7.045 | 7.115 | 0.75 | 1.28 | 1.57, 2.00, 2.50, 3.67 | 0.95 | 1.78 |
 | gen_puzzles (50000) | 0.298 | 0.299 | 0.81 | 1.21 | 1.00, 1.00, 1.53, 3.33 | - | 1.83 |

 Limit 1:

 | dataset | identity | random (mean of 8) | best of 8 / mean | worst of 8 / mean | per-puzzle ratio: median, p90, p99, max | racing 2 / 4 / 8 over single |
 |---|---:|---:|---:|---:|---|---|
 | 17_clue (5000) | 0.456 | 0.466 | 0.65 | 1.45 | 1.00, 1.00, 3.33, 36.0 | 1.69 / 2.83 / 5.21 |
 | magictour | 6.072 | 6.215 | 0.48 | 1.62 | 2.00, 4.50, 10.1, 130 | 1.50 / 2.31 / 3.81 |
 | 1905_11+ (3000) | 34.24 | 36.12 | 0.33 | 1.75 | 4.96, 11.3, 22.3, 70.7 | 1.42 / 1.90 / 2.65 |
 | 1106 | 59.76 | 62.13 | 0.31 | 1.78 | 5.48, 14.6, 41.2, 103 | 1.46 / 1.96 / 2.48 |
 | serg | 6.403 | 6.450 | 0.69 | 1.34 | 1.80, 2.25, 3.00, 4.00 | 1.74 / 3.06 / 5.53 |

 - kaggle: 0 nodes in every orientation.
 - "Racing m" = m orientations advanced in lock-step until the first finishes, costing m times the smallest count.
 - Best of the six fixed orientations over identity, limit 2: 1106 0.88, 1905_11+ 0.90, magictour 0.85, 17_clue 0.86, serg 0.82.
 - Reversing the digits alone changes the count of 97%-99% of the hard puzzles.
5. **Predictor and verdict: KILL.**
 - After the initial propagation tdoku's state is the same object in every orientation, so no feature of the state can tell orientations apart. The whole spread is tie-breaking in the branching rule (lowest band, lowest digit, first configuration).
 - A predictor of the good orientation is therefore a better branching rule under another name, and PR #14 is that rule: it removes 51% of the nodes on 1106 where an *oracle* over 8 orientations removes 19% at limit 2.
 - Racing loses at both limits (1.42x-1.85x for two). At limit 1 the oracle is large (0.31x-0.33x on the hard sets), but it is the luck of meeting the solution early; I found no cheap signal for it.
 - Cost of a predictor: none exists to cost. Composes with nothing. Wasm: not relevant.
 - By-product for the benchmark rules: in the files' published orientation `tdoku_port` needs 4%-6% fewer nodes than in a random orientation on 17_clue, 1905_11+ and 1106 (identity / random = 0.94, 0.95, 0.96; 0.97 on magictour, 0.99 on serg), and reversing the digits alone costs +9% on 1905_11+ and +15% on 17_clue. Results on unpermuted files carry that bias.

---

## Idea 4. Uniqueness proofs (limit 2)

1. **Idea.** After the first solution S is known, prove there is no second one more cheaply than by continuing the same search: restart and refute "F and X != S" along a path chosen with knowledge of S; use unavoidable sets (a second solution differs from S exactly on an unavoidable set that holds no clue; McGuire, Tugemann and Civario 2012, arXiv:1201.0749).
2. **Why it might win.** With S known, every decision has a known "right" arm, so only the wrong arms need refuting and they can be picked for cheapness.
3. **Prototypes.** `guided_a..d` (`src/guided.rs`): phase 1 is tdoku at limit 1; phase 2 restarts from the root and walks to S, refuting the arm that disagrees with S at each step.
 - a: smallest cell, "cell = S" against "cell != S".
 - b: probe "cell != S" for every unsolved cell, apply failed probes for free to a fixpoint, then branch on the cell whose wrong arm leaves the smallest state.
 - c: tdoku's own choice.
 - d: probe the wrong arm of every band/digit option first, then tdoku's choice.

 `$B after1 --dataset ...` prints the comparison (`results/after1.txt`). `results/ua4.py` counts clue-free 4-cell unavoidable rectangles.
4. **Numbers.**

 Share of `tdoku_port`'s limit-2 work that happens after the first solution:

 | dataset | nodes after / total | propagations after / total | time limit 1 -> limit 2 (median; `results/time_l12_v4`, `time_easy_v4`) | puzzles with no node after the first solution |
 |---|---:|---:|---:|---:|
 | kaggle (20000) | 0 / 0 | 0 / 0 | 0.821 -> 0.836 µs (2%, noise) | 20000 of 20000 |
 | 17_clue | 0.086 / 0.541 (16%) | 32% | 2.84 -> 2.98 µs (5%) | 4858 of 5000 |
 | magictour | 2.87 / 8.95 (32%) | 41% | 4.49 -> 7.06 µs (36%) | 727 of 1465 |
 | 1905_11+ (3000) | 27.9 / 62.1 (45%) | 48% | 20.40 -> 39.80 µs (49%) | 197 of 3000 |
 | 1106 | 50.7 / 110.4 (46%) | 47% | 36.03 -> 59.81 µs (40%; 46% by best of passes) | 17 of 375 |
 | serg (multi-solution) | 0.64 / 7.05 (9%) | 20% | 1.62 -> 1.98 µs (18%) | 6177 of 10000 |
 | gen_puzzles | 0.013 / 0.298 (4%) | 12% | 0.346 -> 0.344 µs (0%) | 49562 of 50000 |

 Cost of a guided phase 2 relative to tdoku's continuation (nodes, propagations):

 | dataset | a | b (cell probing) | c | d (band probing) |
 |---|---|---|---|---|
 | 1106 | 2.43x, 2.35x | 2.23x, 5.65x | 2.18x, 2.11x | 1.36x, 3.57x |
 | 1905_11+ (3000) | 2.58x, 2.44x | 2.17x, 7.93x | 2.23x, 2.10x | 1.38x, 5.02x |
 | magictour | 3.66x, 2.87x | 0.18x, 5.35x | 3.11x, 2.44x | 0.02x, 3.38x |
 | 17_clue (5000) | 8.00x, 3.97x | 0.06x, 4.31x | 6.32x, 3.14x | 0.00x, 3.52x |
 | serg | 9.10x, 3.59x | 8.34x, 29.4x | 9.90x, 3.89x | 9.84x, 24.2x |

 Unavoidable sets: 6,041 of the 10,000 serg puzzles have a clue-free 4-cell unavoidable rectangle in their first solution, which certifies a second solution with no search. But tdoku already finds the second solution with zero further nodes in 6,177 of them, and the whole post-solution phase there is 0.64 nodes per puzzle.
5. **Verdict: KILL.**
 - No guided variant needs fewer propagations than continuing (best 2.1x more), and none needs fewer nodes on the hard sets (best 1.36x more).
 - The reason is structural: the continued search has already refuted every wrong arm it tried before reaching S, so only about half the tree is left, while a restart must refute a wrong arm at every step of a fresh path.
 - Where probing makes the node count collapse (magictour, 17_clue) it does so at 3.4x-5.4x the propagations.
 - The useful number for the project: on the hard sets 40%-49% of limit-2 time (45%-46% of nodes) is the proof, so limit-2 gains must come from the branching rule (both halves scale with it), not from a separate proof procedure.
 - Composes with nothing; wasm not relevant.

---

## Idea 5. Batch structure: duplicates, shared grids, caching by canonical form

1. **Idea.** Canonicalise each puzzle under the symmetry group and cache answers; or cache solution grids, since the forum lists were built by neighbourhood search around a few grids.
2. **Why it might win.** A cache hit costs a lookup instead of a search.
3. **Prototype.** `canon` subcommand (`src/canon.rs`): exact canonical form through the minlex solution grid (2 x 1296 x 9 candidate transformations, rows forced), clue mask carried along, automorphisms resolved by the smallest mask. A self-test against random transformations passes on 50 puzzles of every unique-solution dataset. `$B canon --dataset $D/<file> --golden bench/golden/full/<file>.sol --selftest 50`. Output in `results/canon.txt`.
4. **Numbers** (whole files; unbiased is a 50,000 stride sample).

 | dataset | puzzles | identical strings | puzzles equivalent to another under symmetry | distinct solution grids, literal | distinct solution grids up to symmetry | largest group of puzzles on one grid |
 |---|---:|---:|---:|---:|---:|---:|
 | kaggle | 100,000 | 0 | 0 | 100,000 | 99,999 | 2 |
 | unbiased (50,000) | 50,000 | 0 | 0 | 50,000 | 50,000 | 1 |
 | 17_clue | 49,158 | 0 | 0 | 48,505 (1.33% repeats) | 46,301 (5.81%) | 29 |
 | magictour | 1,465 | 0 | 2 (one pair) | 1,460 (0.34%) | 1,423 (2.87%) | 16 |
 | 1905_11+ | 48,766 | 0 | 0 | 47,920 (1.73%) | 43,881 (10.02%) | 12 |
 | 1106 | 375 | 0 | 0 | 325 (13.33%) | 308 (17.87%) | 12 |
 | serg (multi-solution) | 10,000 | 12 (6 pairs) | not computed | - | - | - |
 | gen_puzzles | 500,000 | 344 (172 pairs) | 763 have a unique solution; those sit on 179 grids | - | - | - |

 forum_hardest_1905 (2.1 million puzzles) was not computed. Canonicalisation cost here: 195-243 µs per puzzle, untuned; `tdoku_port` solves the same puzzles in 0.8-60 µs.
5. **Verdict: KILL as an algorithm, and a rule for the benchmark.**
 - Under the full symmetry group the standard datasets contain essentially no repeated puzzles: one pair in magictour and 172 literal pairs in gen_puzzles, at most 0.07% of any file. A canonical-form cache would hit on none of the others and costs more than solving.
 - What the files do contain is shared *solution grids* (13.3% literal repeats on 1106, 1.3%-1.7% on 17_clue and 1905_11+). A solver that remembers earlier solutions and tests them against the next puzzle's clues would get up to that fraction of first-solution answers for 81 comparisons. That is memoisation of the benchmark file, not solving, and it would not help limit 2 (idea 4).

 **Recommendation for the benchmark rules (for the auditor):**
 1. A solver must carry no information from one puzzle to the next. Enforce it rather than trust it: the reported numbers must be reproducible with every puzzle passed through an independent random symmetry transformation and the file order shuffled (`--permute <seed>` exists; add the shuffle). A random transformation destroys literal grid sharing, and recovering it needs a canonicalisation that costs more than the solve.
 2. Publish permuted results as the headline and the unpermuted ones beside them. This also removes the orientation bias measured in idea 3 (4%-6% fewer nodes for `tdoku_port` on the published orientation of 17_clue, 1905_11+ and 1106).
 3. State the redundancy table above next to the datasets. De-duplication is not needed: exact-equivalence redundancy is at most 0.07%.
 4. Canonical-form or solution caching, if anyone wants it, belongs in a separately labelled "batch" category whose timed region includes the cache and the canonicaliser; never in the per-puzzle tables.

---

## Idea 6. Other combinatorics literature

- **Unavoidable sets and hitting-set enumeration** (McGuire, Tugemann, Civario 2012). Built for the opposite question (which clue sets can have a unique completion on a *known* grid). The transferable part is tested in idea 4: the clue-free 4-cell rectangle test fires on 60.4% of serg, where the phase it would replace costs 0.64 nodes per puzzle. KILL.
- **Band tables of the 17-clue searches and of the grid count** (Felgenhauer and Jarvis 2005; Russell and Jarvis 2006; McGuire's checker). They index *solution grids* by band class to enumerate grids or clue sets; a single-puzzle solver has no grid to index until it is done. The per-digit part of that structure is what tdoku already holds (idea 1). Not built; reason as in 1.4.
- **ZDD/BDD compilation.** Compiling the constraint set of one puzzle into a decision diagram is a full search plus bookkeeping, and the diagram of the empty grid is far beyond memory (6.67 x 10^21 grids with little sharing between bands). The per-digit slice that *is* small, 46,656 templates as 6^6, is exactly idea 1's closure, which is where the one measurable effect came from. No evidence found of a competitive solver; not built.

---

## Validation status

- `bench/data/props`, limits 1 and 2, final binary: 33 engines, 66 of 66 "ok" (the last 66 lines of `results/props_validate_final.jsonl`; the first 46 are the earlier run, also all "ok").
- Node-count engines through the worker on the measured datasets, both limits: `results/validate_nodes_a..f.jsonl` 280 of 280 "ok" (20 engines x 7 datasets x 2 limits); `validate_nodes_g.jsonl` 32 of 32 (`tmple`, `vole`, `volx`, `volxe` on the four hard and medium sets); `validate_nodes_h.jsonl` 50 of 50 (`volr0`, `tmplevr`, `tdk_volume`, `tmplev`, `tevol0` on five sets); `validate_nodes_i.jsonl` 6 of 6 (`tmple` on serg, kaggle, gen_puzzles).
- Every timing line quoted has status "ok" in its invocation.
- Not validated by the worker: the `orient`, `canon`, `after1` and `tmplstats` subcommands (they are measurements, not solvers). `canon` has its own invariance self-test; `orient` and `after1` use `tdoku_port` / `LabState` searches whose counts match `tdoku_port`.
- Timing caveats:
- The machine was contended and timings were bimodal between invocations; ratios quoted "by best" are the lowest pass of each solver within one invocation.
- The `tmple` against `tdoku_port` result on 1106 was repeated in five invocations. The composition result has two invocations on 1106 and one on each other dataset.
- `src/tdk/` is a vendored copy of the engine's tdoku files (taken 13:19; `volume.rs` and `wide_x86.rs` at 14:08) and will drift from `engine/`.

## Summary

| # | idea | datasets helped | best measured ratio vs tdoku_port | verdict |
|---|---|---|---|---|
| 1a | band-level template elimination on tdoku's rule (`tmple`) | time: 1106 at limit 2 only; nodes: 1106 0.45x, 1905_11+ 0.51x, 17_clue 0.76x, magictour 0.87x | time 0.96x (best of passes, 5 of 5 invocations), 0.89x instructions; 1.03x-1.54x everywhere else; 1.15x-1.37x slower than the PR #14 port on the same file | KILL (narrow win, below the real bar) |
| 1b | the same on top of the PR #14 port (`tmplevr`) | nodes 0.68x / 0.64x of PR #14 on 1106 / 1905_11+ | 1.04x-1.58x slower than the port alone (8 of 8); instructions 1.06x-1.07x on the hard sets | KILL unless the elimination gets about 2x cheaper |
| 1c | cell-level template closure (`tmplq` and variants) | nodes 0.44x / 0.50x on the hard sets; time: none | 1.14x slower at best (1106, limit 2); instructions 1.07x at best | KILL |
| 1d | pairwise template intersection (`tmpl2`) | nodes 0.40x on 1106 against 0.44x without it | 932M pair tests per 375 puzzles | KILL |
| 1e | exact template counts as branching score (`volx`, `volxe`) | none | 1.4x-3.3x the nodes of the PR #14 rule | KILL |
| 1f | full template bitsets, whole-band filling tables | none shown | not built (cost argument, 1.4) | KILL |
| 2 | exact cover: DLX, dancing cells, bitset X | none | 2.7x-9.2x more nodes; real implementations 7x-14x slower | KILL |
| 3 | orientation choice / racing orientations | none | oracle of 8: 0.75x-0.83x nodes at limit 2; racing 2: 1.78x-1.85x | KILL |
| 4 | guided or restricted second search for limit 2 | none | best 1.36x more nodes and 2.1x more propagations than continuing | KILL |
| 4b | unavoidable-set shortcut for multi-solution puzzles | none | fires on 60.4% of serg; replaces 0.64 nodes per puzzle | KILL |
| 5 | caching by canonical form / shared grids | none legitimately | at most 0.07% equivalent puzzles; canonical form 195-243 µs | KILL; benchmark rule proposed |
| 6 | ZDD/BDD, hitting sets, band-class tables | none | not built (reasons given) | KILL |

Facts worth keeping for the engine work:
1. tdoku's band state is the product form of the 46,656 templates, so "band precomputation" is already in the representation.
2. Eliminating band configurations with no live single-digit template is the only stronger-propagation step measured here that halves nodes on the hard sets. It still gives 0.64x-0.68x on top of PR #14, with one elimination per 2.5-3 nodes, but at its present cost of roughly one node's time per call it loses.
3. 40%-49% of limit-2 time on the hard sets is the uniqueness proof, and no separate proof procedure beats continuing the search.
4. Orientation changes node counts by a median factor of 1.35-1.40 per hard puzzle at limit 2 and 5.0-5.5 at limit 1, so unpermuted benchmarks measure tie-breaking luck along with the solver.
5. The PR #14 port's time on forum_hardest_1106 differed by 18% between two processes of the same binary (42.4 and 50.0 µs best of passes). Any claim of a few percent on that file needs repeated invocations.
