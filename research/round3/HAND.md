# Round 3, track "hand": the seams between the stages (branch `wt-r3-hand`, worktree /home/user/wt-r3-hand, base a598666)

## 1. Outcome
- **Default engine change.** The cell-major front end now writes stage 2's band words straight from the cell masks: no `Boards`, no `from_boards`, no zeroing. Parse and output are cheaper, the clue count is computed once, and the rare paths (`_ns`, `_cmh`, `_cmu`, the round-based stage 2, the round-2 hand-over) moved out of the inlined `solve` (`#[cold] #[inline(never)]`).
- **Effect.**
- Instructions (portable, callgrind): kaggle −6.5%, gen −5.0%, serg −3.9%; node counts identical.
- Time against `_oh` (the round-2 parse, output and hand-over, kept as a variant), same invocations:
  - tuned: kaggle L1 −5.3%, kaggle L2 −7.5%, gen L1 −5.2%, serg L1 −2.0%, serg L2 −2.0%
  - portable: kaggle −4.3% to −4.7%, serg −2.4% / −3.3%, gen −2.6% / −1.7%
- **kaggle L2 against sudoku_race is no longer level:** tuned 0.1154 vs 0.1201 (−3.9%), portable 0.1458 vs 0.1480 (−1.5%).
- **Still not won or not verified.**
- Tuned unbiased L1 is unclear. That dataset takes the rounds path, so only code layout changed (instructions −0.2%). Over 6 alternating base/final pairs, the apex/sudoku_race ratio went from 0.922 to 0.945 (+2.5%); the two series gave +5.4% and −0.4%.
- Not timed in either build: magictour, 1905, 1905_11+ and 1106. Their instructions are within ±0.02% and their nodes are identical, but rule 4's full nine-dataset timing check is not complete.
- gen L2 tuned is a tie against `_oh` (−2.3%).

## 2. Measurements

**Instructions per puzzle** (portable, callgrind, `BenchSolver::solve` inclusive; base = a598666 binary, final = 6e2729c). Node counts are identical in every row.

| set | L | base | final | Δ |
|---|---|--:|--:|--:|
| kaggle | 1 / 2 | 1,763 / 1,763 | 1,649 / 1,649 | −6.5% |
| serg | 1 | 11,151 | 10,720 | −3.9% |
| serg | 2 | 12,727 | 12,307 (at 8090fa6) | −3.3% |
| gen | 1 | 1,385 | 1,316 | −5.0% |
| gen | 2 | 1,435 | 1,368 (at 8090fa6) | −4.7% |
| unbiased | 1 / 2 | 8,933 / 10,790 | 8,917 / 10,774 | −0.2% |
| 17_clue | 1 | 9,622 | 9,620 | 0 |
| magictour | 2 | 45,513 | 45,521 (at 8090fa6) | +0.02% |
| 1905 | 1 | 75,854 | 75,867 (at 8090fa6) | +0.02% |
| 1106 | 2 | 251,235 | 251,246 (at 8090fa6) | 0 |

Steps on serg L1 / kaggle L2 / gen L1:
- v1 (stuck state returned inside the enum): 11,070 / 1,746 / 1,399. A libc memcpy of the 576-byte enum added 248 / 65 per puzzle.
- v2 (state passed by reference): 10,797 / 1,689 / 1,347.
- v3 (rare paths out of line): 10,731 / 1,649 / 1,319.

**Time** (floor µs per invocation; all invocations listed).
- `final` = the shipped default code path. For tuned kaggle and gen that path was timed as `apex_rw120_c2` in a pre-flip binary; it is the same inlined AVX2-kernel path.
- `_oh` runs out of line in these binaries, so it is a slightly pessimistic "before".
- `base` = the a598666 binary in a separate invocation (weaker evidence).
- `_c5` = the AVX-512 kernels, now rejected.

