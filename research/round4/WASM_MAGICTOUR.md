# Round 4: where `apex` loses time on magictour in WebAssembly, and a wasm-only change

Question: in the browser `apex` (wasm simd128) is level with tdoku's wasm build on
`puzzles3_magictour_top1465` at limit 1 and 6% to 16% slower than our own `tdoku_port` in the
same module; natively it is the other way round. Where does the time go, and is there a
wasm-only change that makes `apex` at least 4% faster on magictour limit 1 without costing
more than 2% on the other four datasets at either limit, and without touching native builds?

## 1. Answer

- **Where the time goes.** On magictour 82% (limit 1) and 86% (limit 2) of `apex`'s time in
  wasm is the stage 3 search, and 30% of the total is one function: the branch-volume chooser
  (`choose_volume`, the rule of D15). One chooser call costs 0.49 to 0.56 µs in Node 22; a
  whole search node under tdoku's rule costs 0.82 to 0.98 µs. The rule saves 33% to 41% of the
  stage 3 nodes, which is less than it costs: on every dataset that needs search, `apex` with
  tdoku's rule (`apex_cheap`) is as fast or faster in wasm. Natively the same switch is 7% to
  30% slower on magictour and the two hard sets (section 6.4), so the native default is right
  and the wasm build inherited a rule that does not pay there.
- **Stages 1 and 2, the hand-over, the template step and the front end are not the problem.**
  Skipping stage 2, changing its gate or budget, switching the template step off and
  re-propagating the injected state each move magictour by less than 3%, all ties
  (section 3.3).
- **Change made (wasm only).** `Config::DEFAULT.policy` is `Policy::Cheap` when
  `target_arch = "wasm32"` and stays `Policy::VolumeIfRootWeight(120)` everywhere else
  (`engine/src/apex/mod.rs`). No threshold is involved. Shipping builds, Node 22,
  3 invocations, old default → new default:

  | dataset | limit 1 | limit 2 |
  |---|---|---|
  | magictour_top1465 | 7.15 → 6.32 µs (0.894, 0.890) | 10.48 → 10.16 µs (0.969, 0.970) |
  | kaggle | 0.39 → 0.40 µs (1.002, 1.003) | 0.40 → 0.40 µs (0.991, 1.005) |
  | 17_clue | 2.00 → 2.00 µs (0.998, 0.997) | 2.17 → 2.18 µs (1.006, 1.008) |
  | forum_hardest_1106 | 30.26 → 28.81 µs (0.959, 0.958) | 59.66 → 50.42 µs (0.856, 0.855) |
  | forum_hardest_1905_11+ | 19.93 → 18.51 µs (0.938, 0.940) | 34.98 → 32.54 µs (0.944, 0.944) |

  (µs per puzzle: floor of 3 invocations; in brackets the middle of the three per-invocation
  floor ratios, then of the three median ratios.) Magictour limit 1 is 10.6% faster (the three
  invocations: 0.884, 0.894, 0.920); no dataset is slower by 2% (largest middle ratio 1.008,
  17_clue limit 2). `apex` is then level with `tdoku_port` on magictour in the same module
  (6.32 against 6.43 µs at limit 1, 10.16 against 10.04 µs at limit 2: ties) and 1.5 to 3.0
  times faster on the other four sets.
- **Browsers** (sections 6.2, 6.3): Chromium 158: magictour limit 1 0.919 (floor) / 0.906
  (median), no dataset above 1.012. Firefox 161: magictour limit 1 0.924 / 0.923; magictour
  limit 2 and 1106 limit 1 unchanged (1.005 / 1.001 and 1.003 / 1.001); 17_clue limit 2
  costs 0.5% to 2.0% there (5 invocations of 25 passes; the 3-invocation series of 6.2 has
  1.024 by the floor and 1.012 by the median; Chromium 0.8% to 1.2%, Node 0.4% to 0.9%): the
  one benchmark cell that gets slower, and in Firefox it is at the 2% limit.
- **What it costs.** The search tree in wasm is no longer the native tree. Mean node counts
  rise by 49% to 70% on the three search-heavy sets and the distribution gets a longer tail:
  the largest node count of a magictour puzzle at limit 1 goes from 48 to 172, of a 1106
  puzzle at limit 2 from 88 to 277 (section 5.3). On the tenth of each set that is hardest
  for tdoku's rule the new default is 1.28 to 1.56 times slower; on the tenth that is hardest
  for the volume rule it takes 0.60 to 0.85 of the time. Whole-set times include both.
- **The closest alternative** is the volume rule only at nodes with at least 140 band
  configurations left (`apex_w140`, one line in the same place). On the five benchmark sets
  the two are level within the 4% tie rule in most cells: `apex_w140` gains less on magictour
  limit 1 (0.920 Node, 0.928 Chromium, 0.957 Firefox, against 0.890, 0.900, 0.922) and on
  many-solution inputs, more on 1106 limit 1 and, in Firefox, on 1905_11+; it has no slower
  cell and a shorter tail; its threshold was picked on these datasets and confirmed on the
  held-out sets in Node. Section 7 gives both sets of numbers; the commit implements
  `Policy::Cheap`.
- **Other alternatives measured and not chosen** (section 4): the round-3 chooser kernel as
  wasm default (`chooser: 1`, same tree as native: 0.953 on magictour limit 1, 0.94 on the
  hard sets); `apex_w130`, `apex_w150`, `apex_w160`; root-weight gates 140 to 999; volume
  after k failures or after k nodes; volume for the first k nodes; a rewrite of the chooser's
  hot kernel for V8 (within 3% of the round-3 kernel, not kept).

## 2. Method

- Machine: 4 vCPUs, Intel Xeon 2.30 GHz, shared. Every timed run:
  `flock /tmp/sudoku-bench.lock taskset -c 3 ...`, one hold of the lock per group of
  dataset x limit jobs, 5 to 37 s per hold. Builds, tests, node counts: `taskset -c 0-2`.
- Node v22.23.5 (V8 12.4.254.21). Chromium: Chrome for Testing 158.0.8127.88, `--headless=new`.
  Firefox 161.0.1, `--headless`. rustc 1.97.0, flags of `engine/build_wasm.sh`
  (`+simd128,+bulk-memory,+sign-ext,+nontrapping-fptoint`).
- Timing loop (`wasm_magictour/wb.mjs`): one module instance per invocation; per job the
  puzzles are copied into wasm memory (`batch_reserve`) and a pass is one `solve_batch` call
  over the whole set; 3 warm passes per variant, then 7 to 25 timed passes (given in the job
  spec), the variants interleaved pass by pass with the order rotated every pass. Floor =
  fastest pass, median = median pass, µs per puzzle. `bw.mjs` is the same loop inside a page
  (cross-origin isolated; a pass is repeated until it lasts 30 ms; 5 s of solving before the
  first job of a page so that Firefox has finished its optimising tier).
- Every matrix below was run as 3 separate invocations (a, b, c) unless its heading says 1.
  Cell format: floor tables give the smallest of the 3 invocation floors, median tables the
  middle of the 3 invocation medians, in µs per puzzle; in brackets the middle of the three
  per-invocation ratios to the first row, each ratio taken inside one invocation; `!` = the
  three ratios span more than 0.03. A difference under 4% is a tie on this machine.
- Datasets as the browser harness uses them: `mt` = magictour_top1465 (all 1,465), `kag` =
  kaggle, `k17` = 17_clue, `h1905` = forum_hardest_1905_11+ (first 2,000 each), `h1106` =
  forum_hardest_1106 (all 375). L1 / L2 = limit 1 / limit 2.
- Held-out sets (`gen.mjs`, `top.mjs`, `stride.mjs`; the files themselves are not in git):
  `mtp`, `k17p`, `h1106p`, `h1905p` = the same puzzles under a random validity-preserving
  transformation (digits, rows in bands, bands, columns in stacks, stacks, transpose);
  `mtm1` = magictour with one clue removed per puzzle (1,462 of 1,465 have several
  solutions); `serg2k`, `unb2k`, `gen2k` = first 2,000 of serg_benchmark, unbiased,
  gen_puzzles; `kags`, `unbs`, `k17s`, `h1905s`, `sergs`, `gens`, `h1905fs` = 2,000-puzzle
  stride samples of kaggle, unbiased, 17_clue, 1905_11+, serg, gen_puzzles and the full
  forum_hardest_1905; `*top` = the tenth of a set with the most nodes under `apex_cheap` at
  limit 2, `*topv` = the tenth with the most nodes under `apex_rw120`.
- Modules: `ship0` = build of the parent commit 1419a9f (sha256 aebc3d62..., the module that
  was in `engine/npm`); `new1` = build of this commit (sha256 26645bec..., byte-identical to
  the `engine/npm/sudoku_engine.simd.wasm` committed here); `lab1` to `lab4` = parent commit
  built with `--features lab` (run-time `by_name`, section 9) plus the experiment-only
  patches in `wasm_magictour/lab/`. The same engine in a lab module and in the shipped module
  differs by -1% to +2% (rows `ship0:apex` and `lab2:apex` of table 4.1).
- Variant names (`engine/src/apex/mod.rs`, `variant`): `apex` = default, which is `rw120` in
  `ship0` and the lab modules; `apex_cheap` = tdoku's rule at every node; `apex_rw<N>` =
  volume rule if the root has at least N band configurations left, or after a failed branch;
  `apex_vol` = volume always; `apex_vf<k>` / `apex_vn<k>` = volume after k failed branches /
  after k nodes; `apex_w<k>` = volume at nodes with at least k configurations left; `_cv1` =
  round-3 chooser kernel; `_nob` = no stage 2; `_o<n>` / `_b<n>` = stage 2 gate / budget;
  `_te999` = no template step; `_rp` = re-propagate the injected state; `search_<rule>` =
  stage 3 alone, started from the clues; lab only: `apex_fn<k>` = volume for the first k
  nodes of a puzzle, `apex_burn0` / `apex_burn1` = tdoku's rule, with the chooser (kernel
  0 / 1) called and its result discarded at every entry of the search function, `_stop1` /
  `_stop2` / `_stop3` = return after stage 1 / after stage 2 / after injection and the
  template step.

## 3. Decomposition

### 3.1 Stages (Node 22, lab2, floor µs per puzzle, 3 invocations)

| | mt L1 | mt L2 | k17 L1 | k17 L2 | h1106 L1 | h1106 L2 | h1905 L1 | h1905 L2 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|
| stage 1 only (`apex_rw120_stop1`) | 0.60 | 0.62 | 1.60 | 1.60 | 0.29 | 0.30 | 0.19 | 0.19 |
| + stage 2 (`_stop2`) | 1.04 | 1.23 | 1.83 | 1.92 | 0.30 | 0.30 | 0.19 | 0.18 |
| + injection and template step (`_stop3`) | 1.30 | 1.50 | 1.85 | 1.93 | 1.71 | 1.66 | 1.56 | 1.56 |
| whole engine (`apex`) | 7.24 | 10.52 | 2.00 | 2.15 | 30.37 | 58.33 | 19.50 | 35.75 |
| stage 3 search, by difference | 5.94 (82%) | 9.02 (86%) | 0.15 (8%) | 0.22 (10%) | 28.65 (94%) | 56.67 (97%) | 17.94 (92%) | 34.18 (96%) |
| `tdoku_port`, whole | 6.57 | 9.84 | 3.22 | 3.33 | 48.46 | 85.52 | 27.99 | 56.16 |

(Tables 4.1 and 4.1b; the `_stop1` and `_stop2` cells of the two hard sets are from the
second series.) Kaggle: every puzzle is solved by stage 1 (0 nodes, 0.40 µs); all variants are
within noise there. On magictour stage 2 costs 0.44 µs (limit 1) and 0.61 µs (limit 2) per
puzzle and spends 0.59 and 0.62 nodes per puzzle; injection plus the template step cost
0.26 µs. On the hard sets stage 2 does not run (more than 50 undecided cells) and injection
plus the template step cost 1.4 µs.

### 3.2 Stage 3: the chooser

Counts are per puzzle and exact (untimed counting builds, `lab/patch_cnt.py`); times are
floors from table 4.1. "µs per call" = (`apex_burn0` or `apex_burn1` minus `apex_cheap`)
divided by the number of entries of the search function under tdoku's rule, i.e. the cost of
one discarded chooser call on the same tree. "chooser µs" = calls under `rw120` times the
kernel-0 cost per call (measured on the other tree, so an estimate).

| set | limit | apex µs | stages 1+2+inject+template µs | stage 3 µs | nodes rw120 / cheap (stage 3) | chooser calls rw120 | µs per call v0 / cv1 | chooser µs (share of apex) | µs per node, cheap tree | µs per node without the chooser, rw120 tree | apex_cheap µs |
|---|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| mt | 1 | 7.24 | 1.30 | 5.94 | 3.62 / 5.77 | 4.42 | 0.486 / 0.394 | 2.15 (30%) | 0.898 | 1.046 | 6.48 |
| mt | 2 | 10.52 | 1.50 | 9.02 | 5.10 / 8.66 | 5.89 | 0.531 / 0.432 | 3.13 (30%) | 0.979 | 1.156 | 9.98 |
| h1106 | 1 | 30.37 | 1.71 | 28.65 | 19.09 / 32.48 | 20.09 | 0.563 / 0.468 | 11.32 (37%) | 0.823 | 0.908 | 28.44 |
| h1106 | 2 | 58.33 | 1.66 | 56.67 | 38.62 / 57.71 | 39.62 | 0.531 / 0.431 | 21.03 (36%) | 0.832 | 0.923 | 49.68 |
| h1905 | 1 | 19.50 | 1.56 | 17.94 | 11.66 / 18.69 | 12.66 | 0.504 / 0.415 | 6.38 (33%) | 0.889 | 0.991 | 18.17 |
| h1905 | 2 | 35.75 | 1.56 | 34.18 | 20.71 / 32.53 | 21.71 | 0.524 / 0.430 | 11.38 (32%) | 0.982 | 1.101 | 33.50 |

- The chooser is 30% of `apex`'s time on magictour and 32% to 37% on the two hard sets.
- The volume rule cuts stage 3 nodes by 37% and 41% (magictour), 41% and 33% (1106), 38% and
  36% (1905_11+), and its nodes are each 10% to 18% more expensive even without the chooser
  (last two µs-per-node columns), so the net is negative on all six rows.
- Break-even: with these node counts `rw120` would equal `apex_cheap` if the chooser were
  cheaper by 35% (mt L1), 17% (mt L2), 17% (1106 L1), 41% (1106 L2), 21% (1905 L1), 20%
  (1905 L2). The round-3 kernel (`_cv1`) is 17% to 19% cheaper per call, which is why
  `apex_rw120_cv1` lands between the two (table 4.2).
- The same tree with the chooser called and discarded (`apex_burn0`): magictour 6.48 → 9.70 µs
  (limit 1), 9.98 → 15.04 µs (limit 2); 1106 28.44 → 47.30 and 49.68 → 80.85 µs.

Why the call is expensive in V8 (`node --no-liftoff --print-wasm-code`, `pc.mjs`,
`pcstat.py`; optimised x86-64 code of the wasm module):

- `choose_volume` (kernel 0): 3,699 instructions of straight-line code, 43 calls, 366 loads
  from and 178 stores to the stack frame. 15 of the calls are `memory.fill` of 96 to 288
  bytes (zero-initialised arrays of vectors): with `+bulk-memory` LLVM emits `memory.fill` /
  `memory.copy` for anything larger than one store, and V8 compiles each as an out-of-line C
  call (about 18 instructions of set-up plus the callee).
- Every `i8x16.shuffle` control and every `v128.const` is rebuilt at each use from two 64-bit
  immediates (4 to 5 instructions: `movq imm64`, `vmovq`, `movq imm64`, `vpinsrq`); a swizzle
  with a computed index costs `paddusb` + `pshufb`.
- `choose_volume_r3` (kernel 1): 5,125 instructions, 19 calls (5 `memory.fill`), 839 stack
  loads and 506 stack stores: fewer calls, more spills.
- A rewrite of the kernel's `crossing_sets` for wasm that avoids every fill and reads its
  shuffle controls from memory (`lab/patch_k1.py`; both kernels run side by side on 15 sets
  without a difference, node counts identical) compiled to 6,953 instructions of which 2,784 are
  `vmovups` spills, and measured +1% to -2% on `apex_rw120_cv1` and -1% to -3% on
  `apex_burn1` (table 4.5, 1 invocation: ties). Not kept.

There is no PMU on this VM, so the split inside the chooser is from the code dump, not from a
profile. Natively (section 6.4) the chooser is cheap enough for the rule to pay: `apex_cheap` ÷
`apex` is 1.07 to 1.30 on magictour and the hard sets.

### 3.3 The other hypotheses

Ratios to `apex` in the same module (floor ratio, median ratio), from table 4.1 (lab2,
3 invocations).

| hypothesis | variant | mt L1 | mt L2 | reading |
|---|---|---|---|---|
| (a) the volume chooser costs more than it saves | `apex_cheap` | 0.898, 0.892 | 0.948, 0.971 | confirmed (3.2) |
| (b) stage 2 is wasted on puzzles that need search | `apex_rw120_nob` | 1.024, 1.006 | 0.992, 0.993 | no: tie |
| | `apex_cheap_nob` against `apex_cheap` | 6.43 against 6.48 µs | 10.02 against 9.98 µs | no: tie |
| | `apex_rw120_o40` (gate 40 cells) | 1.012, 1.011 | 0.991, 0.999 | tie |
| | `apex_rw120_b8` (budget 8) | 1.013, 1.009 | 1.009, 1.007 | tie |
| (c) hand-over (injection) | `_stop3` minus `_stop2` | 0.26 µs (3.6%) | 0.27 µs (2.6%) | small |
| | `apex_rw120_rp` (re-propagate) | 1.010, 0.999 | 0.971, 0.989 | tie |
| (d) template step fires on magictour | `apex_rw120_te999` | 0.998, 0.995 | 0.995, 0.998 | no: tie |
| | `apex_cheap_te999` against `apex_cheap` | 6.33 against 6.48 µs | 9.98 against 9.98 µs | tie |
| (e) front end against tdoku's own initialisation | `apex_cheap_nob` against `search_cheap` | 6.43 against 6.40 µs | 10.02 against 9.86 µs | equal |

For (d): the template step is essential on the hard sets whatever the rule (`apex_rw120_te999`
1.393 / 1.378 on 1106, `apex_cheap_te999` 1.584 / 1.476), so it stays. For (e): on magictour
the front end plus injection costs what tdoku's initialisation costs and stage 2 pays for
itself, so `apex` with tdoku's rule equals `tdoku_port` there (6.48 against 6.57 µs). Removing
stages cannot make it faster than `tdoku_port` on this set; only a cheaper chooser or a better
rule could.

## 4. Variants

### 4.1 Verification matrix (Node 22, lab2 unless prefixed, 3 invocations)

