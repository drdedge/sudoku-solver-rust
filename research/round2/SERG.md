# Round 2, track "serg": incremental band-word stage 2 (engineer hand-back, 2026-12-05)

## 1. Outcome
- **What changed in the default engine:** stage 2 of `apex` is now an incremental band-word search ported from hydrosudoku's `subband.rs` (new file `engine/src/apex/jcz.rs`). It starts from the front end's Stuck boards with no re-propagation and no clue scan. The gate is now open ≤ 50 with `min_new` removed (it was 6); budget stays 16, then stage 3 as before. The old engine is still available as `apex_rw120_fr_m6`.
- **Effect on serg (floor):**
- Tuned: limit 1 1.449 → 1.064 µs (−26%), limit 2 1.642 → 1.214 µs.
- Portable: limit 1 1.612 → 1.112 µs (−31%), limit 2 1.888 → 1.265 µs.
- Against the best of hydrosudoku and fastdoku: limit 1 is 0.82× tuned and 0.87× portable; limit 2 is 0.82× tuned and 0.85× portable. All four targets are met.
- Side effects: unbiased −12 to −23%, 17_clue −6 to −11%, gen −4 to −7%, magictour −2 to −6%. The hard sets and kaggle are unchanged within noise.
- **Not won:**
- **sudoku_race at serg limit 1, portable:** apex 1.153 against 1.190 µs floor (0.969×). That is ahead, but inside the 4% tie band. Tuned it is a win: 1.071 against 1.140 (0.940×).
- **gen, portable:** still a hydrosudoku tie or loss (0.186 against 0.179 at limit 1, 0.189 against 0.181 at limit 2). It was not won before either.
- **Hard sets at limit 2:** still level with `tdoku_pr14_fs`, as before.

## 2. Tables (floor µs/puzzle, `--n 20000`, 5 passes; every row `status: "ok"`)
Runs 2 and 3 compare the new default `apex` with `apex_rw120_fr_m6` (= the old default) in the same invocation. Run 1 used `apex_rw120_j_m0`, the same configuration as the new default, against the old `apex`. The ratio columns divide the floors across the three runs.

