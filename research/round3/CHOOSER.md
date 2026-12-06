# Round 3, track "chooser": the branch-volume chooser (branch wt-r3-chooser, base a598666)

## 1. Outcome
- **Default engine: unchanged.** `Config::DEFAULT.chooser = 0` still runs the round-2 kernel. The new kernel is the named variant `apex_rw120_cv1`. Its choices are identical: same `branch_nodes` and `candidates_tried` on all 9 datasets × both limits × both builds, and a per-call check found no difference anywhere.
- **Effect.** With AVX2 flags it runs 11.4% to 11.9% fewer chooser instructions per puzzle, which is 2.8% to 3.8% fewer instructions overall. In the AVX-512 build the chooser binary shrinks from 1147 to 1050 instructions, and stack accesses drop from 192 to 137. Time is a **tie**: over 3 to 4 invocations the new/old ratios run from 0.946 to 1.060 with no consistent sign. Rule 4 therefore keeps it out of the default.
- **Not won.** I could not get the chooser to give a time gain above noise without changing its choices. Incremental caching (option a) is rejected on measured box-reuse numbers (see R3-chooser-3).

## 2. Measurements
**Instructions per puzzle, portable, callgrind on the shipped field binary.** Nodes are identical in every row.

| dataset (n) | L | old (`apex` before) total / chooser | new (`_cv1`) total / chooser | chooser Δ | total Δ | nodes |
|---|---|---|---|---|---|---|
| 1106 (375) | 1 | 127,781 / 35,906 | 123,060 / 31,768 | −11.5% | −3.7% | 19.088 |
| 1106 | 2 | 252,917 / 72,500 | 243,429 / 64,160 | −11.5% | −3.8% | 38.624 |
| 1905 (1000) | 1 | 74,780 / 18,414 | 72,337 / 16,283 | −11.6% | −3.3% | 9.773 |
| 1905 | 2 | 124,364 / 31,380 | 120,232 / 27,760 | −11.5% | −3.3% | 16.674 |
| magictour (1465) | 1 | 32,306 / 6,817 | 31,380 / 6,020 | −11.7% | −2.9% | 4.2137 |
| magictour | 2 | 45,360 / 9,531 | 44,081 / 8,422 | −11.6% | −2.8% | 5.7154 |
| gen (20k) | 1 | 1,445 / 315 | 1,403 / 278 | −11.7% | −2.9% | 0.2266 |
| gen | 2 | 1,492 / 331 | 1,448 / 292 | −11.8% | −2.9% | 0.2428 |

On 1106 L1 the chooser costs 1,795 instructions per call before and 1,581 after, over 15,066 calls. In the tuned build the AVX-512 code cannot be counted dynamically: statically the chooser has 1147 → 1050 instructions and 192 → 137 stack accesses.

**Time.** Floor µs per invocation, all invocations listed, same binary, one dataset per lock. NEW is the round-3 kernel and OLD the round-2 kernel. Invocations 1–2 had NEW as `apex` and OLD as `apex_rw120_cv0`; invocation 3 has NEW as `apex_rw120_cv1` and OLD as `apex`. `ratio` is new/old per invocation; PR14 is `tdoku_pr14_fs`, SR is `sudoku_race`.

