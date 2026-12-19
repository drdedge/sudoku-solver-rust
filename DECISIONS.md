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

## D11. `apex`: SIMD front end in front of the triad search: kept (Phase B)
Source: `research/simd/REPORT.md` (ideas 1-3), ported into `engine/src/apex/`. Stage 1 holds
the candidate cube as per-digit band bitboards in 5 x 256-bit registers (9 x 128-bit in wasm)
and runs naked/hidden singles and locked candidates for all digits at once, in rounds.

Instructions per puzzle, limit 2, portable build (`-C target-cpu=x86-64-v3`), callgrind:

| dataset | tdoku_port | apex |
|---|---:|---:|
| kaggle (20,000) | 7,792 | 2,228 |
| 17_clue (20,000) | 18,984 | 13,026 |
| unbiased (20,000) | 18,001 | 14,622 |
| gen_puzzles (20,000) | 3,260 | 1,892 |

Kept. All of kaggle ends in stage 1 (2.08 rounds on average).

## D12. 256-bit front end by default, also in AVX-512 builds: kept (Phase B)
A 512-bit front end (3 registers) is 8-12% faster on puzzles it finishes alone, but the
256-bit search behind it then ran 6-24% slower on this CPU (`research/simd/REPORT.md`
section 1.8; same binary, same run). The engine uses 256-bit registers on x86-64 in every
build; `apex_<rule>_z4` selects the 512-bit front end for experiments.

## D13. State injection without re-propagation: kept (Phase B)
A puzzle the front end cannot finish is handed to the triad search by converting the front
end's candidate boards into band configurations and box cells (`engine/src/tdoku/inject.rs`)
instead of initialising the search from the clues again. The injected state is not
re-propagated: the front end's fixpoint already contains singles and locked candidates.
This is argued and tested, not proven: the triad state reached this way is slightly weaker
than tdoku's own fixpoint (0.1-9.6% more nodes, `research/simd/REPORT.md`), and soundness is
checked by `engine/tests/apex.rs` (18 engine variants x 4 corpora x 2 modes) and by the
full differential run (D17). Kept: the saved initialisation outweighs the extra nodes on
every dataset measured (D11 table: 17_clue and unbiased rows are search-bound).

## D14. Stage 2 (bounded search on the front-end state): kept, gate unchanged (Phase B)
A stuck puzzle with at most 50 undecided cells and at least 6 cells decided beyond the clues
gets up to 16 guesses propagated by the front end before the triad search is tried. The
parameters come from `research/simd` and were tuned on the benchmark datasets (in-sample).

Same-run timings, tuned build, n = 20,000 stride sample, best of 5 passes, µs/puzzle
(scratch run of 2026-12-05 with the always-volume policy, before D15):

| dataset, mode | with stage 2 | without |
|---|---:|---:|
| 17_clue, limit 1 | 1.322 | 1.494 |
| unbiased, limit 1 | 1.241 | 1.570 |
| unbiased, limit 2 | 1.451 | 1.554 |
| magictour, limit 1 | 3.894 | 3.781 |
| 17_clue / magictour / 1106, limit 2 | 1.318 / 5.424 / 41.39 | 1.329 / 5.435 / 41.38 |

Instruction counts point the other way (17_clue limit 2: 13,026 with, 12,201 without), so
this is a decision by time: the front end's instructions are cheaper than the search's.
Opening the gate to every stuck puzzle (`apex_rw120_o81_m0`) costs +21% instructions on
serg (limit 1: 18,153 against 14,961) and was rejected.

## D15. Branching policy: volume rule gated by root weight, else after the first failure: kept (Phase B/C)
The volume rule (D7) costs about 4x tdoku's rule per decision and only pays where branches
fail. Candidates were compared by instructions per puzzle (portable build, callgrind,
limit 2; "weight" = band configurations still possible, 54 solved ... 324 empty):

| policy | 1106 | magictour | serg | gen (20,000) | props | 17_clue (20,000) |
|---|---:|---:|---:|---:|---:|---:|
| tdoku's rule always (`apex_cheap`) | 450,543 | 52,356 | 16,512 | 1,559 | 8,545 | 13,151 |
| volume always (`apex_vol`, before D16) | 354,841 | 48,248 | 26,762 | 1,918 | 10,907 | 13,000 |
| volume after 1 failed branch (`vf1`) | about 399,000 | - | - | - | - | - |
| volume after 4 nodes (`vn4`) | about 399,000 | - | - | - | - | - |
| volume at node weight >= 100 (`w100`) | 358,838 | 47,875 | 20,455 | 1,789 | 9,894 | 12,995 |
| first 4 nodes or after a failure, weight >= 100 (`a100n4`) | 360,657 | 47,861 | 20,198 | 1,728 | 9,347 | 12,997 |
| root weight in [120, 150) or after a failure (`rb120x150`) | 401,018 | 48,993 | 17,498 | 1,707 | 9,276 | 12,979 |
| **root weight >= 120 or after a failure (`rw120`)** | 355,031 | 48,473 | 17,495 | 1,913 | 10,894 | 13,020 |

