# SAT / CP techniques on top of tdoku's triad propagation

Researcher: SAT/CP. Time box used: 12:57 to 13:45 machine clock (2026-12-05), at least 9 minutes of it queued on the benchmark lock.

**Outcome in one paragraph.** Of 14 variants across the five ideas, 13 are killed with numbers. One survives narrowly: *lazy global unit nogoods* (idea 1c), the size-1 special case of clause learning, done without an implication graph. It is 0.93x-0.95x of `tdoku_port`'s time on `forum_hardest_1106` at limit 2 in three separate locked runs, and 1.00x-1.05x on every other dataset. Whether it composes with PR #14's branching is not measured. Everything else that reduces nodes (full learning, backjumping, lookahead, dilemma rule, pairs, all-different GAC, SCC, parity) costs more per node than it saves, because one tdoku node costs about 4,090 instructions.

## Method and conventions

- Prototype: `research/sat_cp/src/main.rs` (one binary, 105 engines, all on `LabState`, i.e. on tdoku_port's own propagation at its own speed). `sc_plain` is the same framework with every technique off; it reproduces `tdoku_port`'s counts exactly (41,416 nodes / 82,832 propagations on 1106) and its time (61.1 µs against 61.7 and 60.0 in the same run).
- Sanity against the brief: `pr1_fix_pick` = 11,141 / 121,262, `pr2_fix_pick` = 2,835 / 246,056 and `pr3_fix_pick` = 1,756 / 430,240, identical to the brief's `lab_la*` figures.
- `branch_nodes` = real binary branches. `candidates_tried` = **propagations** the search itself performs: branch arms, probe arms, root tests and applications of learned units. Oracle replays (ideas 1a, 1b) are not counted; they are reported separately.
- Datasets: `puzzles6_forum_hardest_1106` (all 375), `puzzles5_forum_hardest_1905_11+` (`--n 3000`, stride), `puzzles3_magictour_top1465` (all 1,465), `puzzles2_17_clue` (`--n 5000`), `puzzles7_serg_benchmark` (all 10,000). Limit 2 unless stated.
- Validation: every engine is "ok" on `bench/data/props` at both limits (210 of 210, `out/validate_props.txt`); every engine quoted below is "ok" through `sbench`'s worker on the dataset it is quoted on (185 of 185, `out/validate_datasets.txt`).
- Builds: tuned = `-C target-cpu=native` for node counts and times; portable = `-C target-cpu=x86-64-v3` for callgrind instruction counts.
- One implementation note a reader must know: `LabState` has no call to eliminate an arbitrary band configuration, and I may not edit the engine. `main.rs` locates the bands' pending-elimination vectors inside `LabState` by a start-up self-test and writes them directly, then lets `decide_band(band, 0, true)` propagate. The self-test asserts that this reproduces `decide_band(.., false)` bit for bit. A real implementation would use the engine's internals.

Commands (run from the repository root):

```
cd research/sat_cp && RUSTFLAGS="-C target-cpu=native" taskset -c 0-2 cargo build --release \
    --target-dir /home/user/sudoku-solver-rust/target/research-sat_cp
RUSTFLAGS="-C target-cpu=x86-64-v3" taskset -c 0-2 cargo build --release \
    --target-dir /home/user/sudoku-solver-rust/target/research-sat_cp/v3      # for callgrind
research/sat_cp/validate.sh                      # props corpus, both limits, every engine
research/sat_cp/validate_ds.sh 2 learn,lu2p_g16  # worker validation on the measured datasets
research/sat_cp/counts.sh 2 tdoku_port,learn,lu2p_g16 1106 1905 magic 17 serg   # nodes, propagations
research/sat_cp/icount.sh 2 tdoku_port,lu2p_g16 third_party/tdoku/data/puzzles6_forum_hardest_1106 0
flock /tmp/sudoku-bench.lock target/research-sat_cp/release/sat_cp run --solvers tdoku_port,lu2p_g16,tdoku_port \
    --datasets puzzles6_forum_hardest_1106=third_party/tdoku/data/puzzles6_forum_hardest_1106 \
    --limits 2 --n 3000 --passes 5 --min-time-ms 300 --out research/sat_cp/out/x.jsonl
```

`SC_STATS=1` makes an engine print its extra counters (conflicts, nogood sizes, hits, tests) on exit. Raw outputs are in `research/sat_cp/out/`.

Baseline, same binary (limit 2): nodes per puzzle 1106 110.44, 1905_11+ 62.14, magictour 8.94, 17-clue 0.541, serg 7.04. Instructions per puzzle (callgrind, x86-64-v3): 1106 449,385; 1905_11+ 278,099 (n=1000); magictour 50,387; 17-clue 19,250 (n=3000).

---

## Idea 1. Clause learning / nogood recording

### 1. Core idea and sources

Record the reason for each dead end as a nogood and use it to prune later nodes (CDCL: Marques-Silva and Sakallah, GRASP, 1996; Moskewicz et al., Chaff, DAC 2001; Eén and Sörensson, MiniSat, SAT 2003, http://minisat.se). Code read: tdoku's `other/other_minisat.cc` (BSD-2) to confirm that its "guesses" column for MiniSat is MiniSat's decision count minus one per model. Papers cited from memory; none was fetched in this session.

### 2. Why it might beat tdoku

tdoku is plain chronological DPLL. If the same dead end is rediscovered in several subtrees, a stored nogood removes the repeats. It would matter only on the hard sets (60-110 nodes per puzzle). Nothing in it depends on SIMD width, so it survives wasm simd128 unchanged.

### 3. Prototypes

- **1a `cbj`, 1b `learn`** (oracle, an upper bound). At every dead end the conflict set is found by replaying subsets of the decision trail from the root and deleting greedily, most recent decision first, so it is an irreducible subset of the decisions. Nogoods are stored as sets of band-configuration literals and unit-propagated at every node by entailment in the state (so a nogood fires whether its literals were decided or derived). The replays are not charged. This bounds what an implication-graph CDCL over the same literals could do; it does not measure 1-UIP clauses over cell and triad literals, which could be more or less general.
- **1c `lu*`** (real, no oracle): lazy global units. When a decision literal "configuration c of (band, digit) holds" fails immediately for the T-th time in a puzzle, test it once against the root state (one propagation). If it fails there, it is false everywhere: eliminate it in the root and in every state the search later resumes. `lu2p_g16` = T 2, positive literals only, tests enabled once the puzzle has used 16 nodes.

### 4. Numbers

Oracle, limit 2, total nodes (ratio to tdoku_port):

| dataset | tdoku_port | `cbj` (1a) | `learn` = learning + CBJ (1b) |
|---|---:|---:|---:|
| 1106 (375) | 41,416 | 35,109 (0.848) | 23,795 (0.575) |
| 1905_11+ (3000) | 186,409 | 168,962 (0.906) | 132,052 (0.708) |
| magictour (1465) | 13,104 | 11,488 (0.877) | 9,108 (0.695) |
| 17-clue (5000) | 2,706 | 2,447 (0.904) | 2,127 (0.786) |
| serg (10000) | 70,449 | 70,430 (1.000) | 70,085 (0.995) |

Limit 1: 1106 22,410 -> 19,303 (`cbj`) -> 14,289 (`learn`, 0.638); 1905_11+ 0.921 / 0.766; magictour 0.896 / 0.808.

Are learned nogoods reused on trees this small? Yes. On 1106 with `learn`: 20,353 dead ends analysed (54.3 per puzzle); a stored nogood forced a literal 4,898 times (13.1 per puzzle, 0.21 per node); 374 of 375 puzzles had at least one such hit. Minimised conflict sets average 2.54 decisions at an average trail depth of 7.2; sizes 1 / 2 / 3 / 4 / 5 / 6+ = 2,549 / 7,750 / 7,068 / 2,526 / 414 / 46. Restricting the store to short nogoods, without backjumping: size 1 only 31,782 nodes (0.767), size <= 2 25,486 (0.615), all 23,587 (0.570). So about 90% of the benefit is in nogoods of one or two literals.

What it costs. The oracle needed 146,567 replays for 23,795 nodes (6.2 replays per node, each several propagations), so replay-based analysis loses outright. An implication graph needs a reason per derived literal, which tdoku's vectorised propagation does not produce. The reference point for a solver that does keep reasons is MiniSat on tdoku's own triad encoding, from tdoku's harness on this machine (`out/tdoku_scc_minisat.txt`; `-n 3000`, cores 0-2 without the lock, so the times are indicative only; its sample differs from sbench's, so its guess counts differ slightly from the table above):

| dataset | tdoku guesses / µs | minisat_augmented (triads) decisions / µs |
|---|---:|---:|
| 17-clue | 0.69 / 2.7 | 1.15 / 195.8 |
| magictour | 8.92 / 6.7 | 18.83 / 523.9 |
| 1905_11+ | 61.17 / 44.5 | 96.85 / 1,940 |
| 1106 | 110.50 / 60.2 | 123.93 / 2,332 |
| serg | 7.05 / 1.9 | 15.46 / 330 |

A real CDCL solver on the same encoding takes more decisions than tdoku on every dataset and 39x-174x the time.

Lazy global units (1c), limit 2. Nodes, and propagations including tests and applications:

| dataset | tdoku_port nodes / props | `lu1` (T=1, both polarities) | `lu2p` | `lu2p_g16` |
|---|---:|---:|---:|---:|
| 1106 | 41,416 / 82,832 | 32,669 / 80,676 | 34,257 / 73,526 (0.888) | 34,487 / 73,895 (0.892) |
| 1905_11+ | 186,409 / 372,818 | 167,991 / 430,806 | 175,490 / 375,374 (1.007) | 176,450 / 375,917 (1.008) |
| magictour | 13,104 / 26,208 | 9,946 / 30,623 | 11,950 / 25,736 (0.982) | 12,290 / 25,303 (0.965) |
| 17-clue | 2,706 / 5,412 | 2,111 / 6,072 | 2,486 / 5,247 (0.970) | 2,539 / 5,137 (0.949) |
| serg | 70,449 / 83,336 | 70,428 / 85,832 | 70,445 / 83,683 | 70,449 / 83,336 (1.000) |

On 1106, `lu1` made 13,766 root tests for 392 hits; those 392 unit facts (about one per puzzle) remove 21% of the nodes. Negative literals never hit on 1106 (0 of 6,808 tests), which is why the positive-only variants win. A scoped variant that tests at the deepest common ancestor of two failures (`ls`) found 3,729 facts but needed 92,081 propagations (1.11x): worse.

Time, tuned build, locked, limit 2 unless marked, µs per puzzle (median; best in brackets):

| run (file in `out/`) | dataset | tdoku_port (first, last) | `lu2p` | `lu2p_g16` |
|---|---|---:|---:|---:|
| `time_lu_a` | 1106 | 62.23, 65.69 (60.17, 60.21) | 59.70 (56.95) | |
| `time_final_l2` | 1106 | 60.89, 62.83 (60.26, 61.93) | 58.05 (56.29) | 69.42 (57.06) |
| `time_final_b` | 1106 | 61.00, 60.42 (59.87, 59.81) | | 56.82 (55.91) |
| `time_final_l2` | magictour | 6.86, 6.85 (6.74, 6.74) | 9.59 (7.24) | 7.14 (6.95) |
| `time_final_l2` | 1905_11+ | 42.12, 38.29 (39.52, 38.07) | 42.18 (40.09) | 40.32 (39.94) |
| `time_final_b` | 17-clue | 2.53, 2.48 (2.44, 2.43) | | 2.51 (2.47) |
| `time_final_b`, limit 1 | 1106 | 33.13, 33.59 (32.69, 32.47) | | 40.04 (32.39) |
| `time_final_b`, limit 1 | 17-clue | 2.35, 2.35 (2.29, 2.33) | | 2.51 (2.37) |

Best-of-5 ratio on 1106 limit 2: 0.946 (`lu2p`), 0.934 (`lu2p`), 0.934 (`lu2p_g16`) in the three runs. Two medians (69.42 and 40.04) are disturbed passes; their best-of values agree with the other runs. Elsewhere 1.00x-1.05x. At limit 1 on 1106 the measured time is 1.00x.

Instructions per puzzle (callgrind, x86-64-v3), against `tdoku_port` and against `sc_plain` (the same framework with the technique off, which isolates the technique from prototype overhead):

| dataset | tdoku_port | `sc_plain` | `lu2p_g16` | vs tdoku_port | vs `sc_plain` |
|---|---:|---:|---:|---:|---:|
| 1106, limit 2 | 449,385 | 465,050 | 422,250 | 0.940 | 0.908 |
| 1106, limit 1 | 241,728 | 250,216 | 238,199 | 0.985 | 0.952 |
| 1905_11+ (n=1000) | 278,099 | 287,072 | 290,595 | 1.045 | 1.012 |
| magictour | 50,387 | 52,044 | 51,775 | 1.028 | 0.995 |
| 17-clue (n=3000) | 19,250 | 19,759 | 19,819 | 1.030 | 1.003 |

### 5. Verdict

- **1a, 1b full learning / CDCL: KILL.** Strongest evidence: the node ceiling with free, perfect conflict analysis is 0.575x on 1106, while the only ways to get the analysis are replay (6.2 replays per node) or reason tracking, and MiniSat with reason tracking on the triad encoding is 39x slower than tdoku with more decisions. PR #14 reaches 0.49x nodes for about 330 extra cycles per decision.
- **1c lazy global units: CONTINUE, low priority and conditional.** Strongest evidence: 0.934-0.946x time on 1106 limit 2 in three locked runs, confirmed by 0.940x instructions. It is the only variant in this report that beats `tdoku_port` anywhere. It is a one-dataset, 6% win, and it is 1.01x on 1905_11+.
  - What to build: in `branch_on_band_and_value`, when the assignment arm fails below the root and the puzzle has used >= 16 nodes, mark (band, digit, lane) in a 324-bit set; on the second failure of the same key, copy the saved root state, eliminate the other configurations of that digit, propagate. If that fails, OR the configuration into a per-band `global_elims` vector, apply it to the root, and on every resume of a negation arm apply `global_elims` to the state (six `vptest`s when nothing is pending). Roughly 40 lines; scalar bookkeeping only, so it works unchanged in wasm simd128.
  - Expected gain when integrated (from the `sc_plain` column): 1106 limit 2 about -9%, limit 1 about -5% in instructions (measured time at limit 1 was 1.00x); 1905_11+ +1%; magictour, 17-clue, serg, kaggle 0% (the gate keeps it off).
  - Composition: independent of a front end for easy puzzles (it never triggers there). **Composition with PR #14 is not measured**; PR #14's rule is 350 lines of AVX2 and belongs to the branching agent. The gain comes from the same failed literal being rediscovered in many subtrees, and a tree half the size has fewer repeats, so expect less than 6%. Test it on the PR #14 port before spending more than an hour on it; if it shows under 3% there, kill it.

---

## Idea 2. Failed-literal probing, lookahead, singleton arc consistency, dilemma rule

### 1. Core idea and sources

Probe both arms of a candidate decision before branching: an arm that fails forces the other (failed literal; lookahead solvers, Heule and van Maaren, Handbook of Satisfiability ch. 5, 2009; singleton arc consistency, Debruyne and Bessière, IJCAI 1997). The dilemma rule keeps what both arms agree on (Sheeran and Stålmarck, FMCAD 1998). Cited from memory. No external code read.

### 2. Why it might beat tdoku

The brief's naive lookahead cuts nodes up to 23x. In exhaustive search (limit 2) both arms of the chosen decision are computed anyway, so a probe of the chosen variable is free; the question is whether the other probes can be made rare or cheap enough. Survives wasm (no new vector code).

### 3. Prototype

Engines `pr<scope>_<mode>[_pick][_dN|_mN]` and `dil*`. Scope 1: the 2-configuration digits of tdoku's band; 2: every 2-configuration (band, digit); 3: every option. Mode `fix`: restart after each failed literal; `pass`: one pass; `first`: stop at the first failed literal. `_pick`: branch on the best-scoring probe, else keep tdoku's rule. `_dN`: only at depth < N (`_d1` = root only); `_mN`: only at depth >= N. In all of them the probe states of the variable finally branched on are reused as the children, so that probe is never wasted.

### 4. Numbers (1106, limit 2; baseline 41,416 nodes / 82,832 propagations)

| variant | nodes | propagations | ratio props | µs (same run: tdoku_port 61.69, 60.00; sc_plain 61.10) |
|---|---:|---:|---:|---:|
| `pr1_fix_pick` | 11,141 | 121,262 | 1.46 | 83.96 |
| `pr1_pass_pick` | 14,961 | 115,324 | 1.39 | 80.94 |
| `pr1_first` (stop at first failed literal) | 19,727 | 115,478 | 1.39 | |
| `pr1_pass_pick_m2` | 15,238 | 108,094 | 1.30 | 80.12 |
| `pr1_pass_pick_m4` | 16,464 | 98,410 | 1.19 | 73.69 |
| `pr1_pass_pick_m6` | 22,256 | 89,454 | 1.08 | |
| `pr1_pass_pick_m8` | 32,041 | 84,482 | 1.02 | |
| `pr1_pass_pick_m10` | 38,828 | 83,036 | 1.002 | |
| `pr2_pass_pick` | 3,374 | 210,580 | 2.54 | 106.89 |
| `pr2_pass_pick_m3` | 4,734 | 157,268 | 1.90 | 97.73 |
| `pr2_fix_d1` (root only) | 41,317 | 102,888 | 1.24 | |
| `pr3_fix_d1` (root only, every option) | 33,226 | 130,956 | 1.58 | |
| `pr2_pass_pick_d3` | 30,118 | 169,700 | 2.05 | |
| `dil1_fix` (vs `pr1_fix` 11,391 / 123,318) | 11,164 | 134,712 | 1.63 | |
| `dil2_fix_pick` (vs `pr2_fix_pick` 2,835 / 246,056) | 2,292 | 250,206 | 3.02 | |

- Time follows propagations: 0.279 µs per propagation for tdoku_port, 0.263 for `pr1_pass_pick`, 0.190 for `pr2_pass_pick`. Callgrind: `pr1_pass_pick_m4` 586,018 instructions per puzzle on 1106 against 449,385 (1.30x) and 54,862 against 50,387 on magictour (1.09x).
- No setting gets under the baseline's propagation count in 35 configurations (`out/counts_probe_1106_l2.txt`, `out/counts_misc_1106_l2.txt`); restricting the probing harder converges to it from above (m4 1.19, m6 1.08, m8 1.02, m10 1.002).
- Root-only probing of the 2-configuration digits finds 4 failed literals in 375 hard puzzles.
- Other datasets, propagation ratio for `pr1_pass_pick` / `pr1_pass_pick_m4`: 1905_11+ 1.44 / 1.15, magictour 1.35 / 1.04, 17-clue 1.19 / 1.03, serg 5.6 / 2.7. On 17-clue root probing removes almost all branching (`pr2_fix_d1`: 2,706 -> 34 nodes) but needs 7,418 propagations against 5,412 (1.37x).
- Limit 1 (1106): 43,536 propagations for tdoku_port, 63,079 for `pr1_pass_pick`, 52,544 for `_m4`.
- Why reuse cannot rescue it: counting only useful work in `pr1_pass` (15,319 branches + 22,352 failed literals, 2 propagations each) gives 75,342, i.e. 0.91x of the baseline even if no probe were ever wasted; the measured total is 119,564. For scope 2 the same accounting gives 0.54x (4,274 + 17,931 decisions), measured 3.19x. Lookahead's saving is "branch first on the variable with a dead arm", which is a branching rule, and PR #14 gets 0.49x nodes without probing.
- Dilemma rule: 2% fewer nodes at scope 1, 19% at scope 2, 14% at scope 3; more propagations at scopes 1 and 2 (the cell-level merge itself is a prototype-only cost and is not counted).

### 5. Verdict

**KILL** (probing in every restricted form, SAC, dilemma rule). Strongest evidence: the best variant measured in the same run is 73.69 µs against 61.69 / 60.00 on 1106, and the propagation count never drops below the baseline in 35 configurations. It does not compose with PR #14: it competes with it for the same saving.

---

## Idea 3. Stronger propagation: pairs, all-different GAC, 2-SAT / SCC

### 1. Core idea and sources

tdoku's unit propagation over triads gives singles and locked candidates. Stronger: naked / hidden subsets, generalised arc consistency on the 27 all-different constraints (Régin, AAAI 1994; Simonis, "Sudoku as a constraint problem", 2005), and reasoning on the binary implication graph (SCC, as in tdoku's `src/solver_dpll_triad_scc.cc`, BSD-2, read; and its write-up, section "Strongly Connected Components", `third_party/tdoku/docs/sudoku.md` lines 774-859, 2019, https://t-dillon.github.io/tdoku/).

### 2. Why it might beat tdoku

Fewer nodes on every dataset that branches; on 17-clue and magictour most of the branching is on puzzles a human would solve with pairs. Scalar passes survive wasm; a vectorised box-only pass would need only swizzles that simd128 has.

### 3. Prototype

`hall_*` engines: after tdoku's propagation, prune by Hall sets on each unit to a fixpoint (sizes 2 and 7 = naked and hidden pairs; 2, 3, 6, 7 = plus triples; all sizes = all-different GAC by Hall's theorem). Written for generality, used for node counts only. `fq*` engines: a lean scalar naked + hidden pairs pass for real cost (`fq1_d1` = one pass, at the root only, only on puzzles that propagation did not solve). SCC: tdoku's own dev solvers, run in its harness.

