# Round 2, track "avx2": front end on AVX2-only builds (engineer hand-back, 2026-12-05)

Numbering note: the D20 to D26 below are the engineer's draft numbers; `DECISIONS.md` is the record.
 (branch `wt-avx2`, worktree /home/user/wt-avx2)

All timings were taken with AVX2 flags (`-C target-cpu=x86-64-v3`) on the AVX-512 Xeon. No AVX2-only CPU was available. Every change is also backed by callgrind instruction counts.

## 1. Outcome
- **What changed in the default engine** (all in `front.rs`, plus a 1-line call change and the default register type in `apex/mod.rs`):
- (a) At the root, the clues are applied to every register first. A cell left with no candidate ends the puzzle before any band logic runs (`run_root`).
- (b) "Exactly one of three" now takes 4 operations instead of 5: `(a^b^c) & !(a&b)`.
- (c) A new packed front-end layout, `Y2P`. Digit 8 moves into the unused pad words, so the candidate cube fits in 4 YMM registers instead of 5. `Y2P` is now the default on every x86-64 build, tuned included.
- The deductions are unchanged: node counts are identical to the old `Y2` layout (unbiased L2 1.4065 guesses/puzzle with both; magictour L2 5.7078 with both).
- **Measured effect on top of the new main baseline (d665172, new stage 2):**
- Portable, floor of 3 invocations: kaggle 0.236→0.173 µs, unbiased 1.223→1.015 / 1.466→1.250, 17_clue 1.353→1.042 / 1.436→1.137, gen 0.179→0.115 / 0.185→0.122.
- Instructions per puzzle (portable): kaggle −11.8%, unbiased −7.3% / −6.1%, 17_clue −10.9% / −10.2%, gen −29.7% / −28.9%.
- Tuned build: also faster, 7–29% on the easy sets.
- **What is still not won:**
- Hard sets (1905, 1905_11+, 1106 at limit 2; magictour L2) are still within ±4% of tdoku_pr14_fs in both builds. They are bound by the search, which the front end does not touch (prune's files).
- On the AVX2 build, `sudoku_race` is still 6–12% faster on kaggle (L2 0.174 vs 0.144 floor).
- Tuned serg L2 floor is 3.8% slower than base (1.226 vs 1.181, inside the 4% tie band, but the sign held in all 3 invocations).

## 2. Tables

### Final run
µs floor (best of passes) per invocation, 20,000-puzzle samples (whole file for magictour, 1106, serg), limits 1/2, all rows status ok.

How to read the columns:
- **base** = `apex` built from main tip d665172 (target/base-*).
- **new** = `apex` at 5131060 (my commits merged onto d665172; target/field-*).
- base and new are in alternating invocations; each invocation also has the rivals ("@b" = rival times from the base invocations, "@n" = from the new ones).
- 3 invocations per binary, per dataset, per build.
- Rival abbreviations: race = sudoku_race, hydro = hydrosudoku, fast = fastdoku, pr14 = tdoku_pr14_fs.

**Portable (x86-64-v3)**

| dataset, L | base | new | best rival (same invocations) | new / best rival |
|---|---|---|---|---|
| kaggle 1 | .244/.251/.236 | .175/.181/.173 | race .163/.166/.158 | 1.07–1.09 (behind race) |
| kaggle 2 | .240/1.051/.248 | .182/.182/.174 | race .152/.151/.144 | 1.20 (behind race) |
| unbiased 1 | 1.223/1.225/1.224 | 1.023/1.055/1.015 | race 1.149/1.155/1.157 | 0.89 |
| unbiased 2 | 1.466/1.475/1.469 | 1.262/1.250/1.266 | hydro@n 1.664/1.721/1.731 | 0.75 |
| 17_clue 1 | 1.353/1.365/1.358 | 1.045/1.049/1.042 | race 1.155/1.572/1.162 | 0.90 |
| 17_clue 2 | 1.448/1.445/1.436 | 1.137/1.143/1.137 | race 1.383/1.383/1.377 | 0.82 |
| gen 1 | .188/.179/.183 | .120/.115/.118 | race .138/.133/.140 | 0.86 |
| gen 2 | .190/.190/.185 | .124/.122/.127 | race .143/.143/.145 | 0.85 |
| magictour 1 | 4.323/4.328/4.346 | 4.218/4.210/4.242 | pr14 4.626/4.567/4.656 | 0.92 |
| magictour 2 | 6.213/6.219/6.116 | 6.141/6.013/6.098 | pr14 6.262/5.993/5.960 | 1.01 (tie) |
| 1905 1 | 13.821/12.948/13.474 | 13.160/13.271/13.327 | pr14 13.414/13.737/14.097 | 0.98 (tie) |
| 1905 2 | 24.206/24.013/24.348 | 23.696/24.600/24.796 | pr14 24.012/24.654/24.794 | 0.99 (tie) |
| 1905_11+ 1 | 16.345/15.848/16.635 | 16.273/16.639/16.182 | pr14 17.668/17.821/17.354 | 0.93 |
| 1905_11+ 2 | 30.779/31.302/30.791 | 31.599/31.494/31.294 | pr14 31.640/31.765/31.275 | 1.00 (tie) |
| 1106 1 | 23.793/22.459/23.750 | 23.544/23.782/23.759 | pr14 25.972/25.746/25.379 | 0.93 |
| 1106 2 | 47.438/45.106/46.166 | 46.484/47.391/47.315 | pr14 46.973/47.756/46.661 | 1.00 (tie) |
| serg 1 | 1.086/1.137/1.148 | 1.029/1.052/1.076 | race 1.181/1.126/1.189 | 0.91 |
| serg 2 | 1.341/1.292/1.343 | 1.264/1.260/1.270 | hydro@n 1.485/1.492/1.488 | 0.85 |

**Tuned (native)**

| dataset, L | base | new | best rival |
|---|---|---|---|
| kaggle 1 / 2 | .194/.187/.199 ; .191/.195/.185 | .163/.161/.161 ; .160/.161/.158 | race .138/.136/.137 ; .123/.126/.131 |
| unbiased 1 / 2 | 1.015/.959/1.020 ; 1.250/1.260/1.260 | .925/.924/.927 ; 1.175/1.158/1.156 | race 1.020/.990/1.018 ; hydro 1.659/1.695/1.674 |
| 17_clue 1 / 2 | 1.030/1.000/1.052 ; 1.140/1.144/1.141 | .917/.896/.889 ; 1.007/1.001/.995 | race .978/.959/.962 ; race 1.145/1.173/1.162 |
| gen 1 / 2 | .157/.157/.156 ; .158/.162/.162 | .115/.114/.108 ; .120/.120/.113 | race .136/.129/.122 ; .132/.129/.127 |
| magictour 1 / 2 | 3.813/3.800/3.598 ; 5.458/5.268/5.367 | 3.652/3.643/3.662 ; 5.300/5.265/5.304 | pr14 3.956/3.855/3.999 ; 5.283/5.163/5.319 |
| 1905 1 / 2 | 11.732/11.845/11.674 ; 21.392/21.557/20.575 | 11.580/11.558/11.689 ; 20.991/21.306/21.265 | pr14 11.952/12.092/12.076 ; 20.919/20.546/21.269 |
| 1905_11+ 1 / 2 | 14.729/14.269/14.596 ; 27.712/27.478/27.087 | 14.546/14.271/14.048 ; 27.525/26.402/26.817 | pr14 15.283/14.782/14.754 ; 26.873/26.504/26.699 |
| 1106 1 / 2 | 20.517/19.907/20.962 ; 41.870/39.566/40.857 | 19.754/19.715/20.223 ; 40.364/41.319/40.801 | pr14 21.913/22.394/21.792 ; 39.956/41.062/39.992 |
| serg 1 / 2 | 1.054/1.011/1.040 ; 1.215/1.181/1.192 | 1.037/.986/1.037 ; 1.231/1.226/1.233 | race 1.128/1.071/1.127 ; hydro 1.502/1.489/1.490 |

### Remaining gap to sudoku_race (portable, same invocations as new apex)
- **kaggle:** we are behind. L1 0.173 vs 0.158 (+9%), L2 0.174 vs 0.144 (+21%). Front end only; 1,900 instructions/puzzle. Closing it needs a different (cell-major or scalar) front end, which another engineer is building.
- **unbiased:** apex ahead. L1 1.015 vs 1.149 (−12%). At L2 race 1.886 and hydro 1.664 vs apex 1.250 (−25% vs hydro).
- **17_clue:** apex ahead. L1 1.042 vs 1.155 (−10%), L2 1.137 vs 1.377 (−17%).
- **gen:** apex ahead. L1 0.115 vs 0.133 (−14%), L2 0.122 vs 0.143 (−15%).

### Earlier runs (before the merge, base = fec4258), same protocol
Portable, new (Y2P + root test) vs base, floors:

| dataset | limit 1 | limit 2 |
|---|---|---|
| kaggle | 0.246→0.179 | 0.248→0.172 |
| unbiased | 1.490→1.137 | 1.876→1.360 |
| 17_clue | 1.497→1.098 | 1.641→1.221 |
| gen | 0.195→0.128 | 0.195→0.133 |
| magictour | 4.410→4.184 | 6.338→5.945 |
| serg | 1.652→1.555 | 1.942→1.834 |

Hard sets: ties.

Tuned, `apex_rw120_p4` vs the `Y2` apex, same binary, 3 invocations: kaggle L2 0.182→0.164, unbiased 1.071→0.915 / 1.370→1.136, 17_clue L2 1.176→1.030, gen L2 0.130→0.121, magictour L2 5.527→5.258. This is what made `Y2P` the default in both builds.

### Instruction counts per puzzle
Portable, callgrind, 2-pass minus 1-pass, n=20,000 (375 for hard sets/serg; 5,000 for mixed/props), limit 1/2.

**Before the merge**

| dataset | fec4258 | + one3 only | + one3 + root test | + Y2P |
|---|---|---|---|---|
| kaggle | 2,228 | 2,114 | 2,185 | 1,894 |
| unbiased L2 | 14,569 | 14,004 | 14,152 | 12,432 |
| 17_clue L2 | 12,985 | – | 12,556 | 10,951 |
| gen L2 | 1,878 | 1,815 | 1,381 | 1,313 |

- magictour L2 47,604→45,875.
- 1106 L2 347,122→346,909.
- serg L2 17,043→16,635.
- mixed L2 91,006→90,002.
- props L2 10,508→9,648.

**After the merge (d665172 → 5131060)**

| dataset | limit 1 | limit 2 |
|---|---|---|
| kaggle | 2,155→1,901 | same |
| unbiased | 9,755→9,039 | 11,697→10,981 |
| 17_clue | 10,526→9,384 | 11,210→10,068 |
| gen | 1,701→1,196 | 1,748→1,243 |

## 3. Decision-log entries

**D20. AVX2 diagnosis.**
- Portable `apex` was 86–91% front-end rounds on unbiased and 17_clue.
- Per register and round: 142 instructions portable vs 106 tuned.
- The closure (`sel_sup`, 6 tests) costs 29 vs 17.
- Singles plus bookkeeping cost 44 vs 32.
- Columns cost 35 vs 28; apply costs 34 vs 29.
- Dynamic count on unbiased: stack ymm loads and stores were 5.4% of front-end instructions, reg-reg moves 2.6%. Spills were not the main cost; operation count was.
- Every candidate formulation of the closure without ternary logic counted 29–50 operations (2×2-minor and singles-rule forms). None was adopted.

**D21. 4-operation "exactly one of three": kept.**
- `(a^b^c) & !(a&b)` is equal to the old `(a^b^c) & !(a&b&c)`.
- Portable instructions alone: kaggle 2,228→2,114 (−5.1%), unbiased L2 14,569→14,004 (−3.9%), gen 1,878→1,815.

**D22. Root empty-cell test (`run_root`): kept.**
- The clues are applied to all registers before round 1's band logic. A cell left with no candidate means Contradiction.
- It fires on 78% of gen puzzles (python classifier, 20,000 stride sample). 95% of gen puzzles already contradicted in round 1.
- gen instructions 1,815→1,381 (−24%). It costs +70 on kaggle and +148 on unbiased L2 against one3-only.
- Hoisting the branch out of the register loop was worse (kaggle 2,199, unbiased 14,200) and was rejected.
- There is no threshold, so no in-sample tuning.

**D23. Duplicate-clue early exit (scout and advisor proposal): not done, by measurement.**
- After D22, only 1,837 of 20,000 gen puzzles (9.2%) have a duplicate clue and no emptied cell.
- Estimated saving about 74 instructions/puzzle on gen, against about 125 on every puzzle (advisor's estimate of the test's cost).
- gen is already 14–15% ahead of every rival in portable.

**D24. Packed 4-register front end (`Y2P`): kept, default on every x86-64 build.**
- Digit 8's three band words go into word 3 of digit lanes 0–2 (registers 0 and 1).
- Rounds stay word-wise except for three corrections:
- the other-two-bands union for registers 0 and 1 (`rr_pair`: 7 extra operations per use, 3 uses per round);
- per-band broadcasts (`bcast_r`: one vpermd);
- the digit folds (`digit8`).
- Same deductions and the same node counts as `Y2`. `Boards` is unchanged: `store` and `load` convert.
- Portable instructions: −13% on kaggle/17_clue, −12% on unbiased.
- Time (fec4258 base): portable unbiased L1 −24%, 17_clue −27%, kaggle −30%. Tuned (Y2P vs Y2, same binary): −10% to −17% on the easy sets.
- Hard sets unchanged.
- Risk: tuned serg L2 floor 1.226 vs 1.181 (+3.8%, 3 of 3 invocations), inside the tie band.
- The old layout stays as `apex_<rule>_y2`; `_p4` forces Y2P.

**D25. SKIP_STABLE on AVX2: rejected again.**
- Instructions: unbiased L2 14,152→13,865, but 17_clue 12,556→12,596 and kaggle 2,185→2,373.
- Simulated mispredictions on unbiased L2: 24→87 per puzzle.

**D26. Dropping the `fin` array from the hot loop: no effect.**
- Instruction counts were identical (the compiler already did it). Reverted.

**Not done:**
- A wasm packed layout. W1 could go from 9 to 8 registers, but digit 8 would span 3 registers and need a triple correction.
- volume.rs without GFNI: prune's file. The chooser is 30% of 1106 instructions; the AVX2 transpose is 5 operations per element.

## 4. Correctness
- `cargo test --release`: all ok in both builds (x86-64-v3 and native), on 2803e46, 2b91920, 9ea72d1 and after the merge (5131060).
- Full differential on the final merged code (5131060), `OUT=/tmp/claude-0/s/643369357025/scratchpad/round2/avx2_diff.jsonl`: **"154 runs 0 not ok"**. 7,734,954 puzzles each for tuned/portable apex, tdoku_port, tdoku_volume and permuted apex.
- The pre-merge differential on 9ea72d1 gave "155 runs 0 not ok".
- wasm: `build_wasm.sh` plus `node test.mjs` gave "268104 checks passed". The rebuilt .wasm files were not committed.

## 5. Branch, commits, merge notes
- Branch `wt-avx2`. Commits since fec4258 (mine; the rest come from the merged branch):
- 2803e46 apex front end: root empty-cell test before round-1 band logic; 4-op exactly-one-of-three
- 2b91920 apex front end: packed 4-register layout (Y2P) for AVX2 builds without AVX-512VL
- 9ea72d1 apex: packed front end (Y2P) as the default on every x86-64 build
- 5131060 Merge branch 'claude/ecstatic-hawking-jdqwoj' into wt-avx2. One conflict in the variant doc comment of `apex/mod.rs`, resolved by keeping both.
- Files touched: `engine/src/apex/front.rs` (most of the change) and `engine/src/apex/mod.rs`:
- the DefaultReg / DEFAULT_NR alias is now `front::Y2P`, 4 on x86-64;
- `node.run()` becomes `node.run_root()` at the root;
- a new variant suffix `_p4`.
- **Merge notes:**
- The `Boards` layout is unchanged.
- `Reg` gained hook methods with defaults: `PACKED`, `pos`, `bcast_r`, `rr_pair`, `digit8`. `xo::and` was added.
- Code that builds `Node<R,NR>` by hand must use `store` / `load` or `R::pos`, not `d / R::N`.
- No new gates or thresholds.
- The cell-major front end another engineer is building should be measured against `apex` with Y2P, not Y2.
- Scratch files (callgrind outputs, timing jsonl in `run1/`, `run2/` and the top level for the final run): /tmp/claude-0/s/643369357025/scratchpad/round2/avx2/