| dataset | L | build | new apex (run 1 / 2 / 3) | before | best rival | new/before | new/rival |
|---|---|---|---|---|---|---:|---:|
| kaggle | 1 | tuned | 0.196 / 0.196 / 0.197 | 0.195 / 0.196 / 0.196 | 0.494 / 0.494 / 0.499 (hydro) | 1.002 | 0.396 |
| kaggle | 2 | tuned | 0.195 / 0.199 / 0.200 | 0.191 / 0.197 / 0.195 | 0.466 / 0.466 / 0.468 (hydro) | 1.020 | 0.418 |
| unbiased | 1 | tuned | 1.017 / 1.016 / 1.023 | 1.160 / 1.150 / 1.154 | 1.432 / 1.431 / 1.463 (hydro) | 0.883 | 0.710 |
| unbiased | 2 | tuned | 1.263 / 1.267 / 1.236 | 1.510 / 1.452 / 1.453 | 1.694 / 1.684 / 1.683 (hydro) | 0.851 | 0.735 |
| 17_clue | 1 | tuned | 1.056 / 1.062 / 1.060 | 1.140 / 1.126 / 1.166 | 1.528 / 1.533 / 1.544 (hydro) | 0.938 | 0.691 |
| 17_clue | 2 | tuned | 1.141 / 1.153 / 1.152 | 1.245 / 1.244 / 1.251 | 1.645 / 1.639 / 1.647 (hydro) | 0.917 | 0.696 |
| magictour | 1 | tuned | 3.780 / 3.772 / 3.844 | 3.859 / 3.840 / 3.861 | 3.982 / 3.999 / 4.031 (pr14_fs) | 0.982 | 0.947 |
| magictour | 2 | tuned | 5.449 / 5.456 / 5.509 | 5.566 / 5.579 / 5.585 | 5.388 / 5.356 / 5.386 (pr14_fs) | 0.979 | 1.017 |
| 1905 | 1 | tuned | 11.612 / 11.649 / 11.623 | 11.698 / 11.672 / 11.624 | 11.953 / 12.044 / 11.980 | 0.999 | 0.972 |
| 1905 | 2 | tuned | 21.328 / 21.412 / 21.186 | 21.231 / 20.793 / 21.320 | 21.066 / 21.281 / 20.909 | 1.019 | 1.013 |
| 1905_11+ | 1 | tuned | 14.543 / 14.629 / 14.475 | 16.979 / 14.772 / 14.646 | 15.661 / 15.151 / 15.176 | 0.988 | 0.955 |
| 1905_11+ | 2 | tuned | 27.355 / 27.238 / 27.369 | 27.033 / 27.206 / 27.337 | 27.137 / 27.010 / 27.085 | 1.008 | 1.008 |
| 1106 | 1 | tuned | 20.655 / 20.962 / 20.678 | 20.654 / 20.673 / 20.701 | 22.164 / 22.181 / 21.998 | 1.000 | 0.939 |
| 1106 | 2 | tuned | 41.162 / 41.276 / 41.149 | 41.007 / 41.173 / 40.962 | 40.654 / 40.633 / 40.744 | 1.005 | 1.013 |
| serg | 1 | tuned | 1.064 / 1.067 / 1.064 | 1.449 / 1.445 / 1.449 | 1.302 / 1.302 / 1.320 (hydro) | 0.736 | 0.817 |
| serg | 2 | tuned | 1.214 / 1.249 / 1.247 | 1.642 / 1.665 / 1.689 | 1.478 / 1.484 / 1.478 (hydro) | 0.740 | 0.822 |
| gen | 1 | tuned | 0.156 / 0.156 / 0.156 | 0.163 / 0.164 / 0.241 | 0.182 / 0.183 / 0.182 (hydro) | 0.959 | 0.859 |
| gen | 2 | tuned | 0.161 / 0.161 / 0.161 | 0.169 / 0.169 / 0.169 | 0.182 / 0.182 / 0.176 (hydro) | 0.955 | 0.917 |
| kaggle | 1 | portable | 0.248 / 0.247 / 0.246 | 0.248 / 0.247 / 0.248 | 0.490 / 0.504 / 0.483 (hydro) | 0.995 | 0.509 |
| kaggle | 2 | portable | 0.315 / 0.249 / 0.247 | 0.244 / 0.249 / 0.243 | 0.478 / 0.480 / 0.470 (hydro) | 1.016 | 0.524 |
| unbiased | 1 | portable | 1.281 / 1.209 / 1.201 | 1.494 / 1.500 / 1.527 | 1.448 / 1.459 / 1.445 (hydro) | 0.804 | 0.831 |
| unbiased | 2 | portable | 1.466 / 1.463 / 1.439 | 1.897 / 1.879 / 1.878 | 1.724 / 1.722 / 1.714 (hydro) | 0.767 | 0.840 |
| 17_clue | 1 | portable | 1.351 / 1.350 / 1.304 | 1.469 / 1.481 / 1.466 | 1.540 / 1.583 / 1.571 (hydro) | 0.889 | 0.846 |
| 17_clue | 2 | portable | 1.435 / 1.451 / 1.399 | 1.633 / 1.623 / 1.550 | 1.678 / 1.676 / 1.653 (hydro) | 0.903 | 0.846 |
| magictour | 1 | portable | 4.221 / 4.202 / 4.338 | 4.378 / 4.443 / 4.528 | 4.633 / 4.607 / 4.512 | 0.960 | 0.931 |
| magictour | 2 | portable | 6.227 / 6.216 / 6.140 | 6.572 / 6.504 / 6.529 | 6.231 / 6.218 / 6.215 | 0.944 | 0.988 |
| 1905 | 1 | portable | 13.508 / 13.287 / 13.429 | 13.482 / 13.498 / 13.451 | 14.145 / 14.026 / 13.953 | 0.988 | 0.952 |
| 1905 | 2 | portable | 24.138 / 24.421 / 24.836 | 24.745 / 25.200 / 24.596 | 25.367 / 25.330 / 24.028 | 0.981 | 1.005 |
| 1905_11+ | 1 | portable | 16.555 / 16.770 / 16.557 | 16.603 / 17.181 / 16.464 | 18.188 / 17.596 / 17.604 | 1.006 | 0.941 |
| 1905_11+ | 2 | portable | 31.404 / 32.288 / 31.112 | 31.721 / 31.282 / 31.396 | 32.249 / 33.250 / 31.609 | 0.995 | 0.984 |
| 1106 | 1 | portable | 23.743 / 23.847 / 23.746 | 23.691 / 23.821 / 23.493 | 25.899 / 25.911 / 25.804 | 1.011 | 0.920 |
| 1106 | 2 | portable | 47.400 / 47.713 / 47.216 | 47.424 / 47.209 / 48.501 | 47.825 / 47.669 / 46.275 | 1.000 | 1.020 |
| serg | 1 | portable | 1.163 / 1.112 / 1.126 | 1.613 / 1.612 / 1.648 | 1.332 / 1.272 / 1.302 (hydro) | 0.690 | 0.874 |
| serg | 2 | portable | 1.339 / 1.265 / 1.300 | 1.961 / 1.888 / 1.920 | 1.511 / 1.490 / 1.500 (hydro) | 0.670 | 0.849 |
| gen | 1 | portable | 0.186 / 0.186 / 0.186 | 0.198 / 0.196 / 0.192 | 0.184 / 0.184 / 0.179 (hydro) | 0.965 | 1.035 |
| gen | 2 | portable | 0.192 / 0.189 / 0.191 | 0.204 / 0.204 / 0.204 | 0.184 / 0.185 / 0.181 (hydro) | 0.925 | 1.045 |