### 4. Numbers

Nodes relative to tdoku_port, limit 2:

| dataset | pairs | + triples | GAC | pairs, boxes only | pairs, root only (`fq_d1`) |
|---|---:|---:|---:|---:|---:|
| 1106 | 0.829 | 0.795 | 0.793 | 0.945 | 0.999 |
| 1905_11+ | 0.847 | | 0.817 | 0.957 | 0.998 |
| magictour | 0.568 | | 0.546 | 0.869 | 0.719 |
| 17-clue | 0.436 | | 0.426 | 0.596 | 0.466 |
| serg | 0.991 | | 0.991 | 0.999 | 0.998 |

Split on 1106: naked pairs alone 0.891, hidden pairs alone 0.872; rows and columns only 0.852, boxes only 0.945. So GAC adds 4% over pairs, and the part that fits tdoku's box vectors (boxes only) is a third of the pair benefit. On top of lookahead GAC adds 4% (`hall_gac_pr2` 2,719 vs 2,835 nodes).

Cost. One tdoku node is about 4,090 instructions, so on 1106 a pairs pass at every node must cost under 0.171 / 0.829 x 4,090 = 843 instructions including the propagation it triggers. Measured instructions per puzzle (callgrind, x86-64-v3; `out/icount_pairs.txt`, `out/icount_final.txt`):