`rw110` gives serg 22,311; `rw130` / `rw140` give magictour 49,241 / 50,173. Chosen: `rw120`.
It keeps the volume rule's gain on the hard sets and removes its loss on serg (many solutions,
3.7-4.1% failed branches). It still pays on gen_puzzles and props, where no root-weight
threshold separates the puzzles from the hard sets (gen root weights reach 189, above
1106's 157-169). The branching-heuristics track reached the same rule independently, on
timings (`research/heuristics/REPORT.md`, idea 3). Caveat: the threshold was chosen on the
benchmark datasets.

## D16. Smaller-volume arm first on two-configuration digits: kept (Phase C -> B)
From `research/heuristics/REPORT.md` (idea 4): the two splits of a digit with two
configurations are the same split, so assert the configuration with the smaller estimated
volume first. Instructions per puzzle, portable build, callgrind, apex with / without:

| dataset, mode | with | without |
|---|---:|---:|
| 1106, limit 1 | 180,758 | 193,748 |
| 1905_11+ (3,000), limit 1 | 123,676 | 128,827 |
| magictour, limit 1 | 34,671 | 35,061 |
| props, limit 2 (multi-solution puzzles) | 10,686 | 10,898 |
| 1106, limit 2 | 357,641 | 355,143 |
| 1905_11+ (3,000), limit 2 | 231,080 | 229,544 |

Kept: -4.0% to -6.7% at limit 1 on the hard sets for +0.7% at limit 2 on unique puzzles
(the chooser stores six more vectors). `tdoku_volume` keeps PR #14's order as the reference.

## D17. Range hints against bounds checks; two machine-word clue loops: kept (Phase C -> B)
From `research/lang_os/REPORT.md`: the only codegen differences between the Rust port and
clang's build of the C++ original were bounds checks in the propagation loop and a 128-bit
clue-mask loop. Four `core::hint::assert_unchecked` range facts (`index_hint!` in
`engine/src/tdoku/mod.rs`; checked as `debug_assert!` when the test suite runs unoptimised)
and two 64/32-bit clue loops. Instructions per puzzle, limit 2, portable build, callgrind,
before -> after:

| dataset | tdoku_port | apex |
|---|---:|---:|
| 1106 | 449,385 -> 428,665 (-4.6%) | 357,641 -> 345,281 (-3.5%) |
| magictour | 50,352 -> 47,858 (-5.0%) | 48,711 -> 47,390 (-2.7%) |
| serg | 16,946 -> 15,663 (-7.6%) | 17,514 -> 16,899 (-3.5%) |
| 17_clue (20,000) | 18,984 -> 17,781 (-6.3%) | 13,026 -> 12,985 (-0.3%) |
| gen_puzzles (20,000) | 3,260 -> 2,688 (-17.5%) | 1,892 -> 1,878 (-0.7%) |
| kaggle (20,000) | 7,792 -> 7,056 (-9.4%) | 2,228 -> 2,228 (front end only) |

Kept. The language track measured -2.5% to -8.6% time for the same change on `tdoku_port`
(tuned, limit 2, same-binary A/B). `apex` gains only in its search stage. Not adopted from
the same report: `-C relocation-model=static` (time gain inside the 1.4% code-layout bias),
BOLT, alignment flags.

## D18. Rivals compiled to wasm32 by us as browser comparison points (Phase A/C)
No rival ships a WebAssembly build. To avoid claiming the browser against JavaScript
packages only, hydrosudoku and fastdoku (both BSD-2-Clause, pinned commits in
`bench/LICENSES.md`) are compiled unmodified to `wasm32-unknown-unknown` with
`+simd128,+bulk-memory,+sign-ext,+nontrapping-fptoint` (`bench/scripts/build_rivals_wasm.sh`)
and driven through the same JS boundary as our package. Caveats recorded with the results:
the build is ours, not the authors'; on wasm32 both fall back to their scalar band engines
(they have no simd128 back end); in that configuration they return the solution at limit 2.

## D19. Profile-guided optimisation of `apex`: not adopted (Phase B, re-test promised in D6)
`bench/scripts/build_pgo.sh tuned apex` (profile from `bench/data/props` only, no benchmark
dataset). Same sources, tuned vs tuned+PGO, three interleaved process-level rounds on core 3
under the lock, 20,000-puzzle samples (1106: all 375; serg: all 10,000), best µs/puzzle per
round; rows in `bench/results/pgo_apex_ab.jsonl`:

| dataset, mode | tuned (3 rounds) | tuned + PGO (3 rounds) | floor PGO ÷ tuned |
|---|---|---|---:|
| kaggle, limit 1 | 0.197 / 0.196 / 0.196 | 0.196 / 0.196 / 0.200 | 1.000 |
| kaggle, limit 2 | 0.195 / 0.196 / 0.198 | 0.195 / 0.194 / 0.197 | 0.998 |
| 17_clue, limit 1 | 1.231 / 1.140 / 1.160 | 1.125 / 1.131 / 1.125 | 0.986 |
| 17_clue, limit 2 | 1.355 / 1.251 / 1.280 | 1.253 / 1.248 / 1.205 | 0.963 |
| forum_hardest_1106, limit 1 | 20.94 / 20.46 / 26.69 | 20.70 / 20.67 / 20.72 | 1.010 |
| forum_hardest_1106, limit 2 | 41.48 / 41.62 / 53.01 | 43.33 / 41.34 / 41.47 | 0.997 |
| serg, limit 1 | 1.466 / 1.468 / 1.450 | 1.405 / 1.444 / 2.064 | 0.969 |
| serg, limit 2 | 1.692 / 1.698 / 1.707 | 1.690 / 1.701 / 2.419 | 0.999 |

Six of eight cells are inside the resolution of the method (1.5% to 3.5%). Two are at its
edge: 17_clue limit 2 (-3.7%, carried by one PGO round) and serg limit 1 (-3.1%, also one
round). No cell shows a gain that repeats across rounds beyond the resolution. Decision: not
adopted. Every published number is from a plain `cargo build --release` with `RUSTFLAGS`
only, which anyone can reproduce without a training step, and the WebAssembly build has no
PGO path. If the two edge cells are real, a PGO build is worth at most about 3% on those
two workloads.

# Round 2 (2026-12-05, after the first deliverable set)

Entries from here on were measured against a field that includes Sudoku Race (D20). Each
entry names the engineer's report it comes from; the reports are under `research/round2/`
and contain every invocation.

## D20. Sudoku Race added as a rival: kept (benchmark)

Sudoku Race (github.com/jaykobdetar/sudoku-race, commit `aeb16ba`, first published
2026-12-05, BSD-2-Clause + MIT) was found by the round-2 literature scout
(`research/equivalents/REPORT.md`). Its single-threaded "solo Challenger" kernel is linked
into the harness as `sudoku_race` (thin adapter, no source patch; the two-core race mode is a
different category and is not measured; limit 2 returns a count only, like fastdoku and
hydrosudoku). Validation: 44 rows `ok`, 0 not ok, on the nine full files plus mixed and
props, both limits, both builds. Timing (floor µs, 3 invocations, its time ÷ `apex` of commit
`8143eb1`): limit 1 tuned kaggle 0.71, unbiased 0.89, 17_clue 0.86, serg 0.74, gen 0.78,
magictour 1.19, 1905 1.13, 1905_11+ 1.14, 1106 1.04; portable kaggle 0.67, unbiased 0.76,
17_clue 0.77, serg 0.72, gen 0.68, magictour 1.09, 1905 0.98, 1905_11+ 1.03, 1106 0.98.
Permuted puzzles change its ratios by at most 0.07. Raw rows:
`bench/results/round1/native_sudoku_race_*.jsonl`. Consequence: the field statements of `CLAIM.md`
of the first deliverable set are out of date (notice added there). Where its speed comes
from: `research/round2/SUDOKU_RACE_DISSECTION.md`. An "H2+PR" variant described in its
documents has no source in the repository and could not be measured.

## D21. Stage 2 = incremental band-word search, gate "open ≤ 50" without `min_new`: kept (default)

`engine/src/apex/jcz.rs`, a port of hydrosudoku's `subband.rs` (BSD-2-Clause; parts credited
there to fastdoku, BSD-2-Clause; texts in `engine/LICENSE-hydrosudoku`). It starts from the
front end's stuck boards with no re-propagation (the 27-bit band words are the same) and
searches with budget 16; when the budget runs out, stage 3 gets the same front-end state.
Gate: every stuck puzzle with at most 50 undecided cells (`min_new` 6 → 0). 50 and 16 are
hydrosudoku's constants and were not tuned here. The stage 2 of D14 (front-end rounds) is
kept as the variant `apex_rw120_fr_m6`; the numbers in D14 to D16 describe that engine.

Same-run floors, 3 invocations per build, new ÷ old: serg 0.74 / 0.74 tuned and 0.69 / 0.67
portable (limit 1 / limit 2); unbiased 0.88 / 0.85 and 0.80 / 0.77; 17_clue 0.94 / 0.92 and
0.89 / 0.90; gen 0.96 / 0.96 and 0.97 / 0.93; magictour 0.98 / 0.98 and 0.96 / 0.94; kaggle
and the three forum_hardest sets within ±2% (no kaggle puzzle reaches stage 2: identical
instruction counts). Instructions per serg puzzle, limit 1, portable: 14,299 → 10,365
(hydrosudoku 12,071, sudoku_race 11,175); about 1,311 instructions per propagated guess
(sudoku_race about 1,190, a tdoku node about 1,400, the old round-based guess about 2,700).
Out of sample (mixed, props, permuted serg): equal or better in both builds. Against rivals
on serg, floors of 3 invocations: tuned 1.071 vs sudoku_race 1.140 (limit 1) and 1.245 vs
fastdoku 1.464 (limit 2); portable 1.153 vs sudoku_race 1.190 (limit 1, a tie) and 1.342 vs
hydrosudoku 1.489 (limit 2). Correctness: 154 differential runs, 0 not ok; tests in both
builds; wasm test 268,104 checks. Report: `research/round2/SERG.md`.

## D22. Wider band-word gate (open ≤ 60): rejected

Hard sets regress by 10% to 27% in both builds (tuned 1905 limit 1 14.52 vs 11.65 µs,
magictour limit 2 7.03 vs 5.46); unbiased and gen gain 2% to 4%.

## D23. Old round-based stage 2 kept for puzzles with `min_new` ≥ 6, band-word search for the rest (`_q50`): rejected

Loses to the band-word search for all stuck puzzles: serg limit 2 tuned 1.300 vs 1.215 µs,
unbiased limit 2 tuned 1.563 vs 1.263.

## D24. Second solution by digit-pair swap at limit 2: rejected

After a first solution, look for a clue-free component of a digit pair that can be swapped
(count = 2 without search). Offline hit rate on serg first solutions: 68.0% for a 4-cell
rectangle, 77.1% for any pair component. The test costs about 4,400 instructions per call;
the search it saves costs about 1,500 per serg puzzle: serg +13.8% instructions, 17_clue
+2.6% (callgrind, portable, limit 2). Not kept. A test under about 300 instructions might
pay; none is known. Clue-only pre-checks were not attempted (0 hits on 2,000 serg puzzles in
the advisor's measurement, `research/advisor/PHASE1.md`).

## D25. Root template elimination in stage 3: default since 280a05e (gate: root weight ≥ 150, clues ≥ 21)

What: one fixpoint pass at the root of the triad search. Per digit it enumerates the 216
row-permutation triples, removes every band configuration that lies on no live single-digit
template, then propagates with tdoku's rules. Run only if the injected root weight is ≥ 150
and the puzzle has ≥ 21 clues. Source: `research/combinatorics` idea 1 in band-level form,
root-only use proposed in `research/equivalents/REPORT.md`. Code: `engine/src/tdoku/template.rs`
(own scalar kernel; AVX2 kernel re-implemented after Sudoku Race's column-triple
factorisation, MIT + BSD-2 notices kept, `engine/LICENSE-sudoku-race`). Variant tokens
`_te<w>`, `_tu<u>`, `_tc<c>`, `_ts` (scalar kernel), `_tk` (both kernels, compared).

Measured (tuned, floor of 3 invocations, candidate ÷ engine without the step, limit 1 / 2):
forum_hardest_1106 0.724 / 0.714 (14.73 / 28.95 µs vs 20.34 / 40.56), forum_hardest_1905
0.801 / 0.730, magictour 1.029 / 0.981, 17_clue 1.007 / 0.992, gen_puzzles 1.001 / 1.027,
props (many-solution property-test corpus) 1.024 / 1.015. Nodes per puzzle at limit 2: 1106
54.61 → 38.62, 1905 26.38 → 17.05, 1905_11+ 33.97 → 23.72. Kernel cost per call, portable:
15.6K instructions (scalar) → 7.3K (AVX2). Wasm in Node, indicative: hard sets 15% to 31%
faster. Correctness: 88 + 44 differential runs, 0 not ok; `template_kernels_agree` test.

Known weaknesses, recorded so nobody has to find them: (a) the two thresholds were chosen on
the benchmark datasets (in-sample): 17_clue has exactly 17 clues, the hard sets 21 to 27;
(b) gen_puzzles limit 2 at +2.7% misses the under-2% cost target (per-invocation ratios
1.033, 1.025, 1.006); (c) on props the step runs on 259 many-solution puzzles that no weight
or clue gate separates from the hard sets. Report: `research/round2/PRUNE.md`.

## D26. Template-step gate alternatives: rejected

No clue gate (`te150`): magictour +5% to 8%, gen +11% to 12%, 17_clue +3%. Lower weight
(`te140`): magictour +17% to 18%. Upper weight cap (`_tu170`): gen +5% / 0%, magictour +4%.
Clue gate 22: 1106 limit-2 nodes 38.62 → 40.44. Weight 155: 1905 limit-2 nodes 17.05 → 19.75.
Gate on the number of cyclic digits (≥ 7): loses 15% of 1905's calls. Restart gate (run the
step only after K nodes, then restart): 1905 limit 1 12.80 µs (K = 4) and 13.84 (K = 8)
against 11.80 without the step and 11.24 with it at the root.