| build | dataset | L | NEW | OLD | ratio | PR14 | SR |
|---|---|---|---|---|---|---|---|
| tuned | 1106 | 1 | 14.332/15.124/15.092/14.503 | 14.671/15.128/15.126/14.498 | 0.977/1.000/0.998/1.000 | 21.01/21.97/22.15/21.61 | 20.69/21.84/21.80/21.45 |
| tuned | 1106 | 2 | 28.570/30.185/30.258/28.976 | 28.611/30.097/29.817/28.810 | 0.999/1.003/1.015/1.006 | 40.48/40.69/40.74/39.47 | 47.40/47.34/47.48/45.59 |
| tuned | 1905 | 1 | 9.119/9.129/8.944/8.866 | 9.175/9.095/9.258/9.057 | 0.994/1.004/0.966/0.979 | 11.62/11.92/12.03/11.78 | 12.42/12.90/12.97/12.95 |
| tuned | 1905 | 2 | 14.721/15.471/15.623/15.412 | 15.261/15.493/15.688/15.366 | 0.965/0.999/0.996/1.003 | 20.79/21.34/20.38/20.53 | 25.54/25.32/25.67/25.45 |
| tuned | magictour | 1 | 3.782/3.677/3.684 | 3.768/3.587/3.769 | 1.004/1.025/0.977 | 3.959/3.840/4.032 | 4.716/4.531/4.630 |
| tuned | magictour | 2 | 5.480/5.381/5.460 | 5.484/5.294/5.333 | 0.999/1.017/1.024 | 5.357/5.280/5.337 | 7.165/7.150/7.203 |
| tuned | gen | 1 | 0.117/0.116/0.117 | 0.117/0.115/0.117 | 1.002/1.017/0.999 | 0.250/0.239/0.244 | 0.130/0.128/0.128 |
| tuned | gen | 2 | 0.122/0.117/0.122 | 0.118/0.120/0.122 | 1.041/0.971/1.000 | 0.249/0.251/0.250 | 0.126/0.132/0.129 |
| portable | 1106 | 1 | 17.074/17.091/16.799/16.408 | 17.220/16.439/17.301/16.465 | 0.991/1.040/0.971/0.997 | 25.93/25.30/26.09/24.83 | 22.53/21.49/22.56/21.63 |
| portable | 1106 | 2 | 32.609/33.322/34.295/33.679 | 34.480/33.056/34.540/32.981 | 0.946/1.008/0.993/1.021 | 47.61/47.64/47.62/45.15 | 48.96/47.24/49.17/48.07 |
| portable | 1905 | 1 | 10.278/10.315/10.786/10.382 | 10.368/10.268/10.578/10.168 | 0.991/1.005/1.020/1.021 | 13.41/13.71/13.80 | 12.78/13.10/17.07 |
| portable | 1905 | 2 | 18.183/17.143/17.984 | 17.657/17.201/16.958 | 1.030/0.997/1.060 | 24.49/24.56/24.39 | 26.01/26.49/26.44 |
| portable | magictour | 1 | 4.042/4.043/4.253 | 4.043/4.065/4.261 | 1.000/0.994/0.998 | 4.393/4.494/4.590 | 4.609/4.651/4.875 |
| portable | magictour | 2 | 5.840/5.964/6.152 | 5.731/6.046/6.156 | 1.019/0.986/0.999 | 5.919/5.931/6.195 | 7.173/7.377/7.552 |
| portable | gen | 1 | 0.134/0.132/0.139 | 0.135/0.134/0.137 | 0.987/0.986/1.012 | 0.267/0.281/0.279 | 0.135/0.140/0.140 |
| portable | gen | 2 | 0.138/0.144/0.144 | 0.141/0.147/0.145 | 0.978/0.983/0.994 | 0.275/0.288/0.286 | 0.138/0.145/0.145 |

Every timing row has `status: "ok"`. Raw files are under `/tmp/claude-0/s/643369357025/scratchpad/round3/chooser/t1`, `/tmp/claude-0/s/643369357025/scratchpad/round3/chooser/t2` and `/tmp/claude-0/s/643369357025/scratchpad/round3/chooser/t3`.

