# Round 2: where Sudoku Race's speed comes from (analyst hand-back, 2026-12-05)

Sudoku Race commit `aeb16ba`; instruction counts by callgrind on the `x86-64-v3` build; no cycle counts (the VM has no PMU).

## 1. Summary

1. **kaggle and gen.** Sudoku Race runs about 15% fewer instructions than apex on kaggle (1,885 vs 2,207 per puzzle) and about 19% fewer on gen (1,444 vs 1,792). It also gets about 1.2-1.3x more instructions per cycle. Its front end (MIT, its own code) keeps one 9-bit candidate mask per cell. It runs cheap naked-single sweeps that update band by band (each sweep uses results from earlier bands in the same sweep). Its hidden-single/locked-candidate step `logic()` runs only when a sweep changes nothing, and on kaggle that is 0.000 times per puzzle. apex instead runs about 856 instructions per round (apply + `band_logic` + bookkeeping) over 2.08 rounds.
2. **serg, limit 1.** It runs 3,345 fewer instructions per puzzle (11,175 vs 14,520, -23%). The saving comes from a second engine: a scalar engine in the JCZ style, taken from fastdoku, started directly from the front end's fixpoint. Handing over costs about 255 instructions, against apex's `inject` at 1,575. A guess with propagation costs about 1,190 instructions, against about 1,400 for a tdoku node.
3. **unbiased and 17_clue.** Instruction counts do not explain the gain. On 17_clue Sudoku Race runs 3.5% *more* instructions (12,329 vs 11,913) but is 23% faster (portable). On unbiased it runs 8.7% fewer but is 24% faster. The mechanism is the same front-end loop as in item 1, at higher IPC; it is not H2 or routing.
4. **Routing.** I rebuilt it in scratch with the routing trees removed. That changes instructions by only -0.7% to +3.3% (serg +3.3%, fresh multi-solution +2.6%), so its lead is in the kernels, not the trees. It holds on our freshly generated `props` puzzles (instruction ratio 0.86-0.94) and under `--permute` (+0.4% kaggle, +2.1% serg). It is fragile on puzzles with two equal clues in a unit: 2,048 instructions vs apex's 1,039.
5. **What to port.** (a) Its handover into a JCZ engine for stuck puzzles with at most 50 open cells: same idea as advisor PHASE1 item 1, now with measured evidence. (b) Its cell-major front end that tries naked singles first. That means replacing stage 1, not tuning it. Do not port the routing trees, its limit-2 (count) path, or `ternary_step`.

**Method.** callgrind on the portable build (x86-64-v3), with harness costs excluded. I built a line-tables copy in scratch; its counts are identical to the shipped binary (kaggle 2,207.3 vs 2,207; 1,884.6 vs 1,885). Costs were attributed per instruction address through the inline chain (`addr2line -i`). Each sample is 2n solves (qualification pass plus one pass). The harness adds about 114 instructions per puzzle for every solver (timers).

**Cycles cannot be measured here.** The VM has no PMU (dmesg: "no PMU driver, software events only") and `perf` is not installed. IPC ratios below are inferred from your measured times and my instruction counts, plus an `llvm-mca` model. I did no locked timing.

## 2. Tables (instructions per puzzle, portable build, limit 1)

### Q1 kaggle (20,000 puzzles)

| phase | apex | fastdoku | sudoku_race | diff (SR − apex) | technique / refs |
|---|---:|---:|---:|---:|---|
| adapter ASCII ↔ values | 0 | 88 | 67 | +67 | apex reads ASCII directly |
| input parse | 100 (`slices`, front.rs:903) | inside `jcz::run` | ≈101 `load()` (packed_cells.hpp:26-30) + 21 `clue_count` | +22 | SR: pshufb lookup into 16-bit lanes, 3 minirows × 4 lanes per row |
| state from clues | 26 (`root`, front.rs:923) | inside `jcz::run` | 59 (gridwave_bridge.cpp:325, 328-335) | +33 | |
| propagation | **1,782**: 2.08 rounds × ≈856 (apply 374, `band_logic` 1,008, run bookkeeping 390, fold 10); front.rs:614-657, 764-852 | `full_update` 3,405 + `jcz::run` self 1,367 (includes its setup) | **≈1,430**: 4.55 sweeps × ≈315, `logic()` 0.000 calls (gridwave_bridge.cpp:336-360; `whole()` / `single()` in packed_cells.hpp:11-25) | **≈ −350** | SR: naked singles only, band by band; hidden singles and locked candidates only on a stall (:361-363) |
| verify | 110 (`complete`) | – | ≈30-100 (:354) | ≈ −40 | |
| output | 168 (`format` + `slice_words`, front.rs:975) | – | 67 `save` (packed_cells.hpp:32) + 11 | ≈ −90 | SR: multiply by 4945, then a 16-entry pshufb lookup |
| entry / dispatch | ≈24 | – | ≈110 (entry.rs `run` 54, wrapper) | +86 | |
| **total** | **2,207** | **4,896** | **1,885** | **−322 (−14.6%)** | |

