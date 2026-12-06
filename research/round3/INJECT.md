# Round 3, track "inject": entering and running stage 3 (branch wt-r3-inject, HEAD 573e24e, base a598666)

### 1. Outcome
- **What changed in the default engine:** two changes, and both build exactly the same search tree (node counts identical on every set).
- An AVX2 version of stage-3 injection. It writes the same state as the old code, bit for bit, and costs about 490 instructions per stage-3 entry instead of about 1,700.
- State copies are now 15 inline 256-bit moves instead of a libc `memcpy` call. This covers the copy in `branch` and the copy at the first solution in `found`.
- **Measured effect:** instructions per puzzle (portable build) fall by 2.9% on magictour (L1 and L2), 1.3% on 1106 L2 and 1.7% / 2.3% on 1905 L2 / L1. Time falls by 0–3% on magictour and the hard sets. Taken one change at a time, the per-invocation signs are mostly consistent but not all; taken together the effect is near the noise level. No dataset regresses beyond noise.
- **Not won:**
- The magictour L2 weak cell stays level: tuned floor 5.258 µs for apex against 5.104 for tdoku_pr14_fs; portable 5.931 against 5.937.
- Open question 3 is answered only in part. Our triad search runs about 5% slower per instruction than PR #14's. That is shown on the same search tree; the cause was not found.
- Item 4 (handing over the work of a stage-2 abort) was not done.

### 2. Tables
**Instructions per puzzle** (callgrind, portable build, same binary). "old" is the variant `apex_rw120_ir_lc`, which uses the old inject and the memcpy copy (it carries about 30 instructions of extra flag tests per puzzle). Nodes are identical in every pair.

| set | L | old | new (apex) | change | nodes |
|---|---|--:|--:|--:|--:|
| magictour | 1 | 32,130 | 30,901 | −3.8% | 4.2137 |
| magictour | 2 | 45,140 | 43,811 | −2.9% | 5.7154 |
| 1106 | 1 | 127,128 | 124,887 | −1.8% | 19.088 |
| 1106 | 2 | 251,676 | 248,382 | −1.3% | 38.624 |
| 1905 (n=2000) | 1 | 73,794 | 72,063 | −2.3% | 9.7705 |
| 1905 (n=2000) | 2 | 124,296 | 122,179 | −1.7% | 16.811 |
| unbiased (n=10k) | 2 | 11,027 | 10,970 | −0.5% | 1.4795 |
| gen | 2 | 1,486 | 1,461 | −1.7% | 0.2428 |

Split of the magictour L2 saving:
- Inject alone: 45,169 (`_ir`) → 44,115.
- Inline copy alone: 44,086 (`_lc`, which carries about 30 instructions of flag overhead) → 43,811. That is −275 on magictour L2; on 1106 L2 it is 250,466 → 248,382 (−2,084).

**Timing, inject** (field binary at a7abe4c; floors in µs, each invocation listed; apex / old inject `apex_rw120_ir` / tdoku_pr14_fs):

| set | L | build | apex | old inject | pr14_fs |
|---|---|---|---|---|---|
| magictour | 1 | tuned | 3.675/3.654/3.644 | 3.761/3.656/3.684 | 3.984/3.835/3.907 |
| magictour | 2 | tuned | 5.401/5.258/5.324 | 5.310/5.469/5.331 | 5.284/5.104/5.137 |
| magictour | 1 | portable | 4.194/4.224/4.005 | 4.291/4.265/4.052 | 4.638/4.633/4.526 |
| magictour | 2 | portable | 5.975/6.157/6.125 | 6.178/6.207/6.105 | 5.939/6.970/6.052 |
| 1905 | 1 | tuned | 9.098/8.970/9.025 | 9.147/9.138/8.738 | 12.155/11.575/11.892 |
| 1905 | 2 | tuned | 15.405/14.780/15.499 | 15.852/15.463/15.428 | 20.315/20.993/20.679 |
| 1905 | 2 | portable | 16.664/17.573/17.641 | 16.735/17.644/17.525 | 24.331/24.646/25.050 |
| 1106 | 1 | tuned | 14.275/14.955/14.659 | 14.749/14.961/14.394 | 22.177/22.162/21.588 |
| 1106 | 2 | tuned | 30.110/28.733/28.742 | 30.174/28.835/30.262 | 40.254/38.833/40.416 |
| 1106 | 2 | portable | 34.275/33.899/33.705 | 34.311/34.509/33.792 | 47.579/48.187/47.633 |