Floor µs (ratio of floors):

| variant | mt L1 | mt L2 | kag L1 | kag L2 | k17 L1 | k17 L2 | h1106 L1 | h1106 L2 | h1905 L1 | h1905 L2 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| `lab2:apex` | 7.24 (1.000) | 10.52 (1.000) | 0.40 (1.000) | 0.40 (1.000) | 2.00 (1.000) | 2.15 (1.000) | 30.37 (1.000) | 58.33 (1.000) | 19.50 (1.000) | 35.75 (1.000) |
| `ship0:apex` | 7.16 (0.990) | 10.54 (1.001) | 0.40 (1.015) | 0.40 (1.002) | 2.05 (1.021) | 2.19 (1.017) | 29.72 (0.993) | 57.79 (0.994) | 19.29 (0.989) | 34.99 (0.990) |
| `lab1:apex` | 7.13 (0.997!) | 10.48 (0.996) | 0.40 (1.001) | 0.40 (0.999!) | 2.08 (1.022) | 2.18 (1.021) |  |  |  |  |
| `lab2:apex_cheap` | 6.48 (0.898) | 9.98 (0.948!) | 0.39 (1.005!) | 0.40 (1.003) | 2.05 (1.007) | 2.15 (1.015) | 28.44 (0.945) | 49.68 (0.852) | 18.17 (0.938) | 33.50 (0.946) |
| `lab2:tdoku_port` | 6.57 (0.908) | 9.84 (0.953!) | 1.22 (3.033!) | 1.19 (3.022!) | 3.22 (1.609) | 3.33 (1.550) | 48.46 (1.596) | 85.52 (1.481) | 27.99 (1.443!) | 56.16 (1.567) |
| `ship0:tdoku_port` | 6.58 (0.911) | 9.86 (0.951!) | 1.23 (3.054) | 1.20 (3.045!) | 3.26 (1.600!) | 3.29 (1.552) |  |  |  |  |
| `lab2:tdoku_volume` | 7.04 (0.977!) | 9.41 (0.923!) | 1.26 (3.135!) | 1.23 (3.143!) | 3.33 (1.654) | 3.39 (1.575) | 42.62 (1.405) | 74.58 (1.279!) |  |  |
| `lab2:search_cheap` | 6.40 (0.908!) | 9.86 (0.942) | 1.22 (3.024!) | 1.20 (3.025!) | 3.25 (1.617) | 3.32 (1.549!) |  |  |  |  |
| `lab2:search_rw120` | 7.24 (1.024!) | 10.14 (0.963) | 1.22 (3.016!) | 1.19 (2.989!) | 3.25 (1.613) | 3.32 (1.550!) |  |  |  |  |
| `lab2:apex_rw120_cv1` | 6.84 (0.965!) | 10.03 (0.953) | 0.40 (0.998) | 0.40 (1.007) | 2.05 (1.008) | 2.17 (1.007) | 28.45 (0.936) | 54.44 (0.933) | 18.27 (0.946!) | 33.59 (0.940) |
| `lab2:apex_cheap_nob` | 6.43 (0.901!) | 10.02 (0.952) | 0.40 (1.003) | 0.39 (0.999!) | 2.06 (1.015) | 2.18 (1.011) | 29.11 (0.952) | 49.86 (0.854) |  |  |
| `lab2:apex_rw120_nob` | 7.41 (1.024) | 10.35 (0.992) | 0.40 (0.998) | 0.39 (1.000!) | 2.05 (1.024) | 2.18 (1.015) |  |  |  |  |
| `lab2:apex_rw120_te999` | 7.22 (0.998) | 10.39 (0.995) | 0.40 (0.997) | 0.39 (0.991) | 2.05 (1.004) | 2.16 (1.005) | 42.55 (1.393) | 80.74 (1.378) |  |  |
| `lab2:apex_cheap_te999` | 6.33 (0.887!) | 9.98 (0.956) | 0.40 (1.000) | 0.39 (0.991) | 2.03 (1.001) | 2.18 (1.014) | 48.39 (1.584) | 86.19 (1.476) | 28.02 (1.438!) | 54.85 (1.568!) |
| `lab2:apex_rw120_rp` | 7.15 (1.010!) | 10.21 (0.971) | 0.39 (1.000!) | 0.40 (1.000) | 2.00 (0.992) | 2.13 (0.990) |  |  |  |  |
| `lab2:apex_cheap_rp` | 6.43 (0.912!) | 10.00 (0.951) | 0.40 (0.999) | 0.38 (0.991!) | 1.99 (0.996) | 2.14 (0.996) |  |  |  |  |
| `lab2:apex_vn8` | 6.52 (0.919!) | 10.30 (0.979) | 0.40 (0.998) | 0.39 (0.986) | 1.97 (0.988) | 2.15 (1.000) | 33.23 (1.096) | 61.14 (1.048) | 20.69 (1.061!) | 37.64 (1.074) |
| `lab2:apex_rw160` | 6.96 (0.972!) | 10.71 (1.018!) | 0.40 (0.999) | 0.39 (0.998) | 1.98 (0.992) | 2.15 (1.001) | 30.70 (1.025) | 59.65 (1.023) |  |  |
| `lab2:apex_rw999` | 6.97 (0.971!) | 10.78 (1.026) | 0.40 (0.999) | 0.40 (0.998) | 2.02 (0.991) | 2.16 (1.002) | 34.47 (1.129) | 61.97 (1.062) | 21.38 (1.096!) | 38.46 (1.076) |
| `lab2:apex_vol` | 7.16 (1.008!) | 10.39 (0.991) | 0.40 (0.999) | 0.40 (1.001) | 2.02 (1.006) | 2.16 (1.006) | 30.22 (0.996) | 58.16 (0.997) |  |  |
| `lab2:apex_burn0` | 9.70 (1.343!) | 15.04 (1.430) | 0.40 (0.998) | 0.40 (0.999) | 2.15 (1.055) | 2.29 (1.068) | 47.30 (1.548) | 80.85 (1.386) | 28.09 (1.460!) | 51.07 (1.453) |
| `lab2:apex_burn1` | 9.09 (1.274!) | 14.10 (1.341!) | 0.40 (0.998) | 0.39 (0.990) | 2.13 (1.044) | 2.28 (1.061) | 44.12 (1.455) | 75.01 (1.286) | 26.34 (1.374!) | 47.92 (1.361!) |
| `lab2:apex_rw120_stop1` | 0.60 (0.085) | 0.62 (0.059) | 0.40 (0.998) | 0.40 (1.000) | 1.60 (0.787) | 1.60 (0.744) |  |  |  |  |
| `lab2:apex_rw120_stop2` | 1.04 (0.143) | 1.23 (0.118) | 0.40 (0.998) | 0.39 (0.993) | 1.83 (0.902) | 1.92 (0.893) |  |  |  |  |
| `lab2:apex_rw120_stop3` | 1.30 (0.179) | 1.50 (0.145) | 0.39 (1.000) | 0.39 (1.001) | 1.85 (0.905) | 1.93 (0.898) | 1.71 (0.057) | 1.66 (0.028) | 1.56 (0.080) | 1.56 (0.045) |
| `lab2:apex_rw120_o40` | 7.33 (1.012) | 10.34 (0.991) | 0.40 (0.998) | 0.40 (0.998) | 2.06 (1.009) | 2.15 (1.002) |  |  |  |  |
| `lab2:apex_rw120_b8` | 7.33 (1.013) | 10.61 (1.009) | 0.40 (1.000) | 0.40 (1.000) | 2.02 (0.998) | 2.14 (0.996) |  |  |  |  |

Median µs (ratio of medians):

| variant | mt L1 | mt L2 | kag L1 | kag L2 | k17 L1 | k17 L2 | h1106 L1 | h1106 L2 | h1905 L1 | h1905 L2 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| `lab2:apex` | 7.52 (1.000) | 10.65 (1.000) | 0.41 (1.000) | 0.41 (1.000) | 2.06 (1.000) | 2.17 (1.000) | 30.68 (1.000) | 61.25 (1.000) | 20.41 (1.000) | 36.11 (1.000) |
| `ship0:apex` | 7.55 (1.004) | 10.65 (1.002) | 0.42 (1.009) | 0.42 (1.012) | 2.10 (1.022) | 2.21 (1.021) | 30.48 (0.994) | 60.64 (0.994) | 20.37 (0.996) | 36.23 (1.003) |
| `lab1:apex` | 7.59 (1.004) | 10.79 (1.005) | 0.42 (1.020!) | 0.42 (1.023) | 2.11 (1.023) | 2.21 (1.022) |  |  |  |  |
| `lab2:apex_cheap` | 6.69 (0.892) | 10.30 (0.971) | 0.41 (1.005) | 0.41 (1.006) | 2.09 (1.004) | 2.20 (1.018) | 29.39 (0.952) | 52.52 (0.857!) | 19.08 (0.937) | 33.94 (0.945) |
| `lab2:tdoku_port` | 6.78 (0.904) | 10.16 (0.958) | 1.24 (3.001!) | 1.23 (2.999!) | 3.33 (1.594!) | 3.36 (1.552!) | 48.73 (1.589) | 90.14 (1.479!) | 29.56 (1.449) | 56.49 (1.565) |
| `ship0:tdoku_port` | 6.79 (0.906) | 10.21 (0.957) | 1.25 (3.038) | 1.25 (3.036!) | 3.31 (1.598!) | 3.38 (1.556) |  |  |  |  |
| `lab2:tdoku_volume` | 7.34 (0.977) | 9.79 (0.924) | 1.29 (3.126!) | 1.28 (3.111!) | 3.41 (1.635!) | 3.41 (1.577!) | 43.41 (1.402) | 79.51 (1.305!) |  |  |
| `lab2:search_cheap` | 6.77 (0.904) | 10.18 (0.960) | 1.24 (2.993!) | 1.23 (2.997!) | 3.29 (1.593!) | 3.36 (1.549!) |  |  |  |  |
| `lab2:search_rw120` | 7.62 (1.014) | 10.53 (0.989) | 1.24 (3.000!) | 1.23 (2.999!) | 3.33 (1.595!) | 3.36 (1.552!) |  |  |  |  |
| `lab2:apex_rw120_cv1` | 7.19 (0.959) | 10.20 (0.958) | 0.41 (1.001) | 0.41 (1.006) | 2.08 (1.007) | 2.18 (1.008) | 28.73 (0.936) | 57.25 (0.935!) | 19.29 (0.942) | 33.96 (0.938) |
| `lab2:apex_cheap_nob` | 6.68 (0.889) | 10.13 (0.954) | 0.41 (1.001) | 0.41 (1.003) | 2.08 (1.007) | 2.19 (1.010) | 29.36 (0.952) | 52.50 (0.857) |  |  |
| `lab2:apex_rw120_nob` | 7.56 (1.006) | 10.59 (0.993) | 0.41 (1.002) | 0.41 (1.001) | 2.11 (1.024) | 2.19 (1.011) |  |  |  |  |
| `lab2:apex_rw120_te999` | 7.46 (0.995) | 10.70 (0.998) | 0.41 (1.000) | 0.41 (1.002) | 2.07 (1.002) | 2.18 (1.006) | 42.91 (1.394) | 84.07 (1.372) |  |  |
| `lab2:apex_cheap_te999` | 6.65 (0.886) | 10.28 (0.963) | 0.41 (1.001) | 0.41 (1.001) | 2.06 (0.999) | 2.19 (1.012) | 48.80 (1.583) | 90.68 (1.481) | 29.70 (1.448) | 57.23 (1.576!) |
| `lab2:apex_rw120_rp` | 7.47 (0.999) | 10.60 (0.989) | 0.41 (1.001) | 0.41 (1.003) | 2.04 (0.990) | 2.14 (0.989) |  |  |  |  |
| `lab2:apex_cheap_rp` | 6.77 (0.906) | 10.30 (0.969) | 0.41 (1.001) | 0.41 (0.999) | 2.05 (0.995!) | 2.16 (0.998) |  |  |  |  |
| `lab2:apex_vn8` | 6.86 (0.913) | 10.65 (0.997) | 0.41 (1.007) | 0.41 (1.001) | 2.05 (0.988) | 2.17 (1.000) | 33.73 (1.096) | 64.12 (1.048) | 21.94 (1.073) | 38.65 (1.075) |
| `lab2:apex_rw160` | 7.27 (0.969) | 11.11 (1.038) | 0.41 (1.000) | 0.41 (1.001) | 2.05 (0.993) | 2.18 (1.003) | 31.52 (1.027) | 62.48 (1.025!) |  |  |
| `lab2:apex_rw999` | 7.30 (0.971) | 11.15 (1.043) | 0.41 (0.998) | 0.41 (1.002) | 2.04 (0.990) | 2.18 (1.005) | 34.72 (1.128) | 65.18 (1.063) | 22.55 (1.102) | 39.54 (1.101) |
| `lab2:apex_vol` | 7.46 (0.995) | 10.63 (0.995) | 0.41 (1.001) | 0.41 (1.000) | 2.07 (1.001) | 2.18 (1.005) | 30.60 (0.997) | 61.09 (0.997) |  |  |
| `lab2:apex_burn0` | 10.00 (1.330) | 15.36 (1.439) | 0.41 (0.998) | 0.41 (1.000) | 2.19 (1.053) | 2.32 (1.071) | 47.79 (1.549) | 85.01 (1.388!) | 30.10 (1.460) | 53.20 (1.481) |
| `lab2:apex_burn1` | 9.41 (1.253) | 14.38 (1.346) | 0.41 (1.001) | 0.41 (1.000) | 2.16 (1.046!) | 2.30 (1.062) | 44.52 (1.447!) | 79.59 (1.292) | 27.81 (1.363) | 49.64 (1.382!) |
| `lab2:apex_rw120_stop1` | 0.63 (0.085) | 0.63 (0.060) | 0.41 (0.999) | 0.41 (0.999) | 1.63 (0.787) | 1.61 (0.746) |  |  |  |  |
| `lab2:apex_rw120_stop2` | 1.08 (0.144) | 1.28 (0.121) | 0.41 (1.000) | 0.41 (1.001) | 1.87 (0.903) | 1.93 (0.893) |  |  |  |  |
| `lab2:apex_rw120_stop3` | 1.35 (0.179) | 1.55 (0.145) | 0.41 (0.998) | 0.41 (1.001) | 1.87 (0.907) | 1.95 (0.899) | 1.76 (0.057) | 1.77 (0.029) | 1.64 (0.080) | 1.65 (0.046) |
| `lab2:apex_rw120_o40` | 7.56 (1.011) | 10.68 (0.999) | 0.41 (0.999) | 0.41 (0.999) | 2.09 (1.009) | 2.17 (1.002) |  |  |  |  |
| `lab2:apex_rw120_b8` | 7.58 (1.009) | 10.74 (1.007) | 0.41 (1.002) | 0.41 (1.001) | 2.06 (0.997) | 2.16 (0.996) |  |  |  |  |

Nodes per puzzle (stage 2 and stage 3 together; the shipped module does not export them):

| variant | mt L1 | mt L2 | kag L1 | kag L2 | k17 L1 | k17 L2 | h1106 L1 | h1106 L2 | h1905 L1 | h1905 L2 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| `lab2:apex` | 4.21 | 5.72 | 0.00 | 0.00 | 0.50 | 0.57 | 19.09 | 38.62 | 11.66 | 20.71 |
| `ship0:apex` |  |  |  |  |  |  |  |  |  |  |
| `lab1:apex` | 4.21 | 5.72 | 0.00 | 0.00 | 0.50 | 0.57 |  |  |  |  |
| `lab2:apex_cheap` | 6.36 | 9.28 | 0.00 | 0.00 | 0.60 | 0.70 | 32.48 | 57.71 | 18.69 | 32.53 |
| `lab2:tdoku_port` | 6.07 | 8.94 | 0.00 | 0.00 | 0.31 | 0.36 | 59.76 | 110.44 | 34.07 | 63.20 |
| `ship0:tdoku_port` |  |  |  |  |  |  |  |  |  |  |
| `lab2:tdoku_volume` | 3.84 | 5.05 | 0.00 | 0.00 | 0.19 | 0.20 | 30.48 | 54.55 |  |  |
| `lab2:search_cheap` | 6.07 | 8.94 | 0.00 | 0.00 | 0.31 | 0.36 |  |  |  |  |
| `lab2:search_rw120` | 3.84 | 5.27 | 0.00 | 0.00 | 0.21 | 0.24 |  |  |  |  |
| `lab2:apex_rw120_cv1` | 4.21 | 5.72 | 0.00 | 0.00 | 0.50 | 0.57 | 19.09 | 38.62 | 11.66 | 20.71 |
| `lab2:apex_cheap_nob` | 6.24 | 9.15 | 0.00 | 0.00 | 0.41 | 0.49 | 32.48 | 57.71 |  |  |
| `lab2:apex_rw120_nob` | 3.98 | 5.46 | 0.00 | 0.00 | 0.30 | 0.33 |  |  |  |  |
| `lab2:apex_rw120_te999` | 4.22 | 5.72 | 0.00 | 0.00 | 0.50 | 0.57 | 28.04 | 54.61 |  |  |
| `lab2:apex_cheap_te999` | 6.37 | 9.30 | 0.00 | 0.00 | 0.60 | 0.70 | 59.70 | 110.66 | 34.06 | 63.23 |
| `lab2:apex_rw120_rp` | 4.07 | 5.52 | 0.00 | 0.00 | 0.45 | 0.53 |  |  |  |  |
| `lab2:apex_cheap_rp` | 6.20 | 9.08 | 0.00 | 0.00 | 0.54 | 0.63 |  |  |  |  |
| `lab2:apex_vn8` | 5.67 | 7.82 | 0.00 | 0.00 | 0.52 | 0.62 | 24.34 | 43.59 | 15.63 | 25.40 |
| `lab2:apex_rw160` | 4.98 | 6.85 | 0.00 | 0.00 | 0.51 | 0.60 | 20.08 | 40.08 |  |  |
| `lab2:apex_rw999` | 5.03 | 6.93 | 0.00 | 0.00 | 0.51 | 0.61 | 23.89 | 43.14 | 14.77 | 24.43 |
| `lab2:apex_vol` | 4.17 | 5.66 | 0.00 | 0.00 | 0.50 | 0.57 | 19.09 | 38.62 |  |  |
| `lab2:apex_burn0` | 6.36 | 9.28 | 0.00 | 0.00 | 0.60 | 0.70 | 32.48 | 57.71 | 18.69 | 32.53 |
| `lab2:apex_burn1` | 6.36 | 9.28 | 0.00 | 0.00 | 0.60 | 0.70 | 32.48 | 57.71 | 18.69 | 32.53 |
| `lab2:apex_rw120_stop1` | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 | 0.00 |  |  |  |  |
| `lab2:apex_rw120_stop2` | 0.59 | 0.62 | 0.00 | 0.00 | 0.41 | 0.47 |  |  |  |  |
| `lab2:apex_rw120_stop3` | 0.59 | 0.62 | 0.00 | 0.00 | 0.41 | 0.47 | 0.00 | 0.00 | 0.00 | 0.00 |
| `lab2:apex_rw120_o40` | 3.98 | 5.46 | 0.00 | 0.00 | 0.42 | 0.49 |  |  |  |  |
| `lab2:apex_rw120_b8` | 4.02 | 5.49 | 0.00 | 0.00 | 0.41 | 0.46 |  |  |  |  |