## D27. Re-propagation of the injected state before stage 3 (`_rp`): rejected as default

Reproduces PR #14's node count exactly (magictour limit 2 5.0471 nodes). Costs 1.9K
instructions per stage-3 entry; magictour −1% (noise), 17_clue and unbiased ±1%, serg +7%.

## D28. Reusing the parent's runner-up choice in the negation arm, top-K choosers: rejected

56% of nodes have an assertion arm that fails at once, but the negation arm picks the
parent's (band, digit) only 6% of the time. Reuse: 1106 limit-2 nodes +1.1% to +3.6%,
instructions −1.9% to −4.0%, time 21.36 vs 20.76 µs (limit 1). Top-K (3, 4, 8): up to +11%
nodes. The chooser is 14% of time on 1106 and 10% on magictour, which caps this line.

## D29. Propagation without the box or band early exit: rejected

Removing the `subset_of` exit of `box_restrict`: 1106 limit 2 44.51 vs 41.74 µs (+6.6%),
magictour +1% to 2%. Removing the band exit is slower still. The real branch predictor
handles these exits better than cachegrind's model suggested.

## D30. Branch-free chooser tail and inline 32-byte state copy: not adopted, unresolved

Identical nodes; both within ±2% of the engine on 1106 over 3 invocations (branch-free tail
40.42 vs 40.58 µs at limit 2). Instructions +1.2% and −0.3%.

## D31. Closed without engine work

Configurations with no support visible to the chooser: 0 in 27,842 chooser calls
(propagation already removes them). "Second solution must differ from the first" as a
limit-2 constraint: vacuous, the open siblings already exclude the first solution.

Numbering note: `research/round2/SERG.md` and `research/round2/PRUNE.md` carry their
engineers' own draft numbers (D20 to D24, D-P1 to D-P7). The numbers in this file are the
record.

## D32. Packed 4-register round front end (`Y2P`): default on every x86-64 build

Digit 8's three band words go into the unused pad word of digits 0 to 2, so the candidate
cube fits in four 256-bit registers instead of five. Same deductions, same node counts
(unbiased limit 2: 1.4065 guesses per puzzle with both layouts). Diagnosis first: with AVX2
flags the engine spent 86% to 91% of its instructions in front-end rounds on unbiased and
17_clue, 142 instructions per register and round against 106 with AVX-512; stack spills were
5.4% of that, so the cost was operation count, not spills. Measured with AVX2 flags, floor
of 3 invocations, limit 1 / 2, before → after (µs): kaggle 0.236 → 0.173 / 0.240 → 0.174,
unbiased 1.223 → 1.015 / 1.466 → 1.250, 17_clue 1.353 → 1.042 / 1.436 → 1.137. With AVX-512
flags against the 5-register layout in the same binary: −10% to −17% on the easy sets, which
is why it is the default there too. Hard sets unchanged. Flagged: serg limit 2 with AVX-512
flags 1.226 vs 1.181 (+3.8%, 3 of 3 invocations); not reproduced in the coordinator's check
(1.209 vs 1.206). The old layout is `_y2`. Report: `research/round2/AVX2.md`.

## D33. Root empty-cell test before round 1's band logic, 4-operation "exactly one of three": kept

The clues are applied to every register first; a cell left without a candidate ends the
puzzle. Fires on 78% of gen_puzzles: 1,815 → 1,381 instructions per puzzle (−24%), +70 on
kaggle and +148 on unbiased limit 2. No threshold. `(a^b^c) & !(a&b)` replaces
`(a^b^c) & !(a&b&c)`: kaggle 2,228 → 2,114 instructions (−5.1%), unbiased limit 2 −3.9%.

## D34. Not adopted on the AVX2 track

Skipping stable registers (`SKIP_STABLE`): unbiased −2% instructions, kaggle +8.6%, simulated
mispredictions 24 → 87 per puzzle; rejected again. Closure formulations without ternary
logic: 29 to 50 operations each, none below the current 29. Duplicate-clue early exit: after
D33 only 9.2% of gen_puzzles would benefit (about 74 instructions saved against about 125
spent per puzzle); not done. Dropping the `fin` array from the hot loop: identical
instruction counts. A packed layout for wasm (9 → 8 registers): not done.

## D35. Naked singles first inside the round front end (`apex_ns`): superseded, kept as a variant

Rounds that only apply placements and count candidates; band logic only when such a round
places nothing. With AVX2 flags, before D32: kaggle 0.249 → 0.191 µs (−23%), gen −23%,
unbiased −3%, 17_clue −5% (with +7% and +10% instructions: more rounds). It closed about 70%
of the kaggle gap to Sudoku Race and almost none elsewhere. Written for the unpacked
layouts, so the variant runs on `Y2`.

## D36. Cell-major front end ported from Sudoku Race (`apex_cm`): kept, used by D37

One 9-bit mask per cell in 16-bit lanes, naked-single sweeps band by band, hidden singles
and locked candidates only on a stall; stuck puzzles are converted to band bitboards (306
instructions) and continue in stages 2 and 3 unchanged. Port of Sudoku Race's MIT code
(`engine/src/apex/cells.rs`, notice in the header, `engine/LICENSE-sudoku-race`); x86-64
AVX2 + BMI2 only. On unbiased and 17_clue it executes 13% to 17% more instructions than the
old round front end and was still 10% to 15% faster (shorter dependency chains). Against the
packed front end of D32, floors of 3 invocations, limit 1 / 2, `apex_cm` vs D32 (µs): AVX2
flags kaggle 0.151 / 0.150 vs 0.183 / 0.187, unbiased 1.092 / 1.333 vs 1.055 / 1.259, serg
1.092 / 1.304 vs 1.065 / 1.232, gen 0.130 / 0.136 vs 0.124 / 0.131; AVX-512 flags kaggle
0.128 / 0.127 vs 0.167 / 0.165, unbiased 0.964 / 1.203 vs 0.939 / 1.189, serg 1.046 / 1.256
vs 1.000 / 1.222, gen 0.109 / 0.113 vs 0.115 / 0.121. So it wins kaggle by 18% to 23% and
loses 1% to 6% elsewhere. Variants: `apex_cmu` (duplicate-clue test before the first sweep:
conflict puzzles 1,900 → 742 instructions, kaggle +6.9%; not default). Rejected on the way:
a converter with 81 × (shift, movemask, pext), 534 instructions. A bug on the way: the first
port wrote byte 255 into solutions (lookup entry 0 must be 0); caught by the harness's
validation. Report: `research/round2/FRONT.md`.

## D36a. Hybrid `apex_cmh` (cell-major sweeps to their first stall, then the packed rounds): rejected

Coordinator's experiment. One invocation, limit 1 / 2, `apex_cmh` vs `apex_cm` vs D32 (µs),
AVX2 flags: kaggle 0.151 / 0.151 vs 0.149 / 0.153 vs 0.187 / 0.185, unbiased 1.145 / 1.384 vs
1.074 / 1.337 vs 1.053 / 1.304, 17_clue 1.151 / 1.256 vs 1.135 / 1.220 vs 1.082 / 1.181, gen
0.139 / 0.148 vs 0.125 / 0.135 vs 0.121 / 0.130. Equal to `apex_cm` on kaggle and worse than
both on the rest. Kept as a variant.

## D37. Clue-count switch between the two front ends (`Config::cm_clues` = 30, token `_cc<n>`): default on x86-64 AVX2 + BMI2 builds

Puzzles with 30 or more clues take the cell-major front end (D36), the rest the packed
rounds (D32). Reason: D36 wins where naked singles finish the puzzle (kaggle) and D32 wins
where band logic is needed; the number of clues is the only signal available before any work
is done. Floors of 3 invocations, limit 1 / 2, µs; `cc0` is the engine without the switch.