Notes on these rows:
- **kaggle limit 2, tuned, shows +1 to +3%.** Callgrind on 20,000 kaggle puzzles at limit 2 gives the same program totals for `apex`, `apex_rw120_fr_m6`, `apex_rw120_j_m6` and `apex_rw120_j_m0_b64` (231.6-231.8M), with 100% of puzzles solved without a guess. No kaggle puzzle reaches stage 2, so this is noise.
- **1905 limit 2, tuned:** the sign changes between runs (+0.5%, +3.0%, −0.6%).

**serg with sudoku_race in the same invocation** (`target/exp-*` binaries: same engine code as commit 5988006, after the merge of `claude/ecstatic-hawking-jdqwoj`). Floor µs, runs 1 / 2 / 3:

| build, L | apex (new) | apex_rw120_fr_m6 | sudoku_race | hydrosudoku | fastdoku |
|---|---|---|---|---|---|
| tuned 1 | 1.085 / 1.085 / 1.071 | 1.467 / 1.468 / 1.466 | 1.148 / 1.140 / 1.147 | 1.326 / 1.305 / 1.338 | 1.344 / 1.322 / 1.343 |
| tuned 2 | 1.281 / 1.245 / 1.275 | 1.711 / 1.667 / 1.724 | 2.133 / 2.089 / 2.145 | 1.494 / 1.490 / 1.496 | 1.464 / 1.510 / 1.527 |
| portable 1 | 1.153 / 1.153 / 1.210 | 1.671 / 1.677 / 1.674 | 1.191 / 1.190 / 1.191 | 1.323 / 1.329 / 1.327 | 1.279 / 1.348 / 1.350 |
| portable 2 | 1.345 / 1.352 / 1.342 | 1.961 / 1.956 / 1.965 | 2.230 / 2.252 / 2.233 | 1.490 / 1.489 / 1.493 | 1.522 / 1.514 / 1.524 |

How much of the gap to sudoku_race stage 2 closes, serg limit 1:
- Tuned: from 1.27× its floor (old engine 1.466 against 1.140) to 0.94× (1.071).
- Portable: from 1.40× (1.671 against 1.190) to 0.97× (1.153). Ahead, but within the 4% tie band.

**Out-of-sample checks for the gate change** (floor µs, one invocation each; columns are new apex / old (`apex_rw120_fr_m6`) / hydrosudoku):

| set, limit | tuned | portable |
|---|---|---|
| mixed, limit 1 | 6.160 / 6.107 / 8.420 | 6.947 / 7.021 / 8.775 |
| mixed, limit 2 | 10.835 / 11.602 / 15.076 | 12.158 / 12.478 / 15.328 |
| props, limit 1 | 0.809 / 0.909 / 0.984 | 0.961 / 1.129 / 1.012 |
| props, limit 2 | 0.881 / 1.002 / 1.034 | 1.043 / 1.243 / 1.063 |
| serg permuted (`--permute 20261205`), limit 1 | 1.149 / 1.550 / 1.406 | 1.223 / 1.792 / 1.478 |
| serg permuted, limit 2 | 1.326 / 1.905 / 1.582 | 1.406 / 2.128 / 1.629 |

**Nodes and instructions on serg** (portable, callgrind, n = 2,000, inclusive `ApexWith::solve` per solve):

| | limit 1 | limit 2 |
|---|---:|---:|
| new apex | 10,365 | 11,945 |
| old apex | 14,299 | 16,812 |
| hydrosudoku | 12,071 | 13,410 |

- Guesses per puzzle (`branch_nodes`): 5.75-5.80 at limit 1, 6.42 at limit 2.
- Candidates per puzzle: 5.90-5.95 at limit 1, 7.63 at limit 2.
- No serg puzzle runs out of the budget: the guess counts are the same with `_b100000`.