### 4.1b The cells of the two hard sets left empty above (Node 22, lab2, 3 invocations)

Floor µs (ratio of floors), median µs (ratio of medians), nodes per puzzle:

| variant | h1106 L1 | h1106 L2 | h1905 L1 | h1905 L2 |
|---|--:|--:|--:|--:|
| `apex` | 28.85 (1.000) | 57.60 (1.000) | 19.32 (1.000) | 34.68 (1.000) |
| `tdoku_volume` | 40.93 (1.417) | 75.03 (1.296) | 27.16 (1.398) | 47.82 (1.386) |
| `search_cheap` | 46.38 (1.606) | 86.15 (1.489) | 28.70 (1.473) | 54.18 (1.563!) |
| `search_rw120` | 40.86 (1.414!) | 80.59 (1.399) | 27.60 (1.410!) | 51.38 (1.482) |
| `apex_rw120_nob` | 28.91 (0.999) | 57.38 (1.001) | 19.32 (0.999!) | 34.54 (0.996) |
| `apex_cheap_nob` | 27.54 (0.955!) | 49.29 (0.856) | 18.17 (0.939!) | 32.53 (0.938) |
| `apex_rw120_te999` | 40.30 (1.398) | 79.94 (1.388) | 27.03 (1.395!) | 50.94 (1.462!) |
| `apex_rw120_rp` | 29.19 (1.011) | 57.71 (1.005) | 19.64 (1.014!) | 34.95 (1.001) |
| `apex_cheap_rp` | 28.00 (0.966) | 49.61 (0.861) | 18.68 (0.952) | 33.04 (0.950) |
| `apex_rw120_stop1` | 0.29 (0.010) | 0.30 (0.005) | 0.19 (0.009) | 0.19 (0.005) |
| `apex_rw120_stop2` | 0.30 (0.010) | 0.30 (0.005) | 0.19 (0.010) | 0.18 (0.005) |
| `apex_rw120_o40` | 28.89 (1.000) | 57.32 (1.002) | 19.33 (0.999) | 34.79 (0.999) |
| `apex_rw120_b8` | 28.82 (0.999) | 57.50 (1.001) | 19.29 (0.999) | 34.90 (1.001) |

| variant | h1106 L1 | h1106 L2 | h1905 L1 | h1905 L2 |
|---|--:|--:|--:|--:|
| `apex` | 30.33 (1.000) | 60.82 (1.000) | 20.28 (1.000) | 35.68 (1.000) |
| `tdoku_volume` | 42.72 (1.417) | 78.41 (1.296) | 28.31 (1.386) | 50.14 (1.402) |
| `search_cheap` | 48.26 (1.603) | 90.33 (1.486!) | 29.56 (1.457!) | 56.32 (1.590) |
| `search_rw120` | 42.25 (1.406) | 84.27 (1.396) | 28.58 (1.406) | 53.55 (1.499) |
| `apex_rw120_nob` | 30.60 (1.004) | 61.09 (1.005) | 20.26 (0.999) | 35.71 (1.001) |
| `apex_cheap_nob` | 29.14 (0.958) | 52.00 (0.856) | 19.10 (0.936) | 33.91 (0.946) |
| `apex_rw120_te999` | 42.59 (1.397) | 84.10 (1.384) | 28.25 (1.393) | 53.36 (1.491!) |
| `apex_rw120_rp` | 30.84 (1.013) | 61.18 (1.005) | 20.57 (1.014) | 36.02 (1.010) |
| `apex_cheap_rp` | 29.45 (0.971) | 52.52 (0.860) | 19.36 (0.950) | 34.02 (0.956) |
| `apex_rw120_stop1` | 0.31 (0.010) | 0.31 (0.005) | 0.19 (0.009) | 0.20 (0.006) |
| `apex_rw120_stop2` | 0.31 (0.010) | 0.31 (0.005) | 0.20 (0.010) | 0.20 (0.006) |
| `apex_rw120_o40` | 30.49 (1.000) | 61.12 (1.005) | 20.26 (0.999) | 35.80 (1.002) |
| `apex_rw120_b8` | 30.47 (1.004) | 60.84 (1.000) | 20.31 (1.001) | 35.71 (1.016) |

| variant | h1106 L1 | h1106 L2 | h1905 L1 | h1905 L2 |
|---|--:|--:|--:|--:|
| `apex` | 19.09 | 38.62 | 11.66 | 20.71 |
| `tdoku_volume` | 30.48 | 54.55 | 19.48 | 33.42 |
| `search_cheap` | 59.76 | 110.44 | 34.07 | 63.20 |
| `search_rw120` | 28.04 | 54.55 | 18.27 | 33.42 |
| `apex_rw120_nob` | 19.09 | 38.62 | 11.66 | 20.71 |
| `apex_cheap_nob` | 32.48 | 57.71 | 18.69 | 32.53 |
| `apex_rw120_te999` | 28.04 | 54.61 | 18.26 | 33.42 |
| `apex_rw120_rp` | 19.09 | 38.62 | 11.66 | 20.71 |
| `apex_cheap_rp` | 32.48 | 57.71 | 18.69 | 32.53 |
| `apex_rw120_stop1` | 0.00 | 0.00 | 0.00 | 0.00 |
| `apex_rw120_stop2` | 0.00 | 0.00 | 0.00 | 0.00 |
| `apex_rw120_o40` | 19.09 | 38.62 | 11.66 | 20.71 |
| `apex_rw120_b8` | 19.09 | 38.62 | 11.66 | 20.71 |

### 4.2 Candidates (Node 22, lab4, 3 invocations)

Floor µs (ratio of floors):

| variant | mt L1 | mt L2 | kag L1 | kag L2 | k17 L1 | k17 L2 | h1106 L1 | h1106 L2 | h1905 L1 | h1905 L2 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| `apex` | 7.30 (1.000) | 10.28 (1.000) | 0.40 (1.000) | 0.40 (1.000) | 1.99 (1.000) | 2.12 (1.000) | 29.81 (1.000) | 59.01 (1.000) | 19.83 (1.000) | 34.26 (1.000) |
| `apex_cheap` | 6.46 (0.890) | 9.92 (0.965) | 0.40 (0.992) | 0.40 (0.999) | 1.97 (1.002) | 2.10 (0.997) | 28.65 (0.959) | 52.03 (0.864) | 18.59 (0.934) | 32.20 (0.943) |
| `apex_w140` | 6.71 (0.920) | 9.81 (0.981!) | 0.40 (1.003) | 0.40 (0.999) | 1.96 (0.989) | 2.08 (0.992) | 27.10 (0.909) | 54.78 (0.911) | 17.90 (0.902) | 31.61 (0.923) |
| `apex_w150` | 6.57 (0.899) | 9.91 (0.971) | 0.39 (0.990) | 0.40 (0.999) | 1.99 (1.002) | 2.13 (1.005) | 26.83 (0.892) | 52.03 (0.870) | 18.07 (0.911) | 31.74 (0.918!) |
| `apex_w140_cv1` | 6.71 (0.915) | 9.97 (0.971) | 0.39 (0.991) | 0.40 (0.998) | 1.97 (0.989) | 2.10 (0.986) | 27.33 (0.903) | 53.36 (0.896) | 17.73 (0.894) | 31.38 (0.908) |
| `apex_w150_cv1` | 6.47 (0.899) | 9.75 (0.969!) | 0.39 (0.991) | 0.40 (0.998) | 2.00 (1.003) | 2.12 (1.003) | 26.62 (0.893) | 51.85 (0.865) | 18.03 (0.902) | 32.40 (0.938) |
| `apex_rw120_cv1` | 6.94 (0.953) | 9.79 (0.958) | 0.39 (0.997) | 0.40 (0.999) | 1.97 (0.997) | 2.05 (0.985) | 27.94 (0.944) | 55.43 (0.942) | 18.33 (0.940) | 32.58 (0.942!) |
| `apex_fn4_cv1` | 6.88 (0.941) | 9.57 (0.943) | 0.40 (0.997) | 0.40 (0.998) | 1.98 (0.996) | 2.06 (0.991) | 27.65 (0.929) | 52.34 (0.870) | 17.51 (0.890) | 30.70 (0.897) |
| `tdoku_port` | 6.55 (0.900) | 9.87 (0.971) | 1.19 (2.990) | 1.21 (3.006!) | 3.16 (1.590) | 3.25 (1.537) | 47.40 (1.593) | 89.09 (1.491) | 29.41 (1.456) | 54.17 (1.581) |

Median µs (ratio of medians):

| variant | mt L1 | mt L2 | kag L1 | kag L2 | k17 L1 | k17 L2 | h1106 L1 | h1106 L2 | h1905 L1 | h1905 L2 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| `apex` | 7.60 (1.000) | 10.68 (1.000) | 0.41 (1.000) | 0.41 (1.000) | 2.06 (1.000) | 2.18 (1.000) | 30.82 (1.000) | 61.01 (1.000) | 20.47 (1.000) | 35.88 (1.000) |
| `apex_cheap` | 6.66 (0.887) | 10.23 (0.969) | 0.41 (0.997) | 0.41 (0.994) | 2.05 (0.996) | 2.19 (1.006) | 29.46 (0.957) | 52.30 (0.856) | 19.16 (0.936) | 33.90 (0.944) |
| `apex_w140` | 6.95 (0.918) | 10.36 (0.973) | 0.41 (0.998) | 0.41 (0.996) | 2.03 (0.984) | 2.15 (0.989) | 27.93 (0.909) | 55.08 (0.903) | 18.41 (0.900) | 33.00 (0.918) |
| `apex_w150` | 6.75 (0.898) | 10.29 (0.970) | 0.41 (0.994) | 0.41 (0.995) | 2.05 (0.996) | 2.18 (1.004) | 27.54 (0.895) | 52.97 (0.867) | 18.64 (0.912) | 33.29 (0.928) |
| `apex_w140_cv1` | 6.86 (0.914) | 10.28 (0.969!) | 0.41 (0.997) | 0.41 (0.998) | 2.02 (0.981) | 2.14 (0.985) | 27.70 (0.897) | 54.44 (0.891) | 18.32 (0.897) | 32.67 (0.910) |
| `apex_w150_cv1` | 6.73 (0.898) | 10.28 (0.970!) | 0.41 (0.995) | 0.41 (0.994) | 2.05 (0.995) | 2.18 (1.004) | 27.40 (0.889) | 52.69 (0.863) | 18.70 (0.914) | 33.33 (0.931) |
| `apex_rw120_cv1` | 7.17 (0.953) | 10.09 (0.956) | 0.41 (0.996) | 0.41 (0.999) | 2.04 (0.990) | 2.16 (0.991) | 28.92 (0.939) | 57.16 (0.935) | 19.37 (0.951) | 34.10 (0.952) |
| `apex_fn4_cv1` | 7.04 (0.936) | 9.96 (0.942) | 0.41 (0.996) | 0.41 (0.996) | 2.04 (0.988) | 2.16 (0.991) | 28.65 (0.932) | 52.71 (0.862) | 18.25 (0.897) | 32.38 (0.902) |
| `tdoku_port` | 6.79 (0.901) | 10.20 (0.958) | 1.23 (2.974) | 1.23 (2.964) | 3.26 (1.580) | 3.34 (1.534) | 49.09 (1.587) | 90.09 (1.476) | 29.87 (1.456) | 56.43 (1.575) |

Nodes per puzzle:

| variant | mt L1 | mt L2 | kag L1 | kag L2 | k17 L1 | k17 L2 | h1106 L1 | h1106 L2 | h1905 L1 | h1905 L2 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| `apex` | 4.21 | 5.72 | 0.00 | 0.00 | 0.50 | 0.57 | 19.09 | 38.62 | 11.66 | 20.71 |
| `apex_cheap` | 6.36 | 9.28 | 0.00 | 0.00 | 0.60 | 0.70 | 32.48 | 57.71 | 18.69 | 32.53 |
| `apex_w140` | 6.25 | 8.95 | 0.00 | 0.00 | 0.51 | 0.60 | 26.27 | 53.17 | 15.49 | 28.18 |
| `apex_w150` | 6.28 | 9.13 | 0.00 | 0.00 | 0.58 | 0.69 | 27.67 | 54.67 | 17.03 | 30.53 |
| `apex_w140_cv1` | 6.25 | 8.95 | 0.00 | 0.00 | 0.51 | 0.60 | 26.27 | 53.17 | 15.49 | 28.18 |
| `apex_w150_cv1` | 6.28 | 9.13 | 0.00 | 0.00 | 0.58 | 0.69 | 27.67 | 54.67 | 17.03 | 30.53 |
| `apex_rw120_cv1` | 4.21 | 5.72 | 0.00 | 0.00 | 0.50 | 0.57 | 19.09 | 38.62 | 11.66 | 20.71 |
| `apex_fn4_cv1` | 4.95 | 7.06 | 0.00 | 0.00 | 0.50 | 0.58 | 28.31 | 55.12 | 15.03 | 28.18 |
| `tdoku_port` | 6.07 | 8.94 | 0.00 | 0.00 | 0.31 | 0.36 | 59.76 | 110.44 | 34.07 | 63.20 |

### 4.3 Other gates (Node 22, lab4, 3 invocations)

Floor µs (ratio of floors):

| variant | mt L1 | mt L2 | kag L1 | kag L2 | k17 L1 | k17 L2 | h1106 L1 | h1106 L2 | h1905 L1 | h1905 L2 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| `apex` | 7.22 (1.000) | 10.21 (1.000) | 0.40 (1.000) | 0.40 (1.000) | 1.94 (1.000) | 2.04 (1.000) | 29.17 (1.000) | 58.12 (1.000) | 19.27 (1.000) | 34.52 (1.000) |
| `apex_cheap` | 6.37 (0.892) | 9.90 (0.970) | 0.40 (0.984) | 0.40 (1.000) | 1.96 (0.997) | 2.08 (1.009) | 28.04 (0.952) | 49.63 (0.854) | 18.05 (0.933) | 32.56 (0.942) |
| `apex_rw140` | 7.05 (0.990) | 10.34 (1.025!) | 0.40 (0.985) | 0.39 (1.016!) | 1.98 (0.995) | 2.07 (0.995!) | 29.20 (0.996) | 58.23 (0.994!) | 19.23 (0.999) | 34.09 (0.994) |
| `apex_rw160` | 6.90 (0.966) | 10.43 (1.043!) | 0.40 (1.000!) | 0.40 (1.000) | 1.93 (0.995) | 2.09 (1.008) | 29.73 (1.019) | 60.43 (1.019!) | 20.48 (1.063!) | 36.28 (1.064) |
| `apex_rw200` | 6.89 (0.954) | 10.60 (1.059) | 0.40 (0.987!) | 0.40 (1.009!) | 1.92 (0.989) | 2.08 (1.008!) | 32.80 (1.124) | 61.92 (1.057!) | 21.51 (1.108!) | 37.06 (1.074!) |
| `apex_rw999` | 6.90 (0.967) | 10.72 (1.050) | 0.40 (0.985!) | 0.40 (1.000) | 1.92 (0.990) | 2.06 (0.998) | 33.01 (1.128) | 61.95 (1.050) | 21.16 (1.098!) | 37.16 (1.077) |
| `apex_vol` | 7.06 (0.978) | 10.24 (1.003) | 0.40 (1.000) | 0.40 (1.000) | 1.94 (1.002) | 2.05 (1.001!) | 29.15 (0.999) | 58.24 (0.991!) | 19.19 (0.997!) | 33.98 (0.988!) |
| `apex_vf2` | 6.86 (0.950) | 10.49 (1.044!) | 0.40 (0.988) | 0.40 (0.999) | 1.91 (0.988!) | 2.05 (1.001!) | 32.79 (1.113) | 61.57 (1.069!) | 21.68 (1.117!) | 37.41 (1.084!) |
| `apex_vf3` | 6.70 (0.931) | 10.29 (1.018!) | 0.40 (0.984) | 0.39 (0.999) | 1.91 (0.988) | 2.04 (0.998) | 32.22 (1.100) | 61.56 (1.044!) | 20.96 (1.087) | 37.10 (1.075!) |
| `apex_vn4` | 6.85 (0.954) | 10.68 (1.049) | 0.40 (0.983!) | 0.39 (1.000!) | 1.94 (0.999) | 2.07 (1.006) | 33.17 (1.125) | 63.19 (1.062!) | 21.57 (1.119!) | 37.38 (1.092!) |
| `apex_vn8` | 6.51 (0.912) | 10.01 (1.003!) | 0.40 (0.984!) | 0.39 (0.998) | 1.95 (0.990) | 2.09 (1.002) | 32.05 (1.073!) | 62.28 (1.057!) | 20.61 (1.069!) | 36.70 (1.068!) |
| `apex_vn16` | 6.35 (0.884) | 9.83 (0.989!) | 0.40 (0.988) | 0.40 (1.001) | 1.92 (0.991) | 2.05 (1.002!) | 29.96 (1.013!) | 60.08 (1.032) | 19.45 (1.009!) | 35.20 (1.021) |
| `apex_vn32` | 6.29 (0.870) | 9.78 (0.970!) | 0.40 (1.001) | 0.40 (0.999) | 1.95 (1.009) | 2.08 (1.006) | 28.87 (0.978) | 54.30 (0.934) | 18.49 (0.959!) | 33.23 (0.963) |
| `apex_vn64` | 6.29 (0.884) | 9.74 (0.967!) | 0.40 (0.998) | 0.39 (0.994) | 1.95 (1.008!) | 2.04 (0.999) | 27.93 (0.937) | 50.47 (0.866) | 18.03 (0.935!) | 32.33 (0.937) |
| `apex_fn1` | 6.64 (0.933) | 9.62 (0.975!) | 0.40 (0.983) | 0.40 (0.999) | 1.99 (1.005) | 2.07 (1.013) | 27.05 (0.913) | 50.02 (0.861) | 17.71 (0.919!) | 31.18 (0.903) |
| `apex_fn2` | 6.82 (0.950) | 9.72 (0.987!) | 0.40 (0.982!) | 0.39 (0.998!) | 1.95 (0.999!) | 2.05 (1.003) | 27.24 (0.930) | 50.15 (0.863) | 17.25 (0.895!) | 31.07 (0.902) |
| `apex_fn4` | 6.89 (0.953) | 9.79 (0.989!) | 0.40 (0.984!) | 0.40 (0.999) | 1.93 (0.998!) | 2.05 (1.003!) | 27.30 (0.930) | 50.30 (0.865) | 17.47 (0.907!) | 31.05 (0.906) |
| `apex_fn8` | 7.07 (0.984) | 9.88 (0.983!) | 0.40 (0.996) | 0.40 (1.000) | 1.94 (1.022!) | 2.05 (1.003) | 27.47 (0.938) | 50.38 (0.867!) | 18.06 (0.937) | 31.30 (0.922) |
| `apex_fn16` | 7.14 (0.990) | 9.94 (0.986) | 0.40 (0.999) | 0.39 (1.000) | 1.98 (1.022!) | 2.04 (0.998) | 27.59 (0.936) | 51.57 (0.887) | 18.70 (0.970!) | 32.52 (0.949) |
| `apex_w130` | 6.60 (0.924) | 9.65 (0.945) | 0.40 (0.984) | 0.39 (1.000) | 1.95 (0.991) | 2.06 (0.997) | 26.89 (0.907) | 54.02 (0.930) | 17.61 (0.914!) | 31.84 (0.922) |
| `apex_w140` | 6.54 (0.905) | 9.74 (0.968) | 0.40 (0.983) | 0.40 (0.999) | 1.96 (0.991!) | 2.03 (0.988) | 26.31 (0.881) | 52.62 (0.905!) | 17.44 (0.905) | 31.44 (0.920) |
| `apex_w150` | 6.43 (0.894) | 9.74 (0.969) | 0.40 (0.999) | 0.39 (0.999!) | 1.98 (1.001!) | 2.06 (1.010) | 26.02 (0.872) | 50.43 (0.868!) | 17.68 (0.917) | 31.66 (0.930) |
| `apex_w160` | 6.37 (0.892) | 9.78 (0.971) | 0.40 (1.001) | 0.39 (0.999) | 1.97 (1.003!) | 2.06 (1.010) | 26.46 (0.893) | 49.32 (0.849!) | 18.38 (0.947) | 32.33 (0.953) |
| `apex_rw160_cv1` | 6.74 (0.942) | 10.17 (1.004) | 0.40 (1.000) | 0.39 (1.000) | 1.94 (0.988) | 2.05 (1.002) | 28.20 (0.959) | 56.62 (0.971) | 19.68 (1.014) | 34.64 (1.020) |