| engine | magictour | 17-clue (n=3000) | 1106 |
|---|---:|---:|---:|
| tdoku_port | 50,387 | 19,250 | 449,385 |
| `sc_plain` | 52,044 | 19,759 | 465,050 |
| `fq1_d1` (one pass, root only) | 55,088 | 21,100 | |
| `fq_d1` (fixpoint, root only) | 59,999 | | |
| `fq1_d3` | 80,352 | | |
| `fq1` (one pass, every node) | 106,584 | | 1,600,735 |

The root pass on magictour saves 1.94 nodes = 7,900 instructions per puzzle and costs 12,700 (the scan plus the propagation of 1.7 cell restrictions). Time, locked, limit 2 (`time_final_l2`): `fq1_d1` magictour 9.93 µs median, 7.78 best, against tdoku_port 6.86 / 6.85 (best 6.74); 1106 64.36 against 60.89 / 62.83; 1905_11+ 40.39 against 42.12 / 38.29.

SCC, tdoku's harness (`out/tdoku_scc_minisat.txt`, guesses per puzzle, µs indicative only):

| dataset | `_tdev_dpll_triad` | `_scc_i` (inference) | `_scc_ih` | tdoku |
|---|---:|---:|---:|---:|
| 17-clue | 0.87 / 71 µs | 0.24 / 91 | 0.14 / 85 | 0.69 / 2.7 |
| magictour | 12.88 / 182 | 5.44 / 398 | 2.82 / 289 | 8.92 / 6.7 |
| 1905_11+ | 126.4 / 1,292 | 52.6 / 3,471 | 33.1 / 2,274 | 61.2 / 44.5 |
| 1106 | 259.3 / 2,558 | 88.1 / 5,333 | 67.5 / 4,372 | 110.5 / 60.2 |
| serg | 6.59 / 63.5 | 6.44 / 207 | 8.45 / 324 | 7.05 / 1.9 |

