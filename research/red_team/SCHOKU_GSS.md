Review of the Schoku and gss addition, commit 84e78e9, 2026-12-06

Review of commit 84e78e9 (Schoku and gss), branch claude/ecstatic-hawking-jdqwoj. Nothing was edited, committed or run on core 3; I read no Schoku source. Nothing from memory was used (the one stored note concerns the site, not this task).

## Result in one paragraph

The numbers hold: I recomputed 510 values of `bench/results/gss_schoku_facts.md` from the raw files with my own script and found 0 mismatches under the stated rule. Both quoted statements are supported by the data. I would not sign sentence A as amended, because of wording and disclosure (findings 2 to 6), not arithmetic. Separately, the clang rows the documents call "being timed" are crashing in the run now in progress (finding 1).

## Findings, most serious first

**1. The clang Schoku rows are not being timed: they crash.** (`CLAIM.md:278-280`, `CLAIM.md:446-448`, `DECISIONS.md` D50 last bullet)
- Evidence: the untracked, in-progress `bench/results/cpu207/native_quick_tuned.jsonl` has 270 rows, 216 `ok` and 54 `crash`. All 54 are `schoku_clang`, `schoku_md_clang` and `schoku_lib_clang`, with detail "sbench: unknown solver schoku_clang; known: ...".
- `target/field-tuned/release/competitors` has mtime 20:21:58 UTC, before a5b0d30 (21:26:11) added the clang entry, so the binary in use predates it.
- `cpu207/native_quick_tuned_permuted.jsonl` is continuing with the same solver list.
- Fix: do not rebuild while the lock is held (that is what invalidated the first gss run). After the run, rebuild the field binary and time the clang rows. Until then write "clang rows have not been timed yet".
- Side note from that file, one round only: Schoku g++ ÷ apex is 1.45 to 4.25, and the closest of the seven on 17_clue limit 1 is sudoku_race at 0.97.

**2. "Schoku taking 1.12 to 6.02 times our time" quotes single-round extremes on a much noisier machine, without saying so.** (`CLAIM.md:89`, `CLAIM.md:222`, `README.md:133`, `STATUS.md:224`, `SUMMARY.md:6`; "per round" is present only in `STATUS.md:129`, `docs/results.md:69`, `CLAIM.md:401`)
- 1.12 is magictour limit 2, condition 2, round 1: apex ran at 9.82 µs against its own floor of 7.35 (+34%).
- 6.02 is kaggle limit 2, T, round 1: `schoku_lib` ran at 0.953 µs against its floor of 0.615 (+55%).
- By fastest pass over the three rounds (best Schoku build ÷ apex) the range is 1.33 to 4.59.
- Noise: apex's fastest pass differs between the three rounds by a median of 15% here (max 1.82x on kaggle limit 1 T; 34 of 54 cells above 10%). In the earlier model-173 files it is a median of 3%, max 6.7%, none above 10%.
- The 4% threshold and "a difference under 4% is a tie on this machine" were calibrated on the quiet machine. `CLAIM.md:442` says only "the rounds spread more widely".
- Schoku's floor ÷ apex's slowest round, the pairing used for the "1.39" of the one-round builds, gives 1.037 on magictour limit 1 A.
- Fix: write "single-round ratios 1.12 to 6.02 (1.33 to 4.59 by the fastest pass of three rounds)" everywhere, and add the spread figures to `CLAIM.md:442` and caveat 1.

**3. Sentence A and its copies still say "one" machine for a field that now spans two.**
- `CLAIM.md:77-80`: "(27 solvers, 41 builds), on 20,000-puzzle samples ... on one Intel Xeon (AVX-512) virtual machine", then "on a second Xeon model" eight lines later.
- Same contradiction in the short form (`CLAIM.md:105-106`), the small-print checklist (`CLAIM.md:163-164`), `README.md:128-129`, `STATUS.md:224`, `SUMMARY.md:6` ("one VM") and `SUMMARY.md:13`.
- `README.md:15` was fixed ("virtual machines"); `README.md:81` still says "one shared virtual machine".
- "20,000-puzzle samples" is not true for gss or the 16 others (5,000).
- Fix: "on samples of up to 20,000 puzzles ... on Intel Xeon (AVX-512) virtual machines: 25 solvers on one, Schoku and gss on a second".

**4. Schoku is the only rival built with Ubuntu's g++, and it carries the distribution's default hardening; this is not disclosed.**
- Evidence: `third_party/build/SCHOKU_BUILD.txt`. The g++ objects have undefined `__stack_chk_fail`, `__printf_chk` and `_GLOBAL_OFFSET_TABLE_` (stack protector, `_FORTIFY_SOURCE`, PIC). The clang objects of the same source have none of these.
- The other C/C++ rivals are clang builds. This may account for part or all of the "5% to 10%" clang advantage.
- No hardening flag is mentioned in `build_schoku.sh`, `CLAIM.md`, D50 or `bench/README.md`.
- Effect on the claim: floor-to-floor 1.33 survives a 10% gain; the lowest single round does not (1.118 ÷ 1.10 = 1.02, below 1.04). So "more than 4% faster in every round of all 54" is not robust to the open compiler question in one comparison.
- Fix: say "g++ build" in sentence A and the README small print. Time clang rows and/or a g++ build with `-fno-stack-protector -U_FORTIFY_SOURCE -fcf-protection=none -fno-pie`, and state the result.