| build | dataset | switch (default) | `cc0` (D32 only) | `apex_cm` (D36 only) | sudoku_race |
|---|---|---:|---:|---:|---:|
| AVX2 flags | kaggle | 0.149 / 0.152 | 0.183 / 0.187 | 0.151 / 0.150 | 0.162 / 0.149 |
| AVX2 flags | unbiased | 1.053 / 1.299 | 1.055 / 1.259 | 1.092 / 1.333 | 1.147 / 1.895 |
| AVX2 flags | 17_clue | 1.095 / 1.190 | 1.096 / 1.193 | 1.132 / 1.228 | |
| AVX2 flags | serg | 1.103 / 1.311 | 1.065 / 1.232 | 1.092 / 1.304 | 1.157 / 2.233 |
| AVX2 flags | gen_puzzles | 0.139 / 0.146 | 0.124 / 0.131 | 0.130 / 0.136 | 0.140 / 0.146 |
| AVX2 flags | mixed | 5.570 / 9.179 | 5.521 / 9.089 | 5.436 / 9.093 | |
| AVX2 flags | props | 0.918 / 0.995 | 0.881 / 0.989 | 0.894 / 1.011 | |
| AVX-512 flags | kaggle | 0.131 / 0.130 | 0.167 / 0.165 | 0.128 / 0.127 | 0.139 / 0.124 |
| AVX-512 flags | unbiased | 0.946 / 1.185 | 0.939 / 1.189 | 0.964 / 1.203 | 1.016 / 1.711 |
| AVX-512 flags | 17_clue | 0.936 / 1.030 | 0.930 / 1.026 | 0.936 / 1.022 | |
| AVX-512 flags | serg | 1.048 / 1.259 | 1.000 / 1.222 | 1.046 / 1.256 | 1.124 / 2.074 |
| AVX-512 flags | gen_puzzles | 0.117 / 0.121 | 0.115 / 0.121 | 0.109 / 0.113 | 0.131 / 0.127 |
| AVX-512 flags | mixed | 4.908 / 8.235 | 4.893 / 8.228 | 4.902 / 8.241 | |
| AVX-512 flags | props | 0.778 / 0.861 | 0.770 / 0.843 | 0.805 / 0.858 | |

Gains: kaggle −19% to −22%. Costs: serg +3% to +6% (its puzzles have 34 or 35 clues, like
kaggle's 29 to 37, so no clue threshold separates them); gen_puzzles with AVX2 flags +12%,
where the switch is worse than either front end alone. Cause, measured by splitting
gen_puzzles at 30 clues: its 437,134 puzzles with 30 or more clues are 99.7% invalid and the
packed rounds refute them in 0.040 µs against 0.054 for the cell-major sweeps (AVX2 flags;
0.044 against 0.041 with AVX-512 flags), while the cell-major front end is the faster one on
the 62,866 puzzles below 30 clues (0.706 against 0.739). The switch sends each half the
slower way. Thresholds 20 and 40 on gen_puzzles: 0.131 and 0.137 (limit 1, AVX2 flags).

Weaknesses, stated: the threshold was chosen on the benchmark datasets (in-sample: kaggle has
29 to 37 clues, unbiased 21 to 31). Out of sample it is neutral on the mixed corpus (within
1%) and costs 1% to 4% on the property corpus. Timings taken while a differential test ran on
another core. Raw rows: scratch only; the benchmark matrix of `bench/results/` supersedes
them. Not applicable to wasm (the cell-major front end is x86-64 only).

## D38. Template gate checked on held-out puzzles (advisor phase 2): 150 kept, 140 not adopted, cost on many-solution inputs stated

The advisor built four sets the gate was not fitted on, from data on disk, with golden
answers from the harness (`research/advisor/PHASE2.md`): forum_hardest_1106 plus one clue of
the solution (`h1106p1`, 375 puzzles, unique), forum_hardest_1905_11+ plus two clues
(`h1905p2`, 603, unique), forum_hardest_1106 minus one clue (`h1106m1`, 375, several
solutions), magictour minus one clue (`magm1`, 733, several solutions). Timed by the
coordinator: floor of 3 invocations, µs per puzzle, limit 1 / 2; `off` = `apex_rw120_te999`.

| build | set | default (150) | 140 | 130 | off |
|---|---|---:|---:|---:|---:|
| AVX-512 flags | h1106p1 | 8.402 / 13.785 | 8.241 / 13.300 | 8.007 / 13.627 | 10.240 / 18.661 |
| AVX-512 flags | h1905p2 | 4.054 / 5.810 | 3.930 / 5.468 | 4.022 / 5.266 | 4.030 / 6.005 |
| AVX-512 flags | h1106m1 | 4.643 / 4.941 | 4.485 / 4.956 | 4.725 / 4.909 | 4.115 / 4.450 |
| AVX-512 flags | magm1 | 3.228 / 3.379 | 3.341 / 3.557 | 3.373 / 3.768 | 2.981 / 3.256 |
| AVX2 flags | h1106p1 | 9.135 / 15.637 | 8.986 / 15.200 | 9.077 / 15.147 | 11.766 / 20.591 |
| AVX2 flags | h1905p2 | 4.468 / 6.577 | 4.393 / 6.122 | 4.404 / 5.940 | 4.595 / 6.985 |
| AVX2 flags | h1106m1 | 5.447 / 5.932 | 5.460 / 5.914 | 5.536 / 5.921 | 4.957 / 5.320 |
| AVX2 flags | magm1 | 3.784 / 4.169 | 3.984 / 4.385 | 4.056 / 4.505 | 3.632 / 4.016 |

Reading: on held-out hard puzzles with one solution the step keeps its gain (h1106p1 −18% to
−26%; h1905p2 −3% to −6% at limit 2, level at limit 1). On puzzles with several solutions it
costs 4% to 13% (h1106m1 +10% to +13%, magm1 +4% to +8%): the search finds solutions quickly
there and the elimination is wasted work. No gate tried separates the two kinds (D25 c).
Threshold 140 against 150: 2% to 7% better on the unique sets, 3% to 5% worse on magm1, and
level in sample with the AVX2 kernel (magictour 3.764 / 5.481 vs 3.762 / 5.453 with AVX-512
flags, 4.281 / 6.259 vs 4.263 / 6.174 with AVX2 flags; forum_hardest_1106 14.60 / 29.58 vs
14.66 / 29.93). Not a clear gain in either direction, so the default stays at 150.

Consequence for claims: a caller that checks uniqueness on a puzzle that is still being
built (several solutions, 19 to 26 clues) pays up to 13% for this step.

## D39. Front-end switch checked per clue count on fresh puzzles (advisor phase 2): 30 kept, cost on many-solution inputs stated

Two families generated for this check, 4,000 puzzles per clue count, seeds fixed. `uni<k>`:
puzzles of the unbiased set with one solution, plus clues of the solution up to k clues (so
still one solution). `bin<k>`: full solution grids with all but k random cells blanked
(98% to 100% with several solutions up to 32 clues, 53% at 42). Floor of 2 invocations,
µs per puzzle, cell-major front end (`apex_cm`) ÷ packed rounds (`apex_rw120_cc0`):

| clues | uni, AVX-512 flags, limit 1 / 2 | uni, AVX2 flags | bin, AVX-512 flags | bin, AVX2 flags |
|---:|---:|---:|---:|---:|
| 24 | 1.04 / 1.02 | 1.02 / 1.03 | 1.04 / 1.06 | 1.01 / 1.01 |
| 26 | 1.03 / 0.99 | 1.05 / 1.06 | 1.04 / 1.05 | 1.06 / 1.03 |
| 28 | 1.05 / 1.01 | 1.04 / 1.04 | 1.03 / 1.05 | 1.10 / 1.06 |
| 30 | 0.95 / 0.92 | 0.98 / 1.00 | 1.11 / 1.09 | 1.11 / 1.11 |
| 32 | 0.89 / 0.89 | 0.89 / 0.91 | 1.11 / 1.12 | 1.17 / 1.14 |
| 34 | 0.83 / 0.78 | 0.86 / 0.88 | 1.11 / 1.16 | 1.16 / 1.13 |
| 36 | 0.80 / 0.76 | 0.80 / 0.80 | 1.13 / 1.11 | 1.15 / 1.13 |
| 38 | 0.75 / 0.74 | 0.78 / 0.80 | 1.10 / 1.09 | 1.12 / 1.10 |
| 40 | 0.72 / 0.72 | 0.74 / 0.74 | 1.05 / 1.05 | 1.06 / 1.10 |
| 42 | 0.71 / 0.70 | 0.73 / 0.73 | 1.02 / 1.03 | 0.98 / 1.00 |

Reading: for puzzles with one solution the crossover is at 30 clues in both builds, on data
the threshold was not chosen on, and the gain grows to 29% at 42 clues. For inputs with
several solutions the packed rounds are the better front end at every clue count, and the
switch costs 5% to 17% from 30 to 40 clues (the same effect as on serg, D37). The clue count
cannot tell the two kinds apart. The switch is kept because a Sudoku puzzle proper has one
solution; the cost on inputs with several solutions or none goes into the claims. Timings
taken on the shared machine with nothing else running; scratch data, generator in this entry.

---

# Round 3 (2026-12-06): the seams of the merged engine

Method: a profile of the merged round 2 engine first
([`research/round3/PROFILE.md`](research/round3/PROFILE.md): instructions per puzzle by phase,
AVX2 build, callgrind; the AVX-512 build cannot be run under valgrind), then four engineers
in separate worktrees, each on one group of the profile's candidates. None of the changes
below alters which path a puzzle takes or which branch the search picks: node counts are
identical on all nine datasets at both limits, so no threshold was added and no held-out
check was needed. Reports: `research/round3/{HAND,INJECT,CHOOSER,KERNEL}.md`.

## D40. Direct hand-over from the cell-major front end to the band-word search, cheaper cell-major parse and output: kept (default)

- What: `cells::jcz_words` writes stage 2's band words straight from the cell masks (no
  `Boards`, no `from_boards`, no zeroing); the parse takes 10 operations per row instead of
  17; output is one 32-byte store per band; the clue count is computed once and passed to
  stage 3's template gate; the rare paths (`_ns`, `_cmh`, `_cmu`, the round-based stage 2,
  the round 2 hand-over) are out of line (`#[cold] #[inline(never)]`). The round 2 code stays
  reachable as the variant `_oh`.