SCC inference cuts the dev solver's guesses 2.4x-3.6x on the four unique-solution sets (1.02x on serg) and makes it 1.3x-3.3x slower; tdoku's author reached the same conclusion in 2019 ("all of our SCC-based solvers are slower than the base dpll+triad version").

### 5. Verdict

**KILL** for pairs, triples, GAC and SCC, at every node and as a root-only pass. Strongest evidence: the cheapest real form (`fq1_d1`) is 1.093x instructions and 1.15x best-of time on magictour, the dataset where a root pass removes the most search (0.783x nodes for that variant). A vectorised pass would have to cost under about 3,000 instructions with its follow-on propagation just to break even on magictour, and under 843 on 1106. The one residual: the 17-clue and magictour node ratios (0.44, 0.57) are large, so if a JCZ-style front end already holds digit-position bitboards, a pairs pass there could be re-examined by its owner; from this representation it does not pay.

---

## Idea 4. Conflict-driven search strategy: backjumping, wdeg, restarts

### 1. Core idea and sources

Conflict-directed backjumping (Prosser, Computational Intelligence 9(3), 1993); dom/wdeg (Boussemart, Hemery, Lecoutre, Sais, ECAI 2004); impact-based search (Refalo, CP 2004); randomised restarts for heavy-tailed search (Gomes, Selman, Kautz, AAAI 1998). Cited from memory.

