# Advisor review, phase 1: critique of the option lists (2026-12-05)

Independent review of the three engineering tracks of round 2 (serg, avx2, prune) before
effort was spent. All numbers are callgrind instruction counts on the portable binary
(`-C target-cpu=x86-64-v3`), untimed. "Instr/puzzle" is the inclusive cost of the solver's
`solve` divided by 2n (the worker runs a qualification pass plus one pass).

## Measurements

| dataset, limit | apex | hydrosudoku | fastdoku | other |
|---|---:|---:|---:|---|
| serg L1 | 14,374 | 12,071 | 12,284 | |
| serg L2 | 16,893 | 13,410 | 13,777 | tdoku_port 15,649 |
| gen L1 | 1,792 | 1,788 | 1,708 | |
| unbiased L2 | 14,666 | 13,154 | | |
| magictour L2 | 47,467 | | | tdoku_pr14_fs 46,787 |

- serg, apex by stage: stage 1 about 2,212; stage 2 (`ApexWith::search`) 1,896 (L1);
  stage 3 (`Search::solve_boards` incl. inject) 11,167 (L1) / 13,431 (L2); `choose_volume`
  975 (L2).
- serg: hydrosudoku and fastdoku never leave their scalar JCZ-style engine
  (`subband::run_into` / `jcz::run`; `full_update` alone 10,300).
- gen, apex: stage 3 594, stage 2 344, rest front end; the 2.8% stuck puzzles carry about
  52% of apex's instructions.
- unbiased, apex: stage 2 7,454 (51%), front end about 5,843 (40%), stage 3 1,369.
- 17_clue L2: apex 13,016 (front end about 8,850, stage 2 3,121, stage 3 1,045).
- 1106 L2: apex 347,101; `choose_volume` self 29.5%; `box_restrict` about 59%; libc memcpy
  of the 480-byte State 1.5%; `count_solutions` self 3.3%.
- magictour L2: nodes apex 5.71, tdoku_pr14_fs 5.05; `apex_rw120_nob` (no stage 2) 44,560
  instr (-6.1% vs apex, -4.8% vs pr14) with 5.46 nodes; L1 33,802 vs 32,383 (-4.2%).

## serg

Reachability: tuned (-11.2% L1, -12.6% L2 needed) reachable if a scalar incremental stage 2
lands. Portable L2 (-26.5%) only with the "second solution without search" shortcut.
Portable L1 (-23.4%) borderline: the port gets about parity with hydrosudoku (est. 11,500 vs
12,071 instr); a 4% win also needs a cheaper AVX2 front end.