## 3. Decision-log entries
**R3-chooser-1. Round-3 volume chooser kernel (`_cv1`): kept as a variant, not the default.**
- What, same arithmetic and same choices as before:
- Each packed half accumulates the + / − sums peer by peer, using a const-generic `peer::<P>` step. A plain `for p` loop was not unrolled: it indexed arrays at run time and cost 2,229 instructions per call instead of 1,787.
- On x86 each box needs 2 transposes instead of 3. The second set goes in the high nibble: `rs = [R0 + R1<<4 | R2]`, `cs = [C0 + C1<<4 | C2]`, and `i1 = i01 >> 4`. Bits 3 and 7 stay clear, so the nibbles index COMPAT through pshufb without a mask.
- AVX2 builds without GFNI use a SWAR 8x8 bit transpose (Hacker's Delight `transpose8`) for both configurations and boxes.
- Popcounts of bytes below 64 skip one mask.
- The band term R>>1 stays in vector registers (`sad` + `pshufb`).
- Wasm keeps the round-2 box transposes, because swizzle zeroes indices ≥ 16.
- Measured: chooser instructions −11.4% to −11.9% (portable), total −2.8% to −3.8%. Tuned: 1147 → 1050 static instructions, 192 → 137 stack accesses. Time: a tie in both builds; ratios run from 0.946 to 1.060 with no consistent sign over 3 to 4 invocations on 1106, 1905, magictour and gen.
- Kept as a variant because rule 4 requires a measured time gain. The chooser is about 14% of time (D28), so an 8–12% chooser cut is about 1–2% of total, below this machine's noise.
- To make it the default, set `chooser: 1` in `Config::DEFAULT`. No other change is needed and node counts are identical.

**R3-chooser-2. Spill reduction alone (peer-by-peer accumulation, first step of R3-chooser-1).** Chooser 1,787 → 1,642 instructions per call (portable, 1106 L1). Dynamic stack instructions 421 → 318 per call. Folded into R3-chooser-1.

**R3-chooser-3. Incremental chooser, caching per-box transposes from the parent (option a): rejected on measurement, not built.**
- Measurement (temporary instrumentation, reverted): boxes unchanged between the parent's chooser call and the child's, out of 9 (1106 L2, assert arm / negation arm):
- 1106: 3.80 / 5.13, about 51% weighted
- 1905: 3.38 / 4.73, about 46%
- magictour: 2.50 / 3.70, about 35%
- gen: 4.82 / 6.92
- Estimate:
- Portable: the box transposes now cost about 360 instructions per call. Skipping half of them saves about 180, minus about 50 for comparing, caching and per-depth stores, so about 120 per call: about 7.5% of the chooser and about 2.6% of total instructions, roughly 1.3% of time.
- Tuned: GFNI transposes cost about 45 per call, so the cache overhead exceeds the saving.
- It would also need a per-depth cache in `Search` and a box-dirty hook in `State`, which belongs to the inject track.

**R3-chooser-4. Early exit (b) and skipping forced choices (d): not pursued.**
- Early exit: the key is a 64-byte SIMD max, so there is no per-candidate loop to stop early.
- Skipping forced choices: the chooser's own `valid` test already returns early when no band is open. Cases with exactly one open band/digit are rare on the hard sets (not measured).

**R3-chooser-5. AVX-512 specifics (e).** The tuned build already uses GFNI and VPOPCNTB (Sapphire Rapids). The remaining work is in the q/lse arithmetic, which shrinks only with the spill fix. I tried no VBMI (vpermb) rewrite of the COMPAT lookups: it would save about 10 to 20 operations per call against roughly 1,050.

## 4. Correctness evidence
- **Tests:** `cargo test --release` passes with `-C target-cpu=x86-64-v3` (2 + 4 + 5 passed) and with `-C target-cpu=native` (2 + 4 + 5 passed). `tests/apex.rs` now also runs `apex_vol_cvk`, `apex_vol_nosf_cvk` and `apex_rw120_cv1`. The `_cvk` variants run both kernels at every node and panic on any difference.
- **Per-call equivalence:** `apex_rw120_cvk` ran on all 9 datasets × L1/L2 × both builds with no panic and all rows ok.
- **Node counts:** `apex` (portable) and `apex_rw120_cv1` (tuned) are identical to the base on all 18 dataset/limit rows. The default's node counts also match the base.
- **Differential** at 5fc1257, `OUT=/tmp/claude-0/s/643369357025/scratchpad/round3/chooser_diff.jsonl`: **"154 runs 0 not ok"**, 7,734,954 puzzles each for tuned apex / tdoku_port / tdoku_volume, portable (the same three) and permuted apex. `tdoku_volume` now runs the round-3 kernel (SF = false), so the differential covers the new kernel on every puzzle in both builds.
- **Wasm:** `engine/build_wasm.sh`, then `node test.mjs`: "268104 checks passed". I restored the rebuilt `.wasm` files with git checkout and did not commit them.

## 5. Branch and merge notes
- **Branch** `wt-r3-chooser`:
- `98de2ab` Volume chooser: same choices with 11-12% fewer instructions (portable)
- `5fc1257` Chooser: keep the round-2 kernel as apex's default, round-3 kernel as _cv1
- **Files in my track:** `engine/src/tdoku/volume.rs` (new `choose` and helpers; the old kernel is kept as `choose_v0`), and the `choose_volume*` functions plus their call site in `engine/src/tdoku/search.rs`.
- **Files outside my track, minimal edits:**
- `search.rs`: one new `Search` field `pub chooser: u8`, initialised to 0 in `Search::new`. The default call site has one extra predictable compare: `self.smaller_first && self.chooser == 0`.
- `apex/mod.rs`: a `Config.chooser` field (`DEFAULT` = 0), `back.chooser = cfg.chooser` in `with_config`, the tokens `cv1` / `cvk`, and a doc line.
- `wide_x86.rs` / `wide_wasm.rs`: added methods `pop8_small`, `transpose8x8` (x86), `lane_sum_half`, `shr16_4`, `idx_lo`.
- `tests/apex.rs`: 3 names added.
- **Conflict risk:** the inject track's edits to `Search::new` / `count_solutions` in `search.rs`, and any change to the `Config` struct literal in `apex/mod.rs`.
- **Gates and thresholds:** no new gates, no thresholds, and no change to which path a puzzle takes, so no held-out check is needed.