- The time ratio is 0.67 (portable), so instructions explain less than half of the gap. Implied IPC ratio SR/apex: kaggle 1.27, gen 1.19, unbiased 1.20, 17_clue 1.34, serg 1.07. The more of the work sits in the front end, the larger the IPC gap.
- `llvm-mca` (Sapphire Rapids model) on the hot loop bodies:
- apex, per register (148 instructions): IPC 2.44. Register dependencies are 53% of the bottleneck; the theoretical throughput bound is 29 cycles, the simulation gives 61.
- Sudoku Race, per band of a sweep (91 instructions): IPC 3.32. It is limited by execution ports, not dependencies.
- Its higher IPC is not explained by memory traffic or branches. callgrind simulation for Sudoku Race shows more memory ops (Dr 291 / Dw 174 vs apex 261 / 92) and more mispredicts (simulated 2.7 vs 1.5). Spills are not the cause on the portable build.

### Q1 gen (20,000 puzzles)

| phase | apex | fastdoku | sudoku_race | diff | technique |
|---|---:|---:|---:|---:|---|
| front end | ≈1,056: 1.11 rounds (slices 100, root 26, apply 199, `band_logic` 537, run 172) | `jcz::run` 1,354 (includes `full_update` 411) | ≈920: `grid_construct` 850, average 1.52 sweeps, most exit at the empty-cell test (:353) after 1 sweep; plus clue_count and entry | ≈ −136 | invalid grids rejected after one cheap sweep |
| stuck puzzles (2.4-2.8%) | stage 2 129 + stage 3 580 | triad 287 | `frontier_finish` 493 (2.44% of puzzles, ≈20.2k each vs apex ≈31.3k) | ≈ −216 | JCZ engine started from the front end's state |
| **total** | **1,792** | **1,708** | **1,444** | **−348 (−19%)** | |

### Q2 serg (5,000 puzzles; apex 6.79 nodes + tries per puzzle)

| phase | apex | fastdoku | sudoku_race | diff | technique / refs |
|---|---:|---:|---:|---:|---|
| front end | 2,132 (2.31 rounds) | – (starts from the clues) | 2,860: `grid_construct` self 2,267 (2.78 sweeps + 1.81 `logic()` calls) + 570 export and routing features (`export_state`, gridwave_bridge.cpp:300-317) | **+728** | |
| stage 2 | 432 (only 3.2% pass the `min_new = 6` gate, mod.rs:196) | – | – | −432 | |
| handover | **1,806** (`inject` 1,575, search.rs:177 + `solve_boards`) | – | **≈255** (`from_stable` 40 + `finish_propagated` 215; frontier_old_plain.rs:1191-1195 copies 27 band words plus unsolved/pairs with dirty = 0, no re-propagation) | **−1,551** | |
| search | 9,553 (box_restrict 5,428, band_eliminate 1,800, count_solutions 1,611, choose_volume 577, extract 135) | 12,350 (`full_update` 10,508 over 7.37 calls ≈ 1,425 each) | ≈8,000: routes 88.4% `frontier_old_plain`, 8.2% `jcz::from_stable`, 3.4% `prices_native` (triad). `full_update` ≈ 6,600 over 5.53 calls ≈ 1,190 each; descend 500 | **≈ −1,550** | scalar band-word engine with a guess budget |
| unattributed | | | | ≈ −700 | not split |
| **total** | **14,520** | **12,438** | **11,175** | **−3,345 (−23%)** | instruction ratio 0.77 vs time ratio 0.72-0.74: mostly explained by instruction count |