### 2. Why it might beat tdoku

Backjumping skips a right arm whose left arm failed for reasons that do not involve the decision. Weights steer branching toward variables that keep failing. Restarts cut heavy tails at limit 1.

### 3. Prototype

`cbj` (oracle conflict sets, as in idea 1). `wdeg` (score = configurations / (1 + weight), weight bumped when an arm of that (band, digit) fails at once: real, no oracle), `wdeg_tie` (weights only break ties among equal configuration counts), `cbj_vs` / `learn_vs` (weights bumped from the oracle's conflict sets, VSIDS style). `rr8`, `rr32`: random choice among tdoku's 2-configuration digits, random arm order, restart after 8 or 32 nodes with the cutoff growing 1.5x; limit 1 only. Impact-based search was not built: it is lookahead-scored branching, covered by idea 2's `_pick` variants and owned by the branching agent.

### 4. Numbers (nodes relative to tdoku_port)

| variant | 1106 | 1905_11+ | magictour | 17-clue | serg |
|---|---:|---:|---:|---:|---:|
| `cbj` (oracle), limit 2 | 0.848 | 0.906 | 0.877 | 0.904 | 1.000 |
| `wdeg`, limit 2 | 1.035 | 1.158 | 0.876 | 0.860 | 1.000 |
| `wdeg_tie`, limit 2 | 1.038 | 1.038 | 0.844 | 0.856 | 1.001 |
| `cbj_vs` vs `cbj`, limit 2 | 1.110 | | | | |
| `learn_vs` vs `learn`, limit 2 | 1.182 | | | | |
| `rand` (no restart), limit 1 | 1.022 | 1.029 | 0.970 | | |
| `rr32`, limit 1 | 1.570 | 1.414 | 1.050 | | |
| `rr8`, limit 1 | 1.880 | 1.781 | 1.301 | | |

- Backjumping on 1106: 5,120 right arms skipped in 35,109 nodes; conflict sets average 3.89 decisions at depth 7.87. A 15% ceiling that needs the same conflict analysis as idea 1.
- There is no heavy tail to cut: nodes per puzzle on 1106 at limit 1 are mean 59.8, median 47, p90 125, p99 203, max 328 (`out/dist_nodes.txt`). At limit 2 a restart without learning only repeats work.

### 5. Verdict

**KILL** all four. Backjumping: at most 0.848x nodes with a free oracle, and no cheap source of conflict sets. Weights: worse on both hard sets in all four variants; the 12-16% on magictour and 17-clue is dominated by PR #14 (0.57x and 0.61x nodes there). Restarts: 1.05x-1.88x nodes.

---

## Idea 5. Encodings, parity and cardinality reasoning

### 1. Core idea and sources

Which redundant clauses make unit propagation strongest (Lynce and Ouaknine, "Sudoku as a SAT problem", 2006; Kwon and Jain, 2006; tdoku's write-up, 2019, which introduces the triad encoding); Gaussian elimination on XOR constraints inside SAT (Soos, Nohl, Castelluccia, SAT 2009). Cited from memory.

### 2. Why it might beat tdoku

A stronger encoding gives more deductions per propagation for free. The 324 exactly-one constraints are also parity equations, and their sums over GF(2) are not unit-propagation consequences.

### 3. Prototype

Encodings: tdoku's harness runs MiniSat on four encodings; I ran it on the five datasets (`out/tdoku_scc_minisat.txt`). Parity: engine `gf2` runs Gauss-Jordan over GF(2) on the 324 equations at every node, applies every variable the system determines, and refutes on 0 = 1.

### 4. Numbers

MiniSat decisions per puzzle by encoding (same solver, so this isolates the encoding):

| dataset | minimal | natural | complete | augmented (triads) |
|---|---:|---:|---:|---:|
| 17-clue | 648.4 | 591.9 | 5.08 | 1.15 |
| magictour | 281.0 | 252.4 | 38.25 | 18.83 |
| 1905_11+ | 808.4 | 771.6 | 131.0 | 96.85 |
| 1106 | 1,094.9 | 1,047.9 | 180.6 | 123.9 |

The triad encoding is the strongest of the four, by 1.35x-4.4x over "complete"; tdoku already uses it. The next step up in propagation strength is idea 3, which is killed on cost.

Parity, limit 2 nodes: 1106 41,416 -> 39,187 (0.946; 1,599 nodes refuted, 2,226 cell restrictions); magictour 13,104 -> 11,850 (0.904). The elimination is a 324-row matrix reduction per node (10^5 to 10^6 word operations) against a 4,090-instruction node. Cardinality reasoning beyond exactly-one has nothing to act on: every Sudoku constraint is exactly-one, and all-different (idea 3) is the cardinality-style strengthening.

### 5. Verdict

**KILL.** Strongest evidence: parity reasoning removes 5% of nodes on 1106 at a cost two orders of magnitude above a node; no encoding stronger than the triad one is known short of the idea 3 propagators.

---

## Limits of this report

- Oracle results (1a, 1b, `cbj`) use irreducible subsets of band-configuration decisions. 1-UIP clauses over cell and triad literals were not measured.
- Composition with PR #14's branching was not measured for anything; only the argument in each verdict is offered.
- tdoku-harness numbers (MiniSat, SCC) were taken on cores 0-2 without the lock: guess counts are exact for that sample, times are indicative.
- The machine was noisy: tdoku_port's two medians within one invocation differ by up to 10% (42.12 and 38.29 on 1905_11+). Ratios under 5% are within that noise; the 1106 result for 1c rests on three runs plus the instruction count.
- 1905_11+ is a 3,000-puzzle stride sample (1,000 for callgrind); 17-clue 5,000 (3,000).
- The prototype reaches into `LabState`'s memory layout (see Method); it is guarded by a start-up self-test but is not something to ship.

## Summary

| idea | datasets helped | best measured ratio vs tdoku_port (limit 2) | verdict |
|---|---|---|---|
| 1a/1b CDCL, nogood learning (oracle) | hard sets, nodes only | nodes 0.575 (1106), 0.708 (1905_11+); no cheap implementation; MiniSat 39x slower | KILL |
| 1c lazy global unit nogoods (`lu2p_g16`) | 1106 only | time 0.934-0.946 (1106); 1.00-1.05 elsewhere; instructions 0.940 | CONTINUE (low priority; test with PR #14 first) |
| 2 failed-literal probing, restricted forms | none | time 1.19 (`pr1_pass_pick_m4`, 1106); props never < 1.002 | KILL |
| 2 root-only probing | none | props 1.24 (1106), 1.37 (17-clue) | KILL |
| 2 dilemma rule | none | props 1.63 (scope 1), 3.02 (scope 2) | KILL |
| 3 naked/hidden pairs, every node | none | nodes 0.829 (1106), instructions 3.56 | KILL |
| 3 pairs, root-only pass | none | nodes 0.783, instructions 1.093, time 1.15 (magictour) | KILL |
| 3 all-different GAC | none | nodes 0.793 (1106): 4% beyond pairs | KILL |
| 3 SCC / 2-SAT (tdoku dev solvers) | none | guesses 0.61 of tdoku (1106), time 73x | KILL |
| 4 backjumping (oracle) | none | nodes 0.848 (1106) | KILL |
| 4 wdeg / VSIDS-style weights | easy sets, nodes only | nodes 1.035 (1106), 1.158 (1905_11+), 0.876 (magictour) | KILL |
| 4 randomised restarts (limit 1) | none | nodes 1.57-1.88 (1106) | KILL |
| 5 encodings | none | triad encoding already the strongest of four | KILL |
| 5 GF(2) parity reasoning | none | nodes 0.946 (1106) at >100x node cost | KILL |