- Instructions per puzzle (AVX2 build): kaggle 1,763 → 1,649 (−6.5%), gen_puzzles
  1,385 → 1,316 (−5.0%), serg limit 1 11,151 → 10,720 (−3.9%); the other six datasets within
  ±0.2%.
- Time against `_oh` in the same invocations (3 each; limit 1 / limit 2): AVX-512 flags
  kaggle −5.3% / −7.5%, gen_puzzles −5.2% / −2.3%, serg −2.0% / −2.0%; AVX2 flags kaggle
  −4.7% / −4.3%, serg −2.4% / −3.3%, gen_puzzles −2.6% / −1.7%.
- The profile's "gates 245 to 262 instructions per puzzle" on the rounds path turned out to
  be mostly the AVX2 parse (`slices`), not gate code; making `Config` a const generic was
  therefore not done.
- Rejected inside this track: returning the stuck cell state inside the result enum (a libc
  `memcpy` of 576 bytes per puzzle: serg +248, kaggle +65 instructions).

## D41. Rounds-path hand-over takes the undecided cells from the front end: kept

`jcz::State::from_boards_open` skips the recount of decided cells. unbiased −34 instructions
per puzzle (8,951 → 8,917 at limit 1), 17_clue −8. Not timed on its own.

## D42. AVX2 injection into the triad search, inline state copies: kept (default on x86-64 AVX2)

- Injection (`tdoku/inject.rs`, `avx2::inject`): the same state bit for bit (unit test on
  20,000 random boards), about 490 instructions per stage-3 entry instead of about 1,700.
  The portable code stays as `inject_ref` (wasm, scalar; token `_ir`).
- `State::dup`: 15 inline 256-bit moves instead of the libc `memcpy` call that `*state`
  compiles to, in `branch` and `found`. The loads have to be volatile, otherwise LLVM turns
  them back into the call. Token `_lc` gives the old copy. This settles D30: a small gain.
- Instructions per puzzle (AVX2 build, both together): magictour 32,130 → 30,901 (limit 1),
  45,140 → 43,811 (limit 2); forum_hardest_1106 limit 2 251,676 → 248,382 (−1.3%);
  forum_hardest_1905 −2.3% / −1.7%.
- Time: 0% to 3% on magictour and the hard sets, sign mostly but not always consistent over
  3 invocations; the inline copy alone on magictour limit 2 was faster in 3 of 3 invocations
  in both builds (−0.8% to −3.1% AVX-512 flags, about −0.6% AVX2 flags).

## D43. Round 3 volume chooser kernel (`_cv1`): variant only, a tie in time

Same arithmetic and the same choice at every node (`_cvk` runs both kernels and panics on a
difference: no panic on nine datasets, both limits, both builds). 11.4% to 11.9% fewer
chooser instructions with AVX2 flags (1,795 → 1,581 per call on forum_hardest_1106), i.e.
2.8% to 3.8% fewer instructions per puzzle on the hard sets, magictour and gen_puzzles; with
AVX-512 flags 1,147 → 1,050 static instructions. Time over 3 to 4 invocations per cell: new /
old between 0.946 and 1.060, no consistent sign in either build. The chooser is about 14% of
time (D28), so an 11% cut of it is 1% to 2% of the total, below what this machine resolves.
Not the default (a default changes only on a measured gain); `chooser: 1` in
`Config::DEFAULT` switches it on.

Rejected by measurement without building: an incremental chooser that caches per-box work
from the parent node. Boxes unchanged between parent and child: 51% (forum_hardest_1106), 46%
(forum_hardest_1905), 35% (magictour); estimated saving about 2.6% of instructions with AVX2
flags and none with AVX-512 flags, where the box transposes cost about 45 instructions per
call (GFNI).

## D44. WebAssembly: simd128 template kernel and packed 8-register front end (`W1P`): kept (wasm default)

- Template kernel on two `v128` halves instead of the scalar kernel: identical results and
  node counts. Node 22, same module, 3 invocations: forum_hardest_1905_11+ −13% (limit 1) /
  −8% (limit 2), forum_hardest_1106 −9% / −5%, held-out h1106m1 −17% / −16%, magm1 −6% / −6%.
- `W1P`: digit 8 moves into the pad words of three registers (the layout of `Y2P`), 8
  registers instead of 9. Same module, 3 invocations: kaggle −11% to −14%, 17_clue −9% to
  −10%, unbiased −6% to −7%, gen_puzzles −5% to −7%, serg −2% to −4%, hard sets ±1%.
- First measurement of round 2's stages in wasm (engine `a598666` against `8143eb1`, separate
  modules, weaker evidence): the template step gives −18% to −27% on forum_hardest_1905_11+
  and −21% to −25% on forum_hardest_1106; the band-word search gives −31% to −33% on serg and
  −10% to −15% on 17_clue; kaggle level.
- Not won in wasm: on the held-out many-solution sets tdoku compiled to wasm is faster than
  `apex` (h1106m1 by 12%, magm1 by 47%).
- Size: `sudoku_engine.simd.wasm` 205,352 → 235,505 bytes for this track alone.

## D45. AVX-512 kernels for the template step (`_t5`) and for the cell-major parse and hand-over (`_c5`): rejected as defaults

- Template: identical results; against the AVX2 kernel on 6 datasets × 2 limits × 3
  invocations every cell within ±5% with mixed sign. The template step is 1.8% to 5.6% of
  instructions, so a faster kernel cannot show, and the cost on many-solution inputs (D38)
  does not shrink this way.
- Cell-major (`vpermb`, `vpermi2b`, `vptestmb`): fewer instructions, slower: kaggle limit 1
  0.1282 vs 0.1157 µs (+10.8%) with AVX-512 flags. Third case on this CPU (after D32 and D36)
  where instruction counts and time disagree for 512-bit code.

## D46. Tried or examined in round 3 and not adopted

- Band-eliminate's "nothing pending" test inlined at the call sites with `box_restrict`
  forced inline: instructions −2.1% (magictour limit 2) and −1.6% (forum_hardest_1106 limit
  2), time on forum_hardest_1106 limit 2 1.5% to 4% slower in both builds. Reverted.
- PR #14's call shape (`box_restrict` not inlined): instructions +2.8% / +3.9%, time not
  better.
- Peer box candidates by `vpermd` in `band_eliminate`: +12% instructions on magictour (LLVM
  hoisted 15 constant loads above the early exit). Not timed.
- Handing the work of an aborted stage 2 to stage 3: the abort wastes about 800 instructions
  per magictour puzzle, re-propagation after the hand-over costs about 1,900 (D27). Not built.
- A shortcut for gen_puzzles' invalid puzzles with 30+ clues: 89.6% of them are already
  refuted in the first sweep; only the duplicate-clue test would be earlier, and it costs
  kaggle 6.9% (D36). Not built.
- A simd128 cell-major front end for wasm: estimate only. 36 live `v128` values against 16
  registers; the x86 gain came from instructions per cycle, which spilling would undo.
- Open question, partly answered: on magictour limit 2 our triad search runs 4.9% to 5.9%
  fewer instructions than tdoku + PR #14 on the identical tree (`search_vol` against
  `tdoku_pr14_fs`, same node counts) and takes the same time or up to 5% more. The gap is in
  the triad search itself (not the front end or stage 2), is not explained by simulated
  branch mispredicts (233.7 vs 230.7 per puzzle) or by the call structure, and needs cycle
  counters, which this virtual machine does not have.

## D47. The merged round 3 engine against the round 2 engine: default kept as merged

Coordinator's check after merging D40 to D45 (commit `ae3abc9`), the two benchmark binaries
run alternately, 3 rounds, both builds, nine datasets
([`research/round3/MERGED_AB.md`](research/round3/MERGED_AB.md)). Ratio of floors, after /
before, limit 1 / limit 2:

| dataset | AVX-512 flags | AVX2 flags |
|---|---|---|
| kaggle | 0.916 / 0.910 | 0.951 / 0.941 |
| gen_puzzles | 0.943 / 0.909 | 0.967 / 0.978 |
| serg | 0.938 / 0.948 | 0.957 / 0.948 |
| magictour | 0.981 / 0.979 | 0.984 / 0.994 |
| unbiased | 0.995 / 1.003 | 0.960 / 1.005 |
| 17_clue | 1.015 / 0.990 | 1.031 / 1.029 |
| forum_hardest_1905 | 1.009 / 0.979 | 1.040 / 0.997 |
| forum_hardest_1905_11+ | 0.964 / 0.979 | 1.004 / 0.993 |
| forum_hardest_1106 | 1.023 / 1.043 | 1.033 / 1.002 |

kaggle, gen_puzzles and serg gain 2% to 9%; the rest is inside the 4% tie band. The one cell
at the band's edge (forum_hardest_1106, limit 2, AVX-512 flags, 1.043) was re-timed with five
more alternating pairs: floors 29.28 before, 29.30 after. The concern raised by the "hand"
track about unbiased limit 1 with AVX-512 flags (possibly +2.5% from code layout) is not
confirmed: 0.995. The round 3 chooser kernel (`_cv1`) against the default in the same
invocations: mean ratio within 1% of 1.00 in both builds, no consistent sign; it stays a
variant (D43).