**Timing, inline copy vs memcpy, magictour** (apex / `apex_rw120_lc`, 3 invocations):

| L | build | apex | memcpy (`_lc`) | per invocation |
|---|---|---|---|---|
| 2 | tuned | 5.398/5.375/5.262 | 5.440/5.412/5.431 | 3 of 3 faster, −0.8% to −3.1% |
| 2 | portable | 6.070/6.058/5.931 | 6.116/6.089/5.970 | 3 of 3 faster, about −0.6% |
| 1 | tuned / portable | | | ±1% |

**Regression sweep** (HEAD, one invocation per set, apex vs old = `apex_rw120_ir_lc`; L1 / L2, µs):

| set | portable | tuned |
|---|---|---|
| unbiased | 1.039 vs 1.052 / 1.269 vs 1.285 | 0.941 vs 0.946 / 1.182 vs 1.188 |
| 17_clue | 1.061 vs 1.090 / 1.170 vs 1.203 | 0.900 vs 0.931 / 1.014 vs 1.025 |
| magictour | 4.219 vs 4.288 / 6.112 vs 6.215 | 3.732 vs 3.817 / 5.422 vs 5.559 |
| 1905 | 10.046 vs 10.237 / 17.341 vs 17.300 | 9.333 vs 9.202 / 15.492 vs 16.003 |
| 1905_11+ | 13.149 vs 13.612 / 23.268 vs 23.973 | 11.898 vs 12.195 / 21.049 vs 21.336 |
| 1106 | 16.987 vs 16.777 / 33.799 vs 34.395 | 15.121 vs 15.288 / 30.265 vs 30.545 |
| serg | 1.125 vs 1.129 / 1.314 vs 1.322 | 1.073 vs 1.071 / 1.257 vs 1.253 |
| gen | 0.133 vs 0.135 / 0.143 vs 0.145 | 0.116 vs 0.117 / 0.114 vs 0.116 |

Kaggle never reaches stage 3, so none of the changed code runs there. Its first invocation showed portable L2 at 0.154 vs 0.148 (+4%). Two re-runs, with sudoku_race included:
- portable L2: 0.151 vs 0.151 and 0.148 vs 0.147 (sudoku_race 0.147, 0.145)
- tuned L2: 0.126 vs 0.129 and 0.123 vs 0.125 (sudoku_race 0.127, 0.122)
- tuned L1: 0.129 vs 0.128 and 0.126 vs 0.123

The signs are mixed, so I read it as code-layout noise.

