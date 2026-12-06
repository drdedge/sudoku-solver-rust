# Advisor review, phase 2: critique of the round-2 engine and its evidence (2026-12-05)

Reviewed at commit `f14c618` (engine sources `7944d92`), before the benchmark matrix was re-run.
 and its evidence (most damaging point first)

**Bottom line.**
- **Template gate (150 / 21):** it pays out of sample on unique hard puzzles (1106 + 1 clue: −24% instructions) and costs 3–8% on many-solution inputs. 150 is not the optimum on held-out unique sets; 140 is (−3% to −6%), and ±10 moves 1106 + 1 clue by −3% / +20%.
- **Clue switch (30):** it cannot be checked with instruction counts at all, and I see no cheap fix that avoids a new threshold.
- **Licences:** three things are missing or stale: the BSD notice in `cells.rs`, the rows in `bench/LICENSES.md`, and a text for the project's own MIT licence.

What I ran (all `taskset -c 0`, about 3 CPU-minutes, no timing, no lock):
- Builds: the current `target/field-portable` binaries (built 22:55).
- Scripts and raw rows: /tmp/claude-0/s/643369357025/scratchpad/round2/advisor2/ (`mk.py`, `cg.sh`, `cg_*.out`, `row_*.json`, `data/`).
- Four new derived sets, each with golden answers from `competitors golden` (+k / −k = clues added from the golden solution / clues removed):

| set | made from | clues | solutions |
|---|---|---|---|
| `h1106p1` | 1106 + 1 clue, 375 puzzles | 21–25 | all unique |
| `h1905p2` | 1905_11+ + 2 clues, 603 puzzles | 23–28 | all unique |
| `h1106m1` | 1106 − 1 clue, 375 puzzles | 19–23 | all have several |
| `magm1` | magictour − 1 clue, 733 puzzles | 16–26 | all have several |

- Every row across all variants came back status ok (no wrong answers).

---

## 1. Where a hostile reviewer will attack, most damaging first

**1. The thresholds were selected on the 9 files and are reported on the same 9 files.**
- Three thresholds plus dozens of variants (D20–D37) were chosen on the same files that publish the result. Only mixed and props are out of sample, and the clue switch already costs 1–4% on props (D37).
- My perturbed sets (section 2) show that the weight gate sits on a cliff set by magictour: the in-sample choice of 150 is not the out-of-sample optimum.
- The fresh matrix run removes the "timed in the same run you selected on" bias. It does not remove the selection on these datasets.

**2. `apex` now contains code from rivals it is ranked against.**
- Stage 2 is hydrosudoku's subband engine (`jcz.rs`).
- The ≥30-clue front end is Sudoku Race's (`cells.rs`).
- The root template kernel follows Sudoku Race's factorisation.
- So "faster than hydrosudoku on serg / unbiased" largely measures hydrosudoku's own search behind our front end, and "faster than Sudoku Race on kaggle" measures its own sweeps without its routing. That is legitimate, but it must be said next to every such row.
- Harness asymmetries that favour `apex`:
- The rivals go through adapters with ASCII ↔ grid conversion, which their own benchmarks do not pay (STATUS §5).
- We compiled them (no PGO).
- Sudoku Race is measured as its single-threaded "solo Challenger" kernel, not its headline two-core race.
- At about 0.12–0.15 µs per puzzle (kaggle, gen), a few ns of adapter overhead decide a 4% call.
- Fix: measure the per-call adapter overhead per rival with a no-op solver behind the same adapter, and publish it next to kaggle and gen.

**3. Rivals that return only a count at limit 2.**
- This biases in their favour (D2), so it is not a fairness problem for us. It is a wording problem.
- Kaggle limit 2 (AVX-512 flags 0.130 vs Sudoku Race 0.124, 5% behind; AVX2 flags 0.152 vs 0.149, a tie) must be reported as "behind / tie against a solver that returns no solution".
- Do not report only a solution-returning variant of the rival, and do not drop the row.

