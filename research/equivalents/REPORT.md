# Equivalent problems and 2022-2026 literature: what could make `apex` faster

Scout run on 2026-12-05. I changed nothing in the repository. All scratch work is under `/tmp/claude-0/s/643369357025/scratchpad/round2/lit/equiv/`, run with `taskset -c 0-2` (never core 3).

## (1) Five-line summary

1. **Main finding (measured):** removing band configurations that lie on no single-digit template, **once, at the root only**, cuts nodes on the hard sets.
 - Under the PR #14 rule: 1106 20,458 → 14,484 (0.708x) at limit 2 and 0.699x at limit 1; 1905_11+ 0.693x.
 - Under tdoku's rule: 1106 41,416 → 21,641 (0.52x).
 - Cost is one call per puzzle. Instructions: 1106 −25% (limit 2) and −22% (limit 1); 1905_11+ −21% and −14%.
 - Solution counts match golden on 6 full files, and the solution grids match on 1106 and 1905_11+. The combinatorics track tried only the cell-level root closure, which does nothing (41,300 nodes); the band-level form is what works.
2. **Where inference pays (Q1):** a depth sweep gives the answer, the root. Applying it at depth < 2, 3, 5 or 8 costs 3x to 36x more calls for at most 4% more node reduction. Every-node and "branching digit only" forms cost more instructions than root-only (146.9M and 149.1M against 103.1M on 1106).
3. **New rival missed by the earlier scout:** Sudoku Race (github.com/jaykobdetar/sudoku-race, first published 2026-12-05, BSD-2-Clause plus MIT).
 - It already uses this root all-digit filter ("H2") and reports 1106 limit-1 branch sites 30.47 → 21.31 with PR #14, the same 0.70 as my measurement.
 - It contains an exact per-digit template kernel. I checked it against brute force: 0 mismatches on 6,750 domains, about 470 instructions or about 135 TSC cycles per digit, against about 1,000 instructions per digit for the combinatorics track's scalar code.
4. **gen_puzzles (Q3):**
 - 87.1% of puzzles fail a single test (a clue's digit already seen by a peer clue, or an empty cell after the clues' peer eliminations). They cost about 990 instructions each in `apex`.
 - 2.5% are multi-solution puzzles needing about 9 nodes. They cost 31,299 instructions each, which is 42% of gen's total.
5. **Little else transfers.** Everything else from the equivalent problems is a KILL for 9x9:
 - Dancing links and dancing cells, ZDD, DSATUR, QCP restarts, backbones, SAT sweeping and vivification, tree-based lookahead, Régin, IP, chess bit tricks, GPU, FPGA, quantum.
 - For Q2 (serg) and Q4 (uniqueness) no equivalent-problem idea beats what exists.
 - Q4's only lever is a smaller tree: the root elimination gives 0.708x nodes at limit 2.

## (2) What I did not repeat, and why

All of these were measured and killed in `RESEARCH.md`, its track reports or `DECISIONS.md`:

- **SAT/CP:** CDCL and nogoods (D10, oracle 0.575x), lazy units (−0.27% on top of the volume rule), probing and lookahead in 35 restricted forms including root-only, the dilemma rule, pairs and GAC at every node and root-only, SCC, backjumping, wdeg, restarts (no heavy tail: p99 203 nodes), encodings, GF(2).
- **Combinatorics:** exact cover with dancing links, dancing cells or bitsets (2.7x to 9.2x more nodes), template closure at every node (`tmple`, `tmplevr`), exact template counts as a branching score, orientation racing, guided second search for limit 2, unavoidable-set shortcut, canonical caching, band DP.
- **Math track:** unique-rectangle symmetry breaking, component decomposition, belief propagation, Knuth's tree-size estimator (one probe is 5 or more propagations, the whole tree about 109), Kullmann's branching theory, neural branching.
- **Heuristics track:** volume-rule ablations, cheaper rules, gating policies, learned scores.

I re-measured only one thing: root-only template elimination. Every earlier root-only test was either cell-level (`tmpl1r`) or a different propagator.

## (3) Findings by equivalence

### 3.1 Latin square / template structure (the one that pays)

**The idea.** Per digit, a template is a choice of a row permutation for each horizontal band and a column permutation for each stack. tdoku's band state is the product of these, so it misses correlations between bands. A band configuration that lies on no live template is dead even when every one of its cells is alive. That is why cell-level root closure did nothing (`tmpl1r`: 41,300 against 41,416) while band-level root elimination halves the tdoku tree.