**Question 3 (why magictour L2 is level with PR #14).** The tree-identical comparison is `search_vol` against `tdoku_pr14_fs`: our triad search from clues, with the same node count as PR #14 (5.0471 on magictour L2, 54.5547 on 1106 L2).

Instructions and simulated branches:

| set | ours | PR #14 | change |
|---|--:|--:|--:|
| magictour L2 instructions | 44,037 | 46,787 | −5.9% |
| 1106 L2 instructions | 344,985 | 362,899 | −4.9% |
| magictour L2 cachegrind mispredicts per puzzle | 233.7 | 230.7 | about equal |

Time ratios, search_vol ÷ pr14_fs:

| set | build | ratios |
|---|---|---|
| magictour L2 | tuned | 1.009/1.011/1.006 and 1.071/1.019/1.015 |
| magictour L2 | portable | 0.979/0.997/0.969 |
| 1106 L2 | tuned | 1.024/1.020/0.990 and 1.030/1.041/1.016 |
| 1106 L2 | portable | 0.989/0.991/0.991 |

So our search runs about 5–9% slower per instruction in the tuned build and about 4–6% slower in the portable build. The stall therefore sits in the triad search (propagation plus chooser), not in the front end or stage 2.

Stage 2 on magictour L2: `apex_rw120_nob` uses 43,151 instructions against 44,114 for apex.

| build | `_nob` | apex | `_nob` change |
|---|---|---|---|
| portable | 5.985/5.685/5.796 | 6.070/6.058/5.931 | −4.1% (floor) |
| tuned | 5.264/5.233/5.231 | 5.398/5.375/5.262 | −0.6% |

Stage 2 is a small net loss on magictour, but changing its gate would be threshold tuning, which the rules exclude.

### 3. Decision-log entries
**R3-inject-1. AVX2 stage-3 injection (`tdoku/inject.rs`, `avx2::inject`): kept, default on x86-64 AVX2.**
- How it works:
- Per band and digit, the band word is broadcast and byte-selected to 32 byte lanes, then tested bit by bit. Digits 0–7 accumulate as bits of a byte; digit 8 goes into a second vector.
- `unpack` turns these into 16-bit cell masks. Two or three `pshufb` per box place them into tdoku's 4x4 box matrix.
- Band configurations come from the AND over the three peers of the mini-row and mini-column unions, one `pshufb` per peer. This is the same rule the old per-digit occupancy tables applied.
- Correctness: the state is identical bit for bit, checked by the unit test `inject_matches_ref` on 20,000 random boards, and node counts are unchanged.
- Cost: about 1,700 → about 490 instructions per stage-3 entry. Magictour −1,054 per puzzle (L2), 1106 L2 about −1,200.
- Time: −0.3% to −3% on magictour and the hard sets; the sign is mostly consistent over 3 invocations but not on every cell.
- The portable code is kept as `inject_ref`; wasm and scalar builds still use it. Token `_ir` selects it.

**R3-inject-2. Inline state copy `State::dup`: kept.**
- How it works: 15 × 256-bit moves replace the libc `memcpy` that `*state` lowers to (480-byte struct), in `branch` and in `found`.
- The loads must be volatile. With plain loads LLVM turned the sequence back into the `memcpy` call and merged the two A/B paths; I checked this by disassembly.
- Instructions: magictour L2 −275 per puzzle, 1106 L2 −2,084 (−0.8%).
- Time, magictour L2: 3 of 3 invocations faster in both builds. Tuned 5.262–5.398 vs 5.412–5.440 µs (−0.8% to −3.1% per invocation); portable about −0.6%.
- Token `_lc` gives the old copy. This settles D30 as a small gain.

**R3-inject-3. Band-eliminate "no pending eliminations" test inlined at call sites, plus `box_restrict` forced inline (38e9966): rejected, reverted in 573e24e.**
- Instructions: magictour L2 43,811 → 42,885 (−2.1%); 1106 L2 248,382 → 244,396 (−1.6%).
- Time, A/B with tdoku_pr14_fs in the same invocation, binaries alternated, 3 rounds:

| set | build | ratio (apex ÷ pr14_fs), before | after |
|---|---|---|---|
| 1106 L2 | portable | 0.714/0.714/0.719 | 0.735/0.723/0.731 |
| 1106 L2 | tuned | 0.702/0.722/0.717 | 0.757/0.758/0.737 |
| magictour | both | | mixed |

So 1106 runs 1.5–4% slower with fewer instructions.

**R3-inject-4. PR #14's call shape (`BandEliminate` 105 instructions calling a separate `BoxRestrict` of 153): rejected.**
- Built by not inlining `box_restrict`, which gives the same shape as PR #14's compiled code.
- Instructions: magictour L2 +2.8% (45,051); 1106 L2 +3.9% (258,140).
- Time, ratio vs pr14_fs: 1106 L2 portable 0.749/0.724/0.733 against 0.714/0.726/0.713 for the current shape; tuned and magictour mixed.
- Copying PR #14's structure does not recover the per-instruction gap.

**R3-inject-5. Peer box candidates by `vpermd` instead of the stack-indexed row select in `band_eliminate`: rejected.**
- Magictour L2 instructions rose from 43,811 to 49,171 (+12%).
- Cause: the changed function shape let LLVM turn the tail call into a loop and hoist 15 constant loads and 6 register saves above the early exit. Not timed.

**R3-inject-6. Question 3 (magictour L2 level with PR #14 although we run 3.5% fewer instructions): partly answered.**
- On the identical tree (`search_vol` vs `tdoku_pr14_fs`) our triad search runs 4.9–5.9% fewer instructions and the same or up to 5% more time (numbers above). It is slower per instruction, more so in the tuned build.
- Front end and stage 2 are not the cause.
- Not explained by simulated mispredicts (233.7 vs 230.7 per puzzle) or by the call structure (R3-inject-3 and -4).
- Observed differences that I did not time separately:
- Rust emits `vzeroupper` before each recursive call; clang passes the vector in a register and does not.
- `peer_triads` goes through the stack with a dynamic index, a store-forwarding round trip; PR #14 does the same.
- The chooser (track "chooser") was not isolated.
- Needs PMU cycle counts or LBR to settle.

**R3-inject-7. Item 4, handing a stage-2 (jcz) abort's work to stage 3: not done.**
- The jcz root state at abort is a valid reduction only if `count == 0`. At limit 2 a first branch that found a solution also removes that candidate in place.
- The jcz fixpoint is not proven to be the front end's fixpoint, so `inject` would need `repropagate` (1.9K instructions, D27). That costs more than the roughly 800 per puzzle the abort wastes.
- It would also change stage-3 paths, which needs held-out checks, and it edits `apex/jcz.rs` (track "hand").

### 4. Correctness
- `cargo test --release` passes with `-C target-cpu=x86-64-v3` and with `-C target-cpu=native`: lib 3 tests (including the new `inject_matches_ref`), plus suites of 4 and 5, all ok.
- Differential on HEAD 573e24e, both builds plus permuted, output in `/tmp/claude-0/s/643369357025/scratchpad/round3/inject_diff.jsonl`: "154 runs 0 not ok", 7,734,954 puzzles per (flavour, solver).
- Wasm: `engine/build_wasm.sh` and `node test.mjs` report "268104 checks passed". The rebuilt `.wasm` files were not committed (restored to HEAD).
- Every timing row has status ok.

### 5. Branch, commits, merge notes
Branch wt-r3-inject, not pushed. `git log --oneline a598666..HEAD`:
- 573e24e tdoku: revert the band_eliminate split / box_restrict inlining of 38e9966 (...); State::dup kept
- 38e9966 tdoku: State::dup (...); band_eliminate split (reverted by 573e24e)
- a7abe4c tdoku inject: AVX2 injection (...); old path as token _ir

Net diff against a598666, by file:
- `engine/src/tdoku/inject.rs` (+257): AVX2 module, `inject_ref`, test.
- `engine/src/tdoku/mod.rs` (+26): `State::dup` only.
- `engine/src/tdoku/search.rs`: `inject_ref` and `lcopy` fields, read from the variant name tokens `_ir` / `_lc` in `Search::new`. It adds one predictable branch per node and per first solution.
- `engine/src/apex/mod.rs` (+1, owned by track "hand"): one line in `variant()` that accepts the tokens `"ir" | "lc"`. Conflict risk only if "hand" rewrites the token match.

Other merge notes:
- Nothing changed in `choose_volume*` (track "chooser") or in `template.rs` / wasm SIMD (track "kernel").
- No new thresholds or gates. No path changes, so no held-out checks are needed.
- Scratch, all under `/tmp/claude-0/s/643369357025/scratchpad/round3/inject/`:
- timing summaries: `t_inj.txt`, `t_q3.txt`, `ab_bc.txt`, `ab_bd.txt`
- raw rows: `t_all/` and `t_kag/`
- callgrind outputs: `cg/`
- scripts: `cg.sh`, `cgb.sh`, `ab.sh`, `absum.py`
- Extra target directories in the worktree that can be deleted: `target/fieldb-*`, `target/fieldc-*`, `target/fieldd-*`.
