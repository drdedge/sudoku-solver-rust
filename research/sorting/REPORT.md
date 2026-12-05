# Sorting, selection and ordering literature: what transfers to `apex`

Searched and measured 2026-12-05. All code is in the scratch area under `/tmp/claude-0/s/643369357025/scratchpad/round2/lit/sorting/`. Nothing in the repository was modified.

## 1. Summary

1. **The sorting part of a decision is already almost free.** The volume chooser picks its best option with `phminposuw` (`wide_x86.rs` `hmax8`) plus a scalar tail. Together that is about 70 of the chooser's ~1,840 instructions per decision (about 4%). The other 96% computes the 324 scores, and no sorting or selection result shrinks that.
2. **The one real finding is branch mispredicts, not instructions.** valgrind's simple branch-predictor model (cachegrind) counts 2.16 mispredicts per decision in the chooser's scalar tail. A branch-free rewrite I prototyped:
 - cuts them to 0.43 per decision;
 - keeps instructions flat;
 - gives identical nodes and answers on 6 datasets;
 - measured 1.5-2.7% faster on the hard sets in one build, but 0.0-0.5% in a second build. That is inside the 1.4% code-layout bias already documented. **CONTINUE (cheap, low value).**
3. **Reordering puzzles inside a batch does nothing.** Ordering by clue count, by an oracle node count, or with search-free puzzles first is within ±1.5% of a random shuffle on 5 datasets. **KILL.**
4. **Secondary tie-break keys do nothing.** 24-26% of decisions have tied best options. Four tie-break keys changed nodes by -0.6% to +1.0%. **KILL.**
5. **The celebrated results do not apply.** AlphaDev, new sorting networks, vqsort and x86-simd-sort, learned sorts, Duan et al.'s shortest paths, funnel hashing, list labelling and Dijkstra-optimal heaps all target n in the hundreds to millions, or data structures this engine does not have. **KILL each.** Most of the simulated mispredicts (25 of 31.6 per node) are in propagation (`box_restrict`), not in ordering. That is outside this track; see section 4, item 3.

## 2. Findings

### 2.0 Where ordering actually happens in the engine (measured)

- **Instruction counts** (callgrind, portable x86-64-v3 build of `sbench` with debug info, apex, 1106, limit 2, all 375 puzzles):
- 130.9M instructions in total; `choose_volume` inclusive is 38.4M (29.4%) over 20,853 calls, so 1,842 instructions per decision.
- The selection part costs about 1.2M (about 58 per call): the 54-option mask build, the band loop, the configuration loop and the smaller-first fix-up (volume.rs lines 366-409). `hmax8` adds about 10 per call.
- On magictour the chooser is 19.6% of instructions (1,234 + calls).
- **Branch mispredicts** (cachegrind `--branch-sim=yes`, same run). This is a simple model and only a stand-in: this VM exposes no hardware counters (`perf stat` reports `<not supported>`).
- 648K mispredicts in total, 31.6 per node.
- `box_restrict<0/1>`: 504K (78%), of which two early-exit tests account for 398K: `if cells.subset_of(candidates)` and `if !eliminating.intersects(cells)` in `tdoku/mod.rs`.
- `band_eliminate`: 51K.
- Chooser tail: 44.2K (2.16 per decision): `if dm[b] == 0` 17.8K, `if cs >> c & 1 == 0` 15.6K, `if key.max(1) == y` 6.0K, the smaller-first branch 2.8K, `where_` 1.7K.
- **Other ordering points:**
- tdoku's cheap rule already uses `phminposuw` (`min_pos_sub`).
- Stage 2 of `apex` picks the first two-candidate cell with bit-sliced counters (c1/c2/c3), which is already a counting network.
- Clue parsing (`front.rs` `slices`) and output (`format`) are already branch-free SIMD (AVX-512 masks, AVX2 movemask, wasm bitmask).

### 2.1 AlphaDev (Nature, 2023-06) and what followed