| set | L | build | final | `_oh` | `_c5` | sudoku_race (same run) | base (separate) |
|---|---|---|---|---|---|---|---|
| kaggle | 1 | tuned | .1217/.1157/.1206 | .1278/.1222/.1280 | .1321/.1282/.1306 | .1371/.1329/.1397 | apex .1239, SR .1350 |
| kaggle | 2 | tuned | .1177/.1154/.1217 | .1247/.1250/.1261 | .1249/.1261/.1309 | .1261/.1201/.1268 | apex .1301, SR .1239 |
| gen | 1 | tuned | .1111/.1074/.1116 | .1159/.1133/.1160 | .1152/.1108/.1133 | .1294/.1262/.1285 | apex .1170, SR .1298 |
| gen | 2 | tuned | .1165/.1163/.1160 | .1209/.1187/.1213 | .1204/.1160/.1202 | .1300/.1291/.1326 | apex .1225, SR .1309 |
| serg | 1 | tuned | 1.0451/1.0442/1.0517 | 1.0727/1.0701/1.0655 | – | 1.1364/1.1332/1.1302 | apex 1.0783, SR 1.1358 |
| serg | 2 | tuned | 1.2310/1.2294/1.2254 | 1.2543/1.2590/1.2537 | – | 2.1136/2.6034/2.1190 | apex 1.2287, SR 2.1255 |
| kaggle | 1 | portable* | .1476/.1454/.1481 | .1560/.1525/.1571 | – | .1646/.1593/.1703 | apex .1454, SR .1566 |
| kaggle | 2 | portable* | .1484/.1458/.1504 | .1532/.1524/.1552 | – | .1510/.1480/.1518 | apex .1467, SR .1405 |
| serg | 1 | portable* | 1.0623/1.1025/1.0855 | 1.0889/1.1149/1.1101 | – | 1.1809/1.1303/1.1891 | apex 1.1200, SR 1.1635 |
| serg | 2 | portable* | 1.2422/1.2925/1.2818 | 1.2848/1.3037/1.3003 | – | 2.1779/2.2446/2.2594 | apex 1.2977, SR 2.2140 |
| gen | 1 | portable* | .1291/.1356/.1350 | .1325/.1393/.1392 | – | .1376/.1401/.1411 | apex .1376, SR .1413 |
| gen | 2 | portable* | .1361/.1408/.1406 | .1384/.1456/.1447 | – | .1387/.1455/.1459 | apex .1458, SR .1460 |

\* Portable binary at 8090fa6. Its cell-major code is identical to the final commit, which adds only the rounds-path `from_boards_open`.

Rounds-path sets, base vs final as separate binaries, apex then sudoku_race in each cell:

| set | build | L | base | final | other |
|---|---|---|---|---|---|
| unbiased | tuned | 1 | .9455/.9040/.9299/.9455/.9275/.9512; SR 1.0209/1.0345/.9994/1.0144/.9946/1.0125 | .9368/.9556/.9581/.9489/.9502/.9499; SR .9752/.9774/1.0201/1.0167/1.0295/1.0128 | exp (round-2 rounds-path shape): .9262/.9333/.9413 |
| unbiased | tuned | 2 | 1.1711/1.1931/1.1993/1.1942/1.1448/1.1930 | 1.1786/1.1365/1.2021/1.1813/1.1840/1.1839 | – |
| unbiased | portable* | 1 / 2 | 1.0109 / 1.2633 | 1.0257 / 1.2656 | 1 invocation |
| 17_clue | portable* | 1 / 2 | 1.1046 / 1.1894 | 1.0913 / 1.1498 | 1 invocation |
| 17_clue | tuned (8090fa6) | 1 / 2 | .9057 / 1.0149 | .9307 / 1.0002 | 1 invocation |

Timing not run: magictour, 1905, 1905_11+, 1106 (any build); 17_clue beyond one invocation.

## 3. Decision-log entries (ready to paste)

**R3-hand-1. Direct cell-major → band-word hand-over, cheaper cell-major parse and output, clue count passed through: kept (default).**
- What changed:
- `cells::jcz_words` builds stage 2's `poss[9*band+digit]` and `unsolved` from the cell masks. `band_bytes` (2 packus, 2 permq, 2 pshufb, or) puts a band's 27 cells into bytes in cell order; then one movemask per digit, and the undecided flag rides in bit 7 of the high byte.
- This replaces `to_boards` + `decided_words` + `from_boards`, 480 instructions per serg puzzle.
- Parse: the byte is clamped to 0..9 and both bytes of each 16-bit lane come from two lookups, 10 operations per row instead of 17.
- Output: one 32-byte store per band instead of per-row stores.
- Stage 2's solution is written by `format_band_words`, without `Boards`.
- The switch's clue count goes to stage 3's template gate instead of being counted again.
- Effect: portable instructions kaggle −6.5%, serg −3.9%, gen −5.0%; node counts identical. Time against `_oh` in the same runs:
- tuned: kaggle −5.3% / −7.5%, gen −5.2% / −2.3%, serg −2.0% / −2.0%
- portable: kaggle −4.7% / −4.3%, serg −2.4% / −3.3%, gen −2.6% / −1.7%
- kaggle L2 against sudoku_race goes from level to −3.9% (tuned) and −1.5% (portable).
- No path change, so no held-out check was needed. The round-2 code stays reachable as `_oh`.

**R3-hand-2. AVX-512 BW/VL/VBMI kernels for the cell-major parse, `band_bytes` and plane extraction: rejected, variant `_c5`.**
- The kernels: `vpermb` plus a masked `vpsllvw` for the parse, `vpermi2b` for `band_bytes`, `vptestmb` for the planes.
- Tuned kaggle over 3 invocations, `_c5` vs AVX2 kernels: L1 .1282 vs .1157 (+10.8% at the floor); L2 .1249 vs .1154. gen L1 .1108 vs .1074.
- Fewer instructions, slower. Same lesson as D36/D32: on this CPU, instruction counts do not predict time for AVX-512 code.

**R3-hand-3. Returning the stuck cell state (2 × 9 × 256 bits) inside the result enum: rejected.**
- It compiled to a libc memcpy call per puzzle: serg +248 and kaggle +65 instructions per puzzle.
- The state is now passed by reference (`front_core(..., &mut cells, &mut fixed)`).