**5. "27 solvers" mixes two counting rules.** (`CLAIM.md:31`, `:78`, `:105`, and every copy)
- The earlier "25 solvers in 28 builds" (audit F1) counted 28 ids minus `tdoku_cc_fs`, `tdoku_pr14_fs` and `fsss2_locked`. So the four `minisat_*` configurations and four `tdev_*` variants each counted as a solver.
- gss's nine configurations (same symbol, configurations 0 to 8, exactly like `minisat_*`) are now counted as one solver.
- By the old rule the field is 35 solvers in 41 builds; by the new rule the old 25 would be about 19.
- The other counts are correct: 41 = 28 + 4 + 9; 30 one-round builds = 21 + 9; 25 without an AVX2 row and on 5,000 samples = 16 + 9.
- Fix: "27 solvers in 41 builds (Schoku and gss counted once each)", or recount consistently.

**6. In the gss file the released tdoku is faster than apex in one cell, and the text does not say so.**
- `native_quick_tuned_gss.jsonl`, serg_benchmark limit 2: apex 2.061 µs, tdoku 2.041 µs, ratio 0.990 (one round; tdoku only counts there).
- It is visible in the table (`CLAIM.md:426`), but the "comparisons that are not ahead" list (`CLAIM.md:445`) is drawn from the Schoku files only.
- apex in that row is 33% above its floor in the Schoku files (1.545), so the 13.5 for gss is conservative; with apex at 1.545 it would be about 18.
- Fix: add "in the single gss round tdoku ÷ apex is 0.99 on serg limit 2".

**7. "Schoku is not the closest rival of any cell" is a cross-machine comparison with a 1.3% margin in one cell.** (`CLAIM.md:46-47`, `:401-402`, `DECISIONS.md:917`)
- 0 of 54 is numerically correct.
- Tightest cell: unbiased limit 2 T, Schoku's lowest ratio 1.454 (model 207) against Sudoku Race's highest 1.435 (model 173).
- tdoku ÷ apex itself moved between machines (1.10 to 8.13 here, 1.21 to 6.79 before).
- The counts 42 / 12 / 0 cannot get worse from this, since apex is ahead of Schoku everywhere.
- Fix: add "comparing ratios measured on two CPU models; smallest margin 1.45 against 1.43" until the model-207 tables exist.

**8. Provenance statements in the facts-file header are inaccurate or hand-typed.** (`bench/results/gss_schoku_facts.md:4-6`, `gss_schoku_facts.py:62,66`)
- "`dirty` because result files were being written": only 79 of 1,332 rows are dirty, and the harness uses `git status --untracked-files=no`. 72 of them are the first rows of round 1 A at commit 0341992, where the Schoku harness code (committed later as 7ee7d99) was uncommitted.
- "nothing here is typed by hand": "g++ 13.3", "v1.0.2 (commit 56a4bab)", "4-vCPU KVM guest" and "built from the tree that is commit 7ee7d99" are literals in the script. Rows have `ffi_build: ""`, with no compiler or binary hash.
- The run date is file mtime, not a row field.
- `DECISIONS.md:937-938` says the checkout changed by "commits of documentation and scripts"; the change was 7ee7d99, the harness commit itself.
- The timeline is consistent with the claim (binary 20:21:58, commit 20:24:58) but is not provable from the rows.
- Fix: correct the two sentences and record the binary's sha256 and the Schoku manifest hash in the rows or the facts file.

