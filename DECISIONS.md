# Decision log

What was tried, the measured effect, and whether it was kept. Newest entries last.
Unless stated otherwise: machine = 4-vCPU KVM guest, Intel Xeon (family 6 model 173, AVX-512
F/BW/VL/BITALG/VBMI2/GFNI), rustc 1.97.0, clang 18.1.3; "tuned" = `-C target-cpu=native`,
"portable" = `-C target-cpu=x86-64-v3`; datasets are tdoku's `data/puzzles*` files at tdoku
commit af42618. Instruction counts are from callgrind on the portable build (valgrind has no
AVX-512) and are deterministic; times on this shared machine are not, so decisions that depend
on a difference under ~10% are made on instruction and node counts, and timing is quoted only
from same-run pairs.

## D1. Two modes, never mixed (Phase A)
`limit 1` (first solution) and `limit 2` (uniqueness proof) are separate workloads with
separate tables. Kept as a harness rule: a row is identified by (solver, dataset, mode, n,
permutation, build). Reason: tdoku's published tables are limit 2; fastdoku's and
hydrosudoku's published tables are limit 1; comparing across them is the most common error
found by the literature scout (`research/literature_scout.md`, section e).

## D2. "Returns the solution" is part of the mode (Phase A)
Upstream tdoku, hydrosudoku and fastdoku return a solution at limit 2 only if two solutions
exist; for a puzzle with exactly one solution they return the count and no grid. Our API
(`solve(puzzle, {limit}) -> {solution, count, nodes}`) needs both. Decision: the harness
records per row whether the solver returned (and had validated) a solution; rivals are run the
way their own benchmark binaries run them (count only at limit 2), which favours them; a
patched upstream tdoku that keeps the first solution (`tdoku_cc_fs`,
`bench/scripts/patches/tdoku-first-solution.patch`) is also run so the cost of that
difference is visible.

## D3. Benchmark field widened after the literature scout (Phase A)
The scout found three 2026 solvers that beat upstream tdoku on some datasets: hydrosudoku
(567ac27), fastdoku (93250e4) and tdoku PR #14 (e1098a5), all BSD-2-Clause. Decision: all
three are in the harness (`research/competitors`, `bench/scripts/fetch_competitors.sh`) and
the bar for any claim is the best of them per dataset, not tdoku alone. Schoku (GPL-3) is
benchmarked as a black box only and never read for porting.

## D4. Naive lookahead branching: rejected (Phase B, experiment)
`engine/src/tdoku/lab.rs` (`lab_la{scope}{score}` engines). forum_hardest_1106, limit 2, 375
puzzles, totals (branch nodes / propagations): tdoku's rule 41,416 / 82,832; probe the
2-configuration digits of the chosen band 11,141 / 121,262; probe every 2-configuration
(band, digit) 2,835 / 246,056; probe every option 1,756 / 430,240. Nodes fall up to 23.6x
but propagations, which is where the time goes, rise 1.46x to 5.2x. Rejected as a branching
rule; kept as a lab tool. (Cheaper proxies are the heuristics agent's topic.)

## D5. Worklist ("wave") propagation: rejected for search, parked for the root (Phase B)
Hypothesis: tdoku's recursive message passing revisits boxes and bands with small increments;
a worklist that alternates "all dirty bands" / "all dirty boxes" with merged messages would do
fewer unit updates. Prototype: `engine/src/tdoku/wave.rs` (feature `wave`), same state, tables
and branching rule as the tdoku port.

Finding 1 (correctness of strength): with merged updates the first version searched 5% more
nodes (43,391 vs 41,416 on 1106, limit 2). Cause, found by walking both search trees in
lockstep: tdoku's rules are not confluent. A digit that drops from two occurrences in a triad
clause to none in one merged step never triggers the "occurs once" assertion that tdoku's
incremental order would have used to reach a contradiction. Adding an explicit test (a digit
missing from all four lanes of a triad clause is a contradiction) restores parity: 41,415
nodes. The same test added to tdoku's own order changes nothing (41,416 nodes, box
iterations 980,682 vs 981,888), so it is not adopted there.

