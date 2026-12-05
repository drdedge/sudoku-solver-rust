# Round 2, track "front": naked singles first and a cell-major front end (engineer hand-back, 2026-12-05)

Note by the coordinator: `apex` in the tables below is the engine at 2ee895a, before the packed AVX2 front end (`Y2P`, `research/round2/AVX2.md`) was merged. The comparison against the current `apex` is in `DECISIONS.md`.

## Outcome
1. Default engine unchanged (`Config::DEFAULT` keeps `front: 0`). New variant `apex_cm` is a cell-major front end ported from Sudoku Race; for puzzles it does not finish it converts its state to `Boards` and runs the current stage 2 (jcz) and stage 3 (template) unchanged. Exact config: `Config { front: 2, ..Config::DEFAULT }`, name `apex_cm`. A second variant `apex_cmu` is `front: 3` (same, but duplicate clues are tested before the first sweep). Task A's variant is `apex_ns` (`front: 1`).
2. Against the merged `apex`, floors from 3 invocations per cell. Portable: kaggle −38%, gen −30%, unbiased −10%, 17_clue −15%, serg L1 −1% (tie), serg L2 −3% (tie). Tuned: kaggle −35%, gen −31%, unbiased −4..−8%, 17_clue −11%, serg L1/L2 tie. `apex_cm` beats sudoku_race in every invocation at limit 1 on kaggle, gen, unbiased, 17_clue and serg, in both builds (kaggle portable 0.152 vs 0.165).
3. Not won: kaggle limit 2 is a tie with sudoku_race (portable 0.149-0.155 vs 0.151; tuned 0.127 vs 0.126-0.137; the rival returns only a count there). On conflict puzzles (two equal clues in a unit) `apex_cm` costs 1,900 instructions vs apex 1,336. `apex_cmu` gets that down to 742, but costs +6.9% instructions and about +5% time on kaggle.

## Table (merged tree at 767d2df; µs floor per invocation; all rows status ok)
Format: dataset, limit, build: apex_cm | apex_cmu | apex | sudoku_race
- kaggle L1 portable: 0.152 0.154 0.155 | 0.156 0.159 0.163 | 0.249 0.251 0.282 | 0.168 0.165 0.167
- kaggle L1 tuned: 0.126 0.122 0.120 | 0.131 0.131 0.133 | 0.192 0.194 0.187 | 0.136 0.137 0.137
- kaggle L2 portable: 0.149 0.153 0.155 | 0.157 0.163 0.163 | 0.242 0.242 0.252 | 0.151 0.151 0.151
- kaggle L2 tuned: 0.127 0.127 0.128 | 0.133 0.135 0.134 | 0.264 0.198 0.197 | 0.137 0.126 0.126
- gen L1 portable: 0.124 0.130 0.130 | 0.120 0.127 0.127 | 0.179 0.188 0.188 | 0.134 0.140 0.140
- gen L1 tuned: 0.109 0.109 0.108 | 0.109 0.108 0.108 | 0.158 0.158 0.159 | 0.129 0.131 0.126
- gen L2 portable: 0.128 0.135 0.133 | 0.126 0.132 0.132 | 0.184 0.193 0.193 | 0.142 0.145 0.146
- gen L2 tuned: 0.114 0.113 0.113 | 0.114 0.114 0.112 | 0.163 0.163 0.163 | 0.132 0.132 0.129
- unbiased L1 portable: 1.099 1.098 1.092 | 1.090 1.089 1.092 | 1.223 1.227 1.220 | 1.144 1.150 1.150
- unbiased L1 tuned: 0.974 0.940 0.992 | 0.967 0.930 0.942 | 1.022 1.018 1.018 | 1.015 1.016 1.022
- unbiased L2 portable: 1.332 1.341 1.512 | 1.334 1.331 1.345 | 1.488 1.466 1.461 | 1.895 1.891 1.908
- unbiased L2 tuned: 1.210 1.201 1.213 | 1.201 1.220 1.216 | 1.259 1.271 1.231 | 1.716 1.716 1.674
- 17_clue L1 portable: 1.129 1.132 1.131 | 1.128 1.130 1.128 | 1.325 1.340 1.336 | 1.149 1.153 1.152
- 17_clue L1 tuned: 0.941 0.935 0.935 | 0.947 0.931 0.931 | 1.057 1.059 1.061 | 1.069 0.962 0.956
- 17_clue L2 portable: 1.224 1.223 1.222 | 1.220 1.198 1.220 | 1.452 1.433 1.437 | 1.385 1.361 1.379
- 17_clue L2 tuned: 1.035 1.026 1.012 | 1.025 1.020 1.002 | 1.157 1.146 1.140 | 1.143 1.173 1.155
- serg L1 portable: 1.134 1.124 1.130 | 1.124 1.125 1.127 | 1.141 1.146 1.145 | 1.184 1.199 1.196
- serg L1 tuned: 1.082 1.072 1.052 | 1.087 1.073 1.078 | 1.075 1.073 1.057 | 1.134 1.131 1.133
- serg L2 portable: 1.275 1.280 1.298 | 1.284 1.262 1.288 | 1.337 1.310 1.335 | 2.165 2.163 2.209
- serg L2 tuned: 1.264 1.365 1.265 | 1.260 1.261 1.262 | 1.260 1.275 1.264 | 2.122 2.123 2.085