**Handover and per-guess cost, next to the analyst's figures** (serg limit 1, portable, per puzzle):
- **Total:** 10,359 instructions; the analyst gives sudoku_race 11,175 and our old engine 14,520.
- **Search:** `Jcz::descend` inclusive is 7,736, which is about 1,311 per propagated guess for 5.90 guesses. sudoku_race: about 1,190 per guess (about 8,000 in all). tdoku node: about 1,400. Our old round-based guess: about 2,700.
- **Handover:** the copy of 27 band words, the `unsolved` masks and `dirty = 0`, inlined into `solve`; no re-propagation. Estimated about 400 instructions together with the popcount gate and the output formatting (10,359 − 7,736 − about 2,212 for the front end). sudoku_race: about 255. Our old path through `inject` + `solve_boards`: 1,806.

## 3. Decision-log entries (ready to paste)

**D20. Stage 2 = incremental band-word search ported from hydrosudoku, gate open ≤ 50 without `min_new`: kept (round 2, serg track).**
- **What:** `engine/src/apex/jcz.rs` is a port of hydrosudoku's `subband.rs` (BSD-2-Clause; parts credited there to fastdoku, BSD-2-Clause). It contains the S3 mini-row closure tables, the dirty worklist, `pext` condense, naked singles, and the `guess_pair` / `guess_cell` search with budget 16.
- **How it starts:** from the front end's Stuck boards with no re-propagation. `Boards[d][band]` and `poss[9*band+d]` are the same 27-bit words; `unsolved` = cells with two or more candidates; `dirty = 0`.
- **Gate:** every stuck puzzle with at most 50 undecided cells (`min_new` 6 → 0). If the budget runs out, stage 3 gets the same front-end state.
- **Effect** (same-run floors, 3 invocations per build, 9 datasets, both limits):
- serg: −26 to −33%.
- unbiased: −12 to −23%.
- 17_clue: −6 to −11%.
- gen: −4 to −7%.
- magictour: −2 to −6%.
- The 1905 / 1905_11+ / 1106 sets and kaggle: within ±2% (kaggle has the same instruction count, because no kaggle puzzle reaches stage 2).
- Out of sample (mixed, props, permuted serg): equal or better in both builds.
- The round-based stage 2 lost on every dataset in both builds, so there is no per-build split.
- Instructions, serg limit 1, portable: 14,299 → 10,365 per puzzle (hydrosudoku 12,071).
- **Caveat:** 50 / 16 are hydrosudoku's constants and were not tuned here. Widening the gate to 60 (`apex_rw120_j_m0_o60`) is rejected (D21).

**D21. Wider band-word gate, open ≤ 60: rejected.** Hard sets regress by +10 to +27% in both builds: tuned 1905 limit 1 is 14.52 against 11.65, magictour limit 2 is 7.03 against 5.46. unbiased and gen gain 2-4%.

**D22. Extra gate in front of the old round-based stage 2 (`_q50`: front-end rounds when `min_new` ≥ 6, band-word search for the rest): rejected.** It loses to the band-word search for all (`j_m0`):
- serg limit 2, tuned: 1.300 against 1.215.
- unbiased limit 2, tuned: 1.563 against 1.263.

**D23. Second solution by digit swap at limit 2 (option c): rejected on instructions.**
- **What:** after the first solution found by stage 2, the cells holding a digit pair are closed over rows, columns and boxes starting from cells decided at the first fixpoint. If the closure is not all 18 cells, a swappable component exists and the count is 2.
- **Offline hit rates** (Python, 1,000 serg first solutions): a 4-cell rectangle 68.0%, any clue-free pair component 77.1%.
- **Measured** (callgrind, portable, limit 2, n = 2,000):
- The test costs about 4,400 instructions per call.
- serg: +13.8% instructions in total (118.5M against 104.2M).
- 17_clue: +2.6% (129.6M against 126.3M).
- The search it would save costs about 1,500 instructions per puzzle on serg.
- **Why rejected:** a rectangle-only version is estimated at 1,000-2,800 instructions and cannot pay either. With the new stage 2, serg limit 2 already wins by 15-18% without it. The code is not kept; the variant is in the scratch directory as `jcz_swap_variant.rs` and `swap_mod.diff`.

**D24 (note). Clue-only pre-checks (option d): not attempted.** The advisor measured 0 hits on 2,000 serg puzzles.