Where the 23% comes from: a round-based stage-2 guess costs about 2,700 instr
(`apex_rw120_m0` on serg: 15,690 per puzzle in `ApexWith::search` for 5.75 guesses, 18,069
total, +26%); a JCZ guess about 1,500; a tdoku node plus inject about 1,700. Estimate: 2,212
(front end) + about 100 (board copy) + about 9,300 (hydrosudoku's search part) = 11,500,
-20% vs 14,374.

Ranked options:
1. TRY FIRST: port hydrosudoku `subband.rs` as stage 2 (`State` with `poss[27]`,
   `update_subband`, `update_all`, `naked_singles`, search `guess_pair` then `guess_cell`,
   budget 16), started from the front end's Stuck boards, not from the clues. Front-end
   `Boards[d][band]` and `poss[band*9+d]` are the same 27-bit words (bit = 9*row + col), so
   injection is a transposed copy plus `unsolved = ALL & !ones` per band. Gate like the
   rivals (`HYBRID_MAX_UNSOLVED = 50`, `HYBRID_GUESS_BUDGET = 16`): open <= 50, no `min_new`.
   serg averages 43.8 open cells; `min_new = 6` sends 92% of serg to stage 3. Expected -20%
   L1 instructions. `apex_rw120_nob` is only -1.5%: the current stage 2 is not the asset on
   serg.
2. TRY FIRST: the swap test at limit 2. Offline on golden solutions: 1,429 of 2,000 serg
   puzzles (71.5%) contain a clue-free component, 1,207 already as a 4-cell rectangle; 0 of
   1,004 false positives on 17_clue; gen: 416 of its 481 multi-solution puzzles. Saves about
   71% of the L2-L1 delta. Projected L2 about 12,200 instr vs hydrosudoku 13,410. Only
   puzzles that reach a search pay: a stage-1 `Solved` is unique, skip the test there.
3. KEEP, cheap: inline the 480-byte State copy in `Search::branch` (libc memcpy: about 990
   instr/puzzle on serg L2, about 1.5% on 1106).
4. SKIP clue-only pre-checks: 0 of 2,000 serg puzzles have two absent digits or two
   clue-free lines in one band/stack (43 of 481 on gen).
5. SKIP dispatch as a separate item: the open <= 50 gate is the dispatch. Clue count cannot
   route (kaggle averages 33.8 clues, serg 34.75).
6. LOW: cheapest guess at L1 (path already almost straight, depth about 6).

Missing: pick stage 2 per build (keep the round-based stage 2 under AVX-512VL if the JCZ
stage 2 loses tuned unbiased / 17_clue L1; D14's 11-21% gains were measured tuned); check
stage 3's L2 delta on serg (apex L2-L1 2,519 vs hydrosudoku 1,339).

Correctness risks:
- Swap test: the component must be the connected component of the 18 cells holding a or b,
  linked through ALL 27 units (each row, column and box joins its a-cell and its b-cell).
  Rows and columns alone are unsound (rows in different bands and columns in different
  stacks: a box then holds only the a of the set). Run only on a validated full solution,
  never a partial state. Return 2 with S written; never at limit 1. Treating
  front-end-decided cells as extra clues is sound, just conservative.
- Pre-checks say "2 if solvable": returning 2 before a solution is found misfires on
  zero-solution puzzles (gen has 97.3%).
- JCZ inject: `is_solved()` is `unsolved == 0`; every cell marked solved must already have
  had its row/column/box sweep applied (true at Stuck, not mid-round).
- A stage-2 abort at limit 2 after one solution must restart stage 3 from count 0.

Measurement traps: run hydrosudoku and fastdoku in the same invocation (tuned best is
fastdoku, portable best hydrosudoku); they return no solution at limit 2 (D2); serg is
self-similar (lines share their first rows): check gates with `--permute`, `mixed`, `props`;
the swap-test hit rate depends on which solution apex finds; instructions may overstate the
gain if the JCZ code has lower IPC (D14 precedent): time it.

## avx2

Reachability: reachable in 3 h: 17_clue (-3% needed), magictour L1 (-1.8%), 1905 L1 (-1%),
perhaps gen L1 and unbiased L1 (-10% / -7.3%). Not on this track alone: unbiased L2 (-13.2%)
and gen L2 (-12.9%) without a new stage 2; magictour L2 (-8.3%), 1905 L2 (-4.2%), 1905_11+ L2
(-3%), 1106 L2 (-3.6%) are search-bound and tied by construction with PR #14.

Where the time is: on unbiased 91% of instructions are front-end rounds (stage 1 plus stage
2), about 885 instr per round in portable (5,843 / 6.59 rounds); 17_clue about 92%. Static
disassembly of `ApexWith<Y2,5>::solve` (inlined `Node::run`): portable 1,041 instructions,
146 stack-relative ymm moves, 0 ternlog; tuned 791 instructions, 76 stack-relative ymm
moves, 94 `vpternlogd`, 267 uses of ymm16-31. So the AVX2 loss is (1) lost ternary-logic
fusion and (2) register spills (16 ymm registers for the m[5], n[5], hs[5], fin[5] arrays).

Ranked options:
1. TRY FIRST: count spill/reload executions in `Node::run`, then restructure for at most
   about 14 live ymm (do not keep `hs[]` and `fin[]` across the two loops; recompute `allx`
   and the `real` masks; constants as memory operands). Up to about 10% of the round.
2. TRY: `sel_sup` is 6 x (and, cmpeq, and, or) = 24 ops per register per round, about 120 of
   885 (14%); AVX-512 needs about 12. One3 (5 ops vs 1) appears twice per register. No
   cheaper AVX2 closure found; expect a few %.
3. TRY: gen. 255,277 of 500,000 gen puzzles (51%) have duplicate clues; hydrosudoku rejects
   them in `init_from_clues` before any propagation. An AVX2 duplicate test on the round-1
   `n` registers costs about 25 ops per register; kaggle pays about +125 on 2,228 (+5.6%):
   gate it to round 1, reject if kaggle moves more than 2%. Larger gen lever: the 2.8% stuck
   puzzles cost 938 instr/puzzle averaged (52%) in stages 2/3; a JCZ stage 2 handles them.
4. LOW: `SKIP_STABLE` under `cfg(not(avx512vl))` (recorded -2.5% instructions, +62
   mispredictions per 17_clue puzzle, net loss); one-line A/B only.
5. SKIP parse/format (under 5% of kaggle's 2,228); SKIP scalar or 128-bit (X1 needs 9
   registers, 1.8x the operations, still spills); SKIP `volume.rs` without GFNI (pr14's C++
   portable build has no GFNI either); wasm bonus only.

Missing: a JCZ stage 2 for unbiased L2 (hydrosudoku 13,154 vs apex 14,666; stage 2 is 51% of
apex's unbiased cost); a build-specific choice of stage-2 engine.

Correctness risks: pad words (4th word, lanes >= 9) must stay zero: any cmpeq-based
replacement produces all-ones in pad lanes, hidden by `zero_words() & real` but not by
`fold_or` / `any` / `solved`; `FINISH_EARLY` must still verify `complete()`; a
duplicate-clue early exit must treat bytes other than '1'..'9' as blanks exactly as `slices`.

Measurement traps: AVX2 flags on an AVX-512 Xeon (Intel AVX2-only CPUs have one shuffle
port; Zen 2/3 have 4 vector ALUs): prefer changes that cut instruction and spill counts;
any edit to shared code changes the tuned binary; gen is 0.18 µs/puzzle (4% = 7 ns, inside
the harness's string-conversion bias); callgrind cannot see the tuned build.

## prune

Reachability: magictour L2 (-9.2% needed, tuned) plausible by combining the stage-2 gate and
re-propagation. 1905_11+ L1 already 4.7% ahead. 1905 and 1106 in both modes unlikely: apex
has PR #14's node count by construction, so 4% must come from per-node cost (chooser 29.5%,
`box_restrict` 59% in portable).

Ranked options:
1. TRY FIRST (was missing): stage 2 is a net loss on magictour. `apex_rw120_nob` cuts
   magictour L2 by 6.1% instructions (below pr14) and L1 by 4.2%; matches D14's time (L1
   3.894 with vs 3.781 without). Needs a single-puzzle gate that keeps unbiased and 17_clue:
   decided cells at hand-off average 26.5 on magictour vs 41.1 / 44.7. Tighter `max_open`
   (40-45) or higher `min_new`; first histogram decided cells and the abort rate.
   Variants exist: `apex_rw120_o45`, `_m10`.
2. TRY: re-propagate after `inject` on magictour-like states: nodes 5.46 (nob) vs 5.05
   (+8%) = about 0.4 nodes x 6,000 instr = 2,400 of 44,560 (5%), minus the cascade.
3. KEEP, cheap: inline the State copy (1.5% on 1106); `count_solutions` self 3.3%.
4. Measure first: how many of the 6 bands are unchanged between a parent and the child it
   chooses on (D5 counts 12.1 band updates per node, so the incremental gain may be near
   zero). Band-restricted and "W" cheaper rules were killed (heuristics report), so was the
   AVX-512 chooser (42.54 vs 42.67 µs).
5. SKIP root-only probing: already killed (RESEARCH.md section 1: propagations 1.24x on
   1106, 1.37x on 17_clue).
6. SKIP pairs (3.56x instructions at every node; time 1.15x at the root on magictour;
   all-different GAC only 4% beyond pairs).
7. SKIP wdeg (nodes 1.035x on 1106, 1.158x on 1905_11+; 0.876x on magictour only).
8. SKIP "differs from S" at limit 2: vacuous. Once the search has found S, every open
   sibling already excludes S's branch. The guided-restart form was killed at 1.36x nodes.
9. LOW: limit-1 value ordering (D16 took the cheap part; the oracle gives 0.75-0.83x but no
   predictor exists).

Correctness risks: caching chooser scores between nodes (a stale option whose first arm
equals the parent recurses forever: assert both arms are non-empty); pruning "sub-trees
that only reproduce S" is unsound; failure weights must reset per puzzle.

Measurement traps: the target is the tuned build but callgrind measures portable (no GFNI:
chooser share overstated); unpermuted files favour tdoku's tie-breaking by 4-6% of nodes
(any tie-break change needs `--permute` seeds); 1106 has 375 puzzles and a heavy tail;
limit-1 node counts are high-variance; a stage-2 gate threshold is in-sample.

## Cross-track conflicts

1. Stage 2 in `apex/mod.rs` is wanted by all three tracks and the gate is pulled in
   opposite directions (serg wants it open, magictour closed). One owner for the stage-2
   engine (serg); the others supply gate data; the gate is decided on all nine datasets plus
   mixed, props and permuted sets.
2. `tdoku/volume.rs` and `search.rs`: prune only.
3. The rw120 volume policy costs gen +23% instructions (D15): any policy change must be
   re-checked on gen.
4. The swap test helps serg and gen but costs every unique puzzle that reaches a search at
   limit 2: it must be cheap (at most about 300 instr) or gated.
5. Front-end register or layout changes touch `Boards`, which the JCZ injection and the swap
   test read.
6. A stage-2 engine chosen per build changes portable and tuned differently: every claim
   needs both builds timed.