**My experiment.** A copy of `research/combinatorics` in `.../equiv/comb/`. Changes:
- new engines `tmplevr_root`, `tmplevr_bd` and `tmple_root`;
- environment variable `ROOT_W` (root-weight gate) and `ROOT_DEPTH` (apply while depth < k).

The elimination code is the combinatorics track's `te.rs`. Node counts are in `nodes.txt`; instructions (callgrind, x86-64-v3 build, whole run including harness) in `icount_gate.txt`.

Nodes at limit 2 (PR #14 port as `volr0`):

| dataset | volr0 | root only (calls) | every node `tmplevr` (calls) | branching digit only `tmplevr_bd` |
|---|---:|---:|---:|---:|
| 1106 (375) | 20,458 | 14,484, 0.708 (375) | 13,887, 0.679 (14,415) | 15,093 |
| 1905_11+ (3,000) | 101,015 | 69,992, 0.693 (3,000) | 64,448 (68,139) | 73,582 |
| magictour | 7,394 | 7,118, 0.963 | 6,836 | 7,022 |
| 17_clue (5,000) | 1,653 | 1,229, 0.743 | 1,198 | 1,336 |
| serg | 64,541 | 64,541, 0 eliminations | 64,536 | 64,539 |

Limit 1 on 1106: 11,430 → 7,992 (0.699). Root call statistics on 1106: 1.86 passes, 11.6 digits examined and 3.3 configurations eliminated per puzzle.

**Instructions per puzzle, root weight gate ≥ 140** (harness overhead from an `--n 1` run subtracted):

| dataset | limit 2 | limit 1 |
|---|---:|---:|
| 1106 | 363.5k → 272.1k (0.749) | 199.2k → 155.0k (0.778) |
| 1905_11+ | 236.1k → 185.5k (0.786) | 0.859 |
| magictour | +4.0% (ungated +14%) | +5.4% (ungated +19%) |
| 17_clue | +1.1% (ungated +2.8%) | |
| serg | +0.45%, gate cost only (ungated +16.5%) | |
| gen | +3.3% | |

**Implied cost per root call.** Using the scalar `te.rs` code: 15.9 nodes saved × 6.66k instructions per node − 91.4k net saving ≈ 14.5k instructions per call.

**Time.** PRELIMINARY: unlocked, core 2, best of passes, harness-validated "ok", noisy.
- 1106 limit 1: 19.1 against 23.3 µs (0.82x).
- 1905_11+ limit 2: 30.4 against 37.6 µs (0.81x).
- magictour: +7% to +13%.
- serg and 17_clue: ±2%.
- File: `.../comb/time.jsonl`.

**Depth sweep at limit 2, gate ≥ 140** (the answer to "where"):

| apply while depth < | 1106 nodes (calls) | 1905_11+ nodes (calls) |
|---|---:|---:|
| 1 | 14,484 (375) | 69,992 (3,000) |
| 2 | 14,485 (1,120) | 69,903 (8,940) |
| 3 | 14,480 (2,489) | 69,200 (18,980) |
| 5 | 14,326 (7,528) | 66,697 (46,589) |
| 8 | 13,946 (13,462) | 64,579 (66,503) |

**Gate sweep (1905_11+ / magictour calls).** Gate 120: 3,000 / 1,117. Gate 140: 3,000 / 303. Gate 150: 2,930 / 106, with 1905_11+ at 70,560 nodes. serg gets 0 calls from 120 up.

- **Literature check for "where":** Woodward, Choueiry and Bessiere, "A Reactive Strategy for High-Level Consistency During Search", IJCAI 2018 (https://ijcai.org/proceedings/2018/193; abstract only). They trigger the stronger consistency (POAC) when the search thrashes. Our data say the opposite for this problem: at the root, once. Verdict: the idea is KILLED by the depth sweep; the root form is CONTINUE.
- **Eppstein and Zhang, "Sudoku Grids That Require Many Clues"**, arXiv 2607.05728 (2026-07-07; search summary only). They use DP and inclusion-exclusion over digit placements for worst-case bounds. Asymptotic, so KILL.

### 3.2 CP table constraints, for the kernel of 3.1

- **Compact-Table** (Demeulenaere et al., CP 2016; not opened, from memory) keeps a bitset over the tuples of a table. The per-digit template table has 46,656 tuples, which is 729 words: too big.
- **Sudoku Race's `compact.hpp` / `ternary.hpp`** is the factored version of that idea.
- Encoding: the 6 row permutations of a band become 8 lanes of 27-bit "column triple" words, so 216 column-permutation triples fit in one 256-bit register.
- Kernel: AVX2 AND and variable shifts (`vpsllvd` / `vpsrlvd`).
- Licence: the files carry no header. The project's `NOTICE` says its original contributions are MIT; the directory's `LICENSE` is BSD-2-Clause (tdoku plus fastdoku). Either way it is permissive and may be ported.
- My test (`.../equiv/kern/bench.cpp`): output identical to a brute-force 46,656-template enumeration on 6,750 domains (1106 roots plus random restrictions), 0 mismatches. The `skip_clean` mode leaves stale horizontal sets, so use `filter<true,false,false>`.
- Cost: 135-140 TSC cycles per digit on this Xeon; 467 instructions per digit (callgrind, x86-64-v3). The `pext` ("compressed") variant is slower, 253 cycles.
- **WebAssembly:** there are no per-lane variable shifts and no `pext` in simd128, so the browser build keeps the scalar `te.rs` algorithm (216-triple byte test). That is portable and is the code measured above.
- Verdict: CONTINUE as the native kernel.

### 3.3 Exact cover (Knuth)

- TAOCP 4B (2022-23) covers dancing links and XCC.
- Volume 4 Fascicle 7, "Constraint Satisfaction" (Addison-Wesley, 2025-03-06; https://www.informit.com/store/art-of-computer-programming-volume-4-fascicle-7-constraint-9780135328248) introduces "dancing cells" as a sparse-set improvement. I read the publisher page only, not the text, and found no Sudoku numbers.
- One line: the problem was already measured; plain exact cover needs 2.7x to 9.2x the nodes, and tdoku copies a 480-byte state with no undo, so there is nothing for sparse sets to save. KILL.
- ZDD/BDD and frontier-based search (Minato; Graphillion; not opened): KILL by the combinatorics track's argument.

### 3.4 Graph colouring

- DSATUR exact variants: San Segundo's PASS (2012) and Furini, Gabrel and Ternier (Networks, 2017), via https://optimization-online.org/?p=13673 (search results only). I found no new 2022-2023 exact DSATUR work.
- DSATUR is the cell-dom rule, which the heuristics track measured at 260 nodes against 110 on 1106. KILL.

### 3.5 Quasigroup completion

- Heavy tails and restarts: there is no tail here (p99 203 nodes) and restarts give 1.57x to 1.88x more nodes. KILL.
- The phase transition explains where hard instances are; it gives no mechanism. KILL.

### 3.6 SAT, 2022-2026

- **CadiBack**, backbone extraction (Biere, Froleyks, Wang, SAT 2023, https://drops.dagstuhl.de/entities/document/10.4230/LIPIcs.SAT.2023.3; abstract only).
- The backbone of a unique puzzle is its whole solution.
- Its "flip / model rotation" filter in Sudoku is a pair swap, i.e. the 4-cell rectangle test that was already killed.
- Q4: KILL.
- **Clausal equivalence sweeping** (Biere, Fazekas, Fleury, Froleyks, FMCAD 2024, https://cca.informatik.uni-freiburg.de/papers/BiereFazekasFleuryFroleyks-FMCAD24.pdf) and **congruence closure** (SAT 2024; abstract and search summary only). Sudoku's triad encoding has no gate structure for congruence, and sweeping finds equivalent literals, which are rare in a 729-variable exactly-one CNF. KILL.
- **Vivification and bounded variable elimination at the root:** the general lesson ("do the expensive inference at decision level 0 under an effort budget") is the lesson of 3.1. The generic forms are KILL (the triad encoding was already the strongest of four).
- **Tree-based lookahead** (Heule, Järvisalo, Biere, CPAIOR 2013, https://fmv.jku.at/papers/HeuleJarvisaloBiere-CPAIOR13.pdf; abstract only). It needs a binary implication graph, which tdoku's vector propagation does not build, and probing is already killed. KILL.
- **Cube-and-conquer:** a parallel method, a different claim category. KILL.

### 3.7 CP all-different

- Régin GAC: measured 4% beyond pairs. Linear-time bounds or range consistency are meaningless for unordered digit labels. KILL.

### 3.8 Integer programming

- arXiv 2610.37411 (2026-10-27) studies puzzle difficulty with IP and CP-SAT and makes no throughput claim (scout's summary). MIP solves take milliseconds. KILL.

### 3.9 Bitboards from other games

- **`pext`:** Sudoku Race's `pext` path is 1.9x slower than its shift path.
- **wasm:** has no `pext`.
- **Transposes in the wasm chooser:** replacing the shuffle-and-compare transposes with 8x8 delta-swap transposes (chessprogramming technique) would cost about 20 ops against 15 now for the 3-element transposes and about 30 for the 6-element ones. Net about 0.
- **N-queens lowest-bit enumeration:** already used.
- Verdict: KILL.

### 3.10 Tiling and polyomino

- The same exact-cover machinery as 3.3. KILL.

### 3.11 GPU / FPGA / quantum

- **Syn2Logic** (arXiv 2608.25536, FPGA): 46 puzzles in 6.19 ms (about 135 µs each). Its own text says tdoku is much faster overall (search summary).
- **D-Wave:** the full 9x9 QUBO did not embed (Towards Data Science, 2021). Mücke, arXiv 2403.04816 (2024), gives no timing. A quantum-inspired tensor-network method, arXiv 2510.19835 (2025), is tested on NYT puzzles only.
- No published number beats a tuned CPU solver on a public dataset. KILL.

### 3.12 New Sudoku-specific work, 2025-2026

**Sudoku Race** (jaykobdetar, 6 commits, all 2026-12-05; BSD-2-Clause plus MIT; read from a clone in `.../equiv/dl/`, treated as untrusted).

- **Own numbers** (Ryzen 7 5800X, AVX2, unpermuted files, own harness, first solution, µs). Released build / its H2+PR variant / exact tdoku PR #14 build:

| dataset | Released | H2+PR | tdoku PR #14 |
|---|---:|---:|---:|
| 1106 | 19.40 | 16.31 | 23.44 |
| 1905 | 11.29 | 8.67 | 12.51 |
| serg | 1.022 | 1.003 | 2.114 |
| gen | 0.110 | 0.121 | 0.256 |

- Count-to-two (limit 2) against fastdoku: 1106 43.66 against 55.69 µs; serg 1.899 against 1.285.
- It also has a two-core "race" mode that starts a second search; that is a separate claim category.
- Of the solvers I found, it is the one that undercuts PR #14 on hard sets. The red-team caveats apply: one CPU, unpermuted files, published the same day.
- **Do not port:** its `ternary_step` (per-node filter of the branching digit only). My `tmplevr_bd` measurement: 149.1M against 103.1M instructions for root-only on 1106.

**Other items, one line each:**
- arXiv 2507.09708 (2025), backtracking study: no relevance.
- The Wikipedia claim that "DLX is microseconds": no source.
- No new forum or Hacker News item found.

### 3.13 Q3: contradiction detection on gen (measured)

Python classifier, `.../equiv/py/gen.py` and `peer.py`, on a 20,000-puzzle stride sample:

| class | share | `apex` instructions per puzzle, limit 2 |
|---|---:|---:|
| duplicate clue in a unit | 50.84% | 995 |
| empty cell after removing clue peers | 36.28% | 991 |
| contradiction during singles | 10.27% | 2,268 |
| stuck after singles (481 of 493 have two or more solutions, 9.2 nodes each) | 2.46% | 31,299 |
| solved by singles | 0.14% | – |

- One unified test catches 87.13%: a clue whose digit is seen by a peer clue, or an unclued cell whose peer clues hold all 9 digits.
- Today these puzzles go through a full round 1, including `band_logic`, before `run()` reports the contradiction.

### 3.14 Q2 (serg) and Q4 (uniqueness)

- **Q2.** `apex` on serg makes 5.92 nodes and 6.18 propagations per puzzle at limit 1: essentially every guess succeeds, so the cost is the per-guess constant.
- No equivalent-problem representation (dancing cells, exact cover, colouring, MDD) beats the band-word incremental update.
- Sudoku Race and fastdoku win serg at limit 1 with a JCZ-style incremental guess engine (BSD-2). That is a port from rivals, outside this track.
- Root template elimination makes 0 eliminations on serg, so it must be gated off there (root weight < 120 for all serg puzzles).
- **Q4.** After the first solution S is found, every unexplored arm is the sibling of a decision S satisfied, so "the second solution differs from S" is already implied by the remaining search. Solution-difference constraints add nothing.
- The cheapest uniqueness proof is a smaller tree: root elimination gives 0.708x nodes at limit 2 on 1106 and 0.693x on 1905_11+, where 40-49% of limit-2 time is the proof.

## (4) Table

| idea | Q | estimated gain | cost | wasm | licence | verdict |
|---|---|---|---|---|---|---|
| Band-level template elimination, root only, gated (W ≥ 140-150) | 1, 4 | 1106 −25% / −22% instructions (limit 2 / limit 1); 1905_11+ −21% / −14% | about 14.5k instructions per call scalar; magictour +4%, gen +3%, 17_clue +1% | yes (scalar) | own algorithm, after `te.rs` | **CONTINUE** |
| Sudoku Race per-digit ternary kernel | 1 | about halves the root call: about 470 instead of about 1,000 instructions per digit | port about 100 lines | no (variable shifts) | MIT / BSD-2 | **CONTINUE** (native) |
| Round-1 early exit for invalid clue sets | 3 | gen −15% to −25% (estimate; 87% of puzzles currently cost about 990 instructions) | about 15-40 instructions on every puzzle (+1-2% kaggle) | yes | own | **CONTINUE** |
| Template elimination at every node, or depth < k | 1 | at most 4% more nodes than root-only | 3x to 36x the calls | – | – | KILL |
| Filter only the branching digit at each node (Sudoku Race `ternary_step`) | 1 | 0.738x nodes | 149.1M against 103.1M (root-only) instructions | – | MIT | KILL |
| Reactive higher consistency on thrashing (IJCAI 2018) | 1 | dominated by root-only | – | – | idea | KILL |
| Dancing links / cells / XCC, Fascicle 7 | 1, 2 | none (2.7x-9.2x nodes) | – | – | – | KILL |
| ZDD / frontier, Eppstein-Zhang DP | 1 | none | – | – | – | KILL |
| DSATUR exact variants | 1 | none (dom rule: 260 nodes) | – | – | – | KILL |
| QCP restarts, heavy tails | 1 | none | – | – | – | KILL |
| Backbones (CadiBack), flips | 4 | none (= 4-cell rectangle) | – | – | MIT | KILL |
| SAT sweeping, congruence, vivification, BVE | 1 | none for this CNF | – | – | – | KILL |
| Tree-based lookahead | 1 | none (no implication graph) | – | – | – | KILL |
| Régin / bounds / range consistency | 1 | +4% over pairs, killed | – | – | – | KILL |
| IP / MIP | – | none | milliseconds | – | – | KILL |
| `pext`, magic, kindergarten bitboards, delta swaps | 2 | about 0 | – | no `pext` in wasm | – | KILL |
| GPU / FPGA / quantum annealing | – | none published above CPU | – | – | – | KILL |
| Solution-difference constraints for limit 2 | 4 | 0 (already implied) | – | – | – | KILL |

## (5) Top three to build

### 1. Root-only band-level template elimination in stage 3 (`engine/src/tdoku/search.rs`, `Search::solve_boards`, after `inject`, before `count_solutions`)

**Gate.** Run it only if the root weight (the existing `weight_of`) is at least W0. Use W0 = 150 (140 was measured). Serg is never below 120 from above, so it gets no calls. The gate was tuned on the benchmark datasets, so it is in-sample.

**Algorithm, repeated to a fixpoint** (1.86 passes per puzzle on average):

1. Take candidate digits d that have at least 2 configurations in at least 2 of the 3 horizontal bands and in at least 2 of the 3 vertical bands. That is `cyclic_digits` in `research/combinatorics/src/te.rs`; other digits cannot have a dead configuration that propagation misses.
2. For each such d:
 - Build the 9 box masks (9 bits per box, row-major within the box) and the 6 configuration sets (6 bits each).
 - Enumerate the live row permutations h0, h1, h2 (at most 216 triples). For each stack s, intersect the three 6-bit sets "column permutations of stack s compatible with row permutation h_b in box (b, s)". A triple lives if all three intersections are non-empty.
 - Collect the live h_b, and the union of the surviving column permutations per stack.
 - Any configuration not collected is dead.
3. OR the dead configurations into `bands[v][b].eliminations` and call `band_eliminate`. If it returns false, the puzzle has 0 solutions.
4. Repeat until a pass eliminates nothing.

**Kernel.** Native: item 2's kernel. wasm: the scalar 216-triple loop. Configuration numbering: the engine's `ELEM` table equals Sudoku Race's `perm`. Keep the routine `#[inline(never)]`.

**Expected.**
- From instruction counts: 1106 limit 2 0.75x, limit 1 0.78x; 1905_11+ 0.79x and 0.86x.
- With the gate: magictour about +4%, 17_clue +1%, gen +3%, serg +0.5%. Gate 150 and the cheaper kernel should roughly halve these.
- Preliminary time: 0.81-0.82x on the hard sets.

**Validation done.** Solution counts against golden on whole files (1106, magictour, serg, gen 500k, 17_clue 49k): 0 mismatches. Solution grids for 1106 and 1905_11+: 0 mismatches.

**Not done.** Measuring it on `apex`'s injected state rather than the LabState built from the clues, and locked timing on core 3.

### 2. Port the exact per-digit kernel (native only)

- Source: Sudoku Race `src/challenger/compact.hpp` and `ternary.hpp`, `compact::filter<true,false,false>` (the vector path). Keep the BSD-2-Clause and MIT notices.
- Input: `cells[9]` (9-bit masks, row-major within each box), `horizontal[3]` and `vertical[3]` (6-bit configuration sets).
- Steps:
- per band, AND three table rows (`factors[s][box_mask]`, 8 × u32) with the band's configuration mask;
- combine the bands through `translate<0/1>`, which is 3 × (`vpsllvd`, `vpsrlvd`) on fixed shift tables;
- test for zero; reduce the surviving configurations.
- Measured: 467 instructions and about 135 TSC cycles per digit; identical to brute force on 6,750 domains (`.../kern/bench.cpp`).
- Use it as the elimination engine of item 1 on x86. Extracting the digit masks from tdoku's state costs about 60 instructions per digit (Sudoku Race's `digit_mask_box`: `cmpeq`, `movemask`, `pext`).
- Expected: the root call goes from about 14.5k to about 8-10k instructions.

### 3. Front-end round-1 early exit for invalid clue sets (Q3, `engine/src/apex/front.rs`, `run()` round 1)

**What.** In round 1, before `band_logic`, test two things:
- **(a) duplicate clues:** two clues of one digit in one row, column or box. In `apply`, accumulate a "two-or-more" carry-save of the row, box and column occupancy that the code already computes.
- **(b) empty cells:** after `apply` on all registers, the OR of the candidate masks over the 9 digits must cover every cell.

If either fires, return `Contradiction` without running `band_logic`.

**Expected.** 87.1% of gen puzzles exit here. They now cost about 990 instructions each including harness, so the estimate is gen −15% to −25% of instructions, at about 15-40 instructions on every other puzzle (kaggle +1-2%). Check this with callgrind, using the class files in `.../equiv/gen_*`.

## (6) Searched but not found or not opened

- **Not opened, abstracts or summaries only:** the IJCAI 2018 text, Fascicle 7 text, CadiBack and FMCAD 2024 full papers, Heule et al. 2013, Syn2Logic, Mücke 2024, Compact-Table, PASS / Furini, Eppstein-Zhang full text. Knuth 1975, the Kilby / Anderson tree-size work, APOAC and Stergiou 2008 are cited from memory.
- **Not found:**
- any 2022-2023 exact-colouring paper;
- any 2025-2026 enjoysudoku thread on uniqueness-check speed (the search returned nothing);
- any 9x9 D-Wave timing;
- any GPU solver result on hard sets.
- **Sudoku Race:** the GitHub API was refused for this session, so I cloned over plain git. I did not build the project, so its numbers are its own. Its released build's routing and the source of its H0 → H2 gain under tdoku's rule (58.2 → 31.8 sites) are consistent with my `tmple_root` (0.52x) but were not reproduced in its code.
- **For the coordinator:** this contradicts the combinatorics track's root-only statement, which applies only to the cell-level closure.

## Files

All under `/tmp/claude-0/s/643369357025/scratchpad/round2/lit/equiv/`:
- `comb/`: modified copy of the combinatorics prototype; results in `nodes.txt`, `icount_gate.txt`, `time.jsonl`.
- `kern/bench.cpp`: check and timing of Sudoku Race's per-digit kernel.
- `py/gen.py`, `py/peer.py`: gen_puzzles classifiers.
- `gen_*`: gen_puzzles sample split by class.
- `dl/sudoku-race`: the clone, untrusted, read only. I compiled two of its header files (`compact.hpp`, `ternary.hpp`) into my benchmark after reading them.
