# Round 2, track "prune": search-tree pruning (engineer hand-back, 2026-12-05)

## 1. Outcome
- **Default engine:** unchanged (`Config::DEFAULT` adds the fields `reprop: false, template_w: 0, template_hi: u32::MAX`, all switched off). The new code is a variant, `apex_rw120_te150`. It runs band-level template elimination once at the root of stage 3 (`engine/src/tdoku/template.rs`, ported from the scout's te.rs as you asked).
- **Effect (tuned build, floor of 3 invocations, against tdoku_pr14_fs):**
- 1106: −23.2% at limit 1, −20.2% at limit 2.
- 1905: −5.9% / −16.2%.
- 1905_11+: −10.1% / −14.7%.
- Nodes fall to 0.62x–0.71x of apex at limit 2.
- The portable build shows the same picture (one invocation): −10% to −26%.
- **Not won:**
- magictour is behind pr14 by 4.2% (limit 1) and 6.6% (limit 2). It is also 5–8% slower than apex itself.
- gen is +11–12% and 17_clue +3% against apex. With the upper weight bound `_tu170`, gen is level at limit 2 and +5% at limit 1.
- Because of these regressions I did not make it the default (brief rule 3). It needs a cheaper kernel (see D-P6) or a better gate. The coordinator decides.

## 2. Tables (µs floor per invocation; tuned unless marked; `te150` = `apex_rw120_te150`; nodes per puzzle)

**Hard sets, tuned, 3 invocations each (apex / te150 / te140 / tdoku_pr14_fs):**

| dataset, limit | apex | te150 | te140 | pr14_fs | nodes apex → te150 (pr14) |
|---|---|---|---|---|---|
| magictour L1 | 3.890 / 3.757 / 3.877 | 4.118 / 4.080 / 4.113 | 4.542 / 4.454 / 4.454 | 4.012 / 4.006 / 3.917 | 4.186 → 4.172 (3.838) |
| magictour L2 | 5.633 / 5.494 / 5.638 | 5.861 / 5.677 / 5.802 | 6.293 / 6.293 / 6.303 | 5.392 / 5.407 / 5.326 | 5.708 → 5.691 (5.047) |
| 1905 L1 | 11.768 / 11.656 / 11.926 | 11.094 / 11.165 / 11.222 | 11.171 / 11.061 / 11.171 | 11.784 / 11.950 / 12.002 | 15.061 → 10.062 (15.675) |
| 1905 L2 | 21.054 / 21.837 / 21.594 | 17.591 / 17.693 / 17.576 | 17.191 / 17.412 / 16.695 | 21.070 / 20.983 / 21.064 | 26.385 → 17.051 (26.388) |
| 1905_11+ L1 | 14.618 / 14.698 / 14.546 | 13.907 / 13.693 / 13.864 | 13.957 / 14.258 / 13.783 | 15.410 / 15.227 / 15.306 | 18.739 → 13.472 (19.778) |
| 1905_11+ L2 | 27.689 / 27.269 / 27.844 | 23.005 / 22.988 / 22.844 | 23.049 / 22.924 / 23.101 | 26.782 / 27.179 / 27.224 | 33.968 → 23.720 (33.976) |
| 1106 L1 | 20.968 / 20.347 / 20.896 | 17.046 / 17.066 / 17.001 | 17.091 / 16.668 / 17.053 | 22.145 / 22.145 / 22.194 | 28.040 → 19.088 (30.480) |
| 1106 L2 | 41.475 / 41.753 / 42.053 | 32.304 / 32.319 / 32.339 | 31.708 / 32.361 / 32.299 | 40.484 / 40.550 / 40.946 | 54.608 → 38.624 (54.555) |

The template rows above are the kernel after the known-skip, SIMD masks and AVX2 band_perms. An earlier run with the plain scalar port (te1 / te140) made 1905 limit 1 slower: 12.22 against apex 11.87.

**Hard sets, portable, 1 invocation (apex / te150 / pr14_fs):**

| dataset | limit 1 | limit 2 |
|---|---|---|
| 1106 | 23.722 / 18.980 / 25.337 | 46.397 / 35.452 / 47.687 |
| 1905 | 13.435 / 12.246 / 13.629 | 24.302 / 19.476 / 24.840 |
| 1905_11+ | 16.703 / 14.966 / 17.816 | 31.203 / 25.769 / 31.666 |
| magictour | 4.542 / 4.781 / 4.618 | 6.513 / 6.608 / 6.237 |

**Easy sets, tuned, 1 invocation (apex / te150 / te140):**

| dataset | limit 1 | limit 2 |
|---|---|---|
| kaggle | 0.196 / 0.198 / 0.196 | 0.195 / 0.194 / 0.196 |
| unbiased | 1.134 / 1.132 / 1.092 | 1.396 / 1.378 / 1.425 |
| 17_clue | 1.128 / 1.166 / 1.182 | 1.247 / 1.285 / 1.296 |
| serg | 1.421 / 1.449 / 1.446 | 1.699 / 1.695 / 1.696 |
| gen | 0.166 / 0.184 / 0.183 | 0.172 / 0.192 / 0.194 |

**Upper bound, 1 invocation from a separate build (apex / te150 / te150_tu175 / te150_tu170):**

| dataset | limit 1 | limit 2 |
|---|---|---|
| gen | 0.165 / 0.184 / 0.176 / 0.174 | 0.172 / 0.193 / 0.183 / 0.172 |
| 17_clue | 1.128 / 1.162 / 1.155 / 1.160 | 1.264 / 1.281 / 1.288 / 1.275 |
| magictour | 3.855 / 4.117 / 4.088 / 4.010 | 5.576 / 5.817 / 5.763 / 5.803 |

Limit-2 nodes with `tu170`: 1106 39.52, 1905 17.06, 1905_11+ 23.76.

**Template gate sweep, callgrind instructions / nodes per puzzle (portable, n = 2000, whole file for magictour and 1106):**

| dataset, limit | apex | te120 | te140 | te150 |
|---|---:|---:|---:|---:|
| kaggle L1 | 2566 / 0 | 2564 / 0 | 2565 / 0 | 2565 / 0 |
| kaggle L2 | 2564 / 0 | 2564 / 0 | 2564 / 0 | 2564 / 0 |
| unbiased L1 | 11921 / 1.149 | 12196 / 1.145 | 11931 / 1.149 | 11921 / 1.149 |
| unbiased L2 | 14692 / 1.350 | 14961 / 1.346 | 14703 / 1.350 | 14692 / 1.350 |
| 17_clue L1 | 12410 / 0.542 | 12827 / 0.531 | 12688 / 0.532 | 12626 / 0.532 |
| 17_clue L2 | 13569 / 0.658 | 13970 / 0.645 | 13836 / 0.646 | 13771 / 0.646 |
| magictour L1 | 34222 / 4.186 | 41642 / 4.076 | 37507 / 4.123 | 35461 / 4.172 |
| magictour L2 | 47901 / 5.708 | 55186 / 5.582 | 51110 / 5.639 | 49091 / 5.691 |
| 1905 L1 | 98072 / 14.98 | 81233 / 9.42 | 81261 / 9.43 | 81935 / 9.77 |
| 1905 L2 | 177318 / 26.66 | 129756 / 16.18 | 129772 / 16.19 | 132153 / 16.81 |
| 1905_11+ L1 | 122708 / 18.90 | 107498 / 13.60 | 107497 / 13.60 | 107749 / 13.68 |
| 1905_11+ L2 | 225096 / 33.87 | 177179 / 23.51 | 177179 / 23.51 | 177666 / 23.63 |
| 1106 L1 | 175727 / 28.04 | 134737 / 19.09 | 134741 / 19.09 | 134684 / 19.09 |
| 1106 L2 | 347066 / 54.61 | 257468 / 38.62 | 257473 / 38.62 | 257413 / 38.62 |
| serg L1 | 18733 / 6.402 | 18736 / 6.402 | 18735 / 6.402 | 18735 / 6.402 |
| serg L2 | 21280 / 7.015 | 21279 / 7.015 | 21282 / 7.015 | 21279 / 7.015 |
| gen L1 | 2193 / 0.214 | 2366 / 0.214 | 2343 / 0.214 | 2328 / 0.214 |
| gen L2 | 2258 / 0.229 | 2429 / 0.229 | 2409 / 0.229 | 2394 / 0.229 |

- Tuned limit-2 nodes, n = 20,000:
- te1 (always on): 1106 38.62, 1905 16.38, 1905_11+ 23.58, magictour 5.571.
- te155: 38.81 / 19.75 / 25.18.
- te160: 41.78 / 23.98 / 29.59.
- Root weight is still the right gate after injection. 150 keeps about all of the node gain, and higher values lose it quickly.
- Cost per call of the kernel (portable, exclusive): 24.1K instructions for the plain port. Known-skip and SIMD masks bring it to 16.5K, AVX2 band_perms to 15.5K.
- On injected states the scout's 0.70x survives fully on 1106 (0.707x) and 1905_11+ (0.698x), and is better on 1905 (0.62x).

**Stage-2 gate (asked by the coordinator; I did not change the gate).**

Callgrind instructions / nodes per puzzle, portable, n = 2000:

| dataset, limit | apex | rp | nob | nob_rp | o45_rp | o40_rp | m10_rp |
|---|---:|---:|---:|---:|---:|---:|---:|
| unbiased L1 | 11926 / 1.149 | 11987 / 1.141 | 12610 / 0.947 | 13437 / 0.893 | 12216 / 1.071 | 12586 / 0.954 | 12241 / 1.063 |
| unbiased L2 | 14698 / 1.350 | 14742 / 1.341 | 14015 / 1.026 | 14769 / 0.970 | 14566 / 1.222 | 14381 / 1.059 | 14535 / 1.206 |
| 17_clue L1 | 12415 / 0.542 | 12348 / 0.511 | 11963 / 0.408 | 12198 / 0.353 | 12149 / 0.476 | 11979 / 0.414 | 12347 / 0.511 |
| 17_clue L2 | 13576 / 0.658 | 13510 / 0.627 | 12530 / 0.455 | 12738 / 0.398 | 13098 / 0.577 | 12733 / 0.490 | 13510 / 0.627 |
| magictour L1 | 34408 / 4.186 | 35055 / 4.041 | 32997 / 3.982 | 33862 / 3.842 | 33824 / 3.855 | 33851 / 3.844 | 34246 / 3.894 |
| magictour L2 | 48166 / 5.708 | 48363 / 5.517 | 45260 / 5.461 | 45614 / 5.271 | 45867 / 5.334 | 45599 / 5.271 | 46693 / 5.398 |
| 1905 L1 / L2 | 98826 / 178670 | 100553 / 180535 | 98049 / 177613 | 99779 / 179476 | 99793 / 179491 | 99795 / 179491 | 99829 / 179525 |
| 1905_11+ L1 / L2 | 123661 / 226811 | 125583 / 228668 | 123648 / 226796 | 125569 / 228654 | 125583 / 228668 | 125583 / 228669 | 125583 / 228669 |
| 1106 L1 / L2 | 177135 / 349825 | 179048 / 351736 | 177122 / 349810 | 179033 / 351726 | 179051 / 351739 | 179052 / 351737 | 179050 / 351738 |
| serg L1 | 18806 / 6.402 | 20498 / 6.398 | 18598 / 6.413 | 20431 / 6.407 | 20496 / 6.398 | 20489 / 6.398 | 20447 / 6.407 |
| serg L2 | 21379 / 7.015 | 23053 / 7.008 | 21133 / 7.029 | 22955 / 7.021 | 23051 / 7.008 | 23046 / 7.008 | 22956 / 7.014 |
| gen L1 | 2202 / 0.214 | 2233 / 0.214 | 2201 / 0.215 | 2248 / 0.214 | 2236 / 0.213 | 2241 / 0.214 | 2236 / 0.211 |
| gen L2 | 2268 / 0.229 | 2298 / 0.228 | 2259 / 0.230 | 2304 / 0.229 | 2299 / 0.227 | 2308 / 0.229 | 2301 / 0.226 |

kaggle is 2564–2567 in every column.

Tuned timing, one invocation (apex / nob / o45 / o40 / m10 / b8):

| dataset | limit 1 | limit 2 |
|---|---|---|
| magictour | 3.906 / 3.788 / 3.787 / 3.795 / 3.839 / 3.883 | 5.617 / 5.396 / 5.423 / 5.399 / 5.491 / 5.601 |
| unbiased | 1.150 / 1.345 / 1.206 / 1.269 / 1.204 / 1.163 | 1.468 / 1.563 / 1.478 / 1.482 / 1.476 / 1.459 |
| 17_clue | 1.128 / 1.119 / 1.108 / 1.108 / 1.127 / 1.121 | 1.254 / 1.207 / 1.203 / 1.211 / 1.251 / 1.236 |

- Further tuned timings (apex / nob / o45, one invocation), all within ±1.5%: serg L1 1.437 / 1.410 / 1.442, L2 1.688 / 1.663 / 1.686; gen 0.163 / 0.165 / 0.166 and 0.172 / 0.169 / 0.172; kaggle ±0.002; 1905_11+, 1106 and 1905 also within 1.5%.
- magictour over 3 invocations, apex / nob / nob_rp at L2: 5.658 / 5.380 / 5.182; 5.475 / 5.242 / 5.273; 5.635 / 5.387 / 5.334. pr14 was 5.384 / 5.214 / 5.401.
- Recommendation: `max_open` 45 (`_o45`) if a single-puzzle gate must be chosen now. It gives magictour −3% (L1) / −3.5% (L2) and 17_clue −1.8% / −4%, at a cost of unbiased +4.9% (L1) / +0.7% (L2); serg and gen are neutral. In-sample threshold.
- Stage 2 alone (`nob`) gets magictour to parity with pr14 at L2 but costs unbiased +17% at L1. Neither gate gives magictour a >4% lead.

## 3. Decision-log entries (ready to paste)

**D-P1. Root band-level template elimination in stage 3 (`apex_<rule>_te<w>[_tu<u>]`): kept as a variant, not the default.**
- What: one fixpoint pass at the root of the triad search, run if the injected root weight is ≥ w (and < u). It removes every band configuration of a digit that lies on no live single-digit template (216 row-permutation triples per digit), then propagates with tdoku's rules.
- Source: research/combinatorics idea 1 (band-level form), root-only use by the round-2 literature scout (research/equivalents/REPORT.md). Our own code, `engine/src/tdoku/template.rs`. Scalar, with AVX2 / BMI2 helpers on x86; it compiles for wasm.
- Nodes at limit 2 on apex's injected state: 1106 54.61 → 38.62 (0.707x), 1905 26.39 → 16.38, 1905_11+ 33.97 → 23.58, magictour 5.708 → 5.571 (te1).
- Time with te150, tuned, floor of 3 invocations, against tdoku_pr14_fs: 1106 −23.2% / −20.2%, 1905 −5.9% / −16.2%, 1905_11+ −10.1% / −14.7% (L1 / L2). Portable: −10% to −26% (one invocation).
- Regressions against apex: magictour +5–8% (te150) and +17–18% (te140); gen +11–12%; 17_clue +3%. `_tu170` brings gen to +5% / 0% and leaves magictour at +4%.
- Cost: 15.5K instructions per call (portable) after the known-skip, SIMD masks and AVX2 band_perms; the plain port cost 24.1K.
- Kept as a variant because of the magictour, gen and 17_clue regressions (rule 3). The gate thresholds 150 / 170 were chosen on the benchmark datasets (in-sample).

**D-P2. Re-propagation of the injected state (`_rp`): kept as a variant, not the default.**
- What: one forced pass of the band and box rules over the injected state (`tdoku::repropagate`).
- Nodes: it reproduces PR #14's node count exactly (`apex_vol_nob_rp` magictour L2 5.0471). With rw120 and stage 2, magictour L2 goes 5.708 → 5.517.
- Cost: +1.9K instructions per stage-3 entry; 1106 nodes are unchanged.
- Time: magictour −1% (within noise); 17_clue and unbiased ±1%; serg +7% (1.551 against 1.442 in `o45_rp` against `o45`).
- Rejected as default.

**D-P3. Runner-up reuse in the negation arm ("stale choice", `stale` 1/2, top-K picks): rejected.**
- Data: 56% of nodes have an assertion arm that fails at once, but the negation arm picks the parent's (band, digit) only 6% of the time.
- Reusing the parent's runner-up: 1106 L2 nodes +1.1% (st1) / +3.6% (st2); instructions −1.9% / −4.0%.
- Time: 1106 L1 21.36 against 20.76, L2 41.94 against 41.62. Slower.
- Top-K with K = 3, 4, 8: more nodes (up to +11%) and more instructions.
- Measured chooser share of time in the tuned build (calling it twice per node): 14% on 1106, 10% on magictour. So chooser skipping is capped low.

**D-P4. Propagation without the box early exit (cachegrind's mispredict hotspot): rejected.**
- Removing the `subset_of` exit of `box_restrict` (ns1) gave 1106 L1 21.30–22.42 against 20.44–20.94, and L2 44.51 against 41.74 (+6.6%). magictour +1–2%.
- Removing the band early exit (ns2) is slower still; removing both (ns3) does not terminate.
- The real predictor handles these branches better than cachegrind's model.

**D-P5. Branch-free chooser selection tail (sorting scout) and inline 32-byte State copy: not adopted, effect unresolved.**
- Nodes identical. Over 3 invocations each sits within ±2% of apex on 1106: branch-free tail L2 floor 40.42 against 40.58; inline copy L1 19.77 against 20.52 in one run, otherwise level.
- Instructions: branch-free tail +1.2%, inline copy −0.3%.

**D-P6. Restart gate for the template step (eliminate only after K nodes, restart from the root): rejected.**
- It wastes K nodes on every hard puzzle. 1905 L1 12.80 (K = 4) / 13.84 (K = 8) against apex 11.80 and te150 11.24. magictour is still slower than apex.

**D-P7. Ideas checked and closed without engine work.**
- "Dead" configurations visible to the chooser (k = 0 on a crossing band): 0 occurrences in 27,842 chooser calls; propagation already removes them.
- Limit-2 "differs from S": vacuous (open siblings already exclude S), as the advisor said.

## 4. Correctness evidence
- `cargo test --release` passes in both builds (x86-64-v3 and native): 2 + 2 + 5 tests. `tests/apex.rs` now also runs `apex_rw120_rp`, `apex_rw120_te1`, `apex_rw120_te150`, `apex_vol_nob_rp_te1` and `apex_cheap_te1`.
- wasm: `engine/build_wasm.sh` builds simd and nosimd; `node test.mjs` reports 268104 checks passed. The rebuilt .wasm files were restored with git checkout, not committed.
- Full differential, every file plus mixed and props, both limits, with a scratch copy of `differential_apex.sh` (solvers `apex` and `apex_rw120_te150`, split over cores 0 and 2 because core 1 was saturated by the other parties):
- tuned and permuted: "88 runs 0 not ok", 7,734,954 puzzles per (flavour, solver);
- portable: "44 runs 0 not ok", 7,734,954 each.
- These ran at commit 2b9c3b2.
- An earlier full four-solver run at 9419553 was stopped by me after 37 runs, 0 not ok (19.9M solves including tdoku_port and tdoku_volume).
- Every timing and node row above has `status: ok`.
- Files: `/tmp/claude-0/s/643369357025/scratchpad/round2/prune_diff_a.jsonl`, `/tmp/claude-0/s/643369357025/scratchpad/round2/prune_diff_b.jsonl`, `/tmp/claude-0/s/643369357025/scratchpad/round2/prune/diff_partial_first.jsonl`.

## 5. Branch, commits, merge notes
Branch `wt-prune`; `git log --oneline fec4258..HEAD`:
- 2b9c3b2 Root template elimination: optional upper root-weight bound (_tu<u>)
- c9aa619 tests: apex variants with re-propagation and root template elimination
- 9419553 Stage 3 experiments: root template elimination (_te<w>) and re-propagation of the injected state (_rp)

Files touched: `engine/src/tdoku/template.rs` (new), `engine/src/tdoku/mod.rs`, `engine/src/tdoku/search.rs`, `engine/src/apex/mod.rs`, `engine/tests/apex.rs`.

Merge notes:
- **Conflict risk in `apex/mod.rs` (owned by the serg engineer):** I added three `Config` fields and the `rp` / `te<w>` / `tu<u>` name parsers. Any other `Config { .. }` literal needs `reprop: false, template_w: 0, template_hi: u32::MAX`.
- **`mod.rs`:** `box_restrict` / `band_eliminate` now forward to `*_impl<.., FORCE>` with `FORCE = false`. Node counts and instructions on the default path are unchanged within 0.1%.
- **`search.rs`:** `solve_boards` now always computes `root_weight`; before, it did so only for the rw policies.
- **To adopt the template step as default:** set `template_w: 150` (and `template_hi: 170` for gen). Both are in-sample thresholds; check them on mixed, props and permuted timings first.
- **Not done:** the faster sudoku-race per-digit kernel (compact.hpp / ternary.hpp; the scout measured 467 against about 1,000 instructions per digit) was skipped for time. It is the obvious next step to remove the magictour and gen regressions.

Scratch: `/tmp/claude-0/s/643369357025/scratchpad/round2/prune/` holds:
- the timing jsonl files (`t_*.jsonl`);
- `gate_cg.txt`, `te_cg.txt`, `te_nodes.txt`;
- the unmerged experiments (stale, ns, bl, ic, dbl, ta) in `experiments.diff` and `search.rs.with_ta`.

---

# Second pass (same engineer, later the same day): `te150` with a clue gate, measured on the merged base 420099c (includes d665172, the jcz stage 2)

**Outcome**
1. Proposed default: keep the current `Config::DEFAULT` and add `template_w: 150, template_clues: 21` (`apex_rw120_te150_tc21`). I did not change DEFAULT. On the hard sets, tuned, it is faster than apex by 3.5–22.8% and faster than pr14_fs by 6.7–20.7%. Magictour is the exception: it is 2.1% ahead of pr14_fs at L1 and 3.2% behind it at L2.
2. Against apex, the clue gate removes most of the cost on the easy sets. Magictour is now +1.5% / +1.1%, which meets the "within 1.5%" target. Remaining costs: gen +3.7% / +2.6%, and props +8.8% / +7.4% (3 invocations). Props is a corpus of puzzles with several solutions; the step runs on 259 such puzzles at the same weights and clue counts as the hard sets, so no cheap gate separates them.
3. Correctness: full differential 88 + 44 runs, 0 not ok. cargo test passes in both builds. wasm build plus test.mjs: 268104 checks passed. The Sudoku Race kernel port (item 2) was not done.

**Merge.** `git merge claude/ecstatic-hawking-jdqwoj` conflicted in `apex/mod.rs`: in DEFAULT and the variant doc comment, I kept both sides' fields.
- Fixed a real bug that the merge exposed: the new jcz path (`run_jcz` falling back to `solve_boards`) entered stage 3 without setting `back.clues`, so `_tc` would have stopped the template step for those puzzles. The clue count is now set once at the start of `Outcome::Stuck`, before every stage-3 entry.
- Commit 420099c.
- Nodes are unchanged by the merge (1106 L2: 54.608 → 38.624).

### Tuned build, 3 invocations, floors in µs per puzzle
Each cell lists the three invocations. te150 (no clue gate) ran only on the sets the gate acts on, as a re-check.

| set, limit | apex | cand | te150 | pr14_fs | sudoku_race | cand/apex | cand/pr14 |
|---|---|---|---|---|---|---:|---:|
| kaggle L1 | .196/.191/.194 | .198/.195/.196 | | | | 1.020 | |
| kaggle L2 | .196/.186/.196 | .197/.190/.195 | | | | 1.023 | |
| unbiased L1 | 1.019/1.022/1.021 | 1.020/1.020/1.017 | | | | 0.998 | |
| unbiased L2 | 1.272/1.262/1.261 | 1.280/1.265/1.221 | | | | 0.968 | |
| 17_clue L1 | 1.058/1.052/1.042 | 1.048/1.054/1.052 | 1.079/1.091/1.091 | | | 1.006 | |
| 17_clue L2 | 1.146/1.148/1.226 | 1.145/1.143/1.138 | 1.160/1.173/1.176 | | | 0.994 | |
| magictour L1 | 3.790/3.807/3.719 | 3.896/3.775/3.859 | 3.871/4.051/3.900 | 3.963/3.988/3.856 | 4.579/4.714/4.493 | 1.015 | 0.979 |
| magictour L2 | 5.508/5.551/5.247 | 5.571/5.527/5.303 | 5.766/5.775/5.629 | 5.366/5.141/5.149 | 7.162/6.810/6.817 | 1.011 | 1.032 |
| 1905 L1 | 11.870/11.787/11.743 | 11.312/10.811/10.976 | | 11.928/11.920/11.752 | 13.104/12.778/12.809 | 0.921 | 0.920 |
| 1905 L2 | 21.304/21.426/21.521 | 17.752/17.554/17.686 | | 21.058/20.892/20.978 | 25.552/25.190/25.399 | 0.824 | 0.840 |
| 1905_11+ L1 | 14.509/14.772/14.708 | 14.107/14.172/14.005 | | 15.205/15.117/15.008 | 16.576/16.480/16.341 | 0.965 | 0.933 |
| 1905_11+ L2 | 27.923/27.535/27.961 | 23.299/22.219/23.274 | | 26.213/26.219/26.558 | 31.985/31.956/30.904 | 0.807 | 0.848 |
| 1106 L1 | 19.963/20.950/20.444 | 17.196/17.131/16.700 | | 22.227/22.120/21.065 | 27.584/21.296/21.217 | 0.837 | 0.793 |
| 1106 L2 | 40.705/40.726/41.766 | 31.755/31.442/31.502 | | 40.677/38.659/38.689 | 45.507/46.142/45.477 | 0.772 | 0.813 |
| serg L1 | 1.063/1.061/1.063 | 1.071/1.066/1.068 | | | | 1.005 | |
| serg L2 | 1.249/1.246/1.252 | 1.248/1.260/1.251 | | | | 1.002 | |
| gen L1 | .156/.157/.155 | .161/.161/.161 | .176/.175/.174 | | | 1.037 | |
| gen L2 | .161/.161/.161 | .166/.165/.165 | .180/.180/.181 | | | 1.026 | |

**The clue gate on this base (te150 / apex):**
- 17_clue: 1.035 / 1.013.
- magictour: 1.041 / 1.073.
- gen: 1.127 / 1.118.

With tc21 these drop to 1.006/0.994, 1.015/1.011 and 1.037/1.026. Hard-set nodes are identical with and without the gate.

**Nodes per puzzle, L2 (apex → cand):**
- 1905: 26.384 → 17.050.
- 1905_11+: 33.968 → 23.720.
- 1106: 54.608 → 38.624.
- magictour: 5.720 → 5.715.

**Mixed and props, tuned.** Mixed ran once. Props ran three times (apex / cand per invocation):
- mixed L1: 5.830 / 5.626 (0.965).
- mixed L2: 10.766 / 9.147 (0.850).
- props L1: 0.774/0.842, 0.790/0.842, 0.812/0.865 → floors 0.774 / 0.842 (**1.088**).
- props L2: 0.866/0.944, 0.865/0.929, 0.885/0.939 → floors 0.865 / 0.929 (**1.074**).

### Portable build, 1 invocation (apex / cand / pr14_fs / race)
| set | L1 | L2 |
|---|---|---|
| kaggle | .237 / .236 | .237 / .237 |
| unbiased | 1.181 / 1.182 | 1.427 / 1.448 |
| 17_clue | 1.312 / 1.334 | 1.403 / 1.414 |
| serg | 1.120 / 1.087 | 1.296 / 1.273 |
| gen | .178 / .181 | .182 / .187 |
| magictour | 4.112 / 4.168 / 4.353 / 4.617 | 6.136 / 6.044 / 5.905 / 7.370 |
| 1905 | 13.381 / 12.205 / 13.844 / 12.784 | 24.055 / 19.434 / 24.424 / 26.464 |
| 1905_11+ | 16.849 / 15.368 / 17.599 / 17.091 | 30.432 / 25.776 / 31.387 / 33.252 |
| 1106 | 23.565 / 18.880 / 25.352 / 22.055 | 46.051 / 35.264 / 46.230 / 46.840 |

### Permuted, tuned, seed 20261205, 1 invocation (apex / cand / pr14_fs)
| set | L1 | L2 |
|---|---|---|
| 17_clue | 1.052 / 1.038 / 2.333 | 1.099 / 1.134 / 2.338 |
| magictour | 3.748 / 3.807 / 3.757 | 5.419 / 5.595 / 5.419 |
| 1905 | 11.586 / 11.092 / 11.701 | 20.619 / 17.759 / 21.203 |
| 1905_11+ | 14.771 / 14.291 / 14.966 | 28.079 / 22.814 / 26.992 |
| 1106 | 20.495 / 17.506 / 21.009 | 41.767 / 32.596 / 41.281 |
| gen | .156 / .161 / .241 | .156 / .168 / .245 |

### Decisions (including failures)
- **Gate for the many-solution case (item 1): clue count ≥ 21. Kept.**
- Trace before the merge (calls / calls that eliminate anything, w ≥ 150, L2): 17_clue 390/153 → 0; magictour 172/33 → 37/13; gen 176/18 → 35/7.
- Hard sets keep all their calls, apart from 1106 losing 2 calls (20 clues, 0 eliminations).
- The gate is fitted to these datasets: 17_clue has exactly 17 clues, and the hard sets have 21–27.
- **Gate on the number of cyclic digits (nc): rejected.** nc ≥ 7 loses 15% of 1905's calls.
- **tc22: rejected.** 1106 L2 nodes go from 38.62 to 40.44.
- **te155: rejected.** 1905 L2 nodes go from 17.05 to 19.75.
- **Magictour sweep (item 3).** Before the merge, magictour could not get within 1.5% of apex at L2 with any gate tried (140/150/155/160, with or without tc). After the merge, tc21 is at +1.5% / +1.1% while keeping 100% of the hard-set node gain.
- **Many-solution cost on props (new, failure).** I made a temporary trace build and discarded it; it is not committed.
- The 259 props puzzles that pass the gate (w ≥ 150, ≥ 21 clues) all have ≥ 2 solutions.
- Their weights are 140–199, the same range as the hard sets. Their clue counts are 21–26 (21: 120, 22: 82, 23: 38), which overlap 1905 and 1106.
- So neither a weight cap (`tu`) nor a clue threshold separates them. The cost is about 2.4 µs per call: 0.06 µs × 10502 puzzles / 259 calls.
- Not solved. If props matters for the default, it needs a cheaper kernel, not a gate.
- **Sudoku Race kernel port (item 2): not done, for time.** Nothing was ported, so no licence files are needed.
- **Bug fix needed for the merge:** the clue count is now set before every stage-3 entry (420099c).
- **Wrong earlier differential (failure).** I stopped the pre-merge differential partway. Its portable half had finished: 44 runs, 0 not ok. The permuted half had a filter bug that skipped the candidate; it is fixed in `diff_te2.sh`.

### Correctness on 420099c
- **Differential, tuned + permuted** (`prune_diff_mc.jsonl`): 88 runs, 0 not ok. apex and cand: 7,734,954 solves each, per flavour.
- **Differential, portable** (`prune_diff_md.jsonl`): 44 runs, 0 not ok.
- **cargo test --release** passes with target-cpu native (2 + 2 + 5) and x86-64-v3 (2 + 2 + 5). A plain `cargo test` without target-cpu runs 0 apex tests because of `cfg(wide_simd)`.
- **wasm:** `build_wasm.sh` then `npm/test.mjs`: "268104 checks passed". I restored the .wasm files afterwards.
- **Not covered:** the scalar template path is still not exercised by any test, because the wasm default does not enable the step.

### Branch
- `wt-prune`, not pushed, tree clean.
- New commits: 485fe10 (`_tc<c>` gate), 285d2d2 (earlier merge), 3e9abe5 (tests: `apex_rw120_te150_tc21`), 420099c (merge of d665172 plus the clue-count fix).
- Files in the scratch dir `/tmp/claude-0/s/643369357025/scratchpad/round2/prune/`:
- Timing: `f_mfin_*.jsonl` and `perm_m_*.jsonl`.
- Summary script: `sum2.py`.
- Campaign script: `final2.sh`.
- Props trace: `props_te.txt`.

# Third pass (same engineer): AVX2 template kernel, scalar-path tests, wasm check; made the default by the coordinator


**Outcome**
1. **New AVX2 per-digit kernel; scalar kernel kept.** The kernel cost per call of the template step (portable) halves or better: props 11.1K → 4.6K instructions, 1106 15.6K → 7.3K. The scalar kernel stays as the reference and the wasm path.
 - Props target (under +4%) is met: +2.4% / +1.5%, tuned, 3 invocations.
 - Gen target (under +2%) is met at L1 (+0.1%) but **not at L2: +2.7%** (per-invocation ratios 1.033 / 1.025 / 1.006).
 - The hard-set gain grew: 1106 −28% / −29%, 1905 −20% / −27% against apex.
2. **Scalar kernel now tested.** A `_ts` variant forces it on the full apex corpora, and a new test compares scalar and vector results on 612,246 digit states (0 differences).
3. **Wasm: enabling the step looks worth it (Node, indicative only).** Hard sets are 15–31% faster; props, magictour and gen are within ±2% apart from noisy outliers. Since the wasm simd128 build of `apex` uses `Config::DEFAULT`, it gets the step automatically when DEFAULT changes; nothing to exclude.

### Item 1: the kernel
I wrote a re-implementation rather than a port: module `avx2` in `engine/src/tdoku/template.rs`, about 150 lines.
- **Factorisation:**
- The 27-bit column-triple words, with 8 lanes. Lane h (6 used) is one row permutation of a band, and its word is the AND of three per-box factors.
- The bands are combined in 8 lanes with fixed variable shifts (`translate<0/1>`). I do not use `skip_clean`.
- **Two differences from Sudoku Race:**
- Each per-box factor is one `vpermd` from an 8-word table per stack (`srlv` + `and` + `permd`), instead of the 48 KB factor tables.
- The kernel outputs only the live row and column permutation sets. The cell-domain rebuild loop is gone, because `template.rs` turns those sets into band-configuration eliminations itself.
- **Licence.** My translate tables follow theirs closely, so I treated it as derived to be safe:
- the header carries both notices (MIT, Copyright (c) 2026 Jaykob Detar; BSD-2-Clause, Tom Dillon and rocketbombs);
- `engine/LICENSE-sudoku-race` holds the MIT and BSD texts copied from the clone.
- **Kernel selection.** `Kernel::{Auto, Scalar, Check}` is a new `Config` / `Search` field, `template_kernel`, with DEFAULT = `Auto`. It is a behaviour-neutral field addition; the DEFAULT values are otherwise unchanged. Tokens: `_ts` forces scalar; `_tk` runs both kernels (and both digit-mask builders) and panics on any difference.
- **Bit-for-bit equality, before any timing.** `_tk` worker runs, tuned and portable, limits 1 and 2, for both `te150_tc21_tk` (the gated root states) and `te1_tk` (every root state):
- sets: 1106, 1905, 1905_11+, magictour, props (10,502), gen (100,000 sample);
- result: 48/48 runs ok — no panic, golden answers matched.

**Callgrind, portable, L2.** Inclusive cost of `template::eliminate`, which includes the band propagation it triggers:

| | calls | before | after (AVX2) | `_ts` (scalar, the wasm path) |
|---|---:|---:|---:|---:|
| props | 518 | 5.746M (11.1K/call) | 2.373M (4.6K/call) | 7.453M (14.4K/call) |
| 1106 | 742 | 11.553M (15.6K/call) | 5.419M (7.3K/call) | not measured |

The props timing regression was larger than its instruction share (2.15% of instructions vs +7–9% time). That points to mispredicts in the branchy 216-triple loop, which the branch-free kernel removes.

**Timing, apex vs `apex_rw120_te150_tc21`.** Same invocation each time, µs per puzzle. Ratio = floor/floor.

| set, limit | apex (tuned ×3) | cand (tuned ×3) | tuned ratio | portable apex / cand | portable ratio |
|---|---|---|---:|---|---:|
| props L1 | .767/.805/.802 | .785/.822/.824 | **1.024** | .935 / .972 | 1.039 |
| props L2 | .845/.881/.887 | .857/.897/.901 | **1.015** | 1.050 / 1.069 | 1.018 |
| gen L1 | .149/.156/.156 | .149/.158/.158 | **1.001** | .178 / .185 | 1.043 |
| gen L2 | .153/.160/.161 | .158/.164/.162 | **1.027** | .182 / .184 | 1.012 |
| magictour L1 | 3.596/3.824/3.801 | 3.701/3.840/3.793 | 1.029 (per run 1.029/1.004/0.998) | 4.316 / 4.190 | 0.971 |
| magictour L2 | 5.468/5.502/5.504 | 5.362/5.497/5.519 | 0.981 | 6.032 / 6.046 | 1.002 |
| 17_clue L1 | 1.030/1.056/1.047 | 1.037/1.069/1.062 | 1.007 | 1.351 / 1.334 | 0.987 |
| 17_clue L2 | 1.133/1.151/1.147 | 1.136/1.149/1.123 | 0.992 | 1.432 / 1.432 | 1.000 |
| 1106 L1 | 20.341/20.942/20.900 | 14.727/15.175/15.132 | 0.724 | 23.343 / 17.030 | 0.730 |
| 1106 L2 | 40.555/41.670/41.292 | 28.945/30.411/30.203 | 0.714 | 48.025 / 33.732 | 0.702 |
| 1905 L1 | 11.386/11.849/11.749 | 9.126/9.338/9.209 | 0.801 | 13.265 / 10.620 | 0.801 |
| 1905 L2 | 21.138/21.273/21.082 | 15.395/15.860/15.499 | 0.730 | 23.579 / 17.820 | 0.756 |

For comparison, box 2 had cand/apex at props 1.088 / 1.074, gen 1.037 / 1.026, 1106 0.837 / 0.772 and 1905 0.921 / 0.824. Nodes are unchanged.

### Item 2: tests (`engine/tests/apex.rs`)
- The existing golden-answer test now also runs `apex_rw120_te150_tc21_ts` and `apex_rw120_te1_ts` over props, mixed and their transformed copies, at both limits.
- New test `template_kernels_agree` runs `apex_rw120_te1_tk` and `apex_rw120_nob_te1_tk` over the same corpora. It requires at least 300 compared digit results; it compares 612,246, with 0 differences.
- Public hooks for the test: `tdoku::TemplateKernel` and `tdoku::template_kernel_checks()`.

### Item 3: WebAssembly
- **Method.** I built a scratch cdylib (`/tmp/claude-0/s/643369357025/scratchpad/round2/prune/wasmx/`) that copies `engine/wasm` with the engine list set to `apex` and the candidate, and compiled it with simd128. Timing script: `wasmx/time.mjs`, on `solve_batch`, Node pinned to core 1, 1 warm-up pass then 5 interleaved passes, floor taken. No .wasm files were committed.
- **Results, cand/apex.** 2 runs; 20,000 puzzles for gen and 1905_11+:

| set | L1 | L2 |
|---|---|---|
| 1106 | 0.686, 0.761 | 0.727, 0.785 |
| 1905_11+ | 0.845, 0.848 | 0.757, 0.762 |
| magictour | 1.009, 1.001 | 1.108, 1.004 |
| props | 1.016, 0.949 | 1.015, 1.017 |
| gen | 1.006, 0.666 | 1.502, 1.010 |

- **Noise.** The 0.666 and 1.502 gen outliers come from the apex side and the cand side respectively. Treat these numbers as indicative only.
- **Recommendation:** enable the step for wasm.

### Decisions (including failures)
- Chose a re-implementation over a port, but kept the notices and licence file because the translate structure is close to theirs.
- Removed the old AVX2 `band_perms` shuffle: the scalar triple loop is now pure scalar on every target, which is exactly the wasm path that `_ts` exercises. As a result, `_ts` on x86 costs 14.4K per call against 11.1K for the old mixed kernel; that is irrelevant to the default.
- Gen L2 at +2.7% does not meet the under-2% target. Its per-invocation ratios are 1.033, 1.025, 1.006, so it is borderline.
- Not done: re-tuning the gate (te / tc) for the cheaper kernel, and no pr14_fs / sudoku_race columns, which were not requested this box.

### Correctness on d8913c0
- **Differential** (`/tmp/claude-0/s/643369357025/scratchpad/round2/prune_diff_kc.jsonl`, `prune_diff_kd.jsonl`):
- tuned + permuted: 88 runs, 0 not ok;
- portable: 44 runs, 0 not ok;
- 7,734,954 solves per (flavour, solver).
- **cargo test --release:** native 2 + 3 + 5 ok; x86-64-v3 2 + 3 + 5 ok.
- **Wasm:** `build_wasm.sh` then `npm/test.mjs` gives "268104 checks passed" (simd=true engines include apex). I restored the .wasm files afterwards.

### Branch
`wt-prune`, not pushed, tree clean. Fast-forwarded to 2bf3816, then:
- dfe6f00: AVX2 kernel, `_ts` / `_tk`, tests;
- d8913c0: notices and `engine/LICENSE-sudoku-race`.

Files in the scratch dir `/tmp/claude-0/s/643369357025/scratchpad/round2/prune/`:
- Timing results: `f_kfin_*.jsonl`.
- `_tk` equality log: `tk_eq.txt`.
- Callgrind helper: `cgk.sh`.
- Wasm scratch crate and Node timing script: `wasmx/`.

## Coordinator's check after making the step the default (`Config::DEFAULT`: `template_w: 150, template_clues: 21`)

Tests: `cargo test --release` passes with `-C target-cpu=x86-64-v3` and `-C target-cpu=native`.
Spot check, one invocation per row, fastest pass in µs per puzzle, 20,000-puzzle samples,
protocol of `bench/README.md`, 4-vCPU KVM guest (Xeon family 6 model 173), other jobs
running on the other cores. `old` = `apex_rw120_fr_m6_te0` (engine before round 2),
`no template` = `apex_rw120_te0`. All rows validated against the golden solutions.

| build | dataset | limit | apex (new default) | no template | old | sudoku_race | tdoku_pr14_fs |
|---|---|---:|---:|---:|---:|---:|---:|
| tuned | forum_hardest_1106 | 1 | 15.136 | 20.884 | 20.881 | 21.831 | 22.097 |
| tuned | forum_hardest_1106 | 2 | 30.379 | 41.015 | 41.695 | 47.218 | 39.574 |
| tuned | forum_hardest_1905 | 1 | 9.443 | 11.815 | 11.661 | 12.811 | 11.996 |
| tuned | forum_hardest_1905 | 2 | 15.929 | 21.409 | 21.397 | 25.400 | 21.018 |
| tuned | forum_hardest_1905_11+ | 1 | 12.513 | 14.579 | 14.554 | 16.532 | 15.034 |
| tuned | forum_hardest_1905_11+ | 2 | 21.224 | 27.695 | 28.356 | 31.506 | 27.171 |
| tuned | magictour_top1465 | 1 | 3.828 | 3.800 | 3.860 | 4.704 | 3.997 |
| tuned | magictour_top1465 | 2 | 5.513 | 5.414 | 5.610 | 7.164 | 5.380 |
| tuned | gen_puzzles | 1 | 0.157 | 0.157 | 0.162 | 0.129 | 0.248 |
| tuned | gen_puzzles | 2 | 0.159 | 0.162 | 0.165 | 0.133 | 0.248 |
| portable | forum_hardest_1106 | 1 | 17.297 | 23.864 | 23.933 | 22.660 | 25.236 |
| portable | forum_hardest_1106 | 2 | 34.392 | 47.598 | 46.612 | 50.134 | 46.150 |
| portable | gen_puzzles | 1 | 0.183 | 0.181 | 0.197 | 0.141 | 0.276 |
| portable | gen_puzzles | 2 | 0.193 | 0.187 | 0.205 | 0.143 | 0.290 |

Single invocations: differences under 4% are ties (magictour and gen_puzzles against "no
template" are inside that band). The sudoku_race limit-2 figures are count-only.