One invocation each. Format: L1 portable / L1 tuned / L2 portable / L2 tuned, as apex_cm vs apex (vs sudoku_race, tdoku_pr14_fs):
- magictour: 4.244 vs 4.238 / 3.797 vs 3.827 / 5.903 vs 6.146 / 5.536 vs 5.513 (sudoku_race 4.850, 4.696, 7.464, 7.191; pr14 4.555, 4.004, 5.903, 5.368)
- 1905: 10.338 vs 10.359 / 9.260 vs 9.332 / 17.374 vs 17.110 / 15.624 vs 15.607
- 1905_11+: 13.047 vs 13.431 / 11.945 vs 11.942 / 23.657 vs 23.580 / 21.061 vs 21.029
- 1106: 17.117 vs 16.648 (+2.8%) / 14.821 vs 15.129 / 33.369 vs 34.290 / 30.286 vs 30.267
- All four hard sets are within ±3%, i.e. noise. sudoku_race is 22-60% behind on them.

Permuted (`--permute 20261205`), apex_cm vs apex vs sudoku_race:
- kaggle L1: portable 0.154 / 0.250 / 0.166; tuned 0.124 / 0.197 / 0.138
- kaggle L2: portable 0.153 / 0.249 / 0.151; tuned 0.126 / 0.198 / 0.123
- 17_clue L1: portable 1.126 / 1.374 / 1.144; tuned 0.903 / 1.029 / 0.952
- 17_clue L2: portable 1.226 / 1.426 / 1.407; tuned 1.032 / 1.154 / 1.384

props and mixed, apex_cm vs apex vs sudoku_race:
- props L1: portable 0.912 / 0.964 / 0.943; tuned 0.804 / 0.825 / 0.885
- props L2: portable 0.984 / 1.064 / 1.194; tuned 0.836 / 0.886 / 1.130
- mixed L1: portable 5.567 / 5.691 / 6.972; tuned 4.708 / 4.761 / 6.757
- mixed L2: portable 9.303 / 9.384 / 13.258; tuned 8.330 / 8.404 / 12.557

### Instructions per solve (callgrind, portable, slope between two sample sizes so fixed process cost cancels; includes harness per-puzzle cost; merged tree)
Format: apex → apex_cm, then sudoku_race and apex_ns where measured.
- kaggle L1: 2,508 → 2,100 (sudoku_race 2,256; apex_ns 2,258 pre-merge). The analyst's method gave apex 2,207 and sudoku_race 1,885: same ordering, different harness accounting.
- kaggle L2: 2,507 → 2,100
- gen: 2,659 → 1,765 (sudoku_race 1,819; apex_ns 2,340)
- unbiased: 9,909 → 11,182 (sudoku_race 10,902; apex_ns 10,748)
- 17_clue: 10,940 → 12,773 (sudoku_race 12,658; apex_ns 12,129)
- serg: 14,634 → 15,392 (sudoku_race 14,876)

props kinds (L1), apex / apex_cm / sudoku_race:
- conflict: 1,336 / 1,900 / 2,364; apex_cmu 742
- unique: 7,759 / 8,369 / 8,368
- multi: 28,407 / 29,893 / 27,159
- loose: 20,213 / 21,363 / 20,615
- deep0: 8,549 / 9,615 / 9,423
- full: 1,665 / 1,077 / 1,195
- fullbad: 1,272 / 944 / 1,061