Finding 2 (cost), event counts over the whole run, tdoku port vs wave:

| dataset (limit 2) | band updates | box updates | box loop iterations | instructions | simulated mispredictions |
|---|---|---|---|---|---|
| forum_hardest_1106, 375 puzzles | 502,191 vs 492,990 | 601,942 vs 675,380 | 981,888 vs 1,048,957 | 169.4M vs 207.9M (+23%) | 1.03M vs 1.08M |
| kaggle, first 20,000 | 270,398 vs 224,470 | 449,193 vs 273,136 | 642,508 vs 482,345 | 155.3M vs 138.3M (-11%) | 555K vs 451K |
| 17_clue, first 10,000 | | | | 189.1M vs 198.8M (+5%) | 1.00M vs 0.83M |

Merging helps the initial cascade from the clues (kaggle: 39% fewer box updates) and hurts
at search nodes (1106: 12% more box updates): there a decision touches one band, the
cascade is a narrow chain with nothing to merge, about half of all propagations end in a
contradiction, and tdoku's depth-first order reaches the contradiction sooner than a
breadth-first sweep does.
Decision: rejected as the search-node propagator. Parked as a possible root propagator; it
is only worth finishing if the band-bitboard front end (D3 rivals; systems/SIMD track) is
not adopted, because that front end removes the same cost by a larger factor (kaggle 0.80 ->
about 0.46 µs).

Useful by-product for profiling: on forum_hardest_1106 the tdoku port spends, per branch
node, 12.1 band updates, 26.1 box messages of which 14.5 do work, and 23.7 box loop
iterations (1.63 per working box update); about 4,090 instructions and 24.9 simulated
mispredictions per node; data-cache misses are zero (the state is 480 bytes).

## D6. Profile-guided optimisation of the tdoku port: no measurable effect yet (Phase B)
`bench/scripts/build_pgo.sh tuned tdoku_port` (instrumented build trained on `bench/data/props`
only, so no benchmark dataset is in the profile). A/B/A/B/A/B on core 3 under the lock, limit 2,
best of 15 passes, µs/puzzle, tuned vs tuned+pgo, three interleaved rounds:

| dataset (limit 2) | tuned | tuned + PGO |
|---|---|---|
| kaggle, 20,000 | 0.793 / 0.887 / 0.956 | 0.810 / 0.811 / 0.812 |
| 17_clue, 20,000 | 2.775 / 2.687 / 2.471 | 2.466 / 2.427 / 2.421 |
| forum_hardest_1106, 375 | 64.34 / 60.49 / 60.40 | 61.19 / 61.36 / 61.01 |

The spread between rounds of the same binary (up to 20% on kaggle) is larger than any
difference between the binaries; the minima differ by -2% (17_clue), +1% (1106), +2% (kaggle).
Decision: PGO is not adopted for the port. It is re-tested on the final engine, where the
front end adds data-dependent branches that a profile can lay out.