Median µs (ratio of medians):

| variant | mt L1 | mt L2 | kag L1 | kag L2 | k17 L1 | k17 L2 | h1106 L1 | h1106 L2 | h1905 L1 | h1905 L2 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| `apex` | 7.48 (1.000) | 10.55 (1.000) | 0.41 (1.000) | 0.41 (1.000) | 2.04 (1.000) | 2.15 (1.000) | 30.09 (1.000) | 61.27 (1.000) | 20.41 (1.000) | 35.43 (1.000) |
| `apex_cheap` | 6.66 (0.891) | 10.22 (0.968) | 0.41 (0.995) | 0.41 (1.000) | 2.03 (1.000) | 2.17 (1.009) | 28.68 (0.953) | 52.43 (0.852) | 19.12 (0.930) | 33.51 (0.943) |
| `apex_rw140` | 7.42 (0.992) | 10.82 (1.025) | 0.41 (1.000) | 0.41 (1.002) | 2.03 (0.994) | 2.15 (1.001) | 30.11 (1.001) | 61.25 (1.000) | 20.38 (0.998) | 35.92 (0.996) |
| `apex_rw160` | 7.25 (0.970) | 10.99 (1.041) | 0.41 (1.001) | 0.41 (1.000) | 2.02 (0.990) | 2.15 (1.001) | 30.79 (1.023) | 62.78 (1.025) | 21.73 (1.058) | 37.95 (1.060) |
| `apex_rw200` | 7.26 (0.971) | 11.03 (1.045) | 0.41 (1.000) | 0.41 (1.003) | 2.01 (0.987) | 2.15 (1.000) | 33.85 (1.125) | 65.07 (1.062) | 22.40 (1.095) | 39.00 (1.089) |
| `apex_rw999` | 7.26 (0.971) | 11.03 (1.045) | 0.41 (1.000) | 0.41 (1.006) | 2.01 (0.987) | 2.15 (1.004) | 33.95 (1.128) | 64.95 (1.060) | 22.48 (1.096) | 39.05 (1.107!) |
| `apex_vol` | 7.44 (0.996) | 10.51 (0.996) | 0.41 (0.999) | 0.41 (0.999) | 2.04 (1.001) | 2.15 (1.002) | 30.62 (0.998) | 61.12 (0.998) | 20.36 (0.993) | 35.76 (1.007) |
| `apex_vf2` | 7.15 (0.957) | 10.97 (1.039) | 0.41 (0.998) | 0.41 (1.002) | 2.01 (0.988) | 2.15 (1.003) | 34.48 (1.123!) | 64.84 (1.056) | 22.28 (1.091) | 38.84 (1.097) |
| `apex_vf3` | 7.06 (0.946) | 10.84 (1.028) | 0.41 (0.997) | 0.41 (0.995) | 2.01 (0.988) | 2.15 (1.001) | 33.94 (1.124!) | 64.51 (1.053) | 22.20 (1.092) | 38.84 (1.087) |
| `apex_vn4` | 7.20 (0.963) | 11.02 (1.044) | 0.41 (0.998) | 0.41 (1.000) | 2.01 (0.988) | 2.15 (1.000) | 34.75 (1.144!) | 65.28 (1.065) | 22.68 (1.110) | 39.43 (1.107) |
| `apex_vn8` | 6.84 (0.916) | 10.53 (0.999) | 0.41 (0.997) | 0.41 (1.006) | 2.01 (0.986) | 2.11 (0.996) | 33.63 (1.109!) | 64.00 (1.048) | 21.83 (1.073) | 38.43 (1.070!) |
| `apex_vn16` | 6.66 (0.894) | 10.30 (0.976) | 0.41 (0.997) | 0.41 (1.001) | 2.00 (0.984) | 2.14 (0.995) | 31.40 (1.040) | 61.72 (1.004) | 20.59 (1.005) | 36.90 (1.027) |
| `apex_vn32` | 6.60 (0.884) | 10.26 (0.972) | 0.41 (1.000) | 0.41 (1.000) | 2.01 (0.987) | 2.14 (0.997) | 30.20 (0.988) | 57.26 (0.930) | 19.52 (0.960) | 34.89 (0.985) |
| `apex_vn64` | 6.64 (0.889) | 10.25 (0.971) | 0.41 (0.996) | 0.41 (1.000) | 2.01 (0.988) | 2.14 (0.997) | 29.24 (0.969!) | 52.75 (0.861) | 19.13 (0.934) | 33.71 (0.952) |
| `apex_fn1` | 6.98 (0.933) | 10.12 (0.959) | 0.41 (0.998) | 0.41 (1.001) | 2.05 (1.007) | 2.14 (1.008) | 27.79 (0.924) | 52.49 (0.858) | 18.53 (0.908) | 32.64 (0.916) |
| `apex_fn2` | 7.16 (0.959) | 10.24 (0.970) | 0.41 (0.999) | 0.41 (1.001) | 2.04 (1.000) | 2.15 (1.001) | 28.71 (0.945!) | 52.85 (0.861) | 18.22 (0.893) | 32.38 (0.903) |
| `apex_fn4` | 7.25 (0.972) | 10.25 (0.971) | 0.41 (1.000) | 0.41 (0.999) | 2.03 (1.000) | 2.16 (1.001) | 28.36 (0.938) | 52.88 (0.863) | 18.43 (0.903) | 32.50 (0.911) |
| `apex_fn8` | 7.41 (0.990) | 10.40 (0.986) | 0.41 (0.999) | 0.41 (1.001) | 2.04 (1.002) | 2.14 (0.999) | 28.47 (0.942) | 53.06 (0.866) | 19.03 (0.931) | 32.91 (0.915) |
| `apex_fn16` | 7.48 (0.999) | 10.47 (0.992) | 0.41 (0.999) | 0.41 (1.000) | 2.03 (1.000) | 2.15 (1.000) | 28.55 (0.949) | 54.29 (0.886) | 19.71 (0.965) | 33.93 (0.955) |
| `apex_w130` | 6.97 (0.932) | 10.16 (0.962) | 0.41 (0.998) | 0.41 (0.996) | 2.02 (0.991) | 2.14 (0.992) | 27.91 (0.924) | 56.72 (0.925) | 18.65 (0.909) | 32.73 (0.924) |
| `apex_w140` | 6.88 (0.920) | 10.28 (0.974) | 0.41 (1.001) | 0.41 (1.000) | 2.01 (0.987) | 2.13 (0.993) | 27.38 (0.906) | 55.14 (0.901) | 18.44 (0.906) | 32.59 (0.916) |
| `apex_w150` | 6.75 (0.902) | 10.25 (0.971) | 0.41 (0.999) | 0.41 (1.003) | 2.04 (1.002) | 2.17 (1.010) | 27.02 (0.893) | 52.89 (0.863) | 18.67 (0.916) | 33.18 (0.919!) |
| `apex_w160` | 6.67 (0.892) | 10.27 (0.973) | 0.41 (1.000) | 0.41 (0.999) | 2.04 (1.002) | 2.17 (1.012) | 27.26 (0.902) | 52.12 (0.847) | 19.22 (0.941) | 33.84 (0.952) |
| `apex_rw160_cv1` | 7.03 (0.942) | 10.60 (1.004) | 0.41 (0.999) | 0.41 (1.002) | 2.02 (0.991) | 2.15 (1.002) | 28.92 (0.958) | 58.51 (0.952) | 20.65 (1.015) | 35.73 (1.008) |

Nodes per puzzle:

| variant | mt L1 | mt L2 | kag L1 | kag L2 | k17 L1 | k17 L2 | h1106 L1 | h1106 L2 | h1905 L1 | h1905 L2 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| `apex` | 4.21 | 5.72 | 0.00 | 0.00 | 0.50 | 0.57 | 19.09 | 38.62 | 11.66 | 20.71 |
| `apex_cheap` | 6.36 | 9.28 | 0.00 | 0.00 | 0.60 | 0.70 | 32.48 | 57.71 | 18.69 | 32.53 |
| `apex_rw140` | 4.75 | 6.43 | 0.00 | 0.00 | 0.49 | 0.58 | 19.09 | 38.62 | 11.66 | 20.71 |
| `apex_rw160` | 4.98 | 6.85 | 0.00 | 0.00 | 0.51 | 0.60 | 20.08 | 40.08 | 13.58 | 23.14 |
| `apex_rw200` | 5.03 | 6.93 | 0.00 | 0.00 | 0.51 | 0.61 | 23.89 | 43.14 | 14.77 | 24.43 |
| `apex_rw999` | 5.03 | 6.93 | 0.00 | 0.00 | 0.51 | 0.61 | 23.89 | 43.14 | 14.77 | 24.43 |
| `apex_vol` | 4.17 | 5.66 | 0.00 | 0.00 | 0.50 | 0.57 | 19.09 | 38.62 | 11.66 | 20.71 |
| `apex_vf2` | 5.30 | 7.27 | 0.00 | 0.00 | 0.52 | 0.62 | 24.14 | 43.36 | 15.02 | 24.67 |
| `apex_vf3` | 5.44 | 7.45 | 0.00 | 0.00 | 0.52 | 0.62 | 24.18 | 43.46 | 15.18 | 24.89 |
| `apex_vn4` | 5.33 | 7.29 | 0.00 | 0.00 | 0.52 | 0.62 | 23.59 | 42.90 | 14.86 | 24.52 |
| `apex_vn8` | 5.67 | 7.82 | 0.00 | 0.00 | 0.52 | 0.62 | 24.34 | 43.59 | 15.63 | 25.40 |
| `apex_vn16` | 5.99 | 8.48 | 0.00 | 0.00 | 0.53 | 0.63 | 25.89 | 45.26 | 16.81 | 27.24 |
| `apex_vn32` | 6.14 | 8.92 | 0.00 | 0.00 | 0.54 | 0.65 | 28.91 | 48.59 | 18.11 | 30.28 |
| `apex_vn64` | 6.25 | 9.16 | 0.00 | 0.00 | 0.56 | 0.66 | 31.68 | 54.01 | 18.56 | 32.21 |
| `apex_fn1` | 6.06 | 8.51 | 0.00 | 0.00 | 0.56 | 0.66 | 30.61 | 57.75 | 17.09 | 30.47 |
| `apex_fn2` | 5.70 | 8.07 | 0.00 | 0.00 | 0.51 | 0.60 | 29.94 | 56.78 | 16.09 | 29.41 |
| `apex_fn4` | 4.95 | 7.06 | 0.00 | 0.00 | 0.50 | 0.58 | 28.31 | 55.12 | 15.03 | 28.18 |
| `apex_fn8` | 4.42 | 6.20 | 0.00 | 0.00 | 0.50 | 0.58 | 25.56 | 51.95 | 13.66 | 26.08 |
| `apex_fn16` | 4.33 | 5.85 | 0.00 | 0.00 | 0.50 | 0.57 | 21.71 | 47.21 | 12.34 | 23.15 |
| `apex_w130` | 5.94 | 8.35 | 0.00 | 0.00 | 0.51 | 0.59 | 24.39 | 49.66 | 14.15 | 25.73 |
| `apex_w140` | 6.25 | 8.95 | 0.00 | 0.00 | 0.51 | 0.60 | 26.27 | 53.17 | 15.49 | 28.18 |
| `apex_w150` | 6.28 | 9.13 | 0.00 | 0.00 | 0.58 | 0.69 | 27.67 | 54.67 | 17.03 | 30.53 |
| `apex_w160` | 6.30 | 9.29 | 0.00 | 0.00 | 0.59 | 0.69 | 29.97 | 56.76 | 18.65 | 32.50 |
| `apex_rw160_cv1` | 4.98 | 6.85 | 0.00 | 0.00 | 0.51 | 0.60 | 20.08 | 40.08 | 13.58 | 23.14 |

- Root-weight gates above 120 (`rw140` to `rw999`): magictour 0.954 to 0.990 at limit 1 but
  1.025 to 1.059 at limit 2, 1106 up to 1.128, 1905_11+ up to 1.108. A gate on the root does
  not remove the cost, because the rule still switches on after the first failed branch.
- Volume always (`vol`): within 2.2% of the default everywhere.
- Volume after 2 or 3 failed branches, after 4 or 8 nodes (`vf2`, `vf3`, `vn4`, `vn8`):
  magictour limit 1 0.912 to 0.954, but 1106 +6% to +13% and 1905_11+ +7% to +12%.
- Volume after 16, 32, 64 nodes: converges to `apex_cheap` (`vn64`: magictour 0.884 / 0.967,
  1106 0.937 / 0.866, 1905_11+ 0.935 / 0.937).
- Volume for the first k nodes (`fn1` to `fn16`): 1106 0.913 to 0.938 / 0.861 to 0.887,
  1905_11+ 0.895 to 0.970 / 0.902 to 0.949, magictour limit 1 0.933 to 0.990.
- Volume at heavy nodes (`w130` to `w160`): magictour limit 1 0.924, 0.905, 0.894, 0.892;
  1106 limit 2 0.930, 0.905, 0.868, 0.849; 1905_11+ limit 1 0.914, 0.905, 0.917, 0.947. The
  higher the threshold, the closer to `apex_cheap`.

### 4.4 Screening runs (1 invocation each: indicative only)

Volume after k nodes, k = 16 to 96 (lab2, floor µs, ratio of floors):

| variant | mt L1 | mt L2 | k17 L1 | k17 L2 | h1106 L1 | h1106 L2 | h1905 L1 | h1905 L2 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|
| `apex` | 7.42 (1.000) | 10.18 (1.000) | 2.01 (1.000) | 2.13 (1.000) | 29.77 (1.000) | 60.61 (1.000) | 19.76 (1.000) | 34.81 (1.000) |
| `apex_cheap` | 6.59 (0.888) | 9.96 (0.978) | 2.02 (1.009) | 2.14 (1.002) | 28.39 (0.953) | 50.51 (0.833) | 18.97 (0.960) | 33.60 (0.965) |
| `apex_vn16` | 6.67 (0.898) | 9.82 (0.964) | 2.00 (0.996) | 2.10 (0.982) | 30.71 (1.031) | 60.00 (0.990) | 20.44 (1.034) | 36.55 (1.050) |
| `apex_vn24` | 6.62 (0.892) | 9.96 (0.978) | 2.00 (0.995) | 2.11 (0.989) | 29.78 (1.000) | 58.30 (0.962) | 19.75 (0.999) | 35.52 (1.020) |
| `apex_vn32` | 6.58 (0.887) | 9.78 (0.961) | 2.00 (0.998) | 2.14 (1.003) | 29.36 (0.986) | 55.29 (0.912) | 19.31 (0.977) | 34.55 (0.993) |
| `apex_vn48` | 6.58 (0.886) | 9.76 (0.958) | 2.00 (0.997) | 2.14 (1.005) | 28.84 (0.969) | 52.96 (0.874) | 18.97 (0.960) | 33.43 (0.960) |
| `apex_vn64` | 6.62 (0.892) | 9.82 (0.965) | 2.00 (0.997) | 2.16 (1.012) | 28.41 (0.954) | 52.33 (0.863) | 19.00 (0.961) | 33.31 (0.957) |
| `apex_vn96` | 6.65 (0.896) | 9.97 (0.979) | 2.01 (1.001) | 2.15 (1.010) | 28.28 (0.950) | 50.93 (0.840) | 18.98 (0.961) | 32.95 (0.946) |

Volume for the first k nodes, k = 1 to 16 (lab4, floor µs, ratio of floors):

| variant | mt L1 | mt L2 | k17 L1 | k17 L2 | h1106 L1 | h1106 L2 | h1905 L1 | h1905 L2 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|
| `apex` | 7.44 (1.000) | 10.57 (1.000) | 2.04 (1.000) | 2.16 (1.000) | 28.80 (1.000) | 59.36 (1.000) | 20.55 (1.000) | 35.83 (1.000) |
| `apex_fn1` | 6.93 (0.931) | 10.07 (0.952) | 2.05 (1.008) | 2.19 (1.012) | 27.46 (0.954) | 51.57 (0.869) | 18.62 (0.906) | 31.85 (0.889) |
| `apex_fn2` | 7.12 (0.957) | 10.23 (0.968) | 2.04 (1.001) | 2.17 (1.005) | 27.29 (0.948) | 51.67 (0.871) | 18.34 (0.892) | 31.87 (0.890) |
| `apex_fn3` | 7.15 (0.961) | 10.17 (0.962) | 2.04 (1.001) | 2.17 (1.006) | 28.17 (0.978) | 51.86 (0.874) | 18.44 (0.897) | 31.99 (0.893) |
| `apex_fn4` | 7.22 (0.970) | 10.24 (0.968) | 2.04 (1.001) | 2.16 (1.001) | 28.09 (0.975) | 50.73 (0.855) | 18.56 (0.903) | 31.40 (0.876) |
| `apex_fn6` | 7.35 (0.988) | 10.40 (0.984) | 2.04 (1.004) | 2.17 (1.004) | 28.27 (0.982) | 50.23 (0.846) | 18.77 (0.913) | 31.39 (0.876) |
| `apex_fn8` | 7.37 (0.990) | 10.41 (0.984) | 2.04 (1.002) | 2.17 (1.006) | 28.07 (0.975) | 50.20 (0.846) | 19.14 (0.932) | 31.44 (0.878) |
| `apex_fn12` | 7.39 (0.993) | 10.48 (0.991) | 2.03 (1.000) | 2.17 (1.005) | 28.07 (0.975) | 51.69 (0.871) | 19.63 (0.955) | 33.09 (0.923) |
| `apex_fn16` | 7.44 (0.999) | 10.43 (0.987) | 2.04 (1.003) | 2.17 (1.005) | 28.24 (0.981) | 52.38 (0.882) | 20.09 (0.978) | 33.22 (0.927) |