Still level with the closest rival after round 3: magictour limit 2 (tdoku + PR #14),
17_clue limit 1 with AVX-512 flags (Sudoku Race), kaggle limit 2 (Sudoku Race, 2% to 7%
ahead per round, not above 4% in every round).

## D48. Fourth native round with the solver order reversed: verdict rule kept, result disclosed

The audit of the round 3 claims ([`research/red_team/ROUND3.md`](research/red_team/ROUND3.md),
finding F23) pointed out that in rounds 1 to 3 `apex` was the first solver timed in every
hold of the benchmark lock, with its rivals after it. If the position mattered (frequency,
cache or scheduler state at the start of a hold), every ratio would carry the same bias.

Measured: one more round of the 20,000-puzzle matrix in the three conditions (AVX-512 flags,
the same on transformed puzzles, AVX2 flags), same binaries, same samples, the nine builds
in the opposite order with `apex` last (`bench/results/native_quick_*_r4rev.jsonl`, 486
rows, all `ok`, commit `f3fdd81`, tree clean). Analysis: section 8 of
`bench/results/round3_claim_facts.md`.

| quantity, over the 54 cells | value |
|---|---|
| `apex`, round 4 ÷ its own fastest of rounds 1 to 3 | 0.961 to 1.097, median 1.029 |
| closest rival, the same | 0.982 to 1.094, median 1.029 |
| the first ÷ the second, per cell | 0.952 to 1.069, median 0.998 |
| cells with ratio above 1.04 in round 4 alone | 47 |
| verdicts over rounds 1 to 3 | 42 ahead, 12 level, 0 behind |
| verdicts if all four rounds must agree | 41 ahead, 13 level, 0 behind |

Reading: the position has no systematic effect (median 0.998; both solvers are 3% slower
than their fastest earlier round, which is what a single round against a best-of-three
gives). One cell changes: gen_puzzles limit 1 with AVX2 flags, 1.05 to 1.09 in rounds 1 to
3, 0.99 in round 4 (`apex` 5.2% slower than its fastest round, Sudoku Race 0.3% faster). It
was already listed as a thin margin (lowest round 1.048). magictour limit 2 with AVX-512
flags had its lowest round so far (0.96); it was level before and stays level.

Decision: the verdict rule stays as written (three rounds, as the generators implement it),
and every statement of the count now carries the four-round figure beside it (41, 13, 0).
A future protocol should rotate the solver order in every round and record a timestamp per
row (`CLAIM.md`, section 6).

## D49. WebAssembly only: `apex` branches by tdoku's rule instead of the gated volume rule

Question (open since the first browser measurements): on magictour in the browser `apex`
was level with tdoku's wasm build at limit 1 and 5% to 25% slower than our own tdoku port
in the same module, while natively it is ahead of both. Investigation and all variants:
[`research/round4/WASM_MAGICTOUR.md`](research/round4/WASM_MAGICTOUR.md).

Cause, measured in Node 22 on the shipping module: on magictour 82% (limit 1) and 86%
(limit 2) of `apex`'s time is the stage 3 search, and 30% of the total is the branch-volume
chooser of D15. One chooser call costs 0.49 to 0.56 µs in V8; a whole search node under
tdoku's rule costs 0.82 to 0.98 µs. The volume rule saves 33% to 41% of the stage 3 nodes,
which is less than it costs there. Natively the same switch is 7% to 30% slower on
magictour and the hard sets, so the native default is right and the wasm build had
inherited a rule that does not pay in wasm. Stage 2, the hand-over, the template step and
the front end each move magictour by less than 3% (ties).

Change: `Config::DEFAULT.policy` is `Policy::Cheap` under `cfg(target_arch = "wasm32")` and
`Policy::VolumeIfRootWeight(120)` everywhere else (`engine/src/apex/mod.rs`). No threshold
is involved. Old default -> new default, shipping builds, Node 22, floor µs per puzzle of 3
invocations (ratio of floors):

| dataset | limit 1 | limit 2 |
|---|---|---|
| magictour_top1465 | 7.15 -> 6.32 (0.894) | 10.48 -> 10.16 (0.969) |
| kaggle | 0.39 -> 0.40 (1.002) | 0.40 -> 0.40 (0.991) |
| 17_clue | 2.00 -> 2.00 (0.998) | 2.17 -> 2.18 (1.006) |
| forum_hardest_1106 | 30.26 -> 28.81 (0.959) | 59.66 -> 50.42 (0.856) |
| forum_hardest_1905_11+ | 19.93 -> 18.51 (0.938) | 34.98 -> 32.54 (0.944) |

Held-out sets in Node (same builds): transformed magictour 0.907 / 0.960, transformed
17_clue 0.995 / 1.013, transformed 1106 0.905 / 0.867, transformed 1905_11+ 0.987 / 0.962,
serg 1.004 / 1.002, unbiased 0.983 / 0.989, magictour with several solutions 0.566 / 0.560,
generated puzzles 0.693 / 0.658. Browsers, new ÷ old in alternating passes (floor, limit 1 /
limit 2): Chromium 158 magictour 0.919 / 0.984, 1106 0.980 / 0.865, 1905_11+ 0.948 / 0.960,
kaggle and 17_clue within 1%; Firefox 161 magictour 0.924 / 1.005, 1106 1.003 / 0.895,
1905_11+ 0.976 / 0.981, kaggle within 1%, 17_clue 0.996 / 1.024.

Costs, accepted:

- **17_clue limit 2** is 0.5% to 2.4% slower in Firefox (two series), 1.1% in Chromium, 0.6%
  in Node. Inside the 4% tie band; the one cell that gets slower.
- **The search tree in wasm is no longer the native tree.** Mean stage 3 nodes rise by 49%
  to 70% on the search-heavy sets and the tail gets longer: the largest node count of a
  magictour puzzle at limit 1 goes from 48 to 172, of a 1106 puzzle at limit 2 from 88 to
  277. On the tenth of each set that is hardest for tdoku's rule the new default takes 1.37
  to 1.56 times as long at limit 2; on the tenth hardest for the volume rule 0.60 to 0.79.
- Node counts reported by the wasm package differ from the native engine's. For an input
  with several solutions at limit 1 the solution returned can be a different valid one.

Alternative measured and not chosen: the volume rule only at nodes with at least 140 band
configurations left (`apex_w140`). No slower cell and a shorter tail, but a smaller gain on
the target (magictour limit 1: 0.920 Node, 0.928 Chromium, 0.957 Firefox) and a threshold
picked on the benchmark sets. Also not chosen: the round 3 chooser kernel as wasm default
(0.953), root-weight gates 140 to 999, volume after k failures or k nodes, a rewrite of the
chooser kernel for V8 (within 3%).

Checks at the merge (commit `0ea7f66`):

- The module rebuilt from the merged sources is byte-identical to the one the experiment
  timed (`sudoku_engine.simd.wasm` sha256 `26645bec…`); the scalar module is unchanged
  (`52e13140…`).
- Native code is unchanged: the two Code Golf binaries rebuilt at the merge are
  byte-identical to the round 3 builds (sha256 `35c8390f…` with AVX-512 flags, `7c4a56a4…`
  with AVX2 flags). The native rows of round 3 therefore stand.
- `cargo test` (12 tests), `engine/npm/test.mjs` (268,104 checks), and the full wasm
  differential in Node: 66 runs, 0 not ok, 7,734,954 validated solves each for `apex` and
  `tdoku_port` with SIMD and `tdoku_port` without (`bench/results/differential_wasm.jsonl`).

Browser head-to-head series with the new module (six rounds per browser, one call per
puzzle; section 6 of `bench/results/round3_claim_facts.md`): 15 comparisons ahead, 10
level, 0 behind; one call per batch 23, 2, 0. On magictour against our own tdoku port:
0.70 to 1.07 at limit 1 and 0.87 to 1.04 at limit 2, level in both modes (it was 0.80 to
0.95 at limit 1 with the old module). The series with the old module counted 22, 3, 0, but
the two series are not a comparison of the modules: this one ran beside documentation and
site work, and the median pass-to-pass spread of a timed cell was 15% (Chromium) and 21%
(Firefox) against 8% and 14% before. The back-to-back figures above are the comparison.

Decision: kept as the default of the WebAssembly build. Not yet done: the same series on
an idle machine.

## D50. Schoku and gss in the harness: both timed, `apex` ahead of both

Asked for by the owner on 2026-12-06, after "gss and Schoku are not in the field" was named
as a gap of the claim.

gss (GPL-3.0-or-later) was already compiled into tdoku's comparison archive and only had to
be listed in `bench/ffi/solvers.txt` (nine configurations).

Schoku (GPL-3.0) is a program that reads a file of puzzles. To time it through the same
per-puzzle boundary as every other solver, its unmodified source file is included by an
adapter of ours (`bench/ffi/schoku_adapter.cc`, built by `bench/scripts/build_schoku.sh`
into an archive under `third_party/build/`, which is not committed). D3 says Schoku is never
read for porting. To keep that, a separate agent read the source and wrote the adapter, and
reported interface facts only: names, options, formats, observed behaviour. The agent that
maintains `engine/` has seen the adapter and that report, not Schoku's source.

Four builds, each validated on all nine datasets through the harness:

- `schoku`: command-line option `-ro` at limit 1 (first solution) and `-rm` at limit 2
  (is there a second solution);
- `schoku_md`: the same with `-md`;
- `schoku_lib`: Schoku's own entry point for tdoku's benchmark, unchanged; it retunes
  itself from its call history and the wall clock;
- `schoku_regular`: `-rr`, the command line's default and the mode of the Code Golf timing.
  It takes the puzzle to have one solution and never checks, so the harness does not run it
  at limit 2 (new mode bit 8 in `solvers.txt`), and on serg and gen_puzzles it returns wrong
  answers at limit 1 (status `wrong`, no time).

The session ran on a different CPU model from the earlier tables (Intel Xeon family 6
model 207; before: model 173), found from the environment record of the rows. `apex` and
tdoku were therefore timed again in the same runs, and every ratio is taken inside one run.

Measured (`bench/results/gss_schoku_facts.md`; 4-vCPU KVM guest, model 207, one pinned
core; C++ built with `-O3 -march=native` or `-march=x86-64-v3`; binary built from the tree
of commit `7ee7d99`):

- Schoku, 20,000-puzzle samples, three rounds, conditions A, T and 2: `apex` ahead in
  54 of 54 comparisons, level in 0, behind in 0; per-round ratios 1.12 to 6.02. The lowest is
  magictour at limit 2 with AVX2 flags. Schoku is not the closest rival of any cell.
- `schoku_regular` at limit 1, the seven datasets where it is right: 1.13 to 5.86.
- gss, 5,000-puzzle samples, one round, AVX-512 flags: the fastest configuration takes 13.5
  (gss1, serg_benchmark, limit 2) to 125.8 (gss2, kaggle, limit 2) times `apex`'s time.
- Cross-check of the adapter: under the Code Golf protocol Schoku took 107.5 ms for 49,151
  puzzles with 17 clues on model 173, 2.19 µs per puzzle for the whole process; through the
  adapter on model 207 `schoku_regular` takes 2.72 µs per puzzle on that dataset, and this
  machine runs `apex` and tdoku 1.2 to 1.9 times slower than model 173 did.
- Model 207 against model 173, fastest pass over three rounds: `apex` 1.21 to 1.61 times
  slower, tdoku 1.21 to 1.89 times. Against tdoku on model 207 by the verdict rule: 50 ahead,
  4 level, 0 behind (released build); 52, 2, 0 (patched build). On model 173 all were ahead.

Not clean in these runs:

- The first gss run was thrown away: the field binary was rebuilt while it ran, and the
  agent that wrote the adapter reported an unpinned busy loop of its own in that window.
  The run reported here was started afterwards. Its job hit a two-hour limit during
  forum_hardest_1905_11+; the missing rows (four gss configurations of that dataset at
  limit 2 and all of the last three datasets) were timed straight after, with the same
  binary and arguments.
- The checkout changed while the Schoku rounds ran: the harness code for Schoku itself was
  committed (`7ee7d99`) during round 1, later commits were scripts and result files. The
  binary did not change. 79 of the 1,332 rows say `dirty`; the rows record four commit ids and no hash
  of the binary.
- The clang build of Schoku was compiled (on the other three cores) while gss rows were
  being timed.
- A clang build of Schoku was about 5% to 10% faster than the g++ build on one hard
  dataset in the adapter agent's rough check. The tables above use g++, the compiler Schoku
  is written for. `build_schoku.sh` now builds both; the clang rows are timed with the
  seven leading builds on model 207 in the next step. The first attempt at that step timed
  nothing for clang: the rebuild of the benchmark binary failed at link time (two compilers'
  copies of the same COMDAT groups in one archive), the runner did not stop on the failure,
  and the old binary answered "unknown solver" (status `crash`). The reviewer found it. The
  files of that attempt were thrown away, `build_schoku.sh` now links with
  `--force-group-allocation`, and the run was started again with a third build added: g++
  without the distribution's default hardening (stack protector, `_FORTIFY_SOURCE`,
  control-flow protection), because Schoku was the only rival compiled with it.