## D7. Volume branching (tdoku PR #14) ported to Rust: kept as the hard-set search rule (Phase B)
`engine/src/tdoku/volume.rs` (feature `volume`, engine `tdoku_volume`): a translation of
`branch_volume::Choose` and `BranchOnConfig` from tdoku PR #14 (e1098a5, BSD-2) over a 32-byte
vector type with two backends, AVX2 (`wide_x86.rs`; GFNI and BITALG used when the build has
them) and WebAssembly simd128 (`wide_wasm.rs`).
Correctness: every puzzle of all nine datasets plus `mixed` and `props`, both modes
(3,867,477 puzzles x 2), status ok. Branch nodes per puzzle are identical to the C++ original on
every dataset compared so far (kaggle 0 / 0, unbiased 0.8239 / 0.8800, 17_clue 0.3118 / 0.3502,
magictour 3.8382 / 5.0471, forum_hardest_1905 15.6781 / 26.4047 at limit 1 / 2; 1106 at limit
2: 20,458 nodes in both), in the GFNI build, the plain AVX2 build and the wasm build.
Effect on branch nodes vs tdoku's rule, limit 2: 1106 110.44 -> 54.55, 1905 62.1 -> 26.4 (full
file), magictour 8.95 -> 5.05, 17_clue 0.553 -> 0.350.
Effect on time in wasm (Node 22, simd128, core 3, 1106, 375 puzzles, best of 7 passes through
the JS `solve()`): limit 1 52.06 -> 49.60 µs, limit 2 94.49 -> 87.84 µs (hydrosudoku compiled
to wasm32: 51.13 and 148.63; fastdoku: 66.02 and 148.68). The node count halves but the time
falls 5-7%: in wasm one decision costs about as much as the propagation it saves, because
each 256-bit operation is two 128-bit ones and the bit-matrix transposes have no GFNI. Native
timing is in BENCHMARK.md once the machine is quiet.
Open: (a) the decision is too expensive for easy puzzles (PR #14 is slower than tdoku on
serg_benchmark and gen_puzzles): adaptive policy, heuristics track; (b) a cheaper wasm
formulation of the transposes.

## D8. JS boundary: TextEncoder.encodeInto / TextDecoder instead of charCode loops: kept (Phase B)
`engine/npm/index.mjs` `solve()`. The puzzle string was copied into wasm memory with a
`charCodeAt` loop and the solution built with `String.fromCharCode`. Replaced by
`TextEncoder.encodeInto` into a cached view and `TextDecoder.decode`, with the old loop as the
fallback for input that is not 81 ASCII characters. A/B in one Node 22.23.5 process, same
wasm module (`tdoku_port`, simd128), kaggle first 20,000, limit 2, core 3 under the lock, 18
timed passes each, interleaved, median (best) µs/puzzle:

| path | µs/puzzle |
|---|---|
| `solve()` before | 2.146 (2.070) |
| `solve()` after | 1.603 (1.575) |
| `solveBatch()` (one call for all puzzles, no strings) | 1.402 (1.372) |

The per-call overhead over the batch path falls from 0.74 to 0.20 µs. Kept. It matters more
once the engine itself is faster: at 0.3 µs of solving, 0.2 µs of boundary is 40% of a call.

## D9. Volume chooser: element masks as constants (Phase B)
`using_elem(p, e)` was evaluated at run time inside the chooser's inner loop (a `const fn`
call is not folded unless used in a const context). Replaced by a constant table.
forum_hardest_1106, limit 2, portable build, callgrind: 144.99M -> 134.59M instructions for
375 puzzles (-7.2%); tdoku port 170.78M. Per decision the chooser now costs about 1,965
instructions without GFNI (about 1,300 of them AVX2 operations) against about 4,120 for the
propagation of one node. Kept.

## D10. Lazy global unit nogoods on top of volume branching: rejected (Phase C follow-up)
The one survivor of the SAT/CP track (`research/sat_cp/REPORT.md`, idea 1c: a decision literal
that fails at once for the second time is tested once against the root state and, if it fails
there, eliminated everywhere; 0.93-0.95x time on forum_hardest_1106 with tdoku's rule) was
re-implemented inside the `tdoku_volume` engine (gate: 16 nodes, positive literals, threshold
2) to test the composition its report left open. All answers validated (1106, 1905_11+
sample, serg, props; both modes).

| dataset, limit 2 | volume | volume + lazy units |
|---|---|---|
| forum_hardest_1106, branch nodes/puzzle | 54.555 | 53.229 (-2.4%) |
| forum_hardest_1106, instructions (callgrind, portable build, 375 puzzles) | 135.01M | 134.65M (-0.27%) |
| magictour_top1465, instructions | 70.73M | 70.22M (-0.73%) |
| forum_hardest_1905_11+ (20,000), branch nodes/puzzle | 33.976 | 33.695 (-0.8%) |

With the tree already halved by the volume rule the repeated failures are rarer, as that
report predicted: under its own 3% kill threshold. Rejected; the code is not kept in the
engine.