The first screening matrix (25 variants, lab1) is `results/m1.jsonl`; every variant in it was
measured again with 3 invocations in tables 4.1 to 4.3.

### 4.5 Chooser kernel rewrite (1 invocation: indicative only)

lab3 = lab2 plus `lab/patch_k1.py` (kernel 1 with the rewritten `crossing_sets`). Floor µs,
ratio to `lab2:apex`:

| variant | mt L1 | mt L2 | h1106 L1 | h1106 L2 | h1905 L1 |
|---|--:|--:|--:|--:|--:|
| `lab2:apex` | 7.14 (1.000) | 10.40 (1.000) | 28.89 (1.000) | 61.32 (1.000) | 19.81 (1.000) |
| `lab2:apex_rw120_cv1` | 6.99 (0.979) | 10.11 (0.972) | 27.15 (0.940) | 57.05 (0.930) | 19.23 (0.971) |
| `lab3:apex_rw120_cv1` | 7.05 (0.988) | 10.14 (0.975) | 26.76 (0.926) | 56.04 (0.914) | 19.06 (0.962) |
| `lab2:apex_burn1` | 9.21 (1.291) | 14.20 (1.366) | 42.02 (1.455) | 79.45 (1.296) | 27.63 (1.395) |
| `lab3:apex_burn1` | 9.13 (1.280) | 13.89 (1.336) | 41.71 (1.444) | 76.81 (1.253) | 27.07 (1.367) |
| `lab3:apex_cheap` | 6.52 (0.913) | 10.22 (0.983) | 27.82 (0.963) | 52.44 (0.855) | 18.98 (0.958) |

## 5. Held-out checks

No threshold was chosen, so nothing in the change itself is fitted to magictour; the checks
below ask whether the direction holds off the five benchmark sets.

### 5.1 Transformed and many-solution sets (Node 22, lab4, 3 invocations)

Floor µs (ratio of floors):

| variant | mtp L1 | mtp L2 | mtm1 L1 | mtm1 L2 | k17p L1 | k17p L2 | h1106p L1 | h1106p L2 | h1905p L1 | h1905p L2 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| `apex` | 7.45 (1.000) | 10.38 (1.000) | 7.73 (1.000) | 8.75 (1.000) | 2.06 (1.000) | 2.20 (1.000) | 30.20 (1.000) | 59.12 (1.000) | 19.99 (1.000) | 35.06 (1.000) |
| `apex_cheap` | 6.61 (0.893) | 9.83 (0.959!) | 4.31 (0.564) | 4.88 (0.557) | 2.04 (0.991) | 2.21 (1.005) | 27.34 (0.905) | 51.25 (0.865) | 19.74 (0.988) | 33.80 (0.964) |
| `apex_w140` | 6.88 (0.923) | 10.13 (0.975) | 5.00 (0.645) | 5.55 (0.633) | 2.03 (0.987) | 2.16 (0.990) | 27.71 (0.920) | 54.13 (0.918) | 18.60 (0.917) | 32.40 (0.928) |
| `apex_w150` | 6.68 (0.910) | 9.94 (0.966!) | 4.71 (0.607) | 5.23 (0.597) | 2.02 (0.981) | 2.20 (1.002) | 27.01 (0.894) | 51.67 (0.877) | 18.93 (0.948) | 33.26 (0.949) |
| `apex_w140_cv1` | 6.72 (0.918) | 9.86 (0.967!) | 4.89 (0.632) | 5.44 (0.621) | 2.03 (0.984) | 2.16 (0.987) | 27.24 (0.906) | 52.65 (0.906!) | 18.43 (0.911) | 31.75 (0.920!) |
| `apex_w150_cv1` | 6.78 (0.911) | 10.06 (0.966) | 4.56 (0.602) | 5.18 (0.592) | 2.02 (0.981) | 2.21 (1.004) | 26.80 (0.893) | 50.92 (0.874!) | 18.87 (0.941) | 33.08 (0.943) |
| `apex_rw120_cv1` | 7.09 (0.948) | 9.95 (0.956) | 7.13 (0.917) | 8.02 (0.920) | 2.04 (0.992) | 2.18 (0.992) | 28.30 (0.938) | 55.51 (0.941) | 19.02 (0.952) | 33.07 (0.948) |
| `apex_fn4_cv1` | 6.94 (0.931) | 9.80 (0.941) | 6.03 (0.762) | 6.46 (0.739) | 2.03 (0.988) | 2.17 (0.985) | 27.01 (0.902) | 50.13 (0.854) | 17.90 (0.897) | 31.68 (0.906) |
| `tdoku_port` | 6.83 (0.915) | 9.72 (0.944!) | 4.33 (0.559) | 4.85 (0.553) | 3.36 (1.630) | 3.48 (1.585) | 47.06 (1.564) | 90.46 (1.528) | 32.36 (1.596) | 57.94 (1.653!) |

| variant | serg2k L1 | serg2k L2 | unb2k L1 | unb2k L2 | gen2k L1 | gen2k L2 |
|---|--:|--:|--:|--:|--:|--:|
| `apex` | 1.81 (1.000) | 2.09 (1.000) | 1.85 (1.000) | 2.19 (1.000) | 0.27 (1.000) | 0.28 (1.000) |
| `apex_cheap` | 1.82 (0.999) | 2.09 (0.996) | 1.82 (0.974) | 2.14 (0.982) | 0.18 (0.667) | 0.18 (0.649) |
| `apex_w140` | 1.78 (0.986) | 2.08 (0.998) | 1.83 (0.976) | 2.15 (0.982) | 0.20 (0.728) | 0.20 (0.714) |
| `apex_w150` | 1.79 (0.996) | 2.10 (1.002) | 1.76 (0.964!) | 2.15 (0.980) | 0.19 (0.710) | 0.20 (0.690) |
| `apex_w140_cv1` | 1.81 (1.000) | 2.10 (0.999) | 1.79 (0.977) | 2.15 (0.980) | 0.19 (0.708) | 0.20 (0.691) |
| `apex_w150_cv1` | 1.82 (0.998) | 2.08 (0.999!) | 1.80 (0.973!) | 2.14 (0.979) | 0.19 (0.687) | 0.19 (0.674!) |
| `apex_rw120_cv1` | 1.82 (1.000) | 2.09 (0.999) | 1.86 (0.996) | 2.17 (0.995) | 0.25 (0.930) | 0.26 (0.927) |
| `apex_fn4_cv1` | 1.82 (0.999) | 2.10 (0.999) | 1.87 (0.999) | 2.18 (0.994) | 0.20 (0.761) | 0.21 (0.745) |
| `tdoku_port` | 2.25 (1.238!) | 2.58 (1.229) | 3.09 (1.656) | 3.33 (1.518) | 0.35 (1.287) | 0.35 (1.247!) |

Median µs (ratio of medians):

| variant | mtp L1 | mtp L2 | mtm1 L1 | mtm1 L2 | k17p L1 | k17p L2 | h1106p L1 | h1106p L2 | h1905p L1 | h1905p L2 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| `apex` | 7.53 (1.000) | 10.74 (1.000) | 7.97 (1.000) | 8.85 (1.000) | 2.08 (1.000) | 2.22 (1.000) | 30.91 (1.000) | 60.90 (1.000) | 20.53 (1.000) | 36.43 (1.000) |
| `apex_cheap` | 6.77 (0.899) | 10.26 (0.958) | 4.50 (0.565) | 4.94 (0.559) | 2.05 (0.988) | 2.23 (1.009) | 27.96 (0.905) | 52.79 (0.869) | 20.07 (0.978) | 35.05 (0.962) |
| `apex_w140` | 6.97 (0.924) | 10.40 (0.971) | 5.14 (0.645) | 5.58 (0.631) | 2.04 (0.980) | 2.19 (0.992) | 28.37 (0.918) | 55.99 (0.919) | 18.81 (0.917) | 33.87 (0.932) |
| `apex_w150` | 6.86 (0.912) | 10.34 (0.967) | 4.85 (0.608) | 5.29 (0.598) | 2.04 (0.979) | 2.24 (1.004) | 27.64 (0.893) | 53.61 (0.880) | 19.31 (0.941) | 34.37 (0.944) |
| `apex_w140_cv1` | 6.90 (0.916) | 10.41 (0.970) | 5.04 (0.632) | 5.49 (0.620) | 2.05 (0.983) | 2.19 (0.988) | 28.01 (0.905) | 55.27 (0.907) | 18.65 (0.908) | 33.44 (0.919) |
| `apex_w150_cv1` | 6.86 (0.912) | 10.35 (0.966) | 4.80 (0.602) | 5.22 (0.590) | 2.04 (0.978) | 2.23 (1.007) | 27.51 (0.892) | 53.56 (0.877) | 19.28 (0.940) | 34.34 (0.943) |
| `apex_rw120_cv1` | 7.16 (0.952) | 10.21 (0.955) | 7.31 (0.917) | 8.15 (0.920!) | 2.06 (0.986) | 2.20 (0.991) | 29.17 (0.946) | 57.22 (0.935) | 19.54 (0.948) | 34.60 (0.951) |
| `apex_fn4_cv1` | 7.01 (0.933) | 10.05 (0.938) | 6.06 (0.763) | 6.51 (0.734) | 2.05 (0.982) | 2.20 (0.992) | 27.94 (0.904) | 52.16 (0.856) | 18.39 (0.894) | 33.01 (0.908) |
| `tdoku_port` | 6.85 (0.916) | 10.09 (0.940) | 4.46 (0.561) | 4.88 (0.552) | 3.40 (1.633) | 3.53 (1.594) | 48.24 (1.563) | 93.25 (1.528) | 32.72 (1.594) | 60.21 (1.664) |

| variant | serg2k L1 | serg2k L2 | unb2k L1 | unb2k L2 | gen2k L1 | gen2k L2 |
|---|--:|--:|--:|--:|--:|--:|
| `apex` | 1.83 (1.000) | 2.14 (1.000) | 1.90 (1.000) | 2.24 (1.000) | 0.28 (1.000) | 0.29 (1.000) |
| `apex_cheap` | 1.83 (0.998) | 2.13 (0.996) | 1.85 (0.974) | 2.21 (0.983) | 0.19 (0.673) | 0.19 (0.638) |
| `apex_w140` | 1.84 (0.995) | 2.14 (0.997) | 1.85 (0.980) | 2.21 (0.985) | 0.21 (0.723) | 0.21 (0.721) |
| `apex_w150` | 1.84 (1.000) | 2.13 (0.997) | 1.84 (0.977) | 2.20 (0.980) | 0.20 (0.717) | 0.20 (0.705) |
| `apex_w140_cv1` | 1.83 (0.997) | 2.14 (0.997) | 1.85 (0.977) | 2.20 (0.984) | 0.20 (0.721) | 0.20 (0.680!) |
| `apex_w150_cv1` | 1.83 (0.999) | 2.13 (0.995) | 1.84 (0.977) | 2.20 (0.981) | 0.19 (0.682!) | 0.20 (0.679!) |
| `apex_rw120_cv1` | 1.83 (0.999) | 2.13 (0.995) | 1.88 (0.995) | 2.23 (0.994) | 0.26 (0.936) | 0.27 (0.928) |
| `apex_fn4_cv1` | 1.84 (1.000) | 2.14 (1.000) | 1.88 (0.994) | 2.24 (0.997) | 0.21 (0.749) | 0.22 (0.756!) |
| `tdoku_port` | 2.27 (1.241!) | 2.63 (1.225) | 3.12 (1.654) | 3.41 (1.519) | 0.36 (1.285) | 0.36 (1.243!) |

Nodes per puzzle:

| variant | mtp L1 | mtp L2 | mtm1 L1 | mtm1 L2 | k17p L1 | k17p L2 | h1106p L1 | h1106p L2 | h1905p L1 | h1905p L2 | serg2k L1 | serg2k L2 | unb2k L1 | unb2k L2 | gen2k L1 | gen2k L2 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| `apex` | 4.22 | 5.72 | 6.90 | 7.64 | 0.42 | 0.52 | 19.16 | 38.50 | 11.73 | 21.01 | 5.77 | 6.44 | 1.23 | 1.44 | 0.23 | 0.24 |
| `apex_cheap` | 6.42 | 9.22 | 8.84 | 9.54 | 0.48 | 0.65 | 31.55 | 58.64 | 19.74 | 33.85 | 5.77 | 6.44 | 1.25 | 1.46 | 0.28 | 0.29 |
| `apex_w140` | 6.23 | 9.02 | 8.48 | 9.15 | 0.44 | 0.56 | 26.66 | 54.26 | 15.87 | 29.19 | 5.77 | 6.44 | 1.24 | 1.46 | 0.27 | 0.28 |
| `apex_w150` | 6.40 | 9.19 | 8.71 | 9.36 | 0.45 | 0.64 | 27.89 | 55.62 | 17.76 | 31.83 | 5.77 | 6.44 | 1.25 | 1.46 | 0.28 | 0.29 |
| `apex_w140_cv1` | 6.23 | 9.02 | 8.48 | 9.15 | 0.44 | 0.56 | 26.66 | 54.26 | 15.87 | 29.19 | 5.77 | 6.44 | 1.24 | 1.46 | 0.27 | 0.28 |
| `apex_w150_cv1` | 6.40 | 9.19 | 8.71 | 9.36 | 0.45 | 0.64 | 27.89 | 55.62 | 17.76 | 31.83 | 5.77 | 6.44 | 1.25 | 1.46 | 0.28 | 0.29 |
| `apex_rw120_cv1` | 4.22 | 5.72 | 6.90 | 7.64 | 0.42 | 0.52 | 19.16 | 38.50 | 11.73 | 21.01 | 5.77 | 6.44 | 1.23 | 1.44 | 0.23 | 0.24 |
| `apex_fn4_cv1` | 4.81 | 7.08 | 7.66 | 8.37 | 0.42 | 0.52 | 27.67 | 54.81 | 15.18 | 28.92 | 5.77 | 6.44 | 1.23 | 1.43 | 0.27 | 0.28 |
| `tdoku_port` | 6.09 | 8.90 | 8.72 | 9.42 | 0.26 | 0.38 | 60.90 | 115.19 | 37.95 | 68.03 | 6.31 | 6.99 | 0.98 | 1.08 | 0.28 | 0.29 |

- `apex_cheap` on transformed magictour: 0.893 (L1), 0.959 (L2); in-sample 0.890 and 0.965.
- Largest loss of `apex_cheap` in these tables: `k17p` L2 1.005 (floor); on the shipping
  builds (6.1) the three invocations give 1.009, 1.013, 1.013 (floor) and 1.023, 1.009, 1.010
  (median). `h1905p` gains less than `h1905` (0.988 / 0.964 against 0.934 / 0.943).
- Many-solution inputs gain most: `mtm1` 0.564 / 0.557, `gen2k` 0.667 / 0.649. The chooser
  runs at almost every node there and saves 22% (`mtm1`) and about 18% (`gen2k`) of the nodes.

### 5.2 Tails: the hardest tenth for either rule (Node 22, lab4, 3 invocations)

Floor µs (ratio of floors):

| variant | mttop L1 | mttop L2 | mttopv L1 | mttopv L2 | h1106top L1 | h1106top L2 | h1106topv L1 | h1106topv L2 | h1905top L1 | h1905top L2 | h1905topv L1 | h1905topv L2 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| `apex_rw120` | 10.95 (1.000) | 17.18 (1.000) | 12.97 (1.000) | 21.42 (1.000) | 31.99 (1.000) | 63.16 (1.000) | 41.06 (1.000) | 99.31 (1.000) | 23.92 (1.000) | 45.13 (1.000) | 37.97 (1.000) | 70.31 (1.000) |
| `apex_cheap` | 14.21 (1.275!) | 24.74 (1.447) | 10.70 (0.845) | 16.65 (0.789) | 45.76 (1.434) | 98.27 (1.556) | 31.45 (0.767) | 59.78 (0.602) | 33.71 (1.411) | 61.90 (1.372!) | 24.87 (0.665) | 47.30 (0.664) |
| `apex_w150` | 13.87 (1.245!) | 23.65 (1.375) | 11.07 (0.856) | 17.28 (0.807) | 35.39 (1.103) | 74.25 (1.176) | 33.66 (0.822) | 74.07 (0.747) | 25.60 (1.065) | 48.88 (1.083) | 28.39 (0.754) | 53.64 (0.757) |
| `apex_w140` | 13.53 (1.211!) | 22.15 (1.289) | 11.00 (0.862) | 18.23 (0.853) | 37.76 (1.181) | 69.61 (1.105) | 36.51 (0.896) | 85.06 (0.857) | 23.80 (0.994) | 45.62 (1.011) | 30.21 (0.805) | 57.20 (0.800) |
| `apex_rw120_cv1` | 10.54 (0.943) | 16.15 (0.939) | 12.19 (0.952) | 20.10 (0.943) | 29.93 (0.933) | 58.89 (0.932) | 38.02 (0.926) | 92.64 (0.933) | 22.49 (0.940) | 42.33 (0.938) | 35.49 (0.935) | 66.73 (0.934) |
| `tdoku_port` | 13.83 (1.236!) | 23.64 (1.378) | 11.03 (0.858) | 16.54 (0.772) | 56.80 (1.775!) | 125.32 (1.992) | 59.86 (1.464) | 118.30 (1.198) | 45.83 (1.924!) | 89.00 (1.971!) | 33.82 (0.891) | 65.31 (0.918) |

Median µs (ratio of medians):