- No round of the Schoku files has the solver order reversed.

Review (2026-12-06, `research/red_team/SCHOKU_GSS.md`): 510 values recomputed, 0 mismatches;
the wording was not signed as first written. The single-round range 1.12 to 6.02 is now
given with the range by fastest pass over three rounds (1.33 to 4.59), the second machine is
described as noisier (median spread of `apex` between rounds 15% against 3%), and the
compiler is named. Findings and what was done about each: `CLAIM.md` section 8.

Decision: both solvers are in the field (27 solvers, 41 builds at that point; 45 after D51). Sentence A of `CLAIM.md`
loses "gss and Schoku are not included" and gains their results. The counts 42, 12, 0 are
unchanged, because neither is the closest rival of any cell.

## D51. The second machine: closest rivals and Schoku in three compilations

Why: D50 left two things open, both named by the review of that step
(`research/red_team/SCHOKU_GSS.md`): the count against the closest rival existed for one CPU
model only, and Schoku had been timed only as a g++ build with Ubuntu's default hardening.

Method: `bench/scripts/run_second_machine.sh` on the machine of D50 (4-vCPU KVM guest, Intel
Xeon family 6 model 207, one pinned core). `apex`, the seven three-round builds and seven
Schoku rows (g++ default, clang++, g++ without hardening; command-line rules and own entry
point), samples of 20,000 puzzles, conditions A, T and 2, three rounds and a fourth with the
solver order reversed. C++ built with `-O3 -march=native` or `-march=x86-64-v3`; engine
sources as in D50. Hashes of the binaries were taken before the first round and checked
after the last. Tables: `bench/results/cpu207_facts.md` (`bench/scripts/cpu207_facts.py`).

Measured (3456 rows, every one validated and with a time):

- Against the closest rival, verdict rule over three rounds: 31 ahead, 23 level, 0 behind
  (29, 25, 0 with the fourth round). Model 173: 42, 12, 0. Per-round ratios 0.73 to 1.97.
- The closest rival is faster than `apex` in each of three rounds in two comparisons, both
  "level" by the rule: 17_clue limit 1 (A): Sudoku Race 0.86 to 0.99; magictour_top1465 limit 2 (2): tdoku + PR #14* 0.98 to 0.98.
- By the fastest pass over three rounds: 0.967 to 1.57; above 1.04 in 42, within 4% in 12, below
  1/1.04 in 0. Model 173 by that measure: 48, 6, 0. Same class on both in 48 of 54.
- Spread of `apex` between rounds: median 11%, largest 61%, 28 of 54 above 10%. Model 173:
  3%, 7%, 0.