### Per phase (front end alone, measured with a scratch driver)
Sweeps and logic steps per puzzle match the analyst's counts for Sudoku Race (the port is faithful):
- kaggle: 4.55 sweeps, 0.00 logic steps. Front end 1,620 instructions in total: load about 110, about 315 per sweep, output about 75. The analyst's table has apex at 1,782 in propagation alone.
- gen: 1.52 sweeps, 0.10 logic steps; front end 786.
- unbiased: 11.71 sweeps, 3.98 logic steps; front end 6,544, of which logic 2,847. 54% of puzzles are handed over.
- 17_clue: 17.19 sweeps, 6.99 logic steps; front end 10,097, of which logic 4,070 (579 per call). 24% handed over.
- serg: 2.75 sweeps, 1.78 logic steps; front end 2,733 (logic 1,045), plus the duplicate test `fixed_consistent` 208 (about 115 per call) and the converter to `Boards` 306 per hand-over. The converter was 534 per call before I rewrote it to take two rows at a time through bytes.

### Where the speed comes from
On unbiased and 17_clue, `apex_cm` executes 13-17% more instructions than `apex` and is still 10-15% faster. That means roughly 1.3x more instructions per cycle, consistent with the analyst's llvm-mca model: about 3.3 instructions per cycle for this sweep against 2.4 for apex's per-register round, which is limited by dependency chains. There is no PMU on this VM. I did not run llvm-mca myself, because the gap to the rival is closed.