**9. Stale or inconsistent documents.**
- `BENCHMARK.md:5` ("where every solver of the field stands") and its field table (`:61-80`) have no Schoku or gss; `RESULTS.md` likewise.
- `SUMMARY.md:16` says "`DECISIONS.md` (D1 to D49)" and does not list `gss_schoku_facts.md`.
- `bench/README.md:19` says "adds its four rows"; `solvers_schoku.txt` now has seven.
- `bench/results/tdoku_bench_summary.md:47` says gss is "not benchmarked" (true only of tdoku's own harness).
- `docs/results.md:69` is headed "Solvers outside the field" but is mostly about solvers now inside it.
- `DECISIONS.md:924` says "1.2 to 1.6 times slower" for apex and tdoku; the next bullet gives tdoku 1.21 to 1.89.
- I found no remaining "25 solvers / 28 builds" or "not timed" text outside historical records (`research/red_team/*`, `RESEARCH.md:231,265`, `CLAIM.md:639`).

**10. Presentation of a threshold case.**
- "serg_benchmark limit 1, A, tdoku: 1.04 to 1.63 (level)" (facts section 4, `CLAIM.md:445`): the low end is 1.036. Print three decimals where a bound rounds onto 1.04.
- From `pass_ns ÷ n` instead of the 4-decimal `best_us`, eight printed values move by one unit in the last digit (for example 9.95 becomes 9.96, 7.83 becomes 7.82). None changes a verdict.

**11. Minor disclosure gaps.**
- `schoku_regular` is the fastest Schoku row in 8 of the 21 limit-1 cells where it has a time, and is excluded from the 54. This is harmless (all 63 of its ratios are at least 1.13) but could be stated.
- There is no reversed-order round for Schoku; apex is timed first in each lock hold.
- The gss "one round" was two jobs, and the Schoku clang build was compiled while gss rows were being timed. Only D50 mentions the first; nothing mentions the second.

## Data hygiene: what checked out

- **Rows:** 1,332 in total (9 × 126 Schoku, 198 gss). All are family 6 model 207 stepping 2, nproc 4, hypervisor true.
- **Status:** each Schoku file has 115 `ok`, 9 `unsupported` (`schoku_regular` at limit 2) and 2 `wrong` (`schoku_regular` at limit 1 on serg and gen_puzzles). All 198 gss rows are `ok`. The non-ok rows are disclosed in facts section 2, caveat 7 and D50.
- **Sample sizes:** Schoku files use 20,000, or the whole file for magictour (1,465), forum_hardest_1106 (375) and serg (10,000). The gss file uses 5,000, or 1,465 and 375.
- **Modes:** no ratio mixes limits.
- **Solutions:** `returns_solution` is true for every `ok` Schoku row at both limits, and false for released tdoku at limit 2.
- **Engine:** native apex source is unchanged since the earlier rounds; the only engine diff is wasm-only.
- **Tables:** the `CLAIM.md` tables are verbatim copies of the facts file.

## Recomputation

510 values checked (441 table cells, 69 values in text), 0 mismatches using `best_us` as the rule states.

| claim | recomputed |
|---|---|
| Schoku verdicts | 54 ahead, 0 level, 0 behind |
| Schoku per-round range | 1.118 to 6.016 |
| All three limit-honouring builds, every round (486 ratios) | all above 1.04, lowest 1.118 |
| `schoku_regular` | 1.134 to 5.859 over 63 ratios |
| Schoku closest rival anywhere | 0 of 54 |
| Drift table | matches |
| tdoku on this CPU | 50 / 4 / 0 released, 52 / 2 / 0 patched; 0.95 to 9.95 |
| gss range | 13.49 to 125.8 |
| gss rows with a time | 162 of 162 |

## Fairness of the Schoku comparison

- **Mode mapping** is fair: `-ro` at limit 1 and `-rm` at limit 2 is what Schoku's own tdoku-benchmark entry does, and the best of three builds per cell is shown.
- **Default mode** (`-rr`) is handled and disclosed properly.
- **Per-puzzle calling** is disclosed, and the Code Golf cross-check is consistent with no adapter penalty (2.72 against 2.19 µs, machine drift about 1.29).
- **Not adequately disclosed:** compiler and hardening (finding 4), the noise level of the second machine (finding 2), and the fact that the closest rivals have no model-207 data yet (stated at `CLAIM.md:446-448`, but not in sentence A).

## Verdict

- **"apex is more than 4% faster in every round of all 54 comparisons, with Schoku taking 1.12 to 6.02 times our time":** supported by the data, for the g++ build on model 207, with 1.12 and 6.02 as single-round extremes.
- **"gss ... took at least 13.5 times our time":** supported (13.49; one round; conservative).
- **Sentence A as amended:** I would not sign it. I would sign it with these changes:
  1. "(27 solvers, 41 builds; Schoku and gss counted once each), on samples of up to 20,000 puzzles ..."
  2. Replace "on one Intel Xeon (AVX-512) virtual machine" with "on Intel Xeon (AVX-512) virtual machines", and begin the count sentence with "On the first machine, against the closest rival ...".
  3. Replace the Schoku sentence with: "Schoku (four builds, compiled by us with g++) was timed in three rounds in every condition on a second, noisier virtual machine with another Xeon model: our solver was more than 4% faster than its fastest build in every round of all 54 comparisons (single-round ratios 1.12 to 6.02; 1.33 to 4.59 by the fastest pass of three rounds); a clang build of Schoku has not been timed yet."
  4. Keep the gss sentence, and add: "The count 42 / 12 / 0 has not been repeated on the second machine."

My scripts are in `/tmp/claude-0/s/643369357025/scratchpad/` (`rc.py` and `rc2.py` are the recomputation; `h.py`, `x.py`, `y.py`, `z.py` are the hygiene and noise checks).