**R3-hand-4. Rare paths out of line instead of `Config` as a const generic: kept.**
- `#[cold] #[inline(never)]` on `solve_rounds_rare` (`_ns`, `_cmh`), `solve_cells_rare` (`_cmu`, `_oh`, `_c5`), `stage2_rounds` (`_fr`), `cells::stuck_legacy` and `cells::stage3_words`.
- Portable instructions vs v2: kaggle −40, serg −66, gen −28.
- Not timed on its own: the default-path timing above includes it.
- The "gates 245–262 per puzzle" of PROFILE.md are mostly the AVX2 `slices` parse, whose instructions carry no line info. By addr2line attribution, 166 of them per unbiased L1 puzzle are `mod.rs:?`, mostly `slices`. They are not gate code.

**R3-hand-5. Rounds-path stuck hand-over takes the undecided cells from the front end's `ones`: kept.**
- `jcz::State::from_boards_open` does a transposition only, with no c1/c2 count.
- unbiased L1 / L2 −34 instructions vs the commit before (8,951 → 8,917; 10,808 → 10,774); 17_clue −8.
- Not timed on its own.

**R3-hand-6. Exp: round-2 shape of the rounds path in `solve` (cell-major changes kept): not adopted.**
- Motivation: one series on tuned unbiased L1 showed final +5.4% against base in apex/sudoku_race ratio.
- A second series rotating exp/final/base gave ratios 0.925 / 0.931 / 0.935, and floors .9262 / .9489 / .9275.
- Pooled over 6 pairs, final vs base is +2.5%, under the 4% tie threshold.
- The patch is in scratch: /tmp/claude-0/s/643369357025/scratchpad/round3/hand/exp_rounds_path_shape.patch. The coordinator's matrix should decide.

**R3-hand-7. Refutation shortcut for gen's invalid puzzles with 30+ clues (work-list item 6): not attempted.**
- Of gen's 437,134 puzzles with 30+ clues, 89.6% are refuted in the first sweep (48.5% have duplicate clues) and 0.1% get stuck.
- So nothing is left to cut short except the up-front duplicate test, which costs kaggle 6.9% (D36).
- gen's cell-major path costs about 545 instructions per puzzle that takes it.

## 4. Correctness
- `cargo test --release` passes with `-C target-cpu=x86-64-v3` and with `-C target-cpu=native`: 2 + 4 + 5 tests in each.
- New checks:
- `jcz_words` (both kernels) against `to_boards` + `decided_words` on every stuck puzzle of the corpora;
- the round-2 parse and output against the golden solutions;
- `apex_rw120_oh`, `apex_rw120_c5` and `apex_cm_oh` added to `every_hand_over_path_agrees_with_golden`.
- Wasm: `engine/build_wasm.sh`, then `node test.mjs`: "268104 checks passed". The rebuilt `.wasm` was restored, not committed.
- Full differential on the 6e2729c binaries: **154 runs 0 not ok**.
- Because core 1 was shared with another track's differential, tuned datasets 0–3 came from the stock script on core 1. The remaining tuned datasets, portable and permuted ran from a scratch copy of the script that differs only in `--cpu` (0 or 2) and the flavour/dataset selection.
- Totals: 7,734,954 puzzles per (flavour, solver).
- Merged rows: /tmp/claude-0/s/643369357025/scratchpad/round3/hand/diff_merged.jsonl

## 5. Branch, commits and merge notes
- Branch: `wt-r3-hand`. Commits since a598666:
- 6e2729c apex: AVX-512 kernels of the cell-major parse/hand-over only as variant _c5
- 91350a6 apex: rounds-path stuck hand-over takes the undecided cells from the front end's ones
- 8090fa6 apex: direct cell-major -> band-word hand-over, cheaper cell-major parse/output, clue count passed through, rare paths out of line
- Files touched:
- `engine/src/apex/cells.rs`
- `engine/src/apex/mod.rs`
- `engine/src/apex/jcz.rs` (entry side only: `from_words`, `from_boards_open`)
- `engine/src/apex/front.rs` (output code only: `format` split into `format_slices` + `format_band_words`)
- `engine/tests/apex.rs` (not owned by any track; additions only)
- No `tdoku/` files touched.
- Conflict risks:
- `ApexWith::solve` in mod.rs was restructured into `rounds_tail`, `stage2_rounds`, `solve_rounds_rare` and `solve_cells_rare`. Another track's edits to `solve` will conflict.
- `Config` gained `old_hand` and `wide_cells`; any `Config { .. }` literal without `..DEFAULT` must add them.
- New variant tokens: `_oh`, `_c5`.
- `cells::Front` and `cells::front`/`front_with` keep their old signatures.
- No new thresholds or gates. Every path and node count is unchanged.
- Not done: timing of the hard sets in both builds, and more invocations of tuned unbiased/17_clue (see R3-hand-6). The time box was exceeded by about 45 minutes, mostly waiting on the lock.