| variant | mttop L1 | mttop L2 | mttopv L1 | mttopv L2 | h1106top L1 | h1106top L2 | h1106topv L1 | h1106topv L2 | h1905top L1 | h1905top L2 | h1905topv L1 | h1905topv L2 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| `apex_rw120` | 11.44 (1.000) | 17.59 (1.000) | 13.22 (1.000) | 22.02 (1.000) | 32.74 (1.000) | 63.69 (1.000) | 41.55 (1.000) | 100.49 (1.000) | 24.32 (1.000) | 46.63 (1.000) | 38.13 (1.000) | 72.21 (1.000) |
| `apex_cheap` | 14.42 (1.263) | 25.30 (1.446) | 11.09 (0.839!) | 17.29 (0.785) | 46.42 (1.417!) | 98.87 (1.556) | 32.16 (0.771) | 60.87 (0.606) | 33.91 (1.406) | 63.73 (1.369) | 25.63 (0.672) | 47.75 (0.662) |
| `apex_w150` | 14.07 (1.235) | 24.13 (1.372) | 11.29 (0.854!) | 17.80 (0.808) | 36.09 (1.101) | 75.12 (1.180) | 34.50 (0.829) | 75.08 (0.747) | 25.93 (1.071) | 50.48 (1.086) | 29.17 (0.761) | 54.22 (0.753) |
| `apex_w140` | 13.72 (1.202) | 22.38 (1.275) | 11.46 (0.860!) | 18.74 (0.851) | 38.28 (1.174!) | 70.89 (1.113) | 37.38 (0.888) | 86.85 (0.859) | 24.05 (0.993) | 47.24 (1.013) | 30.80 (0.808) | 57.70 (0.799) |
| `apex_rw120_cv1` | 10.71 (0.942) | 16.51 (0.940) | 12.55 (0.950) | 20.74 (0.942) | 30.30 (0.925!) | 59.64 (0.933) | 38.77 (0.929!) | 93.66 (0.931) | 22.76 (0.937) | 43.94 (0.942) | 36.03 (0.937) | 67.31 (0.933) |
| `tdoku_port` | 14.13 (1.236) | 24.06 (1.369) | 11.26 (0.844!) | 17.06 (0.773) | 57.36 (1.752!) | 126.64 (1.991) | 60.52 (1.450!) | 119.91 (1.186) | 46.25 (1.916!) | 91.18 (1.969) | 34.18 (0.899) | 65.88 (0.919) |

Nodes per puzzle:

| variant | mttop L1 | mttop L2 | mttopv L1 | mttopv L2 | h1106top L1 | h1106top L2 | h1106topv L1 | h1106topv L2 | h1905top L1 | h1905top L2 | h1905topv L1 | h1905topv L2 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| `apex_rw120` | 7.11 | 10.97 | 9.82 | 16.36 | 20.18 | 40.47 | 27.11 | 68.50 | 14.65 | 28.29 | 23.93 | 44.73 |
| `apex_cheap` | 19.43 | 32.56 | 14.55 | 21.50 | 56.13 | 121.76 | 37.47 | 71.58 | 37.40 | 69.97 | 26.19 | 47.29 |
| `apex_w150` | 18.19 | 30.30 | 14.31 | 21.92 | 38.97 | 85.08 | 35.55 | 82.89 | 26.66 | 51.76 | 28.41 | 52.88 |
| `apex_w140` | 17.30 | 27.70 | 14.08 | 22.59 | 39.32 | 73.97 | 37.00 | 89.24 | 23.16 | 45.63 | 28.70 | 53.83 |
| `apex_rw120_cv1` | 7.11 | 10.97 | 9.82 | 16.36 | 20.18 | 40.47 | 27.11 | 68.50 | 14.65 | 28.29 | 23.93 | 44.73 |
| `tdoku_port` | 18.81 | 30.99 | 13.67 | 19.63 | 71.45 | 161.05 | 78.32 | 153.55 | 54.50 | 107.11 | 38.20 | 71.53 |

The selection decides the sign: on the tenth chosen by `apex_cheap`'s node count the cheap
rule loses 28% to 56%, on the tenth chosen by `apex_rw120`'s node count it gains 15% to 40%.
Each rule has its own hard puzzles; `apex_w140` and `apex_w150` sit between the two on both.

### 5.3 Node-count distribution (untimed, whole sets, lab4)

| set | limit | variant | mean | median | p90 | p99 | max |
|---|---|---|--:|--:|--:|--:|--:|
| mt | 1 | `apex` | 4.21 | 3 | 8 | 16 | 48 |
| mt | 1 | `apex_cheap` | 6.36 | 5 | 12 | 32 | 172 |
| mt | 1 | `apex_w140` | 6.25 | 4 | 12 | 36 | 174 |
| mt | 1 | `apex_w150` | 6.28 | 5 | 12 | 32 | 174 |
| mt | 1 | `apex_fn4` | 4.95 | 3 | 10 | 27 | 158 |
| mt | 1 | `tdoku_port` | 6.07 | 4 | 12 | 32 | 172 |
| mt | 2 | `apex` | 5.72 | 5 | 11 | 24 | 105 |
| mt | 2 | `apex_cheap` | 9.28 | 7 | 18 | 51 | 172 |
| mt | 2 | `apex_w140` | 8.95 | 7 | 17 | 50 | 176 |
| mt | 2 | `apex_w150` | 9.13 | 7 | 17 | 50 | 176 |
| mt | 2 | `apex_fn4` | 7.06 | 5 | 14 | 46 | 158 |
| mt | 2 | `tdoku_port` | 8.94 | 6 | 18 | 52 | 172 |
| h1106 | 1 | `apex` | 19.09 | 16 | 41 | 55 | 61 |
| h1106 | 1 | `apex_cheap` | 32.48 | 27 | 61 | 98 | 143 |
| h1106 | 1 | `apex_w140` | 26.27 | 20 | 56 | 103 | 106 |
| h1106 | 1 | `apex_w150` | 27.67 | 22 | 52 | 96 | 138 |
| h1106 | 1 | `apex_fn4` | 28.31 | 23 | 57 | 93 | 135 |
| h1106 | 1 | `tdoku_port` | 59.76 | 47 | 125 | 203 | 328 |
| h1106 | 2 | `apex` | 38.62 | 39 | 60 | 76 | 88 |
| h1106 | 2 | `apex_cheap` | 57.71 | 52 | 91 | 174 | 277 |
| h1106 | 2 | `apex_w140` | 53.17 | 52 | 82 | 133 | 175 |
| h1106 | 2 | `apex_w150` | 54.67 | 52 | 80 | 161 | 288 |
| h1106 | 2 | `apex_fn4` | 55.12 | 51 | 87 | 145 | 287 |
| h1106 | 2 | `tdoku_port` | 110.44 | 100 | 178 | 350 | 448 |
| h1905 | 1 | `apex` | 11.66 | 9 | 24 | 40 | 70 |
| h1905 | 1 | `apex_cheap` | 18.69 | 15 | 37 | 72 | 115 |
| h1905 | 1 | `apex_w140` | 15.49 | 12 | 33 | 59 | 96 |
| h1905 | 1 | `apex_w150` | 17.03 | 13 | 34 | 69 | 111 |
| h1905 | 1 | `apex_fn4` | 15.03 | 11 | 32 | 62 | 100 |
| h1905 | 1 | `tdoku_port` | 34.07 | 27 | 67 | 121 | 202 |
| h1905 | 2 | `apex` | 20.71 | 18 | 37 | 56 | 106 |
| h1905 | 2 | `apex_cheap` | 32.53 | 30 | 55 | 92 | 165 |
| h1905 | 2 | `apex_w140` | 28.18 | 25 | 51 | 82 | 133 |
| h1905 | 2 | `apex_w150` | 30.53 | 28 | 52 | 85 | 129 |
| h1905 | 2 | `apex_fn4` | 28.18 | 25 | 50 | 81 | 116 |
| h1905 | 2 | `tdoku_port` | 63.20 | 56 | 101 | 187 | 260 |

With tdoku's rule the mean rises by 51% and 62% (magictour), 70% and 49% (1106), 60% and 57%
(1905_11+); p99 grows 1.6 to 2.3 times and the maximum up to 3.6 times (magictour limit 1:
48 → 172). At 0.9 µs per node the slowest magictour puzzle costs about 0.15 ms instead of
0.05 ms.

## 6. Final confirmation on the shipping builds

`ship0:apex` = parent commit, `new1:apex` = this commit, `ship0:tdoku_port` for reference.

### 6.1 Node 22 (3 invocations)

Floor µs (ratio of floors):

| variant | mt L1 | mt L2 | kag L1 | kag L2 | k17 L1 | k17 L2 | h1106 L1 | h1106 L2 | h1905 L1 | h1905 L2 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| `ship0:apex` | 7.15 (1.000) | 10.48 (1.000) | 0.39 (1.000) | 0.40 (1.000) | 2.00 (1.000) | 2.17 (1.000) | 30.26 (1.000) | 59.66 (1.000) | 19.93 (1.000) | 34.98 (1.000) |
| `new1:apex` | 6.32 (0.894!) | 10.16 (0.969) | 0.40 (1.002) | 0.40 (0.991) | 2.00 (0.998) | 2.18 (1.006) | 28.81 (0.959) | 50.42 (0.856) | 18.51 (0.938) | 32.54 (0.944) |
| `ship0:tdoku_port` | 6.43 (0.905!) | 10.04 (0.959) | 1.19 (3.035!) | 1.20 (2.979!) | 3.18 (1.579) | 3.31 (1.525) | 48.48 (1.605!) | 88.09 (1.477!) | 29.23 (1.467) | 55.07 (1.577) |

| variant | mtp L1 | mtp L2 | mtm1 L1 | mtm1 L2 | k17p L1 | k17p L2 | h1106p L1 | h1106p L2 | h1905p L1 | h1905p L2 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| `ship0:apex` | 7.27 (1.000) | 10.63 (1.000) | 7.88 (1.000) | 8.71 (1.000) | 2.04 (1.000) | 2.19 (1.000) | 30.18 (1.000) | 58.57 (1.000) | 19.86 (1.000) | 36.23 (1.000) |
| `new1:apex` | 6.64 (0.907) | 10.18 (0.960) | 4.46 (0.566) | 4.89 (0.560) | 2.04 (0.995) | 2.22 (1.013) | 27.06 (0.905) | 52.02 (0.867) | 19.59 (0.987) | 34.77 (0.962) |
| `ship0:tdoku_port` | 6.74 (0.921) | 10.04 (0.946) | 4.41 (0.562) | 4.83 (0.552) | 3.32 (1.626) | 3.47 (1.586) | 47.44 (1.572) | 91.69 (1.557!) | 32.41 (1.632!) | 59.73 (1.652) |

| variant | serg2k L1 | serg2k L2 | unb2k L1 | unb2k L2 | gen2k L1 | gen2k L2 |
|---|--:|--:|--:|--:|--:|--:|
| `ship0:apex` | 1.81 (1.000) | 2.10 (1.000) | 1.87 (1.000) | 2.23 (1.000) | 0.27 (1.000) | 0.28 (1.000) |
| `new1:apex` | 1.81 (1.004) | 2.09 (1.002) | 1.83 (0.983) | 2.20 (0.989) | 0.18 (0.693) | 0.18 (0.658) |
| `ship0:tdoku_port` | 2.23 (1.239) | 2.56 (1.223) | 3.11 (1.662) | 3.41 (1.530) | 0.34 (1.282) | 0.35 (1.236!) |

Median µs (ratio of medians):

| variant | mt L1 | mt L2 | kag L1 | kag L2 | k17 L1 | k17 L2 | h1106 L1 | h1106 L2 | h1905 L1 | h1905 L2 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| `ship0:apex` | 7.48 (1.000) | 10.53 (1.000) | 0.41 (1.000) | 0.41 (1.000) | 2.07 (1.000) | 2.21 (1.000) | 30.80 (1.000) | 61.07 (1.000) | 20.35 (1.000) | 35.93 (1.000) |
| `new1:apex` | 6.66 (0.890) | 10.20 (0.970) | 0.41 (1.003) | 0.41 (1.005) | 2.06 (0.997) | 2.22 (1.008) | 29.49 (0.958) | 52.37 (0.855) | 19.13 (0.940) | 33.91 (0.944) |
| `ship0:tdoku_port` | 6.77 (0.906) | 10.11 (0.960) | 1.23 (2.985) | 1.23 (3.000) | 3.26 (1.586!) | 3.38 (1.536) | 49.07 (1.590!) | 91.91 (1.486!) | 29.69 (1.459) | 56.69 (1.577) |

| variant | mtp L1 | mtp L2 | mtm1 L1 | mtm1 L2 | k17p L1 | k17p L2 | h1106p L1 | h1106p L2 | h1905p L1 | h1905p L2 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| `ship0:apex` | 7.45 (1.000) | 10.74 (1.000) | 7.99 (1.000) | 8.80 (1.000) | 2.08 (1.000) | 2.22 (1.000) | 30.97 (1.000) | 61.30 (1.000) | 20.43 (1.000) | 36.51 (1.000) |
| `new1:apex` | 6.74 (0.905) | 10.32 (0.961) | 4.53 (0.567) | 4.99 (0.563) | 2.07 (0.997) | 2.24 (1.010) | 28.05 (0.902) | 53.49 (0.869) | 20.02 (0.980) | 34.94 (0.961) |
| `ship0:tdoku_port` | 6.85 (0.919) | 10.11 (0.944) | 4.48 (0.560) | 4.87 (0.554) | 3.38 (1.629) | 3.52 (1.586) | 48.85 (1.557!) | 94.53 (1.542!) | 32.83 (1.602) | 60.66 (1.661!) |

| variant | serg2k L1 | serg2k L2 | unb2k L1 | unb2k L2 | gen2k L1 | gen2k L2 |
|---|--:|--:|--:|--:|--:|--:|
| `ship0:apex` | 1.84 (1.000) | 2.14 (1.000) | 1.89 (1.000) | 2.25 (1.000) | 0.28 (1.000) | 0.30 (1.000) |
| `new1:apex` | 1.84 (1.001) | 2.14 (1.003) | 1.85 (0.981) | 2.22 (0.986) | 0.19 (0.691) | 0.20 (0.663!) |
| `ship0:tdoku_port` | 2.27 (1.238) | 2.63 (1.233) | 3.13 (1.654) | 3.42 (1.517) | 0.36 (1.272) | 0.36 (1.233) |

All three per-invocation ratios of `new1:apex` to `ship0:apex`:

| set | limit | variant | nodes | floor µs | median µs | floor ratio per invocation | median ratio per invocation |
|---|---|---|--:|--:|--:|---|---|
| mt | 1 | `new1:apex` |  | 6.323 | 6.660 | 0.884 / 0.894 / 0.920 | 0.887 / 0.894 / 0.890 |
| mt | 2 | `new1:apex` |  | 10.157 | 10.204 | 0.969 / 0.969 / 0.968 | 0.968 / 0.970 / 0.970 |
| kag | 1 | `new1:apex` |  | 0.395 | 0.413 | 1.002 / 0.994 / 1.005 | 1.003 / 1.002 / 1.010 |
| kag | 2 | `new1:apex` |  | 0.400 | 0.414 | 1.010 / 0.982 / 0.991 | 1.022 / 1.005 / 1.003 |
| k17 | 1 | `new1:apex` |  | 2.001 | 2.064 | 0.993 / 0.998 / 0.998 | 0.994 / 0.997 / 1.000 |
| k17 | 2 | `new1:apex` |  | 2.184 | 2.215 | 1.004 / 1.009 / 1.006 | 1.019 / 0.999 / 1.008 |
| mtp | 1 | `new1:apex` |  | 6.639 | 6.741 | 0.903 / 0.907 / 0.913 | 0.905 / 0.905 / 0.904 |
| mtp | 2 | `new1:apex` |  | 10.182 | 10.319 | 0.960 / 0.965 / 0.957 | 0.963 / 0.961 / 0.959 |
| mtm1 | 1 | `new1:apex` |  | 4.460 | 4.531 | 0.566 / 0.566 / 0.568 | 0.567 / 0.566 / 0.573 |
| mtm1 | 2 | `new1:apex` |  | 4.889 | 4.987 | 0.559 / 0.560 / 0.562 | 0.554 / 0.566 / 0.563 |
| k17p | 1 | `new1:apex` |  | 2.037 | 2.072 | 0.995 / 1.008 / 0.987 | 1.001 / 0.997 / 0.990 |
| k17p | 2 | `new1:apex` |  | 2.221 | 2.240 | 1.009 / 1.013 / 1.013 | 1.023 / 1.009 / 1.010 |
| h1106 | 1 | `new1:apex` |  | 28.806 | 29.490 | 0.959 / 0.961 / 0.950 | 0.961 / 0.958 / 0.946 |
| h1106 | 2 | `new1:apex` |  | 50.421 | 52.374 | 0.856 / 0.859 / 0.845 | 0.855 / 0.860 / 0.848 |
| h1106p | 1 | `new1:apex` |  | 27.057 | 28.046 | 0.905 / 0.909 / 0.897 | 0.902 / 0.911 / 0.896 |
| h1106p | 2 | `new1:apex` |  | 52.017 | 53.495 | 0.866 / 0.867 / 0.888 | 0.873 / 0.869 / 0.857 |
| serg2k | 1 | `new1:apex` |  | 1.812 | 1.841 | 1.003 / 1.004 / 1.004 | 1.001 / 1.006 / 1.001 |
| serg2k | 2 | `new1:apex` |  | 2.090 | 2.139 | 1.003 / 1.002 / 0.997 | 1.003 / 1.005 / 0.996 |
| unb2k | 1 | `new1:apex` |  | 1.835 | 1.849 | 0.987 / 0.983 / 0.977 | 0.985 / 0.981 / 0.978 |
| unb2k | 2 | `new1:apex` |  | 2.201 | 2.220 | 0.992 / 0.989 / 0.987 | 0.969 / 0.986 / 0.986 |
| gen2k | 1 | `new1:apex` |  | 0.184 | 0.192 | 0.681 / 0.697 / 0.693 | 0.694 / 0.684 / 0.691 |
| gen2k | 2 | `new1:apex` |  | 0.184 | 0.196 | 0.668 / 0.638 / 0.658 | 0.663 / 0.639 / 0.671 |
| h1905 | 1 | `new1:apex` |  | 18.515 | 19.127 | 0.940 / 0.938 / 0.929 | 0.943 / 0.940 / 0.930 |
| h1905 | 2 | `new1:apex` |  | 32.536 | 33.909 | 0.955 / 0.944 / 0.930 | 0.947 / 0.944 / 0.938 |
| h1905p | 1 | `new1:apex` |  | 19.594 | 20.018 | 0.987 / 0.999 / 0.971 | 0.995 / 0.980 / 0.971 |
| h1905p | 2 | `new1:apex` |  | 34.768 | 34.938 | 0.971 / 0.962 / 0.952 | 0.967 / 0.961 / 0.955 |

Stride samples of the large sets (the benchmark uses the first 2,000 puzzles of each; this
asks whether those are special). Floor µs (ratio of floors), then median:

| variant | kags L1 | kags L2 | unbs L1 | unbs L2 | k17s L1 | k17s L2 | sergs L1 | sergs L2 | gens L1 | gens L2 | h1905s L1 | h1905s L2 | h1905fs L1 | h1905fs L2 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| `ship0:apex` | 0.40 (1.000) | 0.40 (1.000) | 1.83 (1.000) | 2.21 (1.000) | 1.95 (1.000) | 2.09 (1.000) | 1.80 (1.000) | 2.09 (1.000) | 0.23 (1.000) | 0.24 (1.000) | 22.03 (1.000) | 39.03 (1.000) | 17.00 (1.000) | 28.87 (1.000) |
| `new1:apex` | 0.40 (0.995) | 0.40 (0.996) | 1.80 (0.985) | 2.22 (0.991) | 1.95 (0.988) | 2.12 (0.993) | 1.83 (1.007) | 2.10 (1.004) | 0.16 (0.720) | 0.17 (0.706) | 20.65 (0.942) | 35.50 (0.909) | 16.56 (0.992) | 29.04 (0.989) |
| `ship0:tdoku_port` | 1.21 (3.033) | 1.20 (3.025!) | 3.07 (1.681) | 3.40 (1.528) | 3.42 (1.732) | 3.51 (1.670) | 2.25 (1.248) | 2.57 (1.234) | 0.32 (1.415) | 0.33 (1.368!) | 29.40 (1.346) | 53.70 (1.391!) | 24.38 (1.475!) | 45.58 (1.573) |

| variant | kags L1 | kags L2 | unbs L1 | unbs L2 | k17s L1 | k17s L2 | sergs L1 | sergs L2 | gens L1 | gens L2 | h1905s L1 | h1905s L2 | h1905fs L1 | h1905fs L2 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| `ship0:apex` | 0.42 (1.000) | 0.42 (1.000) | 1.90 (1.000) | 2.28 (1.000) | 2.01 (1.000) | 2.15 (1.000) | 1.85 (1.000) | 2.15 (1.000) | 0.24 (1.000) | 0.26 (1.000) | 22.82 (1.000) | 40.77 (1.000) | 17.38 (1.000) | 30.23 (1.000) |
| `new1:apex` | 0.42 (1.001) | 0.41 (0.992) | 1.87 (0.985) | 2.26 (0.989) | 1.99 (0.989) | 2.14 (0.994) | 1.86 (1.004) | 2.15 (1.004) | 0.17 (0.719!) | 0.19 (0.713) | 21.64 (0.948) | 37.24 (0.913) | 17.31 (0.990) | 29.90 (0.987) |
| `ship0:tdoku_port` | 1.24 (2.998) | 1.24 (2.972!) | 3.19 (1.681) | 3.47 (1.515) | 3.47 (1.727) | 3.58 (1.668) | 2.30 (1.245) | 2.65 (1.236) | 0.34 (1.396!) | 0.35 (1.354!) | 30.67 (1.344) | 56.72 (1.384) | 25.77 (1.475!) | 47.27 (1.561) |

On stride samples nothing is slower than 1.007 (serg limit 1, floor); 17_clue is 0.988 / 0.993,
unbiased 0.985 / 0.991, 1905_11+ 0.942 / 0.909, gen_puzzles 0.720 / 0.706, and the full
forum_hardest_1905 (2,135,371 puzzles, easier on average than its 11+ subset) 0.992 / 0.989.

### 6.2 Browsers (shipping builds, 3 invocations each)

Chromium 158, floor µs (ratio of floors), then median:

| variant | mt L1 | mt L2 | kag L1 | kag L2 | k17 L1 | k17 L2 | mtm1 L1 | mtm1 L2 | h1106 L1 | h1106 L2 | h1905 L1 | h1905 L2 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| `ship0:apex` | 7.13 (1.000) | 10.15 (1.000) | 0.39 (1.000) | 0.39 (1.000) | 2.01 (1.000) | 2.14 (1.000) | 7.33 (1.000) | 8.33 (1.000) | 29.14 (1.000) | 57.90 (1.000) | 19.15 (1.000) | 33.84 (1.000) |
| `new1:apex` | 6.50 (0.919) | 9.88 (0.984!) | 0.38 (0.997!) | 0.38 (0.993!) | 2.00 (0.995) | 2.14 (0.998) | 4.30 (0.579) | 4.68 (0.573) | 28.57 (0.980!) | 49.86 (0.865) | 18.09 (0.948) | 32.10 (0.960) |
| `ship0:tdoku_port` | 6.49 (0.911) | 9.83 (0.968) | 1.14 (2.923!) | 1.15 (2.939!) | 3.08 (1.542) | 3.21 (1.491) | 4.21 (0.571) | 4.59 (0.566) | 47.38 (1.626) | 86.59 (1.498) | 28.10 (1.483) | 53.97 (1.599!) |

| variant | mt L1 | mt L2 | kag L1 | kag L2 | k17 L1 | k17 L2 | mtm1 L1 | mtm1 L2 | h1106 L1 | h1106 L2 | h1905 L1 | h1905 L2 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| `ship0:apex` | 7.42 (1.000) | 10.54 (1.000) | 0.41 (1.000) | 0.41 (1.000) | 2.11 (1.000) | 2.24 (1.000) | 7.65 (1.000) | 8.58 (1.000) | 29.96 (1.000) | 59.53 (1.000) | 20.07 (1.000) | 35.14 (1.000) |
| `new1:apex` | 6.73 (0.906) | 10.38 (0.985) | 0.41 (0.993) | 0.41 (1.000!) | 2.10 (0.994) | 2.26 (1.009) | 4.44 (0.580) | 4.91 (0.574) | 29.22 (0.974) | 52.07 (0.871) | 19.05 (0.948) | 33.63 (0.953) |
| `ship0:tdoku_port` | 6.75 (0.911) | 10.20 (0.967) | 1.21 (2.922!) | 1.20 (2.917!) | 3.24 (1.537) | 3.34 (1.493) | 4.38 (0.571) | 4.85 (0.564) | 48.56 (1.621) | 89.67 (1.506) | 29.54 (1.470) | 55.86 (1.590) |

Firefox 161, floor µs (ratio of floors), then median:

| variant | mt L1 | mt L2 | kag L1 | kag L2 | k17 L1 | k17 L2 | mtm1 L1 | mtm1 L2 | h1106 L1 | h1106 L2 | h1905 L1 | h1905 L2 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| `ship0:apex` | 6.94 (1.000) | 9.74 (1.000) | 0.38 (1.000) | 0.39 (1.000) | 2.04 (1.000) | 2.12 (1.000) | 7.22 (1.000) | 7.87 (1.000) | 27.61 (1.000) | 56.13 (1.000) | 18.84 (1.000) | 34.26 (1.000) |
| `new1:apex` | 6.54 (0.924!) | 9.86 (1.005) | 0.38 (1.002) | 0.40 (1.005) | 2.04 (0.996) | 2.16 (1.024) | 4.30 (0.605) | 4.75 (0.599) | 27.68 (1.003) | 49.44 (0.895) | 18.60 (0.976) | 33.65 (0.981) |
| `ship0:tdoku_port` | 6.46 (0.926) | 9.63 (0.987) | 1.14 (2.962) | 1.17 (2.966!) | 3.15 (1.550!) | 3.24 (1.523!) | 4.20 (0.593) | 4.56 (0.588) | 45.92 (1.662) | 85.12 (1.542!) | 28.70 (1.507) | 55.99 (1.631) |

| variant | mt L1 | mt L2 | kag L1 | kag L2 | k17 L1 | k17 L2 | mtm1 L1 | mtm1 L2 | h1106 L1 | h1106 L2 | h1905 L1 | h1905 L2 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| `ship0:apex` | 7.28 (1.000) | 10.27 (1.000) | 0.40 (1.000) | 0.41 (1.000) | 2.10 (1.000) | 2.22 (1.000) | 7.42 (1.000) | 8.18 (1.000) | 29.40 (1.000) | 58.35 (1.000) | 19.61 (1.000) | 34.46 (1.000) |
| `new1:apex` | 6.72 (0.923) | 10.28 (1.001) | 0.41 (1.000) | 0.41 (1.000) | 2.11 (1.002) | 2.24 (1.012) | 4.49 (0.606) | 4.88 (0.598) | 29.44 (1.001) | 52.08 (0.889) | 19.08 (0.973) | 33.91 (0.980) |
| `ship0:tdoku_port` | 6.73 (0.925) | 10.08 (0.981) | 1.19 (2.944!) | 1.20 (2.946!) | 3.26 (1.558) | 3.32 (1.498) | 4.39 (0.592) | 4.80 (0.587) | 48.60 (1.657!) | 90.56 (1.551) | 29.51 (1.505) | 56.28 (1.632) |

A first browser series without the 5 s warm-up is kept in `results/fb.jsonl`: its Chromium
numbers agree with the above (magictour limit 1 0.903 / 0.902); in Firefox the first job of
each page (magictour limit 1, 1106 limit 1) was timed while the optimising compiler was still
running on the one core available (medians 40% to 50% above the floors) and is not used.

17_clue and kaggle again with 25 and 15 passes and 5 invocations (the cells closest to the 2%
limit); all per-invocation ratios of `new1:apex` to `ship0:apex`, Chromium, then Firefox:

| set | limit | variant | nodes | floor µs | median µs | floor ratio per invocation | median ratio per invocation |
|---|---|---|--:|--:|--:|---|---|
| k17 | 1 | `new1:apex` |  | 2.010 | 2.113 | 0.998 / 1.008 / 1.001 / 0.995 / 0.997 | 1.000 / 1.001 / 0.992 / 0.994 / 0.996 |
| k17 | 2 | `new1:apex` |  | 2.127 | 2.261 | 1.012 / 1.011 / 1.011 / 1.012 / 1.008 | 1.011 / 1.008 / 1.001 / 1.010 / 1.013 |
| kag | 1 | `new1:apex` |  | 0.384 | 0.411 | 1.005 / 1.005 / 1.006 / 0.996 / 0.989 | 1.000 / 0.967 / 1.006 / 1.002 / 1.004 |
| kag | 2 | `new1:apex` |  | 0.395 | 0.410 | 1.004 / 1.006 / 1.008 / 1.018 / 0.993 | 1.006 / 1.011 / 1.011 / 0.997 / 0.996 |
| k17p | 1 | `new1:apex` |  | 1.982 | 2.094 | 0.990 / 0.992 / 0.988 / 0.983 / 0.991 | 0.992 / 0.998 / 0.995 / 0.985 / 0.987 |
| k17p | 2 | `new1:apex` |  | 2.175 | 2.273 | 1.008 / 1.003 / 1.011 / 1.029 / 1.020 | 1.011 / 1.026 / 1.014 / 1.008 / 1.008 |

| set | limit | variant | nodes | floor µs | median µs | floor ratio per invocation | median ratio per invocation |
|---|---|---|--:|--:|--:|---|---|
| k17 | 1 | `new1:apex` |  | 2.035 | 2.112 | 1.006 / 1.007 / 0.990 / 1.006 / 1.002 | 1.003 / 1.002 / 1.001 / 1.006 / 1.005 |
| k17 | 2 | `new1:apex` |  | 2.131 | 2.269 | 1.019 / 1.005 / 1.012 / 1.007 / 1.008 | 1.008 / 1.020 / 1.016 / 1.013 / 1.014 |
| kag | 1 | `new1:apex` |  | 0.392 | 0.405 | 0.996 / 1.000 / 0.999 / 1.000 / 1.012 | 0.995 / 1.000 / 1.021 / 0.997 / 0.997 |
| kag | 2 | `new1:apex` |  | 0.385 | 0.405 | 1.014 / 1.000 / 0.998 / 0.994 / 1.006 | 1.004 / 1.002 / 0.993 / 1.000 / 0.995 |
| k17p | 1 | `new1:apex` |  | 1.988 | 2.086 | 1.000 / 0.995 / 0.985 / 0.994 / 1.005 | 0.994 / 0.991 / 0.984 / 0.996 / 0.995 |
| k17p | 2 | `new1:apex` |  | 2.164 | 2.291 | 1.018 / 1.011 / 1.020 / 1.020 / 1.017 | 1.016 / 1.024 / 1.025 / 1.016 / 1.020 |

17_clue limit 2 is the one benchmark cell that gets slower: Chromium +0.8% to +1.2% (floor) in
all five invocations, Firefox +0.5% to +1.9% (floor) and +0.8% to +2.0% (median) here, and
+2.4% (floor) / +1.2% (median) in the shorter series above; limit 1 is unchanged (0.990 to
1.008). On the transformed 17_clue set at limit 2 the cost is +0.3% to +2.9% in Chromium and
+1.1% to +2.0% (floor), +1.6% to +2.5% (median) in Firefox. So in Firefox this cell sits at the
2% limit, not clearly inside it. In Node the same cells are +0.4% to +0.9% (`k17`) and +0.9%
to +1.3% (`k17p`), and the stride sample of the whole 17_clue file is 0.988 / 0.993 (6.1).
Cause: the 17_clue puzzles that reach the search need 0.60 / 0.70 nodes per puzzle with
tdoku's rule against 0.50 / 0.57.

### 6.3 Candidates in the browsers (lab4, 3 invocations)

Chromium 158, floor µs (ratio of floors), then median:

| variant | mt L1 | mt L2 | k17 L1 | k17 L2 | h1106 L1 | h1106 L2 | h1905 L1 | h1905 L2 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|
| `apex_rw120` | 7.13 (1.000) | 9.97 (1.000) | 2.00 (1.000) | 2.18 (1.000) | 29.14 (1.000) | 58.12 (1.000) | 19.32 (1.000) | 34.46 (1.000) |
| `apex_cheap` | 6.45 (0.900) | 9.76 (0.977) | 2.04 (1.002) | 2.20 (1.010) | 28.35 (0.972) | 50.83 (0.875) | 18.00 (0.947) | 33.01 (0.963) |
| `apex_w140` | 6.63 (0.928) | 9.99 (0.984) | 2.00 (0.995!) | 2.15 (0.988) | 26.78 (0.916) | 53.24 (0.914) | 17.40 (0.912) | 32.08 (0.928) |
| `apex_w150` | 6.44 (0.911) | 9.92 (0.981) | 2.02 (0.998) | 2.19 (1.009) | 26.20 (0.895) | 51.53 (0.887) | 18.00 (0.929) | 31.97 (0.946!) |
| `apex_rw120_cv1` | 6.89 (0.954!) | 9.65 (0.956) | 2.01 (1.005) | 2.15 (0.993) | 27.28 (0.936) | 54.48 (0.937) | 18.12 (0.943) | 32.29 (0.947) |
| `tdoku_port` | 6.52 (0.912) | 9.63 (0.964) | 3.09 (1.555) | 3.25 (1.504) | 47.38 (1.623) | 87.77 (1.510) | 28.46 (1.473) | 54.11 (1.598!) |

| variant | mt L1 | mt L2 | k17 L1 | k17 L2 | h1106 L1 | h1106 L2 | h1905 L1 | h1905 L2 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|
| `apex_rw120` | 7.43 (1.000) | 10.51 (1.000) | 2.10 (1.000) | 2.23 (1.000) | 30.32 (1.000) | 60.04 (1.000) | 20.01 (1.000) | 35.35 (1.000) |
| `apex_cheap` | 6.69 (0.901) | 10.29 (0.978) | 2.10 (0.996) | 2.25 (1.009) | 29.27 (0.965) | 52.15 (0.868) | 19.02 (0.949) | 33.80 (0.958) |
| `apex_w140` | 6.92 (0.931) | 10.32 (0.983) | 2.08 (0.985) | 2.21 (0.983) | 27.46 (0.906) | 54.70 (0.911) | 18.21 (0.911) | 32.74 (0.927) |
| `apex_w150` | 6.79 (0.915) | 10.31 (0.982) | 2.10 (0.999) | 2.24 (1.004) | 27.10 (0.894) | 52.73 (0.877) | 18.56 (0.928) | 33.21 (0.940) |
| `apex_rw120_cv1` | 7.11 (0.954) | 9.99 (0.951) | 2.09 (0.993) | 2.21 (0.987) | 28.15 (0.928!) | 56.03 (0.932) | 18.85 (0.942) | 33.33 (0.943) |
| `tdoku_port` | 6.81 (0.915) | 10.10 (0.962) | 3.26 (1.548) | 3.35 (1.495) | 48.63 (1.604!) | 90.34 (1.506) | 29.59 (1.479) | 56.33 (1.596) |

Firefox 161, floor µs (ratio of floors), then median:

| variant | mt L1 | mt L2 | k17 L1 | k17 L2 | h1106 L1 | h1106 L2 | h1905 L1 | h1905 L2 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|
| `apex_rw120` | 7.05 (1.000) | 9.98 (1.000) | 2.00 (1.000) | 2.12 (1.000) | 27.77 (1.000) | 55.31 (1.000) | 18.96 (1.000) | 32.46 (1.000) |
| `apex_cheap` | 6.52 (0.922) | 10.06 (1.008) | 2.02 (0.988) | 2.14 (1.014!) | 27.75 (1.010) | 49.52 (0.895) | 18.60 (0.979) | 32.62 (0.993!) |
| `apex_w140` | 6.68 (0.957) | 10.02 (1.004) | 2.00 (0.972) | 2.09 (0.996) | 26.10 (0.940) | 53.01 (0.954) | 17.71 (0.929) | 31.24 (0.954) |
| `apex_w150` | 6.52 (0.932) | 10.03 (1.007) | 2.01 (1.007) | 2.17 (1.020) | 26.15 (0.925) | 51.39 (0.929) | 17.88 (0.963!) | 31.60 (0.962!) |
| `apex_rw120_cv1` | 6.83 (0.968) | 9.51 (0.953) | 2.00 (0.999) | 2.09 (0.999) | 26.54 (0.940) | 51.95 (0.939!) | 17.95 (0.962!) | 30.68 (0.934) |
| `tdoku_port` | 6.61 (0.944) | 9.86 (0.988) | 3.15 (1.566!) | 3.22 (1.519) | 46.10 (1.660!) | 86.83 (1.555) | 28.65 (1.515!) | 53.24 (1.626) |