**4. The machine.**
- One shared 4-vCPU KVM guest. 17–28% of process runs are 6–64% slow (lang_os).
- The guest reports 1 thread per core, but host SMT siblings cannot be excluded from inside a guest.
- D37's timings ran while a differential test ran on another core (stated in D37).
- Floor of 3 invocations with a 4% tie band, across about 36 cells and many variants: a few 4–6% "wins" will be noise picked by selection.
- Required wording: one machine, one CPU model, ties below 4%, and every number from the fresh matrix only.

**5. "AVX2" means AVX2 flags on an Intel AVX-512 Xeon (family 6, model 173).**
- `pext` is used in `cells.rs` (2 uses), `jcz.rs` (2), `inject.rs` (1) and `template.rs` (2). It is microcoded and very slow on AMD Zen 1 and Zen 2, which are x86-64-v3 CPUs.
- Intel AVX2-only cores have fewer vector ports, and one shuffle port on client parts.
- So the x86-64-v3 numbers do not transfer to "AVX2 CPUs". hydrosudoku and fastdoku use `pext` too; tdoku_pr14 does not.

**6. WebAssembly ships a different engine.**
- No cell-major front end, the scalar template kernel, and no 4-register packed layout (x86 only).
- Native round-2 gains must not be quoted for the npm package without measuring it separately.