- The JCZ-style engine (`frontier_old_plain`, derived from fastdoku's jcz.rs) handles about 88% of serg puzzles.
- A guess with propagation there costs about 1,190 instructions. Apex's round-based stage-2 guess costs about 2,700 (PHASE1 figure); a tdoku node costs about 1,400 plus a one-off inject of 1,575.

### Q3 unbiased and 17_clue (5,000 puzzles each)

| dataset | apex (stage 1 / 2 / 3) | fastdoku | sudoku_race | diff |
|---|---|---:|---|---:|
| unbiased | 11,794 (about 5,840 in 6.61 rounds / 4,793 / 1,073) | 11,475 | 10,769: front 6,383 (11.69 sweeps + 3.93 `logic()` calls); 53.9% go on to search (37% `frontier_old_plain`, 10% jcz) | −1,025 (−8.7%); time −24% |
| 17_clue | 11,913 (8,866 in 10.27 rounds / 2,197 / 825) | 11,850 | 12,329: front 10,140 (17.15 sweeps + 7.06 `logic()` calls); 76% finish in the front end | **+416 (+3.5%)**; time −23% |

- Same mechanism as Q1: a front-end loop that runs more but cheaper, higher-IPC steps.
- Its deduction power is similar to apex's. `logic()` (gridwave_bridge.cpp:73-100) does row/column/box hidden singles plus locked candidates through `transversal`.
- It is not the H2 root filter: H2 is not in the released build (docs/SEARCH-RULES.md:9-11), and `compact::filter` costs ≤ 103 per puzzle on these sets.

## 3. What to port, ranked

**1. JCZ second engine for stuck puzzles with at most 50 open cells, entered from the front end's fixpoint without re-propagation.**
- Gain: serg limit 1 about −20 to −23%. Evidence: −3,345 instructions measured on the Sudoku Race side, of which handover −1,551 and search −1,550.
- Also gen: stuck puzzles cost ≈20.2k vs ≈31.3k.
- Limit 2: use fastdoku's JCZ count (serg L2: fastdoku 13,857 vs apex 16,717 vs Sudoku Race 23,893).
- Hard sets: no cost when gated (open ≤ 50, budget 16; magictour and 1905 are mostly above 50 open). Unmeasured on our engine.
- WebAssembly: yes, it is scalar u32.
- Source: `src/challenger/src/frontier_old_plain.rs` (from_stable :1191, update_subband hot lines :733/737), derived from fastdoku `src/jcz.rs`. Keep the fastdoku BSD-2 notice and Sudoku Race's MIT notice (Copyright (c) 2026 Jaykob Detar). Cleaner alternative: hydrosudoku subband.rs (BSD-2), as PHASE1 proposed.
- Size: about 1,100 lines, plus a transposed copy from `Boards` (same 27-bit band words).

**2. Cell-major front end: naked singles first, band by band, `logic()` only on a stall.**
- Gain: kaggle up to −30% time (measured gap 0.67-0.71; 15% instructions plus IPC), gen about −8% (front-end share), 17_clue and unbiased about −15 to −20% (time; instructions flat or up).
- Hard sets: the front end is under 2% of 1106 cost, so ±1-2% (unmeasured). It needs a converter from cell masks to apex's `Boards` or to triad state. Sudoku Race's own handover costs 500-570 per puzzle on serg.
- WebAssembly: not directly. A row is 12 × 16-bit lanes = 192 bits, so a 128-bit port needs two v128 per row, and `whole()` / `permute4x64` must be redone. pshufb maps to `i8x16.swizzle`; the shifts are by constants (allowed). `pext` appears only in export (`live_cells` / `plane_slice`, gridwave_bridge.cpp:118-162) and can be replaced by movemask plus shuffles. The wasm gain is unmeasured.
- Source: gridwave_bridge.cpp:17-100 and 321-364, packed_cells.hpp. These are Sudoku Race's own files, MIT; keep the MIT notice.
- Size: about 450 lines C++ → Rust, plus converters; 1-2 weeks.

**3. Early exit for invalid grids after the first elimination** (already in REPORT item 3). gen front end ≈ −136 instructions measured on Sudoku Race. Keep apex's duplicate-clue test: Sudoku Race costs 2,048 vs apex 1,039 on the `conflict` puzzles. Our own code; WebAssembly yes.

**Do not port:**
- the routing trees (≤ 3.3% of instructions, see Q4);
- the count path `count_challenger` (entry.rs:113-128), which uses the triad count with per-node `ternary_step` + `compact::filter` (≈4,800 of 23,893 per serg L2 puzzle);
- `restrict_house` (symbol_order.hpp), which is pruning valid only for the first solution.

**Architecture recommendation.**
- apex's whole-board digit-major round evaluates every rule for every digit each round, and the model shows it is limited by dependency chains (IPC 2.44). Each round still costs about 560 before any band logic (apply + count + bookkeeping), against about 315 for a whole sweep in Sudoku Race. I would not expect apex's current front end to reach Sudoku Race's speed through local changes. A "naked-only round first" variant in apex's representation is untested.
- The realistic route is what Sudoku Race's structure shows: a cell-major front end for easy and mid puzzles, a JCZ engine for stuck puzzles with at most 50 open cells, and the tdoku/PR #14 stage 3 for hard ones.
- Do item 1 first: it is wasm-safe and independent of item 2.

## 4. In-sample or fragile parts of its lead

- **Routing trees are hard-coded thresholds.** gridwave_bridge.cpp:309-310 and search_choice.hpp:114ff. Features: clues, open cells, logic rounds, sweeps, first/second-sweep gains, per-band open counts, minirow-arrangement counts, digit widths.
- **The fitting is not documented.** NOTICE says "No external puzzle corpus, trained lookup, research ledger, or binary is shipped."
- **Fresh puzzles, in its docs.** docs/SEARCH-RULES.md:3: "H2 + PR was fastest on the nine public collections combined, but it was consistently slower on the fresh mixed set." README.md:38: "The fastest variant on the weighted public benchmark lost on fresh puzzles, so it did not replace the default." docs/METHOD.md:3: "The training portions of the public corpora are not a blind holdout."
- **Measured: trees removed** (scratch build, fixed fastdoku-style routing). gen −0.7%, serg +3.3%, unbiased 0.0%, 17_clue +0.6%, props unique −0.2%, props multi +2.6%. The lead is in the kernels.
- **Fresh `props` puzzles** (instructions per puzzle, Sudoku Race vs apex vs fastdoku):

| props kind | sudoku_race | apex | fastdoku | SR/apex |
|---|---:|---:|---:|---:|
| unique | 7,993 | 8,520 | 9,436 | 0.94 |
| multi | 23,366 | 27,272 | 18,895 | 0.86 |
| loose | 17,188 | 19,391 | 13,927 | 0.89 |
| deep0 | 7,278 | 8,298 | 7,863 | 0.88 |
| conflict | 2,048 | 1,039 | 607 | **1.97** |

- On multi and loose, fastdoku is cheaper than both.
- **`--permute 20261205`** (Sudoku Race): kaggle 1,878 → 1,886, serg 10,636 → 10,860. Orientation is not being exploited.
- **Tuned constants:** GRID_LIMIT 20 (gridwave_bridge.cpp:3) and HYBRID 50/16 (lib.rs:585/588).

## 5. Why it loses on hard sets and at limit 2

- **Hard sets.** On 1106 limit 1 it runs *fewer* instructions: 162,112 vs apex 175,427 vs fastdoku 215,777. Its main costs there are triad `band_eliminate_full` ≈83k, `strength_scalar` 28.5k and `compact::filter` + `ternary_step` 18k. Apex's main costs are `choose_volume` 52.7k and `box_restrict` 101k. That fits the portable ratio of 0.98.
- Its loss on the tuned build (1.04-1.14) is consistent with its intrinsics being fixed at 256 bits while apex's stage 3 uses AVX-512 in the tuned build. I did not measure this (no cycles, no AVX-512 in valgrind). magictour (1.09 portable) was not dissected.
- **Limit 2.** `count_challenger` drops the JCZ engine and routing and runs the triad count from the front-end planes, with a branching-digit filter at every node. serg L2: 23,893 instructions vs apex 16,717 vs fastdoku 13,857. That is the reason it loses on serg and unbiased at limit 2.
- What not to copy: its limit-2 path and the per-node filter.

## 6. Not determined, and files left

**Not determined:**
- Cycles or IPC directly (no PMU). The IPC figures are inferred and modelled.
- Whether apex could get within reach with naked-only rounds in its own representation (not tested).
- The WebAssembly cost of the cell-major layout.
- magictour and 1905 dissection.
- Tuned-build instruction counts.
- `bench/data/mixed`: not run. It is a reshuffle of public sets 0-6, so it adds no fresh evidence; `props` was used instead.
- Locked timing: none done.

**Files**, all in `/tmp/claude-0/s/643369357025/scratchpad/round2/dissect/`:
- `cg/`: shipped-binary callgrind for kaggle, gen and serg, three solvers.
- `cgd/`: line-tables build runs; each `*.attr.pkl` maps addresses to costs and inline chains.
- `cgp/`: props, permuted, ablation, serg L2 and 1106 runs.
- `sim/`: branch and cache simulation.
- `mca/apex_reg.s`, `mca/sr_band.s`: inputs to the llvm-mca model.
- Scripts: `cg.sh`, `cgd.sh`, `cgp.sh`, `attr.py`, `phase.py`, `apexstage.py`, `srphase.py`, `srfn.py`, `calls.py`, `addrs.py`, `summ.py`.
- `comp/` + `tgt/`: line-tables copy of the harness (the emit_cover output was reused, not re-run).
- `srcopy/` + `comp_abl/` + `tgt_abl/`: Sudoku Race with the routing trees removed (marked `ABLATION` in gridwave_bridge.cpp).
- `props/`: `bench/data/props` split by kind, with golden files.

Nothing was edited in `/home/user/sudoku-solver-rust` or the `wt-*` worktrees. All work ran under `taskset -c 0-2`.