- Schoku: `apex` ahead in 54 of 54 against each compilation and against the fastest of all
  seven rows; single-round ratios 1.10 to 5.04, 1.28 to 4.16 by fastest pass; 1.12 to 4.10 in the
  reversed-order round. Clang build ÷ default g++ build, median by condition and entry
  point: 0.94 to 0.99. g++ without hardening: 0.99 to 1.01. Schoku is the closest rival of no
  comparison (Sudoku Race 28, tdoku + PR #14 20, hydrosudoku 4, tdoku 1, fastdoku 1).

Not clean: this is a shared virtual machine and the spread above is its noise; nothing was
done to separate noise from a real difference between the CPU models. 125 rows say `dirty`:
the binaries were built before `build_schoku.sh` and `solvers_schoku.txt` were committed
(`c911b56`, during the first file), and documents and scripts were edited and committed
during the run. The hash file, not the commit id in the rows, identifies the binaries.

Review (`research/red_team/SECOND_MACHINE.md`, same reviewer as D50): about 683 values
recomputed, 0 mismatches; sentence A not signed as first written. What it added:

- The check by fastest pass used three of the four rounds. Over all four: above 1.04 in 44,
  within 4% in 9, below 1/1.04 in 1 (magictour_top1465 limit 2 (A): tdoku + PR #14* 0.914).
  Model 173 over four rounds: 49, 5, 0.
- 29 comparisons are ahead on both machines (27 with the fourth rounds). Single-round
  ratios against the closest rival: 0.73 to 1.97 here, 0.95 to 1.51 on model 173. A rival row is
  faster than `apex` in 44 of 3024 single timings over four rounds; in no comparison in each
  of the four.
- "Level" on this machine therefore means "not decided", and sentence A now says so, in
  the reviewer's wording. "1% to 14%" was replaced by "0.86 to 0.99 of our time".

Decision: sentence A states both counts and names the two comparisons where the rival was
faster in every round. "Ahead of or level with every solver timed" stays, since no
comparison is "behind" on either machine by the rule. The field is 27 solvers in 45 builds
(Schoku: eight rows). The first attempt at this run is described in D50.

## D52. Range hints at the remaining bounds checks of the search: kept, gain about 0.1%

Question (from the owner, after a review of Anthropic's Rattle, whose proofs let it drop
bounds checks): do the bounds checks left after D17 cost anything? The portable `sbench`
binary still had 50 panic call sites (bounds and slice checks) in engine code. Those on
the search path: the volume choosers (`volume.rs`), the branch step of
`Search::count_solutions` and of `Volume` (`search.rs`, `volume.rs`), tdoku's chooser
(`mod.rs`), the template step (`template.rs`), the apex front end's `single` / `remove`
(`front.rs`) and `jcz::descend`. `index_hint!` moved from `tdoku/mod.rs` to
`lib.rs` so that `apex` can use it too.

Instructions per puzzle, portable build (x86-64-v3), callgrind, `apex`, before -> after (stride
samples: kaggle, unbiased, 17_clue, serg, gen_puzzles 2,000 each; 1905 and
1905_11+ 500; magictour and 1106 whole):

| dataset | limit 1 | limit 2 |
|---|---:|---:|
| kaggle | 1,642 -> 1,642 (0.00%) | 1,642 -> 1,642 (0.00%) |
| unbiased | 9,004 -> 9,001 (-0.04%) | 10,947 -> 10,942 (-0.04%) |
| 17_clue | 9,579 -> 9,577 (-0.02%) | 10,256 -> 10,253 (-0.03%) |
| magictour | 30,913 -> 30,883 (-0.10%) | 43,829 -> 43,787 (-0.09%) |
| forum_hardest_1905 | 74,102 -> 74,025 (-0.10%) | 124,776 -> 124,646 (-0.10%) |
| forum_hardest_1905_11+ | 94,862 -> 94,761 (-0.11%) | 164,796 -> 164,621 (-0.11%) |
| forum_hardest_1106 | 124,936 -> 124,792 (-0.12%) | 248,509 -> 248,219 (-0.12%) |
| serg | 10,720 -> 10,708 (-0.11%) | 12,295 -> 12,281 (-0.11%) |
| gen_puzzles | 1,377 -> 1,375 (-0.10%) | 1,427 -> 1,426 (-0.10%) |

Node counts are identical in every row. `tdoku_port`, limit 2: 1106 -0.10%, 17_clue -0.01%.
Almost all of the gain is in `count_solutions` (-1.9% of its own instructions on 1106).

Not every hint helps. Three were measured and dropped: `k < 32` in the choosers (+0.4% of
the chooser's instructions), and every hint in `template.rs`, including those in the scalar
kernel, which native builds never run: with them `template::eliminate` took 0.2% to 2.1%
more instructions. Each hint is a fact for the optimiser, and it can change code
generation around it in either direction.

Checks: the test suite with debug assertions in an optimised build (`CARGO_PROFILE_RELEASE_
DEBUG_ASSERTIONS=true`; an unoptimised `apex` test overflows the stack), AVX2 and native
flags, 12 of 12 pass. All 3,845,153 puzzles of the nine datasets, both limits, with debug
assertions: output (solution, count, nodes, candidates) identical to the binary before the
change. Both wasm builds compile.

Decision: kept. The gain is far below the timing resolution of this machine (D17's 1.5% to
3.5%) and was not timed. The safety checks in the search are now exhausted as a lever: what
is left of Rust's abstraction cost in the hot path is nil by instruction count.

## D53. AVX2-only builds: `apex` is `apex_cm_cv1_b32_l55` (new token `_l<n>`: stage-2 gate at limit 1)

Question: on Zen 5 (GCP `c4d-standard-8`, AMD EPYC 9B45, SMT off) `apex` led its closest
rival in every AVX-512 cell but only 13 of the 18 AVX2 cells (`bench/results/sudoku-zen5/`):
level on unbiased, 17_clue, gen_puzzles (limit 1) and magictour (limit 2), behind Sudoku Race
on magictour limit 1 (0.95 to 0.96). Can the AVX2 build win them?

Method: `JOB=sweep` of `bench/gcp/vm_job.sh`: setup as for the second machine, then
`run_native.sh quick portable` over the variants and the three rivals that are closest in
some AVX2 cell (Sudoku Race, tdoku + PR #14, hydrosudoku), three rounds and a fourth in reverse
order, every answer validated. Ratio = the lowest rival time in that round / the variant's
time (fastest pass); ahead / behind = more than 4% in each of the four rounds. Four sweeps:

1. 16 settings of the existing tokens (`bench/results/sudoku-zen5-sweep/`). Only `_cm` (the
   cell-major front end for every puzzle, D36) won cells (unbiased and gen_puzzles limit 1)
   at no cost anywhere (0.996 of the default's time at worst). `_cv1` (D43) and `_b32` each
   won magictour limit 2 for under 1%. `_o60` was the only setting that helped magictour
   limit 1 (1.02), and cost 19% on forum_hardest_1905, as D22 found.
2. Combinations on `_cm` (`sudoku-zen5-sweep2/`): `apex_cm_cv1_b32` 16 ahead, 2 level, 0
   behind, nowhere slower than the default (0.998). A wider stage-2 gate (`_o55`) wins
   magictour limit 1 and loses magictour limit 2 and up to 13% on forum_hardest_1905: it
   helps the first-solution search and hurts the uniqueness proof.
3. Hence `Config::max_open_l1` (token `_l<n>`): the gate at limit 1 only; limit 2 keeps 50
   (`sudoku-zen5-sweep3/`, commit 3d3d043).
4. The same list on Intel (GCP `c4-standard-8`, Xeon 6985P-C, family 6 model 173: the model
   of the first machine) (`sudoku-c4-sweep3/`).

Verdicts, AVX2 build, ahead / level / behind of 18, and the lowest ratio:

| variant | Zen 5 | Intel |
|---|---|---|
| `apex` (before) | 13 / 5 / 0, 0.960 (magictour L1) | 15 / 3 / 0, 1.013 (magictour L2) |
| `apex_cm_cv1_b32` | 16 / 2 / 0, 0.972 | 16 / 2 / 0, 1.023 |
| `apex_cm_cv1_b32_l52` | 16 / 2 / 0, 1.001 | 15 / 3 / 0, 1.020 |
| `apex_cm_cv1_b32_l55` | **17 / 1 / 0, 1.029 (17_clue L1)** | **16 / 2 / 0, 1.021 (magictour L2)** |
| `apex_cm_cv1_b32_l58` | 15 / 1 / 2, 0.903 (1905 L1) | 14 / 2 / 2, 0.890 (1905 L1) |
| `apex_cm_cv1_b32_l60` | 15 / 1 / 2, 0.899 | 14 / 2 / 2, 0.890 |

Cells that change, ratio ranges over four rounds, `apex` -> `apex_cm_cv1_b32_l55`:

| cell | Zen 5 | Intel |
|---|---|---|
| unbiased L1 | 1.03-1.04 -> 1.13-1.15 | 1.10 -> 1.12 |
| 17_clue L1 | 0.98 -> 1.03-1.04 | **1.07 -> 1.03-1.04** (ahead -> level) |
| magictour L1 | 0.96 -> 1.05-1.06 | 1.10-1.12 -> 1.11-1.13 |
| magictour L2 | 1.04 -> 1.06 | 1.01-1.02 -> 1.02-1.03 |
| forum_hardest_1905 L1 | 1.19-1.20 -> **1.05** | 1.31 -> **1.08-1.10** |
| gen_puzzles L1 | 0.99 -> 1.12-1.13 | 1.03-1.05 -> 1.17-1.18 |
| kaggle L2 | 1.08-1.09 -> 1.08-1.09 | 1.04 -> 1.04-1.05 |

Costs against the old default, same runs: forum_hardest_1905 limit 1 is 12% slower on Zen 5
and 16% slower on Intel (the wider gate; still ahead of every rival); on Intel 17_clue limit 1
is 3% slower (the cell-major front end, as in D37). Limit 2 is unchanged by `_l55` by
construction.

Decision: in x86-64 builds with AVX2 and BMI2 and without AVX-512, `Config::DEFAULT` is
`apex_cm_cv1_b32_l55`; every other build keeps the previous default. Variant names are now
parsed on `Config::BASE` (the previous default) in every build, so that a name such as
`apex_rw120_cc0` means the same engine everywhere; in AVX2-only builds `apex` and
`apex_rw120` are no longer the same engine. `_cc<n>` (D37) has no effect on the new AVX2
default, which sends every puzzle to the cell-major front end.

Weaknesses, stated: the gate value 55 and the combination were chosen on the benchmark
datasets (in sample, like D37's threshold) and not checked on held-out puzzles (D38, D39);
no AVX-512 build was timed with these settings, so those builds keep the old default; quick
profile only (20,000-puzzle samples, 5 passes), one VM of each kind; the published AVX2
tables (`BENCHMARK.md`, `RESULTS.md`) predate this change and are not re-run here.

Confirmation (2026-12-19): the full second-machine benchmark on a new `c4d-standard-8` VM at
commit `b99fd94` (`bench/results/sudoku-zen5-d53/`). It ran the seven three-round builds and
Schoku, three rounds plus one reversed, and had 0 wrong answers in 154 differential runs.
Results, from `bench/results/zen5_facts.md`:

- All 54 comparisons: 50 ahead, 4 level, 0 behind (before: 49, 4, 1).
- AVX2 cells: 14, 4, 0 (before: 13, 4, 1). The magictour limit 1 cell that was behind is
  now level (1.034 to 1.037). Unbiased and gen_puzzles at limit 1 moved from level to
  ahead.
- forum_hardest_1905 limit 1 moved from ahead to level (1.039 to 1.043). The AVX2 build is
  15% slower there, against the 12% the sweep found.
- The three other level AVX2 cells are 17_clue limit 1 (1.02), magictour limit 1 and
  magictour limit 2 (1.03).
- Against the full field this run is less favourable than sweep 3's 17, 1, 0 against the
  three rivals. It puts those four cells 1% to 3% closer.
- Between the two VMs the unchanged AVX-512 build of `apex` differs by 0.994 to 1.008 per
  cell.

The decision stands: no cell is behind, and the closest rival is faster than `apex` in none
of the rounds.