**7. Originality.**
- Stages 1 (for ≥30 clues), 2 and 3 are now mostly ported (tdoku, PR #14, hydrosudoku, Sudoku Race).
- Our own work is the round front end, the packed layout, the hand-over, the template step at the root, and the gates.

---

## 2. Out-of-sample tests for each threshold

Instructions per puzzle, limit 2 unless stated, portable build, callgrind. `te<w>` sets the template weight gate, `tc<c>` the template clue gate.

| set | template off (`te999`) | default 150/21 | te140 | te160 | tc0 | tc23 |
|---|---:|---:|---:|---:|---:|---:|
| h1106p1 L2 | 156,516 | **119,061 (−24%)** | 115,103 | 142,977 | – | 123,509 |
| h1106p1 L1 | 90,791 | 70,726 (−22%) | | | | |
| h1905p2 L2 | 52,236 | 50,211 (−3.9%) | 46,985 | 52,236 | – | 50,211 |
| h1106m1 L2 (several solutions) | 46,616 | 50,372 (**+8.1%**) | 50,372 | 50,271 | 51,665 | 46,690 |
| magm1 L2 (several solutions) | 35,386 | 36,385 (+2.8%) | 37,902 | 35,520 | 37,411 | 35,682 |
| magm1 L1 | 32,129 | 33,073 (+2.9%) | | | | |

### a) Template weight ≥ 150
- On unique perturbed hard puzzles, 140 beats 150 by 3.3% (h1106p1) and 6.4% (h1905p2).
- 160 throws away most of the gain (h1106p1 −8.6% instead of −24%).
- In sample, 140 cost magictour +17–18% (D26). So 150 is set by one dataset, and the response is steep: ±10 in weight moves h1106p1 by −3% / +20%.

Test to build (data already on disk):
- Perturbation families: 1106, 1905 and magictour with +1, +2 and +3 golden clues, plus magictour−1 and 1106−1, plus `--permute`.
- Note: permutation alone does not change weight or clue count, so it is not out-of-sample for the gate.
- Run `te130` to `te170` in steps of 5, node and instruction counts first, then time.

Drop or replace the gate if either holds:
- the best weight on the perturbed unique sets is ≥ 10 away from 150 in a majority of families; or
- the default loses more than 2% time against "template off" on any perturbed unique family.

On today's numbers the first condition is half met (140 is better on 2 of 2 unique families).

### b) Template clues ≥ 21
- The clue gate does not protect inputs with several solutions: h1106m1 +8.1%, magm1 +2.8% / +2.9%.
- Removing it (`tc0`) is worse still: +10.8% / +5.7%.
- `tc23` happens to fix the −1 sets but loses 3.7% of the gain on h1106p1. It is just another fitted number.
- Same finding as D25(c) on props.

Why it matters: an editor that checks uniqueness (limit 2) on a partially entered puzzle is exactly this input.

Test:
- 16- to 26-clue puzzles with several solutions, made by removing 1–3 clues from all four hard files and from 17_clue.

Drop the clue gate if:
- the cost exceeds 3% time on puzzles with several solutions at limit 2; or
- a gate that is not fitted (none known) does as well.

Otherwise keep it and state the 3–8% cost on such inputs.

### c) Front-end switch at 30 clues
- Instruction counts cannot judge it: the cell-major front end executes 13–17% more instructions and is faster (D36). I therefore did not try to validate it untimed.
- Untimed facts:
- **gen ≥30 clues** (21,894 puzzles, stride 20, L1): switch (cell-major) 708 instr/puzzle; packed rounds (`cc0`) 459; `cmu` 623; `cmh` 648.
- **serg L1 / L2:** switch 11,171 / 12,730; packed 10,216 / 11,774 (+9.3% / +8.1% for the switch); `cmh` 10,916 / 12,475.

Test (needs a timing window after the matrix):
- Take golden solution grids from unbiased and 17_clue.
- Blank random cells to get bins of k = 24, 26, …, 40 clues, about 5,000 puzzles per bin.
- Add a second family made the same way from gen's invalid rows (invalid inputs) and from serg's grids with permutation.
- Time `apex_rw120_cc0` against `apex_rw120_cm` per bin, same invocation, 3 invocations.

Keep 30 only if both hold:
- the per-bin crossover lies at 30 ± 2 on every family; and
- the switch stays within 2% of the better single front end on the aggregate of every family.

Otherwise:
- if one front end is within 2% on every family, use that front end alone;
- if not, publish the switch as a kaggle-specific trade.

Today's in-sample data already fails the second condition on gen with AVX2 flags (+12%, worse than either front end alone) and on serg (+3% to +6%).

---

## 3. Licences and attribution: what is missing

**1. `engine/src/apex/cells.rs` carries only the MIT notice ("its own (MIT-licensed) code"). That cannot be shown.**
- The ported files (`packed_cells.hpp`, `gridwave_bridge.cpp`) sit in `src/challenger/` and have no per-file licence headers.
- That directory carries fastdoku's BSD-2-Clause LICENSE (identical sha256 per `bench/LICENSES.md`) and fastdoku's NOTICE.
- Sudoku Race's top-level NOTICE says its kernels "build on fastdoku" and that "for files mixing original and upstream code, retain both the applicable upstream notices and the MIT notice".
- Fix: give the `cells.rs` header and the README table row the same two notices `template.rs` has: MIT (Jaykob Detar) and BSD-2-Clause (Tom Dillon 2019; rocketbombs 2026). The full texts are already in `engine/LICENSE-sudoku-race`.

**2. `bench/LICENSES.md` is stale.**
- The Sudoku Race row says "not ported: benchmarked only".
- Line 64 says the only ported code is tdoku.
- hydrosudoku and fastdoku have no row at all, although `jcz.rs` is a port of hydrosudoku, which credits fastdoku.
- Add rows (commits, licence, file, ported/not ported), and record the provenance of `cells.rs` from point 1.

**3. No licence text for the project's own code.**
- `engine/Cargo.toml` and `engine/npm/package.json` declare `"MIT AND BSD-2-Clause"`.
- No MIT text is committed; the engine README says so itself.
- The npm `files` list has no MIT text either. This must be fixed before anything is published.

**4. npm package: correct as it stands, but unguarded.**
- It ships `LICENSE-tdoku` and `LICENSE-hydrosudoku`, and does not ship `LICENSE-sudoku-race`. That is only correct while `cells.rs` and `template::avx2` stay x86-only under `cfg`.
- Add a check, in the build or a test, that the wasm module contains no symbols from those modules. Otherwise a future `cfg` change silently breaks the licence.

**5. `jcz.rs`: fine.**
- Its header names the hydrosudoku copyright and points to `engine/LICENSE-hydrosudoku`, which reproduces hydrosudoku's LICENSE verbatim, including the "Portions derived from tdoku / informed by fastdoku" lines, plus fastdoku's licence.
- hydrosudoku's NOTICE (a preprint pointer) is not required by BSD-2. Mentioning it is courteous, not required.

**6. Minor risk, not ours to fix.**
- Sudoku Race grants MIT on "agent-authored additions … to the extent the project holds rights in them".
- Note this in `LICENSES.md`; it is a reason to keep its BSD notice as well (point 1).

---

## 4. What the evidence supports, and wording to avoid

Every number must come from the fresh matrix, with dataset, mode, build flags ("x86-64-v3 flags" or "native = AVX-512"), CPU (Intel Xeon family 6 model 173, 4-vCPU KVM guest, shared), commit, statistic (floor of N invocations), and the rule that differences under 4% are ties.

Expected verdicts from D20–D37, to be confirmed by the matrix and not quoted before:

| dataset | limit 1 | limit 2 |
|---|---|---|
| kaggle | ahead of Sudoku Race by 6–8% | tie (AVX2 flags) / 5% behind (AVX-512) against a count-only rival |
| unbiased | ahead by about 7–8% of Sudoku Race (D37) | ahead; best rival hydrosudoku or fastdoku, not Sudoku Race (1.895 / 1.711) |
| 17_clue | unknown: Sudoku Race is not in D37's table | unknown, same reason |
| serg | ahead with AVX-512 (1.048 vs 1.124, 7%); marginal with AVX2 (1.103 vs 1.157, 4.7%; could fall to a tie) | ahead of hydrosudoku and fastdoku by about 12–14% (D21, before the +3–6% of the switch); recompute |
| gen_puzzles | AVX2 flags: tie (0.139 vs 0.140); AVX-512: ahead | AVX2 flags: tie (0.146 vs 0.146); AVX-512: ahead |
| hard sets | 1106 and 1905: ahead of tdoku_pr14_fs with a large template gain (1106 tuned 14.73 / 28.95 µs) | same |
| magictour | do not predict: D21 × D25 ratios multiplied across runs are not evidence | same |

Wording to avoid:
- "fastest Sudoku solver" (anywhere, on the web, or "on all datasets").
- "AVX2 CPUs". Say "AVX2 flags, measured on an AVX-512 Intel CPU"; Zen 1/2 `pext` is a known unknown.
- "beats Sudoku Race" without "its single-threaded kernel, as linked in our harness; not its two-core race mode".
- "faster uniqueness check than X" where X returns only a count.
- "our algorithm" for the whole engine. Name the ported parts per stage.
- "thresholds validated out of sample". Only mixed and props were used; this report adds perturbed-set counts showing the template gate's cost on inputs with several solutions.
- Native round-2 ratios applied to the npm or wasm package.
- Any ratio of one mode to the other, or a product of ratios from different runs.

---

## 5. A cheap fix for the gen_puzzles and serg cost of the clue switch?

I do not see one that is not another fitted threshold. The numbers say why:
- **serg:** the cost is the cell-major front end's fixed cost on puzzles it does not finish: +955 instr/puzzle at L1, +9.3%.
- Handing over at the first stall (`cmh`) recovers only 255 of those 955, and D36a measured `cmh` as worse elsewhere.
- **gen ≥30 clues:** the cell-major front end costs 708 vs 459 instr per puzzle (+54%) on 99.7% invalid inputs.
- `cmu` (duplicate test up front) gets to 623 but costs kaggle +6.9% (D36), about a third of the switch's kaggle gain.
- The packed rounds win here through D33's empty-cell test on the band bitboards, which is cheaper than a full first sweep.
- Every remedy I can construct either does work twice (run D33's root test on the band bitboards before the cell-major sweeps: it helps gen and costs kaggle a parse plus the test), or decides on a signal available only after a first sweep or stall (another threshold).
- The one experiment worth one timing slot: compose `cc30` with `cmu`, with the duplicate test merged into the existing first-stall `fixed_consistent` call rather than up front, so kaggle (which never stalls) pays nothing.
- Accept it only if kaggle moves by under 1% and gen with AVX2 flags falls by more than 4%.
- If not, keep the switch and state its gen and serg cost, as D37 already does.

Memory: none was used, and there is nothing new to save.
