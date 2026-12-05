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