## Decision-log entries (ready to paste)
- **D-front-A (naked singles first in apex's own representation, `apex_ns`).** Rounds that only apply placements and count candidates; `band_logic` runs only when such a round places nothing. Measured before the merges, portable, kaggle: 2,507 → 2,260 instructions, 0.249 → 0.191 µs (−23%); gen −23% (0.196 → 0.151). unbiased −3% and 17_clue −5% in time, but +7% and +10% instructions (more rounds). serg about −5% in both builds. It closed about 70% of the kaggle and gen gap and almost none on unbiased and 17_clue. Superseded by apex_cm, kept as a variant. Wasm-compatible, since it is generic over `Reg`.
- **D-front-B (cell-major front end, `apex_cm`, `engine/src/apex/cells.rs`).** Ported from Sudoku Race (MIT): one 9-bit mask per cell in 16-bit lanes, naked-single sweeps updated band by band, `logic()` (hidden singles plus transversal locked candidates) only on a stall, run to a fixpoint (no GRID_LIMIT). Not ported: routing, clue-count exit, restrict_house. Dropped the rival's ASCII adapter (reads and writes ASCII directly). Added a converter to `Boards` (306 instructions) and a test that decided cells do not repeat a digit in a unit, at the first stall and before hand-over. Result: the table above. Kept as a variant and recommended as the default for x86 AVX2+BMI2 builds. The flip is the coordinator's after its own check.
- **D-front-C (duplicate test before the first sweep, `apex_cmu`).** conflict 1,900 → 742 instructions (apex 1,336), but kaggle +143 instructions (+6.9%) and +4-7% time; unbiased, 17_clue, gen and serg are equal within noise. Not chosen as the default: conflict puzzles are a small share of props, and on props as a whole cmu and cm are equal within noise. Revisit if inputs with duplicate clues matter.
- **D-front-D (converter, rejected first version).** 81 × (shift, movemask, pext) per hand-over cost 534 instructions. Replaced by packing two rows into bytes (packus + permute4x64, one pext gives 18 bits): 306.
- **Failed on the way:** the first port wrote 255 bytes in the solution. Entry 0 of the output lookup must be 0, because it is also the lookup of every high byte; otherwise packus saturates. Caught by the harness ("wrong") and fixed.

## Correctness
- `cargo test --release` passes in both builds (x86-64-v3 and native) on the final merged tree (767d2df): lib 2, apex 4, golden 5. The apex tests include the new `cell_major_front_end_outcomes_are_proofs`, which checks props, mixed and both transformed sets: Solved only with the unique golden solution, Contradiction only with 0 solutions, Stuck keeps the golden digit in every cell and the decided flags are correct. The hand-over test now also runs `apex_ns`, `apex_ns_fr_m6`, `apex_cm`, `apex_cm_fr_m6`, `apex_cm_fr_o81_m0_b1000000`, `apex_cm_nob` and `apex_cmu`.
- Full differential (copy of `differential_apex.sh` with solvers apex and apex_cm, permuted flavour for both, on copies of the merged binaries): "132 runs 0 not ok"; 7,734,954 solves each for tuned, portable and permuted, for both apex and apex_cm. The same differential also passed before the second merge (132 runs, 0 not ok). Output: /tmp/claude-0/s/643369357025/scratchpad/round2/front_diff.jsonl
- Wasm: `engine/build_wasm.sh`, then `cd engine/npm && node test.mjs`: "268104 checks passed". The rebuilt .wasm files were reverted, not committed. `cells.rs` is cfg-gated to x86_64 + avx2 + bmi2; `naked.rs` also compiles for wasm32.

## Branch and merge notes
- Branch `wt-front`, not pushed.
- `git log --oneline 267bd08..HEAD --first-parent`:
- 767d2df Merge claude/ecstatic-hawking-jdqwoj (template elimination default); apex_cm passes the clue count to stage 3's template gate
- d2a9675 apex_cm: converter two rows at a time (534 → 306)
- fe6b7e0 apex_cmu: duplicate-clue test before the first sweep (variant)
- 3fd690e apex_cm: fix output lookup; tests
- 502c391 Merge claude/ecstatic-hawking-jdqwoj (new stage 2)
- 9380827 apex: cell-major front end (WIP)
- f06e1e1 apex: naked-singles-first rounds as apex_ns; dispatch stub
- Merged base: 2ee895a. The coordinator branch has moved past it since (AVX2 front.rs rewrite); I have not merged that.
- Lines touched outside the new files (`cells.rs`, `naked.rs`), against 2ee895a:
- `engine/src/apex/front.rs`: 2 lines, `mod xo` → `pub(crate) mod xo` (x86 and wasm copies). This can conflict with the AVX2 rewrite; resolve by keeping `xo` crate-visible.
- `engine/src/apex/mod.rs`:
  - `pub mod naked;` and the cfg'd `pub mod cells;`
  - new Config field `front: u8` (3 doc lines) and `front: 0` in DEFAULT
  - `DEFAULT_RULE` const
  - in `solve`: a cfg'd `if self.cfg.front >= 2 { return cells::solve(...) }`, and `node.run()` → `if self.cfg.front == 1 { naked::run(&mut node) } else { node.run() }`
  - variant parser: `apex_ns*` / `apex_cm*` prefix handling (3 lines) and the tokens `ns`, `cm`, `cmu`
  - one doc line
- `engine/tests/apex.rs`: the new test plus 7 variant names.
- Merge risk: `cells::solve` duplicates `ApexWith::solve`'s stuck path (stage 2 gate, jcz, stage 3, and the template clue count). If stage 2/3 gates change in mod.rs, mirror them there. It reads private fields from the child module, so no refactor of mod.rs was needed.
- Licence: `cells.rs` carries the MIT notice (Copyright (c) 2026 Jaykob Detar) and says what was taken from where (`packed_cells.hpp`; `gridwave_bridge.cpp` lines 17-100, 280-298 and 321-364). Add `engine/LICENSE-sudoku-race` with the MIT text from `third_party/competitors/sudoku-race/LICENSE-MIT`. No BSD-2 parts were taken.
- What a WebAssembly (simd128) version would need: a row is 12 × 16-bit lanes, so two v128 per row (or a row-pair layout).
- `whole()` and `permute4x64` (rotating box groups) become `i8x16_shuffle` across the two halves.
- pshufb → `i8x16_swizzle`; `mullo_epi16` → `i16x8_mul`.
- `pext` (`row_bits`, converter, decided cells) → `i8x16_bitmask` plus scalar compaction or a small table.
- `testz` → `v128_any_true`; `blendv` → `v128_bitselect`.
- Expect about 1.5-2x the instructions per sweep. Unmeasured.

Scripts and raw results are in /tmp/claude-0/s/643369357025/scratchpad/round2/front/ (merged-tree timing summary: summary_merged.txt; earlier: summary_v1.txt, summary_v2.txt).