## 4. Correctness evidence
- **`cargo test --release`:** passes in `engine/` with `-C target-cpu=x86-64-v3` and with `-C target-cpu=native` (2 + 2 + 5 tests ok in each). Run at commit 5988006 and again after the merge.
- **New test cases:** `engine/tests/apex.rs` now also checks `apex_rw120_fr_m6`, `apex_rw120_fr_o81_m0_b2`, `apex_rw120_j_o81_m0_b2`, `apex_rw120_j_o81_m0_b1000000`, `apex_cheap_j_o81_m0_b1000000` and `apex_rw120_fr_m6_q81`, on 4 corpora at both limits.
- **wasm:** `engine/build_wasm.sh` then `node test.mjs` gives "268104 checks passed".
- **Differential:** run with `OUT=/tmp/claude-0/s/643369357025/scratchpad/round2/serg_diff.jsonl` on field binaries of commit 5988006. Summary line: "154 runs 0 not ok" (154 distinct flavour/solver/dataset/limit rows; 7,734,954 puzzles per flavour × solver).
- The script process died after 93 runs (all ok), with no error in its log.
- The remaining 61 runs were made by `/tmp/claude-0/s/643369357025/scratchpad/round2/serg/diff_resume.sh`. It uses the same worker commands and skips rows already present.

## 5. Branch, commits, merge notes
- **Branch:** `wt-serg`. Engine commit `5988006` ("apex stage 2: incremental band-word search ported from hydrosudoku, gate open <= 50 without min_new"). Then merge commit `cd166dc` of `claude/ecstatic-hawking-jdqwoj`, which you asked for: harness and Sudoku Race; brings in 4bedb3d, 03a4fa8, fe4322d, 6fee42b, 42e77b7 and others.
- **`git log --oneline fec4258..HEAD`** (top of output; my only commits are 5988006 and the merge cd166dc):
- cd166dc Merge branch 'claude/ecstatic-hawking-jdqwoj' into wt-serg
- 03a4fa8 Add Sudoku Race results and a notice that the field claims are out of date
- 6b4f863 Merge branch 'wt-rival' into claude/ecstatic-hawking-jdqwoj
- 4bedb3d Bench: add Sudoku Race (aeb16ba) solo Challenger kernel as rival sudoku_race
- fe4322d, 6fee42b, 42e77b7 (Code Golf and research commits from that branch)
- 5988006 apex stage 2: incremental band-word search ported from hydrosudoku, gate open <= 50 without min_new
- 892d614, 43fcc6b, d8a55a4, f9b4ebe (from that branch)
- **Files touched by me:**
- `engine/src/apex/jcz.rs` (new)
- `engine/src/apex/mod.rs`: `Config` gains `jcz` and `jcz_open`; `DEFAULT` changes `min_new` to 0 and `jcz` to true; new `run_jcz`; variant tokens `_j`, `_fr`, `_q<n>`.
- `engine/tests/apex.rs`
- `engine/LICENSE-hydrosudoku` (new): the hydrosudoku and fastdoku BSD-2 texts. The attribution is also in the `jcz.rs` header and the `mod.rs` header.
- **Sudoku Race:** I did not port from it, so no Sudoku Race MIT notice is needed.
- **Things to know for the merge:**
- **Conflict risk:** in `apex/mod.rs`, in the `Config` struct and `DEFAULT` and in the stuck branch of `solve`. The avx2 and prune tracks were told not to edit stage 2, but check that their `Config` additions take the new `jcz` / `jcz_open` fields.
- **Files I did not touch:** `front.rs`, `tdoku/search.rs` and `tdoku/volume.rs`.
- **Old engine for comparison:** `apex_rw120_fr_m6`.
- **Gate and threshold:** no new tuned threshold. 50 / 16 are hydrosudoku's constants; `min_new` was removed.
- **wasm:** the tracked `engine/npm/sudoku_engine.simd.wasm` was not rebuilt or committed, to avoid binary conflicts. Rebuild it with `engine/build_wasm.sh` after merging.
- **The stage-2 numbers in `DECISIONS.md` D14 / D15 / D16 now describe the old engine.** The swap test (D23) failed only because the test itself is expensive. A version under about 300 instructions might still pay at limit 2 on serg.

Everything is in `/tmp/claude-0/s/643369357025/scratchpad/round2/serg/`:
- Sweep results: `s1_*`, `s2_*`, `s3_*` (`.txt` and `.jsonl`)
- serg runs with sudoku_race: `race_*.jsonl`
- Out-of-sample runs: `g_*.jsonl`