- **The result.** Reinforcement learning over assembly found sort3/sort4/sort5 routines a few instructions shorter than the human ones (for example, a 3-element variable sort in 25 instructions). They were merged into LLVM libc++ as branchless sort3-5 for integral types; secondary reports give up to 70% on short inputs and about 1.7% beyond 250K elements. Sources:
- DeepMind code: https://github.com/deepmind/alphadev (2023; not opened, description from search).
- LLVM review D118029: https://reviews.llvm.org/D118029 (2022-23; via search summary).
- Justine Tunney's analysis: https://justine.lol/sorting (2023-06-12; via search summary).
- **Follow-up.** Aly, Jensen and ElAarag, arXiv 2503.05934 (2025-03-07, abstract opened), use AlphaDev networks as merge and quick sort base cases: at least 1.5x over classical merge sort. I found no 2024-26 work extending the AlphaDev kernels themselves.
- **Relevance.** None. The engine sorts nothing; its only order-statistic is one maximum over 54 bytes, already done with one SIMD reduction. The previous math track also killed AlphaDev (`research/math/REPORT.md` #18). No new reason to revisit.

### 2.2 Sorting and selection networks: new bounds

- **The result.** Optimal depth is known up to 17 inputs (Ehlers and Müller 2015, https://arxiv.org/abs/1501.06946, search summary). The newest result found is depth-13 networks for 28 channels (Chengu Wang, arXiv 2511.04107, 2025-11, search summary). I found no 2024-26 size-optimality result for n ≥ 13.
- **Relevance.** None for sorting, since nothing is sorted. The closest thing is a "selection network" for the maximum of 54 keys, and that is exactly the `vpmaxub` tree plus `phminposuw` already in `hmax8` (about 7 instructions). No published network beats one hardware horizontal-min instruction.

### 2.3 SIMD sorting libraries: vqsort / Highway, Intel x86-simd-sort

- **vqsort** (Blacher, Giesen, Sanders, Wassenberg, arXiv 2205.05982, 2022-05-12, abstract via search): vectorised quicksort with sorting-network base cases and robust pivot sampling. Claimed 10-20x over std::sort on AVX2/AVX-512 and 1.59x inside ips4o.
- **x86-simd-sort** (Intel; https://github.com/intel/x86-simd-sort, README via search; Phoronix on v2.0 and v6.0, undated in the snippets): AVX-512/AVX2 qsort, qselect, partial sort and argsort (argsort and argselect are AVX-512 only); used by NumPy ≥ 1.25 and PyTorch.
- **Licences.** From memory, not verified: GitHub API access was refused in this session. Highway is Apache-2.0 / BSD-3-Clause; x86-simd-sort is BSD-3-Clause. Both are permissive, but no code from them is proposed.
- **Relevance.** These pay off from roughly 100 elements up. Our selection is one argmax over 54 bytes that already live in two registers. Their small-n kernels (bitonic networks in registers) are what `hmax8` already is.
- **The one transferable trick** is the argmin-by-packing idiom: put the value in the high bits and the inverted index in the low bits, then take one horizontal min. It is used in proposal 4.1b.

### 2.4 Branchless partitioning and modern library sorts

- **The result.** BlockQuicksort (Edelkamp and Weiß; bound on expected mispredicts; arXiv 1604.06697, via search) and the 2024 Rust std sorts: ipnsort (unstable, pdqsort-derived) and driftsort (stable), by Bergdoll and Peters, merged in rust-lang PR #124032 (2024-04). Sources: https://github.com/Voultapher/sort-research-rs/blob/main/writeup/ipnsort_introduction/text.md and https://doc.rust-lang.org/src/core/slice/sort/unstable/mod.rs.html (via search; licence MIT/Apache-2.0 as part of Rust std).
- **Relevance.** No data is partitioned. The lesson that transfers: turn a data-dependent loop exit into a mask plus `tzcnt` and conditional moves. That is proposal 4.1, measured below.

### 2.5 Learned and adaptive sorts

- **The result.** LearnedSort 2.0 (Kristo, Vaidya, Kraska, arXiv 2107.03290, 2021-07, via search): a model of the data's distribution places keys into buckets; 1.6x over v1.
- **Relevance.** None. It needs large n for the model to pay off, and there is no key distribution here.

### 2.6 "Breaking the sorting barrier" for shortest paths

- **The result.** Duan, Mao, Mao, Shu, Yin, STOC 2025, arXiv 2504.17033 (2025-04, revised 2025-07): directed single-source shortest paths in O(m log^(2/3) n), beating Dijkstra's n log n sorting bound on sparse graphs. Follow-up: O(m √log n · log log n), arXiv 2602.07868 (2026-02, ICALP 2026). Both via search summary; PDFs not read.
- **Relevance.** None. It is an asymptotic bound for graphs with millions of vertices, and the solver has no shortest-path or frontier-ordering step.

### 2.7 Priority queues

- **The result.** Haeupler, Hladík, Rozhoň, Tarjan, Tětek, "Universal optimality of Dijkstra via beyond-worst-case heaps", FOCS 2024, arXiv 2311.11793 (2023-11, v4 2025-05; via search). A working-set heap makes Dijkstra universally optimal. Shorter proof: arXiv 2504.17327 (2025).
- **Relevance.** None. The search is depth-first recursion with a 480-byte state copy and has no queue. A best-first search over nodes would need a heap, but the decision is per node and the tree has about 55 nodes.

### 2.8 Hash tables

- **The result.** Farach-Colton, Krapivin, Kuszmaul, "Optimal Bounds for Open Addressing Without Reordering", arXiv 2501.02305 (2025-01, v2 2025-02; via search). Funnel hashing reaches O(log² δ⁻¹) worst-case expected probes and disproves Yao's 1985 conjecture.
- **Relevance.** None. The engine has no hash table, and caching by canonical form or by solution was killed by the combinatorics track (at most 0.07% equivalent puzzles; canonical form costs 195-243 µs).

### 2.9 List labelling

- **The result.** Bender et al., "Nearly Optimal List Labeling", arXiv 2405.00807 (2024): O(log n · polyloglog n) amortised expected cost. Earlier: arXiv 2203.02763 (2022). Both via search.
- **Relevance.** None. No ordered list is maintained.

### 2.10 Branch ordering as a bandit problem

- **The result.** Wattez, Koriche, Lecoutre, Paparrizou, Tabary, ECAI 2020: picks the variable-ordering heuristic with a multi-armed bandit, using restarts as trials (https://ebooks.iospress.nl/pdf/doi/10.3233/FAIA200115, via search). Koriche et al., IJCAI 2022: best-arm identification over Luby restarts (https://ijcai.org/proceedings/2022/258, via search).
- **Relevance.**
- A bandit needs many trials. Learning across puzzles is forbidden (no state between puzzles), and inside one puzzle there are about 55 nodes.
- Restarts were already killed: 1.57-1.88x the nodes (SAT/CP track).
- Choosing which arm to try first is already in the engine (D16, smaller-volume arm first).
- **KILL.**

### 2.11 Ordering puzzles inside a batch (measured)

- **Mechanism.** `solve_batch` may legitimately reorder its inputs. Grouping similar puzzles could help the branch predictor and caches.
- **Literature.** Only the general idea: partition a batch by operation type so a branch runs long one-directional streaks (a hash-insertion patent surfaced by search). Nothing on solvers.
- **Measurement.** `order/` binary. One process per dataset; each order timed by the best of 15-25 interleaved passes; apex, native build, core 1. Ratio is against a random shuffle.

| dataset (n, limit) | file order | by clue count | by nodes (oracle) | search-free first (oracle) |
|---|---:|---:|---:|---:|
| mixed (11,840, L2) | 1.009 | 1.008 | 0.999 | 1.010 |
| unbiased (20,000, L2) | 1.001 | 0.998 | 0.999 | 1.000 |
| gen_puzzles (20,000, L2) | 0.997 | 0.995 | 0.992 | 0.997 |
| serg (10,000, L2) | 0.985 | 0.995 | 0.991 | 0.999 |
| kaggle (20,000, L1) | 0.998 | 1.004 | 1.003 | 1.003 |

Even the oracle sort is within 1.5%, below the 4% tie threshold. The hot code is about 9.9 KB (lang_os track), so there is no cache effect to recover. **KILL.**

### 2.12 Secondary tie-break keys (measured)

- **Frequency of ties** (instrumented scratch copy, first 20,000 puzzles or the whole file, limit 2): at the best 8-bit score, 2 or more (band, digit) options tie in 26.4% of decisions on 1106, 24.3% on 1905_11+ and 24.0% on magictour (mean 1.34-1.38 options). Configurations tie in 72-75% of decisions.
- **Keys tried** in place of "lowest band, digit":
1. the unrounded sum of the two score terms (removes rounding ties);
2. fewer configurations first;
3. more configurations first;
4. a combination of 1 and 2.

Nodes per puzzle (baseline, then keys 1-4):

| dataset, limit | baseline | key 1 | key 2 | key 3 | key 4 |
|---|---:|---:|---:|---:|---:|
| 1106, L2 | 54.463 | 54.598 | 54.269 | 54.553 | 54.394 |
| 1106, L1 | 27.965 | 28.072 | 27.918 | 27.918 | 28.048 |
| 1905_11+, L2 | 32.657 | 32.569 | 32.576 | 32.729 | 32.529 |
| 1905_11+, L1 | 17.936 | 17.938 | 17.912 | 17.972 | 17.919 |
| magictour, L2 | 5.708 | 5.733 | 5.680 | 5.765 | 5.716 |
| magictour, L1 | 4.186 | 4.194 | 4.162 | 4.167 | 4.173 |

All within -0.6% to +1.0%. This agrees with the combinatorics track: tie-breaking spread is noise with no predictor. **KILL.**

### 2.13 Branch-free selection tail in the volume chooser (prototype, measured)

- **Mechanism.** `engine_bl/src/tdoku/volume.rs`, a scratch copy of the engine. Details in 4.1. It keeps exactly the same decisions.
- **Equivalence.** Same counts, solutions and branch nodes as the repository engine on 1106 (L1, L2), 1905_11+ (3,000), magictour (L1, L2), serg, and 17_clue (5,000). 0 mismatches.
- **Simulated mispredicts** (cachegrind, v3 build, 1106 L2): chooser 44,445 → 8,903, that is -1.73 per decision. Chooser instructions flat (about -0.7%).
- **Time.** Best of 20-60 interleaved passes, both engines in one binary, native build; ratio = branch-free ÷ base.
- First build: 1106 L2 0.974, 0.980, 0.981, 0.983, 0.982 (five processes, cores 1 and 2). 1106 L1 0.979. 1905_11+ L2 0.981. magictour L2 0.985, L1 0.973. serg L2 0.992. 17_clue L2 1.000.
- Second build, which also contained a stage-2 change (2.14) that 1106 barely executes: 1106 L2 1.000, 1.000, 0.999, 1.005. 1905_11+ 0.995.
- The base engine itself moved 1% between the two binaries (41.6 against 41.2 µs).
- **Conclusion.** About 1.7 fewer simulated mispredicts per decision, worth 0-2.6% of time on the hard sets. That is not resolved against layout bias on this VM.

### 2.14 Branch-free digit enumeration in stage 2 (prototype, measured)

- **Mechanism.** Replace the `for d in 0..9 { if b.0[d][band] & bit != 0 ... }` loop in `apex/mod.rs` `search` with a 9-bit set built branch-free and walked with `tzcnt`.
- **Result.** 17_clue L1 0.996, unbiased L1 0.994, 1106 L2 1.000. Identical nodes. Noise. **KILL.**

## 3. Mapping table

The base costs are about 400 cycles per volume decision and about 0.55 µs per node.

| idea | where in the engine | estimated / measured gain | cost | wasm simd128 | licence | verdict |
|---|---|---|---|---|---|---|
| (a) Best-of-324 as a selection network / `phminposuw` / `vpminub` tree | `volume.rs` `hmax8` | 0: already `vpmaxub` + `phminposuw`, about 7 instructions of 1,842 | - | already a 4-step `u8x16_max` tree | - | KILL (already done) |
| (a') Branch-free selection tail: ordered 54-bit mask + `tzcnt` + table + config hit-mask | `volume.rs` lines 369-409 | -1.73 simulated mispredicts per decision (about 30 cycles at 17 per mispredict); time 0-2.6% on 1106, 1905_11+, magictour; 0 on easy sets | about 40 lines, 1 day including protocol runs | plain scalar Rust (`ctz`, selects); not measured | own code | CONTINUE (low value) |
| (a'') AVX-512 VBMI ordering: `vpermb` of ya‖yb into band·9+digit order, then `vpcmpeqb` → k-mask → `kmovq` → `tzcnt` | same | replaces about 25 scalar ops; under 1% of the chooser | small; only for builds with AVX-512 VBMI; the AVX-512 chooser back end was killed before (42.54 vs 42.67 µs) | no | own code | KILL unless 4.1 lands and shows the tail matters |
| (b) Top-k / tournament tree reused between parent and child | `volume.rs` | ≤ about 70 instructions per decision (the whole selection part); scores still recomputed in full; a branch changes most bands | dirty tracking costs more than 70 instructions | - | - | KILL |
| (b') Bound-and-prune (threshold-algorithm style: score only the top candidates exactly) | score computation | scoring is SIMD over all 324 at once, so pruning saves nothing unless whole 32-byte halves are pruned | - | - | - | KILL |
| (c) Batch ordering by clue count / difficulty / outcome | `solve_batch` | ±1.5% even with an oracle (2.11) | - | - | - | KILL |
| (d) Branch ordering as a bandit | `search.rs` | no trials: about 55 nodes per puzzle, no learning across puzzles; restarts already 1.57-1.88x nodes | - | - | - | KILL |
| (d') Secondary tie-break keys | `volume.rs` | -0.6% to +1.0% nodes (2.12) | - | - | - | KILL |
| (e) Sorting-network-style scalar code: clue parsing, output | `front.rs` `slices` / `format` | 0: already branch-free SIMD on all three targets | - | already | - | KILL (already done) |
| (e') Branch-free digit enumeration, stage 2 | `apex/mod.rs` `search` | 0.994-1.000 (2.14) | - | - | - | KILL |
| AlphaDev sort3-5 kernels | none (nothing sorted) | 0 | - | - | Apache-2.0 (from memory) | KILL |
| vqsort / x86-simd-sort | none | 0 (built for n ≥ 100) | - | - | Apache-2.0 or BSD-3 / BSD-3 (from memory) | KILL |
| Learned sort, list labelling, funnel hashing, working-set heaps, Duan et al. shortest paths | none | 0 | - | - | - | KILL |

## 4. What to build

The literature yields one small engineering change. The honest remaining slots are a variant of it and a measurement.

### 4.1 Branch-free selection tail in `tdoku/volume.rs` (CONTINUE, expected 0-2.5% on the hard sets)

Replace everything after `let mb = yb.cmpeq8(target).movemask8();` with:

1. **Build one 54-bit mask in (band, digit) order.** Same per-band masks as today:
 - dm0 = (ma & 0xff) | ((mb>>9 & 1)<<8)
 - dm1 = (ma>>8 & 0xff) | ((mb>>10 & 1)<<8)
 - dm2 = mb & 0x1ff
 - dm3 = (ma>>16 & 0xff) | ((mb>>25 & 1)<<8)
 - dm4 = (ma>>24 & 0xff) | ((mb>>26 & 1)<<8)
 - dm5 = mb>>16 & 0x1ff

 Then m = dm0 | dm1<<9 | dm2<<18 | dm3<<27 | dm4<<36 | dm5<<45 (as u64).
2. **Find the winner.** t = tzcnt(m | 1<<63); band b = t/9 (the compiler emits a multiply-shift); digit d = t - 9b. This keeps the exact tie order (lowest band, then digit).
3. **Locate its byte.** A static 54-entry table POS[t] = (half<<7) | byte index, generated by the existing `where_` logic. Select the half's vectors by reference with a conditional select (cfg, B, lv[6], up[6]).
4. **Configuration.** cs = cfg byte k; bv = B byte k. Then `hit = Σ_c ((max(1, (lv[c][k] + 255 - bv + 1) >> 1) == y) & (cs>>c & 1)) << c`. out_c = tzcnt(hit != 0 ? hit : cs), written with a mask, not a branch.
5. **Smaller first.** Compute both c1 = tzcnt(cs) and c2 = 31 - lzcnt(cs), plus the `up` comparison, unconditionally. Then out_c = popcnt(cs) == 2 ? sf : out_c.
6. **Return** Some((b, d, out_c)). The `None` case is already handled earlier by `valid_a | valid_b`.

The working prototype is `/tmp/claude-0/s/643369357025/scratchpad/round2/lit/sorting/engine_bl/src/tdoku/volume.rs`. It also contains research-only instrumentation: the `TIES` counters and the `MODE` block. Delete both before porting.

Acceptance:
- `differential_apex.sh` shows identical node counts and answers. This is required, and the prototype already has it on 6 datasets.
- callgrind shows instructions flat.
- Floor of 3 rounds, plain and permuted, on 1106, 1905_11+ and magictour, both limits. Adopt only if the gain exceeds the 1.4% layout bias in both rounds.
- In wasm it is plain Rust (`i64.ctz`, `select`). Check in Node that V8 does not turn the selects back into branches.

### 4.2 Variant of 4.1: 16-bit packed key plus one `phminposuw` (try only if 4.1 lands and is still measurable)

This is the argmin-by-packing idiom from the SIMD-sort libraries.

1. Interleave ya and yb with a constant rank vector (`vpunpcklbw` / `vpunpckhbw` against 255 - rank(band, digit)) to get 54 u16 keys (key << 8 | inverted rank).
2. Take `vpmaxuw` across the 4 vectors, invert, then `phminposuw`.
3. The winning rank gives (band, digit) directly. This replaces steps 1-2 of 4.1 and `hmax8` with about 14 vector instructions and no scalar mask assembly.

Gain over 4.1: probably under 15 instructions per decision. On AVX-512 VBMI, `vpermb` + `vpcmpeqb` + `kmovq` + `tzcnt` does the same in about 5. wasm has neither instruction; keep 4.1's scalar path there.

### 4.3 Not a build: measure real branch misses before any further branch-free work

- Every number above on mispredicts comes from cachegrind's simple model. In it, 25 of 31.6 mispredicts per node sit in two early-exit tests in `box_restrict` (`cells.subset_of(candidates)`, `!eliminating.intersects(cells)`): 199K each over 20,478 nodes on 1106.
- If a real predictor agrees, that is a lever roughly 10x larger than anything in this track. The trade is a branch-free "always do the work" path for some instructions.
- This VM has no hardware counters. On bare metal (any AVX2 or AVX-512 box), run `perf stat -e branch-misses` and `perf record -e branch-misses` on `sbench solve --solver apex --quiet` for 1106 and magictour.
- It belongs to the propagation or SIMD track, not this one. The SIMD track's killed "skip-stable registers" is related but not the same test.

## 5. What I searched and could not find or open

- **Searches** (all 2026-12-05): AlphaDev follow-ups 2024-25; sorting-network size and depth 2024-25; vqsort; x86-simd-sort argsort/argselect; Duan et al. shortest paths; funnel hashing; list labelling 2024; Dijkstra universal optimality; driftsort / ipnsort; bandit variable ordering; AVX-512 uint8 horizontal argmin benchmarks; LearnedSort; batch ordering for branch prediction.
- **Not found:**
- any 2024-26 extension of the AlphaDev kernels themselves (only the 2025 base-case paper);
- any size-optimal sorting network result for n ≥ 13 in 2024-26;
- any measured benchmark of `phminposuw` against a `vpminub` tree for byte argmin;
- anything on ordering puzzles or constraint instances in a batch for throughput.
- **Opened directly:** only the arXiv 2503.05934 abstract. Everything else is from search-result summaries, including arXiv 2504.17033, 2602.07868, 2501.02305, 2405.00807, 2311.11793, 2205.05982 and 2107.03290, the LLVM review, the DeepMind repository and the Phoronix pages. Dates come from those summaries; the 2.0 and 6.0 release dates of x86-simd-sort were not given.
- **Licences not verified:** the GitHub API was refused in this session, so the licences of Highway, x86-simd-sort, AlphaDev, SorterHunter and sort-research-rs are from memory. No third-party code is proposed for porting, so nothing depends on them.
- **Measurement limits:**
- No hardware counters in this VM. Mispredicts are cachegrind's simple model.
- Timings ran on cores 1-2 without the benchmark lock, as quick A/B checks rather than the repository's protocol.
- The second-build result shows layout bias of the same size as the effect.

**Scratch files** (all under `/tmp/claude-0/s/643369357025/scratchpad/round2/lit/sorting/`):
- `/tmp/claude-0/s/643369357025/scratchpad/round2/lit/sorting/order/` and `/tmp/claude-0/s/643369357025/scratchpad/round2/lit/sorting/order_results.txt`: batch ordering.
- `/tmp/claude-0/s/643369357025/scratchpad/round2/lit/sorting/ab/`, `/tmp/claude-0/s/643369357025/scratchpad/round2/lit/sorting/ab_results.txt` and `/tmp/claude-0/s/643369357025/scratchpad/round2/lit/sorting/ab_results2.txt`: branch-free tail A/B.
- `/tmp/claude-0/s/643369357025/scratchpad/round2/lit/sorting/engine_bl/`: the patched engine copy. Its `apex/mod.rs` was reverted to the repository version after 2.14.
- `/tmp/claude-0/s/643369357025/scratchpad/round2/lit/sorting/ties/`: tie statistics and tie-break keys.
- `/tmp/claude-0/s/643369357025/scratchpad/round2/lit/sorting/cg_puzzles6_forum_hardest_1106.out` and `/tmp/claude-0/s/643369357025/scratchpad/round2/lit/sorting/ann1106.txt`: callgrind.
- `/tmp/claude-0/s/643369357025/scratchpad/round2/lit/sorting/cgb1106.out` and `/tmp/claude-0/s/643369357025/scratchpad/round2/lit/sorting/cgb_ann.txt`: cachegrind branch simulation.
- `/tmp/claude-0/s/643369357025/scratchpad/round2/lit/sorting/ab/cg_ab.out`: cachegrind, base against branch-free.