| variant | mt L1 | mt L2 | k17 L1 | k17 L2 | h1106 L1 | h1106 L2 | h1905 L1 | h1905 L2 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|
| `apex_rw120` | 7.25 (1.000) | 10.23 (1.000) | 2.10 (1.000) | 2.21 (1.000) | 29.07 (1.000) | 57.79 (1.000) | 19.56 (1.000) | 34.11 (1.000) |
| `apex_cheap` | 6.69 (0.924) | 10.27 (1.004) | 2.09 (0.999) | 2.22 (1.008) | 29.28 (0.999) | 52.13 (0.903) | 19.12 (0.979) | 33.72 (0.973) |
| `apex_w140` | 6.89 (0.950) | 10.27 (1.005) | 2.07 (0.987) | 2.18 (0.990) | 27.45 (0.938) | 54.35 (0.941) | 18.21 (0.935) | 32.14 (0.942) |
| `apex_w150` | 6.80 (0.935) | 10.29 (1.005) | 2.10 (1.004) | 2.23 (1.010) | 27.20 (0.928) | 52.69 (0.911) | 18.65 (0.954) | 33.00 (0.967) |
| `apex_rw120_cv1` | 7.03 (0.970) | 9.75 (0.953) | 2.08 (0.998) | 2.19 (0.994) | 27.79 (0.951) | 54.05 (0.935) | 18.39 (0.942) | 32.24 (0.945) |
| `tdoku_port` | 6.73 (0.930) | 10.09 (0.987) | 3.25 (1.555) | 3.32 (1.504) | 48.43 (1.667) | 89.73 (1.553) | 29.48 (1.503) | 55.78 (1.623!) |

- In both browsers every candidate is faster than `rw120` on magictour limit 1 (Chromium /
  Firefox, floor): `apex_cheap` 0.900 / 0.922, `apex_w150` 0.911 / 0.932, `apex_w140` 0.928 /
  0.957, `apex_rw120_cv1` 0.954 / 0.968.
- Chromium agrees with Node cell by cell.
- Firefox differs in two places. Magictour limit 2 does not move for any change of rule (1.004
  to 1.008); only the cheaper kernel helps there (0.953). And `apex_cheap` gains nothing
  measurable on 1106 limit 1 and little on 1905_11+ (1.010, 0.979, 0.993), where `apex_w140`
  gains 4.6% to 7.1%.
- `apex_w140` has no cell above 1.005 in either browser. `apex_cheap` has 17_clue limit 2 at
  1.010 (Chromium) and 1.014 (Firefox) and 1106 limit 1 at 1.010 in Firefox.

### 6.4 Native control (not changed by this commit; 3 invocations)

`wasm_magictour/nat`: the same loop natively, engines by name. Floor µs (ratio of floors),
then median, for `-C target-cpu=native`, then the same two tables for
`-C target-cpu=x86-64-v3`:

| variant | mt L1 | mt L2 | kag L1 | kag L2 | k17 L1 | k17 L2 | h1106 L1 | h1106 L2 | h1905 L1 | h1905 L2 | mtm1 L1 | mtm1 L2 | gen2k L1 | gen2k L2 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| `native:apex` | 3.54 (1.000) | 5.27 (1.000) | 0.11 (1.000) | 0.11 (1.000) | 0.88 (1.000) | 0.94 (1.000) | 14.28 (1.000) | 28.53 (1.000) | 9.96 (1.000) | 17.69 (1.000) | 3.16 (1.000) | 3.41 (1.000) | 0.09 (1.000) | 0.09 (1.000) |
| `native:apex_cheap` | 4.01 (1.125) | 6.40 (1.214) | 0.11 (0.996) | 0.11 (0.999) | 0.90 (1.020) | 0.98 (1.044) | 18.57 (1.298) | 33.56 (1.176) | 12.54 (1.230) | 22.19 (1.241) | 2.67 (0.846) | 2.89 (0.848) | 0.08 (0.882) | 0.08 (0.872) |
| `native:apex_w150` | 4.00 (1.129) | 6.38 (1.212) | 0.11 (0.995) | 0.11 (0.999) | 0.90 (1.030) | 0.98 (1.041) | 16.95 (1.187) | 32.93 (1.152) | 11.69 (1.173) | 21.48 (1.188) | 2.72 (0.869) | 2.95 (0.864) | 0.08 (0.909) | 0.08 (0.896) |
| `native:tdoku_port` | 4.30 (1.214) | 6.71 (1.259) | 0.73 (6.671!) | 0.72 (6.679!) | 2.04 (2.318) | 2.10 (2.222!) | 31.32 (2.193) | 57.38 (2.011) | 19.38 (1.943) | 36.95 (2.078!) | 2.90 (0.921) | 3.13 (0.919) | 0.21 (2.394!) | 0.21 (2.363!) |

| variant | mt L1 | mt L2 | kag L1 | kag L2 | k17 L1 | k17 L2 | h1106 L1 | h1106 L2 | h1905 L1 | h1905 L2 | mtm1 L1 | mtm1 L2 | gen2k L1 | gen2k L2 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| `native:apex` | 3.72 (1.000) | 5.41 (1.000) | 0.12 (1.000) | 0.11 (1.000) | 0.92 (1.000) | 1.00 (1.000) | 15.01 (1.000) | 30.04 (1.000) | 10.23 (1.000) | 18.21 (1.000) | 3.17 (1.000) | 3.50 (1.000) | 0.09 (1.000) | 0.09 (1.000) |
| `native:apex_cheap` | 4.19 (1.125) | 6.56 (1.213) | 0.11 (0.995) | 0.11 (0.998) | 0.94 (1.023) | 1.04 (1.040) | 19.46 (1.287) | 34.74 (1.157) | 12.59 (1.231) | 22.52 (1.237) | 2.69 (0.850) | 2.97 (0.846) | 0.08 (0.872) | 0.08 (0.858) |
| `native:apex_w150` | 4.21 (1.132) | 6.58 (1.212) | 0.11 (0.990) | 0.11 (0.995) | 0.94 (1.021) | 1.03 (1.029) | 17.53 (1.168) | 34.40 (1.145) | 11.97 (1.170) | 21.74 (1.194) | 2.75 (0.869) | 3.03 (0.864) | 0.08 (0.897) | 0.08 (0.883) |
| `native:tdoku_port` | 4.53 (1.216) | 6.79 (1.255) | 0.77 (6.619!) | 0.76 (6.615!) | 2.14 (2.310) | 2.18 (2.183!) | 32.78 (2.184) | 60.39 (2.011) | 19.86 (1.941) | 37.81 (2.078) | 2.94 (0.928) | 3.22 (0.919) | 0.21 (2.402) | 0.22 (2.317!) |

| variant | mt L1 | mt L2 | kag L1 | kag L2 | k17 L1 | k17 L2 | h1106 L1 | h1106 L2 | h1905 L1 | h1905 L2 | mtm1 L1 | mtm1 L2 | gen2k L1 | gen2k L2 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| `x86-64-v3:apex` | 4.12 (1.000) | 5.81 (1.000) | 0.14 (1.000) | 0.14 (1.000) | 1.01 (1.000) | 1.11 (1.000) | 16.53 (1.000) | 32.71 (1.000) | 11.07 (1.000) | 19.75 (1.000) | 3.53 (1.000) | 3.91 (1.000) | 0.11 (1.000) | 0.11 (1.000) |
| `x86-64-v3:apex_cheap` | 4.42 (1.072) | 6.87 (1.176) | 0.15 (1.001) | 0.14 (0.999) | 1.03 (1.018) | 1.14 (1.031) | 20.10 (1.239) | 36.10 (1.104!) | 13.12 (1.185) | 23.39 (1.194) | 2.76 (0.785) | 3.04 (0.793) | 0.09 (0.822) | 0.09 (0.798) |
| `x86-64-v3:apex_w150` | 4.49 (1.094) | 6.87 (1.177) | 0.14 (1.000) | 0.14 (0.999) | 1.03 (1.019) | 1.14 (1.026) | 18.26 (1.124) | 35.95 (1.099) | 12.53 (1.131) | 22.70 (1.151) | 2.87 (0.821) | 3.17 (0.823) | 0.09 (0.864) | 0.10 (0.845) |
| `x86-64-v3:tdoku_port` | 4.73 (1.160!) | 7.08 (1.204) | 0.84 (5.779) | 0.83 (5.774!) | 2.24 (2.214) | 2.32 (2.102) | 34.22 (2.090!) | 63.34 (1.943!) | 20.71 (1.868) | 39.72 (2.011) | 3.01 (0.849) | 3.30 (0.845) | 0.22 (2.022) | 0.22 (1.946!) |

| variant | mt L1 | mt L2 | kag L1 | kag L2 | k17 L1 | k17 L2 | h1106 L1 | h1106 L2 | h1905 L1 | h1905 L2 | mtm1 L1 | mtm1 L2 | gen2k L1 | gen2k L2 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| `x86-64-v3:apex` | 4.21 (1.000) | 6.14 (1.000) | 0.15 (1.000) | 0.15 (1.000) | 1.07 (1.000) | 1.15 (1.000) | 17.17 (1.000) | 34.27 (1.000) | 11.62 (1.000) | 20.70 (1.000) | 3.77 (1.000) | 4.11 (1.000) | 0.11 (1.000) | 0.12 (1.000) |
| `x86-64-v3:apex_cheap` | 4.59 (1.090) | 7.25 (1.180) | 0.15 (1.000) | 0.15 (1.001) | 1.09 (1.015) | 1.19 (1.034) | 21.30 (1.238) | 38.05 (1.110) | 13.79 (1.186) | 24.73 (1.202) | 2.97 (0.786) | 3.26 (0.793) | 0.09 (0.816) | 0.10 (0.804) |
| `x86-64-v3:apex_w150` | 4.62 (1.099) | 7.27 (1.182) | 0.15 (0.999) | 0.15 (1.000) | 1.09 (1.016) | 1.18 (1.028) | 19.35 (1.128) | 37.92 (1.104) | 13.20 (1.136) | 23.94 (1.156) | 3.07 (0.818) | 3.39 (0.825) | 0.10 (0.857) | 0.10 (0.839) |
| `x86-64-v3:tdoku_port` | 4.96 (1.177) | 7.47 (1.216) | 0.84 (5.785!) | 0.84 (5.796) | 2.36 (2.198) | 2.42 (2.100) | 35.90 (2.110) | 66.40 (1.939) | 21.80 (1.863) | 41.62 (2.016) | 3.17 (0.841) | 3.47 (0.842) | 0.23 (2.000) | 0.23 (1.938) |

Native node counts (untimed, `results/n.nodes.jsonl`; identical to the wasm counts of the same
variant; the `nodes` field of `n.jsonl` itself is cumulative and must not be used):

| variant | mt L1 | mt L2 | k17 L1 | k17 L2 | h1106 L1 | h1106 L2 | h1905 L1 | h1905 L2 | mtm1 L1 | mtm1 L2 | gen2k L1 | gen2k L2 |
|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| `apex` | 4.21 | 5.72 | 0.50 | 0.57 | 19.09 | 38.62 | 11.66 | 20.71 | 6.90 | 7.64 | 0.23 | 0.24 |
| `apex_cheap` | 6.36 | 9.28 | 0.60 | 0.70 | 32.48 | 57.71 | 18.69 | 32.53 | 8.84 | 9.54 | 0.28 | 0.29 |
| `apex_w150` | 6.28 | 9.13 | 0.58 | 0.69 | 27.67 | 54.67 | 17.03 | 30.53 | 8.71 | 9.36 | 0.28 | 0.29 |
| `tdoku_port` | 6.07 | 8.94 | 0.31 | 0.36 | 59.76 | 110.44 | 34.07 | 63.20 | 8.72 | 9.42 | 0.28 | 0.29 |

Natively tdoku's rule is slower by 12% and 21% (magictour), 30% and 18% (1106), 23% and 24%
(1905_11+) with `target-cpu=native`, and by 7% to 24% with `x86-64-v3`; 17_clue +2% to +4%.
So the change must not be made natively, and it is not: the `cfg` is on `target_arch`. Seen in
passing and outside this question: natively the many-solution sets prefer tdoku's rule too
(`mtm1` 0.79 to 0.85, `gen2k` 0.80 to 0.88).

## 7. Recommendation

Adopt the wasm-only default `Policy::Cheap` (this commit). Measured effect on the shipping
build in Node 22: magictour limit 1 -10.6% (7.15 → 6.32 µs floor, 7.48 → 6.66 µs median),
limit 2 -3.1%; 1106 -4.1% / -14.4%; 1905_11+ -6.2% / -5.6%; kaggle and 17_clue within ±1%
(largest: 17_clue limit 2 +0.6% floor, +0.8% median). Chromium agrees. Firefox gains 7.6% on
magictour limit 1, 10.5% on 1106 limit 2, 2% on 1905_11+ and nothing on magictour limit 2 and
1106 limit 1.

Reasons for this variant rather than the others that pass the same test:

1. It has no parameter, so nothing is fitted to the benchmark sets; `apex_w140` / `apex_w150`
   carry a node-weight threshold chosen on them.
2. It has the largest gain on the target (magictour limit 1 in Node: 0.890 against 0.920 for
   `w140`, 0.899 for `w150`, 0.953 for `rw120_cv1`) and on many-solution inputs (`mtm1` 0.564
   against 0.645, 0.607, 0.917).
3. It removes the dependence of the wasm build on how each engine compiles the chooser.

What speaks against it, for the caller to weigh:

- 17_clue limit 2 gets slower: +0.6% (Node), +1.1% (Chromium), +0.5% to +2.4% (Firefox, two
  series); on the transformed 17_clue set up to +2.5% (Firefox median). Inside the 2%
  allowance in Node and Chromium, at it in Firefox (6.2).
- The tail (5.2, 5.3).
- In Firefox the gain is confined to magictour limit 1 and 1106 limit 2 (6.3).

`apex_w140` (`Policy::VolumeIfWeight(140)` in the wasm `DEFAULT_POLICY`, one line) answers
all three and gives up part of the target. Ratios to the default, floor, limit 1 / limit 2:

| | `apex_cheap` Node | `apex_w140` Node | `apex_cheap` Chromium | `apex_w140` Chromium | `apex_cheap` Firefox | `apex_w140` Firefox |
|---|---|---|---|---|---|---|
| magictour | 0.890 / 0.965 | 0.920 / 0.981 | 0.900 / 0.977 | 0.928 / 0.984 | 0.922 / 1.008 | 0.957 / 1.004 |
| 17_clue | 1.002 / 0.997 | 0.989 / 0.992 | 1.002 / 1.010 | 0.995 / 0.988 | 0.988 / 1.014 | 0.972 / 0.996 |
| forum_hardest_1106 | 0.959 / 0.864 | 0.909 / 0.911 | 0.972 / 0.875 | 0.916 / 0.914 | 1.010 / 0.895 | 0.940 / 0.954 |
| forum_hardest_1905_11+ | 0.934 / 0.943 | 0.902 / 0.923 | 0.947 / 0.963 | 0.912 / 0.928 | 0.979 / 0.993 | 0.929 / 0.954 |
| `mtm1` (many solutions) | 0.564 / 0.557 | 0.645 / 0.633 | | | | |
| hardest tenth for the cheap rule, limit 2: mt, 1106, 1905_11+ | 1.447, 1.556, 1.372 | 1.289, 1.105, 1.011 | | | | |
| hardest tenth for the volume rule, limit 2: mt, 1106, 1905_11+ | 0.789, 0.602, 0.664 | 0.853, 0.857, 0.800 | | | | |

(Tables 4.2, 5.1, 5.2, 6.3; kaggle in Node: 0.992 / 0.999 and 1.003 / 0.999.) By the 4% tie rule the two are
level on magictour limit 1 in all three engines; `apex_w140` is ahead on 1106 limit 1 (all
three) and on 1905_11+ limit 1 in Firefox, `apex_cheap` on 1106 limit 2 (Node, Firefox) and on
many-solution inputs. `apex_w140` passes the 4% target in Firefox by 0.3 points (floor; 1.0 by the median) and its
threshold was picked among 130, 140, 150, 160 on the benchmark sets (held-out sets in Node:
0.917 to 0.998, `gen2k` 0.728 / 0.714, table 5.1). The commit implements `Policy::Cheap`
because it has no parameter and the larger effect on the cell the question is about; if no
slower cell and the shorter tail matter more, switch the one line.

Further points:

- Node counts reported by the wasm package now differ from the native engine's for the same
  puzzle (they equal native `apex_cheap`). `branch_nodes` in stored wasm differential results
  change accordingly; counts, and solutions of puzzles with one solution, do not. For a
  puzzle with several solutions at limit 1 the solution returned may be a different valid one.
- The volume rule would pay in wasm again if the chooser were about 40% cheaper there (3.2).
  That is a code-generation project (no fills, no rebuilt constants, fewer live vectors) whose
  first attempt was a tie; not recommended without a profiler.

Not changed: native builds (same constant as before under `cfg(not(target_arch = "wasm32"))`),
the scalar wasm module (byte-identical: it has no `apex`), `ENGINES`, `DECISIONS.md` (left to
the caller; this would be a new entry next to D15 and D44).

## 8. Correctness

- `RUSTFLAGS="-C target-cpu=x86-64-v3" taskset -c 0-2 cargo test --release -p sudoku-engine`:
  3 + 4 + 5 tests passed.
- `cd engine/npm && taskset -c 0-2 node test.mjs` with the rebuilt modules: 268,104 checks
  passed (both builds, every engine, both limits, props and mixed).
- Full wasm differential of `apex` in the rebuilt SIMD module (`bench/scripts/differential_wasm.mjs`
  run from a copy that reads the data and golden files of the main checkout;
  `results/diffw.jsonl`): the 9 tdoku datasets complete plus mixed and props, both limits,
  22 rows, 7,734,954 answers, 0 not ok.
- Lab variants: `check.mjs` (count equal to `tdoku_port`'s, valid solution, equal solution when
  the puzzle has one) for all 47 solving variants timed, on 15 sets at both limits (the five
  benchmark sets, the held-out sets, all of props and mixed): 9,163,778 checks, 0 mismatches
  (`results/check.lab4.txt`). The same check for `new1:apex`: 50,290 checks, 0 mismatches. The
  rewritten kernel was compared with kernel 1 position by position (`_cvk`, panics on a
  difference): no difference.

## 9. What is in the commit

- `engine/src/apex/mod.rs`: the wasm-only default (the change).
- `engine/npm/sudoku_engine.simd.wasm`: rebuilt with `engine/build_wasm.sh`; the scalar module
  is unchanged. `engine/README.md`, `engine/npm/README.md`: one sentence each.
- `engine/wasm/Cargo.toml`, `engine/wasm/src/lib.rs`: feature `lab` (off by default) with two
  extra exports, `make_engine` (any `by_name` variant at run time) and `engine_nodes`.
  Experiment-only and harmless: a build without the feature is byte-identical to a build
  without these lines (checked against the parent commit's module before the engine change).
  `ENGINES` is untouched.
- `research/round4/WASM_MAGICTOUR.md` (this file, assembled by `mkreport.py` from
  `report.tmpl.txt` and the result files) and `research/round4/wasm_magictour/`: the timing
  and analysis scripts, the native control (`nat/`), the experiment-only patches against the
  parent commit (`lab/lab.patch`: burn, stop and first-k-nodes policies; `lab/patch_k1.py`:
  kernel rewrite; `lab/patch_cnt.py`: counting builds) and the raw result lines (`results/`).
  The scripts contain the absolute paths of the session they ran in. No puzzle files and no
  experiment modules are committed.
