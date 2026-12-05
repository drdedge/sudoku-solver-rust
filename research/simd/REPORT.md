# research/simd: how much machine-level speed is left, especially on easy puzzles

Date 2026-12-05. Machine: the shared 4-core VM (Intel Xeon @ 2.30 GHz, AVX2 and AVX-512 F/BW/VL/VBMI2/GFNI). Everything lives in `research/simd/`.

## Result first

A round-based SIMD front end solves every kaggle puzzle without the search engine in 2.08 rounds and 2,242 instructions (AVX2). It uses no worklist and no tables; the 9x9x9 candidate cube sits in 3 ZMM, 5 YMM or 9 XMM/v128 registers. `tdoku_port` needs 7,811 instructions and `hydrosudoku` 4,493. Simulated branch mispredictions per puzzle are 1.0, against 28.7 and 7.8.

| dataset, limit 2, locked | tdoku_port µs | hydrosudoku µs | front end µs (engine) | ratio vs tdoku_port | instruction ratio (AVX2) |
|---|---:|---:|---|---:|---:|
| 0_kaggle (series v3) | 0.827 | 0.713 | 0.184 (`fe_z4`), 0.201 (`fes_y2`) | 0.22, 0.24 | 0.29 |
| 2_17_clue (v3) | 2.812 | 1.661 | 1.259 (`fes_z4`), 1.397 (`fes_y2`) | 0.45, 0.50 | 0.64–0.72 |
| 1_unbiased (v3) | 3.062 | 2.091 | 1.477 (`fes_z4`), 1.539 (`fes_y2`) | 0.48, 0.50 | 0.75–0.79 |
| 8_gen_puzzles (v3) | 0.367 | 0.267 | 0.192 (`fes_z4`), 0.194 (`fe_y2`) | 0.52, 0.53 | 0.45–0.49 |
| 7_serg (v4) | 1.723 | 1.737 | 1.743 (`fesd_y2`) | 1.01 | 0.95–0.97 |
| 6_1106 (v4, best-of) | 60.33 | 57.59 | 60.52 (`feid_y2`) | 1.00 | 0.996 |

Verdicts:
- Idea 1 (front end): CONTINUE.
- Idea 2 (tdoku's initialisation): answered; its fix is idea 1 plus state injection; CONTINUE.
- Idea 3 (batch across puzzles): measured; KILL for the engine.
- Idea 4: branch-free rounds CONTINUE (they are idea 1); skip-stable registers KILL; undo trail KILL; table shrinking KILL.
- Idea 5 (wasm): CONTINUE.
- Idea 6 (GPU): KILL.

## How to read the numbers

- **Locked timings.** `flock /tmp/sudoku-bench.lock <binary> run ...` (worker pinned to core 3), tuned build (`-C target-cpu=native`), 5 passes, min 300 ms. Every row has harness status "ok". `tdoku_port` and `hydrosudoku` are in every invocation.
- **Noise.** The machine was loaded by several agents throughout. The same code measured `tdoku_port` on serg limit 2 at 1.68, 1.72 and 2.12 µs in three invocations, and on kaggle at 0.83 and 1.03 µs. Only ratios inside one row are usable, and a single row can still be off by 10–20%. Where series disagree, both are shown. Instruction counts are the stable evidence.
- **Instruction counts.** callgrind `--branch-sim=yes` on the portable build (`-C target-cpu=x86-64-v3`, AVX2; valgrind has no AVX-512). Per puzzle = (run with n=3000 minus run with n=1000) / 2000, which removes process start and dataset parsing. "Mispredictions" are simulated conditional plus indirect.
- **Brief's kaggle figure.** With this method `tdoku_port` costs 7,811 instructions per kaggle puzzle. The brief's ~15,100 does not reproduce; a single run divided by n includes start-up and parsing.
- **Limits** are never mixed; every table states limit 2 or limit 1.
- **Nodes** for the `fe*` engines = back-end `branch_nodes` plus front-end search nodes (binary decisions on a two-candidate cell).
- **hydrosudoku adapter.** It returns a solution only at limit 1; at limit 2 it only counts. The `fe*` engines and `tdoku_port` write the solution at both limits, so limit-2 comparisons slightly favour `hydrosudoku`.
- **Engine revisions.** `rs-v2` and `rs-v3` were built against `engine/` at 217d6ce; `rs-v4` and `rs-v5` at c7228c8. `tdoku_port` node counts are identical in all of them.
- **hydrosudoku cross-check.** The scout's binary `target/competitors-tuned/release/competitors`, on kaggle limit 2 in one locked invocation (`out/ref-competitors.log`), gave `tdoku_port` 0.837 µs, `hydrosudoku` 0.609 (best 0.557) and `fastdoku` 0.506. That matches `hydrosudoku` in my binary (0.565–0.713, best 0.558–0.559). The brief's 0.455 did not reproduce today.

## Prototype, build and run commands (shared by all ideas)

Crate `research/simd` (package `research-simd`, own workspace):

| file | content |
|---|---|
| `src/fe.rs` | The front end. Register trait `Reg` with back ends `X1` (SSE, 1 digit per register, 9 registers), `Y2` (AVX2, 2 digits, 5 registers), `Z4` (AVX-512, 4 digits, 3 registers), `W1` (wasm simd128, 9 registers). The round (`apply`, `band_logic`, `complete`); `Node::{root, run, place, remove, store, load}`; `slices` (parse) and `format` (write). |
| `src/solver.rs` | `Fe<R, NR, B: Back>`: front end, optional bounded search on the front-end state, hand-off through trait `Back`. `ClueBack` turns decided cells into clues for `tdoku_port`. |
| `src/tdoku_instr/` | Copy of `engine/src/tdoku` (BSD-2 port of tdoku) with counters (feature `tdcount`), `init` split into `init_clues_only` / `init_cascade`, and the state injection `inject` + `Tdoku::solve_boards`. |
| `src/batch.rs` | Idea 3: the same round with one digit of N different puzzles per register. |
| `src/main.rs` | Harness registration, `InjBack`, and the subcommands `festats`, `tdstats`, `fixed`, `batch`, `quick`. |
| `src/hydro_adapter.rs` | hydrosudoku adapter (copy of the one in `research/competitors`). |
| `wasm/` | cdylib with `tdoku_port`, `fe_w1`, `fes_w1` and hydrosudoku's scalar band engine; `bench.mjs` times them in Node. |
| `run_timing.sh`, `run_timing_inject.sh`, `run_wasm_timing.sh`, `tabulate.py` | The locked series and the table generator. |
| `out/` | Every raw result quoted here (`*.jsonl`, `*.log`, `callgrind-*.txt`, `festats-v3.txt`, `validation-v*.txt`). |

Engines registered with the harness:

| name | registers | hand-off | front-end search |
|---|---|---|---|
| `fe_x1`, `fe_y2`, `fe_z4` | 9 XMM / 5 YMM / 3 ZMM | clues to `tdoku_port` | none |
| `fes_x1`, `fes_y2`, `fes_z4` | as above | clues to `tdoku_port` | budget 16 nodes, at most 50 open cells, at least 6 cells decided beyond the clues |
| `fei_y2` | 5 YMM | state injection through `box_restrict` | none |
| `feid_y2`, `feid_z4` | 5 YMM / 3 ZMM | direct state injection | none |
| `fesd_y2`, `fesd_z4` | 5 YMM / 3 ZMM | direct state injection | as `fes_*` |
| `tdoku_instr` | – | the instrumented copy alone | – |
| `tdoku_port`, `hydrosudoku` | – | references | – |

`*_z4` falls back to the YMM code when the build has no AVX-512.

```sh
cd /home/user/sudoku-solver-rust
T=target/research-simd; D=third_party/tdoku/data
# tuned build (AVX-512): all locked timings
RUSTFLAGS="-C target-cpu=native" taskset -c 0-2 cargo build --release \
  --manifest-path research/simd/Cargo.toml --target-dir $T/tuned
# portable build (AVX2): all instruction counts
RUSTFLAGS="-C target-cpu=x86-64-v3" taskset -c 0-2 cargo build --release \
  --manifest-path research/simd/Cargo.toml --target-dir $T/v3
# box/band update counters
RUSTFLAGS="-C target-cpu=x86-64-v3" taskset -c 0-2 cargo build --release --features tdcount \
  --manifest-path research/simd/Cargo.toml --target-dir $T/v3cnt
# wasm (simd128)
(cd research/simd/wasm && RUSTFLAGS="-C target-feature=+simd128,+bulk-memory,+sign-ext,+nontrapping-fptoint" \
  cargo build --release --target wasm32-unknown-unknown --target-dir ../../../target/research-simd/wasm)

B=$T/tuned/release/research-simd      # snapshots used for the record: $T/bin/rs-v2 .. rs-v5
# validation (harness worker; status must be "ok")
$B worker --solver fesd_y2 --dataset bench/data/props --golden bench/golden/full/props.sol \
  --limit 2 --cpu 2 --passes 1 --min-time-ms 1 --warmup 1 --warmup-ms 1
# node counts
taskset -c 0-2 $B solve --solver fesd_y2 --dataset bench/data/props --limit 2 --quiet
# locked timing series (one flock per dataset, each under 60 s)
research/simd/run_timing.sh        $T/bin/rs-v3 v3   # tdoku_port,hydrosudoku,fe_y2,fe_z4,fes_y2,fes_z4
research/simd/run_timing_inject.sh $T/bin/rs-v4 v4   # tdoku_port,hydrosudoku,fes_y2,fei_y2,feid_y2,fesd_y2,fesd_z4
python3 research/simd/tabulate.py v2 v3 v4 v4b       # the tables below (median and best-of)
# instruction counts
valgrind --tool=callgrind --branch-sim=yes $T/v3/release/research-simd solve --solver fe_y2 \
  --dataset $D/puzzles0_kaggle --limit 2 --quiet --n 3000
# front-end coverage, tdoku's update counts, fixed cost, batch, wasm
$B festats --dataset $D/puzzles1_unbiased --n 50000 --limit 2 --budget 16 --open 50
$T/v3cnt/release/research-simd tdstats --dataset $D/puzzles0_kaggle --n 20000
valgrind --tool=callgrind $T/v3/release/research-simd fixed --dataset $D/puzzles0_kaggle --n 3000
flock /tmp/sudoku-bench.lock taskset -c 3 $B batch --dataset $D/puzzles0_kaggle --n 100000 --passes 7
research/simd/run_wasm_timing.sh $T/wasm/wasm32-unknown-unknown/release/research_simd_wasm.wasm
```

Validation (`out/validation-v4.txt`): 200 harness-worker runs, all "ok".
- Engines: `fe_x1`, `fe_y2`, `fe_z4`, `fes_y2`, `fes_z4`, `fei_y2`, `feid_y2`, `feid_z4`, `fesd_y2`, `fesd_z4`.
- Limits: 2 and 1.
- Corpora: `props` (10,502), `mixed` (11,840), kaggle (100,000), 17-clue (49,158), unbiased (50,000), gen_puzzles (50,000), serg (10,000), magictour (1,465), 1905_11+ (2,000), 1106 (375).
- Every locked row below also carries status "ok".

---

## Idea 1: a front end that beats hydrosudoku on easy puzzles

### 1.1 Core idea and sources

The JCZSolve family uses a worklist: pop one changed band, look up its 9-bit mini-row occupancy in a table, update the two other bands and the columns, repeat. This prototype replaces it with rounds in which every rule is evaluated for all 27 (digit, band) words at once, using shifts and boolean logic.

Representation: per digit, three 27-bit band words (bit = 9*row_in_band + column) in one 128-bit "digit lane" `[band0, band1, band2, 0]`. A register holds 1, 2 or 4 digit lanes.

One round (`apply` + `band_logic` + the queue step in `Node::run`):
1. **Apply.** Place the cells decided in the previous round (the clues in round 1): clear the other digits from those cells and the digit from row, box and column.
2. **Closure.** Per (digit, band), keep only mini-rows that take part in one of the 6 row→box arrangements still possible. This is locked candidates in both directions, done with 6 test-and-or steps and no table.
3. **Columns.** Pointing and claiming against the two other bands (lane rotation inside the register).
4. **Row-hidden singles.** After closure and claiming this covers box- and column-hidden singles.
5. **Naked singles.** A carry-save "at least one / at least two" count across the 9 digits.

Cells found in steps 4 and 5 are queued for the next round. A contradiction is a zero band word or a cell without candidates. When every cell is decided the grid is verified (`complete`: every digit in every row, box and column).

Two further rules:
- `FINISH_EARLY`: when a round's queue completes the grid, the queued assignment is verified directly and the round that would merely apply it is skipped.
- Stuck (nothing changed): the caller gets the candidate boards and the mask of decided cells.

Sources and licences:
- **tdoku**, T. Dillon, BSD-2-Clause, https://github.com/t-dillon/tdoku and the write-up https://t-dillon.github.io/tdoku/ (2019). It is the back end; `src/tdoku_instr/` is a copy of the repository's port.
- **hydrosudoku**, https://github.com/tassiovirginio/hydrosudoku (2026-12, BSD-2-Clause; preprint https://zenodo.org/records/24756696), and **fastdoku**, https://github.com/rocketbombs/fastdoku (2026-08, BSD-2-Clause). I read `hydrosudoku/src/subband.rs`, `clue_scan.rs` and `fastdoku/src/jcz.rs` for the band-word representation and the front-end/back-end split. No code is copied except one byte-expansion idiom in the AVX2 `format`, credited in the source.
- **JCZSolve** (zhouyundong_2012; enjoysudoku thread http://forum.enjoysudoku.com/3-77us-solver-2-8g-cpu-testcase-17sodoku-t30470.html, 2012–2013) originated the band-word representation. Its source, fsss2 and rust_sudoku were not opened.
- **Carry-save counting** across bit planes is the Harley–Seal construction (Warren, Hacker's Delight; Muła, Kurz, Lemire, "Faster population counts using AVX2 instructions", 2018).
- This prototype's own: round-based evaluation, the table-free 6-arrangement closure, the 4-digits-per-ZMM layout, the early finish and the state injection.

### 1.2 Why it can beat tdoku and hydrosudoku, and wasm

- **The incumbents are serial.** `tdoku_port` spends 7,811 instructions on a kaggle puzzle that needs no guess: 1,880 in the clue loop and 5,572 in the propagation cascade, with 26.8 mispredictions in the cascade (idea 2). `hydrosudoku`'s worklist spends 4,493 with 7.8 mispredictions. Both are chains of data-dependent branches and table lookups.
- **A round is straight-line code.** It costs about 1,040 instructions (AVX2, 5 registers), with no table and no data-dependent branch inside. kaggle needs 2.08 rounds. The `fixed` subcommand under callgrind gives 79 instructions per puzzle for parse + root + store + format; the rounds are the other ~2,160 (96%).
- **Width is used inside one puzzle.** 9 digits × 3 bands fit 3 ZMM registers, so AVX-512 cuts the register count from 5 to 3, and ternary logic folds two boolean steps into one.
- **wasm simd128 survives.** Every operation is a 32-bit lane shift, boolean, compare, subtract or `i32x4_shuffle`. The rounds need no ternary logic, swizzle or byte popcount (`W1` back end, 9 registers). Measured in idea 5.

### 1.3 Coverage: how many puzzles never reach the search engine

`festats`, tuned build, limit 2 (`out/festats-v3.txt`). "Search" is the bounded search on the front-end state (budget 16 nodes, at most 50 open cells, at least 6 cells decided beyond the clues).

| dataset | n | clues | solved by rounds | contradiction by rounds | stuck | of all: finished by bounded search | handed to back end | rounds/puzzle (no search) | cells decided at hand-off |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 0_kaggle | 50,000 | 33.82 | 100.00% | 0 | 0 | 0 | 0 | 2.077 | – |
| 1_unbiased | 50,000 | 25.67 | 45.01% | 0 | 54.99% | 48.84% | 6.15% | 6.592 | 41.1 |
| 2_17_clue | 49,158 | 17.00 | 76.03% | 0 | 23.97% | 19.23% | 4.74% | 10.235 | 44.7 |
| 8_gen_puzzles | 50,000 | 38.77 | 0.12% | 97.09% | 2.78% | 1.27% | 1.52% | 1.113 | 33.8 |
| 7_serg | 10,000 | 34.75 | 0 | 0 | 100% | 7.84% | 92.16% | 2.397 | 37.2 |
| 3_magictour | 1,465 | 22.10 | 4.10% | 0 | 95.90% | 9.08% | 86.83% | 3.861 | 26.5 |
| 5_1905_11+ | 48,766 | 23.63 | 0 | 0 | 100% | 0 | 100% | 1.305 | 23.6 |
| 6_1106 | 375 | 22.03 | 0 | 0 | 100% | 0 | 100% | 1.784 | 22.5 |
| props | 10,502 | 43.25 | 29.00% | 35.18% | 35.81% | 22.83% | 12.98% | – | 41.1 |

- kaggle round histogram: 0.16% of the puzzles need 1 round, 91.9% need 2, 7.9% need 3.
- Back-end nodes after a clue hand-off equal `tdoku_port`'s to within 1.6%:

| dataset | hand-off nodes | tdoku_port nodes |
|---|---:|---:|
| unbiased | 1.139 | 1.130 |
| 17-clue | 0.579 | 0.570 |
| serg | 7.0449 | 7.0449 |
| magictour | 8.951 | 8.945 |
| 1106 | 110.4427 | 110.4427 |

The front end replaces the initialisation; it does not change the search.

### 1.4 Instructions per puzzle (AVX2 build, limit 2, one binary)

`out/callgrind-final.txt`; simulated mispredictions per puzzle in brackets.

| dataset | tdoku_port | hydrosudoku | fe_x1 | fe_y2 | fes_y2 | fei_y2 | feid_y2 | fesd_y2 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 0_kaggle | 7,811 (28.7) | 4,493 (7.8) | 3,553 (3.1) | 2,242 (1.0) | 2,242 (1.0) | 2,194 (1.0) | 2,194 (1.0) | 2,194 (1.0) |
| 2_17_clue | 19,422 (103.9) | 12,881 (90.6) | 19,596 (37.8) | 13,481 (27.5) | 13,993 (16.3) | 12,651 (23.3) | 12,474 (22.5) | 13,692 (15.7) |
| 1_unbiased | 17,973 (97.8) | 12,727 (81.5) | 19,637 (63.6) | 15,688 (56.8) | 14,128 (17.6) | 14,081 (46.3) | 13,453 (42.6) | 13,864 (16.8) |
| 8_gen_puzzles | 3,240 (6.2) | 1,789 (7.7) | 2,188 (3.7) | 1,556 (2.6) | 1,576 (2.3) | 1,486 (2.3) | 1,457 (2.2) | 1,514 (2.1) |
| 7_serg | 17,038 (85.7) | 13,471 (78.1) | 20,344 (86.5) | 18,950 (83.5) | 18,961 (80.0) | 17,574 (74.4) | 16,212 (68.0) | 16,459 (65.7) |
| 3_magictour | 49,532 (294.9) | 47,180 (371.1) | 53,588 (290.4) | 51,277 (287.6) | 53,993 (278.0) | 49,240 (271.1) | 48,188 (266.0) | 51,297 (259.4) |
| 6_1106 | 466,113 (2,836) | 416,608 (3,075) | 468,927 (2,839) | 467,881 (2,836) | 467,886 (2,837) | 465,826 (2,818) | 464,468 (2,811) | 464,472 (2,811) |

Reading:
- **kaggle.** The YMM front end needs 0.29x of `tdoku_port`'s instructions and 0.50x of `hydrosudoku`'s, with 1/29 and 1/8 of the mispredictions. The SSE variant `fe_x1` (the shape of the wasm build) needs 0.45x of `tdoku_port`.
- **17-clue and unbiased.** `feid_y2` and `fesd_y2` need 0.97x–1.09x of `hydrosudoku`'s instructions with 0.17x–0.52x of its mispredictions, and 0.64x–0.77x of `tdoku_port`'s instructions.
- **serg and hard sets.** The front end decides nothing `tdoku` would not, so only the price of the hand-off counts (1.6).
- **hydrosudoku's back end.** It needs 0.89x of `tdoku_port`'s instructions on 1106 and 0.79x on serg. Not investigated.

`FINISH_EARLY` (`out/callgrind-nofinish.txt`), kept:

| case | off | on | change |
|---|---:|---:|---:|
| kaggle `fe_y2` | 2,419 | 2,263 | −6.4% |
| kaggle `fe_x1` | 4,176 | 3,595 | −13.9% |
| 17-clue `fe_y2` | 13,504 | 13,599 | +0.7% |
| 17-clue `fe_x1` | 21,084 | 19,842 | −5.9% |

### 1.5 Locked wall-clock (tuned build; median µs/puzzle, ratio to `tdoku_port` of the same invocation in brackets)

Series v3 (`rs-v3`):

| dataset | limit | n | tdoku_port | hydrosudoku | fe_y2 | fe_z4 | fes_y2 | fes_z4 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| props | 2 | 10502 | 1.288 | 1.077 (0.84) | 1.550 (1.20) | 1.142 (0.89) | 0.969 (0.75) | 1.016 (0.79) |
| props | 1 | 10502 | 1.385 | 1.086 (0.78) | 0.957 (0.69) | 1.185 (0.86) | 0.894 (0.65) | 0.953 (0.69) |
| 0_kaggle | 2 | 100000 | 0.827 | 0.713 (0.86) | 0.263 (0.32) | 0.184 (0.22) | 0.201 (0.24) | 0.207 (0.25) |
| 0_kaggle | 1 | 100000 | 0.961 | 0.608 (0.63) | 0.209 (0.22) | 0.254 (0.26) | 0.287 (0.30) | 0.196 (0.20) |
| 1_unbiased | 2 | 50000 | 3.062 | 2.091 (0.68) | 1.965 (0.64) | 2.600 (0.85) | 1.539 (0.50) | 1.477 (0.48) |
| 1_unbiased | 1 | 50000 | 2.111 | 1.776 (0.84) | 1.911 (0.91) | 1.686 (0.80) | 1.184 (0.56) | 1.142 (0.54) |
| 2_17_clue | 2 | 49158 | 2.812 | 1.661 (0.59) | 1.364 (0.49) | 1.382 (0.49) | 1.397 (0.50) | 1.259 (0.45) |
| 2_17_clue | 1 | 49158 | 2.248 | 1.924 (0.86) | 1.496 (0.67) | 1.469 (0.65) | 1.178 (0.52) | 1.129 (0.50) |
| 3_magictour | 2 | 1465 | 6.747 | 7.300 (1.08) | 6.831 (1.01) | 7.536 (1.12) | 7.004 (1.04) | 7.593 (1.13) |
| 6_1106 | 2 | 375 | 60.178 | 57.515 (0.96) | 60.521 (1.01) | 65.163 (1.08) | 61.793 (1.03) | 65.610 (1.09) |
| 7_serg | 2 | 10000 | 2.123 | 1.801 (0.85) | 1.829 (0.86) | 2.474 (1.17) | 2.289 (1.08) | 2.097 (0.99) |
| 7_serg | 1 | 10000 | 1.442 | 1.382 (0.96) | 1.629 (1.13) | 2.127 (1.47) | 1.707 (1.18) | 1.819 (1.26) |
| 8_gen_puzzles | 2 | 50000 | 0.367 | 0.267 (0.73) | 0.194 (0.53) | 0.198 (0.54) | 0.203 (0.55) | 0.192 (0.52) |
| 8_gen_puzzles | 1 | 50000 | 0.363 | 0.202 (0.56) | 0.216 (0.60) | 0.190 (0.52) | 0.163 (0.45) | 0.214 (0.59) |

Series v2 (`rs-v2`: the same design before `FINISH_EARLY`), a repeat that shows the noise:

| dataset | limit | tdoku_port | hydrosudoku | fe_y2 | fe_z4 | fes_y2 | fes_z4 |
|---|---:|---:|---:|---:|---:|---:|---:|
| 0_kaggle | 2 | 0.863 | 0.571 (0.66) | 0.227 (0.26) | 0.223 (0.26) | 0.228 (0.26) | 0.241 (0.28) |
| 0_kaggle | 1 | 0.839 | 0.618 (0.74) | 0.222 (0.26) | 0.197 (0.24) | 0.228 (0.27) | 0.250 (0.30) |
| 1_unbiased | 2 | 3.141 | 1.765 (0.56) | 2.001 (0.64) | 2.180 (0.69) | 1.622 (0.52) | 1.628 (0.52) |
| 2_17_clue | 2 | 2.421 | 1.760 (0.73) | 1.391 (0.57) | 1.461 (0.60) | 1.338 (0.55) | 1.428 (0.59) |
| 8_gen_puzzles | 2 | 0.268 | 0.209 (0.78) | 0.172 (0.64) | 0.166 (0.62) | 0.178 (0.66) | 0.160 (0.59) |
| 7_serg | 2 | 1.684 | 1.560 (0.93) | 2.044 (1.21) | 2.108 (1.25) | 2.449 (1.45) | 2.146 (1.27) |
| 7_serg | 1 | 1.771 | 1.373 (0.78) | 1.624 (0.92) | 1.748 (0.99) | 2.243 (1.27) | 1.721 (0.97) |
| 3_magictour | 2 | 7.774 | 7.124 (0.92) | 6.851 (0.88) | 7.389 (0.95) | 7.055 (0.91) | 9.255 (1.19) |
| 6_1106 | 2 | 61.687 | 57.628 (0.93) | 62.900 (1.02) | 65.193 (1.06) | 65.142 (1.06) | 65.876 (1.07) |

Series v4 (`rs-v4`: injection hand-off, and search + injection):

| dataset | limit | n | tdoku_port | hydrosudoku | fes_y2 | fei_y2 | feid_y2 | fesd_y2 | fesd_z4 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| 0_kaggle | 2 | 100000 | 1.026 (best 0.828) | 0.565 (0.55) | 0.203 (0.20) | 0.202 (0.20) | 0.203 (0.20) | 0.207 (0.20) | 0.182 (0.18) |
| 0_kaggle | 1 | 100000 | 1.079 | 0.599 (0.55) | 0.205 (0.19) | 0.202 (0.19) | 0.202 (0.19) | 0.228 (0.21) | 0.181 (0.17) |
| 1_unbiased | 2 | 50000 | 2.471 | 1.738 (0.70) | 1.511 (0.61) | 1.860 (0.75) | 1.591 (0.64) | 1.466 (0.59) | 1.469 (0.59) |
| 1_unbiased | 1 | 50000 | 2.136 | 1.493 (0.70) | 1.237 (0.58) | 1.789 (0.84) | 1.389 (0.65) | 1.186 (0.56) | 1.142 (0.53) |
| 2_17_clue | 2 | 49158 | 2.364 | 1.790 (0.76) | 1.301 (0.55) | 1.448 (0.61) | 1.662 (0.70) | 1.692 (0.72) | 1.258 (0.53) |
| 2_17_clue | 1 | 49158 | 2.406 | 1.588 (0.66) | 1.326 (0.55) | 1.375 (0.57) | 1.285 (0.53) | 1.518 (0.63) | 1.090 (0.45) |
| 7_serg | 2 | 10000 | 1.723 | 1.737 (1.01) | 1.933 (1.12) | 1.775 (1.03) | 2.032 (1.18; best-of 1.00) | 1.743 (1.01) | 1.994 (1.16) |
| 7_serg | 1 | 10000 | 1.453 | 1.372 (0.94) | 1.749 (1.20) | 1.549 (1.07) | 1.450 (1.00) | 1.581 (1.09; best-of 1.00) | 2.055 (1.41) |
| 8_gen_puzzles | 2 | 50000 | 0.277 | 0.212 (0.76) | 0.167 (0.60) | 0.162 (0.58) | 0.159 (0.57) | 0.184 (0.66) | 0.153 (0.55) |
| 8_gen_puzzles | 1 | 50000 | 0.312 | 0.200 (0.64) | 0.163 (0.52) | 0.160 (0.51) | 0.157 (0.50) | 0.156 (0.50) | 0.143 (0.46) |
| 3_magictour | 2 | 1465 | 7.078 | 7.275 (1.03) | 7.018 (0.99) | 6.668 (0.94) | 6.629 (0.94) | 6.834 (0.97) | 7.262 (1.03) |
| 6_1106 | 2 | 375 | 71.099 (best 60.328) | 58.076 | 63.487 | 62.514 | 61.138 (best 60.518) | 61.008 (best 60.274) | 76.078 (best 74.749) |
| props | 2 | 10502 | 1.241 | 1.143 (0.92) | 1.337 (1.08) | 0.966 (0.78) | 1.095 (0.88) | 1.102 (0.89) | 0.989 (0.80) |
| props | 1 | 10502 | 1.190 | 1.142 (0.96) | 0.883 (0.74) | 0.860 (0.72) | 0.818 (0.69) | 0.844 (0.71) | 0.878 (0.74) |

Series v4b (`rs-v4`):

| dataset | limit | n | tdoku_port | hydrosudoku | fe_y2 | feid_y2 | fesd_y2 | fesd_z4 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| 5_1905_11+ | 2 | 600 | 40.636 | 37.181 (0.91) | 38.921 (0.96) | 38.831 (0.96) | 42.282 (1.04) | 41.992 (1.03) |
| mixed | 2 | 11840 | 17.880 | 15.460 (0.86) | 17.966 (1.00) | 17.838 (1.00) | 15.528 (0.87) | 16.863 (0.94) |
| mixed | 1 | 11840 | 9.234 | 8.992 (0.97) | 8.658 (0.94) | 8.612 (0.93) | 8.393 (0.91) | 9.116 (0.99) |

Branch nodes per puzzle at limit 2 (series v4, v4b):

| dataset | tdoku_port | fei_y2 | feid_y2 | fesd_* |
|---|---:|---:|---:|---:|
| unbiased | 1.130 | 1.143 | 1.196 | 1.490 |
| 17-clue | 0.570 | 0.579 | 0.625 | 0.815 |
| serg | 7.045 | 7.045 | 7.055 | 7.035 |
| magictour | 8.945 | 9.098 | 9.169 | 9.723 |
| 1106 | 110.443 | 110.664 | 110.664 | 110.664 |
| 1905_11+ (n 600) | 63.793 | – | 63.890 | 63.890 |
| props | 2.759 | 2.762 | 2.774 | 2.819 |

Best-of tables for all series: `python3 research/simd/tabulate.py v2 v3 v4 v4b`.

### 1.6 The hand-off and its cost

Two hand-offs were built.

1. **Clues** (`ClueBack`; works with today's engine). The decided cells are written as extra clues and `tdoku_port` initialises from scratch.
2. **State injection** (`InjBack`; `inject` in `src/tdoku_instr/mod.rs`). tdoku's search state is built directly from the candidate boards:
   - band configurations from the 9-bit mini-row / mini-column occupancy through two 512-byte tables;
   - cell lanes by an AVX2 transposition of the 9 × 27 bits of a band;
   - triad lanes from the configurations.

   `fei_*` passes each box through `box_restrict`, so tdoku's own logic re-checks everything. `feid_*` installs the boxes as they are.

Cost on puzzles the front end cannot help (instructions per puzzle, AVX2):

| | tdoku_port | clue hand-off `fe_y2` | injection via box_restrict `fei_y2` | direct injection `feid_y2` |
|---|---:|---:|---:|---:|
| 7_serg | 17,038 | 18,950 (+11.2%) | 17,574 (+3.1%) | 16,212 (−4.8%) |
| 3_magictour | 49,532 | 51,277 (+3.5%) | 49,240 (−0.6%) | 48,188 (−2.7%) |
| 6_1106 | 466,113 | 467,881 (+0.38%) | 465,826 (−0.06%) | 464,468 (−0.35%) |

Locked, serg (series v4):
- Clue hand-off (`fes_y2`): 1.12x at limit 2 and 1.20x at limit 1.
- `feid_y2`: 1.00x at both limits (limit 2 by best-of; its median is a noisy 1.18).
- `fesd_y2`: 1.01x at limit 2.
- With injection the front end costs nothing on its worst dataset. `hydrosudoku` stays ahead there (0.94–1.01x).

The direct variant leaves the state short of tdoku's own fixpoint, so the search starts from slightly different states: nodes +0.1% (serg), +0.2% (1106), +2.5% (magictour), +5.8% (unbiased), +9.6% (17-clue) against `tdoku_port`. It still costs fewer instructions than `fei_y2` everywhere.

Correctness of the direct variant. `box_restrict` is skipped, so a box is only as consistent as the front end left it.
- Argument: tdoku visits a box whenever one of its triads changes. A box that is never visited again had all its triads fixed at injection. Every digit of that box is then confined to one mini-row and one mini-column, i.e. one cell, which the front end's fixpoint has already placed (it is a row-hidden single).
- Evidence: 80 worker runs "ok" for `feid_y2`, `feid_z4`, `fesd_y2`, `fesd_z4` on the 10 corpora × 2 limits, including the contradictory and multi-solution corpora.
- A property test of exactly this invariant should accompany the integration. `fei_*` is the fallback and costs 1,362 instructions more per serg puzzle.

### 1.7 Bounded search on the front-end state (`fes_*`, `fesd_*`)

When the rounds stall with few open cells, the engine branches on a two-candidate cell, copies the node (3–9 registers) and runs rounds again. After 16 nodes it gives up and hands the root state to the back end.

- **Coverage.** This keeps 48.8% of unbiased and 19.2% of 17-clue away from the back end (1.3).
- **Instructions.** Unbiased 15,688 → 14,128 (`fe_y2` → `fes_y2`), mispredictions 56.8 → 17.6. 17-clue 13,481 → 13,993, mispredictions 27.5 → 16.3.
- **Locked (v3).** Unbiased limit 2: 0.64 → 0.50 of `tdoku_port`; limit 1: 0.91 → 0.56. `mixed` limit 2 (v4b): 1.00 → 0.87.
- **serg.** The first version lost 1.2x–1.7x because nearly every puzzle burned the budget. The rule "search only if the rounds decided at least 6 cells beyond the clues" cut the searched share to 7.8%.
- **magictour.** The search costs: 51,297 against 48,188 instructions with `feid_y2`; nodes 9.72 against 9.17.
- **Tuning.** The three parameters (16, 50, 6) were chosen on these datasets; there is no hold-out.

### 1.8 Register width: 512 bits help the front end and hurt the back end behind it

- **Easy puzzles.** kaggle limit 2: `fe_z4` 0.184 µs against `fes_y2` 0.201 (v3); `fesd_z4` 0.182 against `fesd_y2` 0.207 (v4). ZMM gives 0.88–0.92x of the YMM time for 0.6x of the registers. 512-bit boolean work runs on 2 ports on Intel cores of this generation; YMM runs on 3.
- **Hard sets,** where the front end decides nothing:

| dataset (series) | tdoku_port | fe_y2 | fe_z4 | fesd_z4 |
|---|---:|---:|---:|---:|
| 1106 (v3) | 60.2 | 60.5 (1.01) | 65.2 (1.08) | – |
| 1106 (v2) | 61.7 | 62.9 | 65.2 (1.06) | – |
| 1106 (v4, best-of) | 60.3 | – | – | 74.7 (1.24) |
| magictour (v3) | 6.75 | 6.83 | 7.54 (1.12) | – |
| serg limit 1 (v4) | 1.453 | – | – | 2.055 (1.41) |

  The front end's own work on a 1106 puzzle is under 0.5 µs. A loss of 3–14 µs therefore means the 256-bit back end runs slower after 512-bit code. `vzeroupper` is emitted. The remaining candidate is the core's 512-bit frequency licence (Downs, "Gathering Intel on Intel AVX-512 Transitions", 2020, cited from memory). I could not isolate it, because hardware counters are unavailable here.
- **Recommendation.** Use the 256-bit front end by default. Use the 512-bit one only when the caller knows the stream is easy, or after measuring on the deployment CPU.

### 1.9 Verdict: CONTINUE

Strongest evidence: kaggle, limit 2, locked, same invocation (v3).
- `tdoku_port` 0.827 µs, `hydrosudoku` 0.713 (best 0.559), `fe_z4` 0.184, `fes_y2` 0.201.
- That is 0.22x–0.24x of `tdoku_port` and 0.26x–0.36x of `hydrosudoku`.
- Instructions: 2,242 against 7,811 and 4,493.

What to build into the engine, in order:
1. `fe.rs` as the first stage of the default solver (YMM variant; XMM/v128 variant for wasm and plain x86-64), with the clue hand-off. No engine change is needed.
2. `Tdoku::solve_boards` (state injection; 1.6 and "Interface" below), to remove the hand-off loss on serg-like inputs.
3. The bounded front-end search with the min-6 rule.
4. An optional ZMM variant behind a "stream is easy" switch.

Expected gain per dataset (time relative to `tdoku_port`, YMM, steps 1–3; ranges are the spread of the locked series):

| dataset | limit 2 | limit 1 |
|---|---:|---:|
| 0_kaggle | 0.20–0.26 | 0.19–0.30 |
| 2_17_clue | 0.50–0.72 | 0.52–0.63 |
| 1_unbiased | 0.50–0.61 | 0.56–0.58 |
| 8_gen_puzzles | 0.55–0.66 | 0.45–0.75 |
| props | 0.75–0.89 | 0.65–0.74 |
| mixed | 0.87 | 0.91 |
| 7_serg | 1.00–1.01 (0.95–0.97 by instructions) | 1.00–1.09 |
| 3_magictour | 0.94–1.04 | – |
| 5_1905_11+ | 0.96–1.04 | – |
| 6_1106 | 1.00 (0.996 by instructions) | – |

Composition. The front end leaves the back end's branching rule untouched. It therefore composes with the volume branching of tdoku PR #14 (now `engine` feature `volume`, commit c7228c8): the two act on disjoint puzzle populations (rounds decide 100% of kaggle and nothing of 1106). Not measured together.

---

## Idea 2: where tdoku_port's time goes on easy puzzles

### 2.1 Question and method

No new algorithm. This is an accounting of `tdoku_port` (BSD-2 port of tdoku; write-up https://t-dillon.github.io/tdoku/, 2019) on puzzles without guesses, to see whether a cheaper initialisation exists. `src/tdoku_instr/` is the engine with `init` split into two non-inlined functions and with counters (`--features tdcount`, subcommand `tdstats`). callgrind attributes instructions to the parts.

### 2.2 Numbers (AVX2 build, limit 2, per puzzle)

| dataset | clue loop | initial cascade | search | total |
|---|---:|---:|---:|---:|
| 0_kaggle (33.8 clues) | 1,880 (1.0 mispredictions) | 5,572 (26.8 mispredictions) | 0 (extract 139, choose 143) | 7,811 |
| 2_17_clue (17 clues) | 971 | 15,045 | 3,039 | 19,422 |
| 7_serg (34.8 clues) | 1,925 | 2,886 | 11,986 | 17,038 |
| 6_1106 (22.0 clues) | together at most 13,400 (2.9%) | | 4,099 per node × 110.44 nodes | 466,113 |

- **The clue loop is already cheap.** About 56 instructions per clue: it ANDs the clue into its box and defers all propagation.
- **The cascade is where a kaggle puzzle is solved.** Per puzzle there are 40.6 `box_restrict` calls (22.5 change something; 32.1 inner fixpoint iterations) and 50.9 `band_eliminate` calls (13.5 change something). So 45% of the box visits and 73% of the band visits find nothing, and the cascade carries 26.8 of the puzzle's 28.7 mispredictions.
- **Hard sets.** Initialisation is at most 2.9% of the work on 1106, so no initialisation trick matters there. One search node costs 4,099 instructions and 24.9 mispredictions. `count_solutions` itself (choice of the branch plus two 480-byte state copies) is 282 of them.

### 2.3 Is there a cheaper initialisation?

Yes, but not inside tdoku's cascade. The round-based front end does the same deductions in 2.08 straight-line rounds (idea 1). For puzzles that still need search, building the state from the front end's boards replaces the clue loop and most of the cascade: serg 17,038 → 16,212 instructions and 17-clue 19,422 → 12,474 with the direct variant.

### 2.4 Verdict: CONTINUE (as part of idea 1)

Strongest evidence: 5,572 of the 7,811 instructions and 26.8 of the 28.7 mispredictions of a kaggle puzzle are the initial cascade. The front end replaces all of it with 2,242 instructions and 1.0 mispredictions. Nothing separate to build.

---

## Idea 3: bit-slicing across puzzles (batch)

This is a different claim category: throughput of a batch, with no per-puzzle latency. It cannot be expressed through `Solver::solve(puzzle, limit, solution)`, so the harness can neither time nor validate it, and it must never share a results table with per-puzzle engines.

### 3.1 Core idea and sources

Classic bit-slicing (Biham, "A fast new DES implementation in software", FSE 1997) gives every SIMD lane to a different problem instance. Here that means the same round as idea 1, but a register holds one digit of N different puzzles (9 registers per batch; N = 1, 2, 4 for XMM, YMM, ZMM). `src/batch.rs` reuses `apply`, `band_logic` and `complete` unchanged. Only the control logic becomes per-lane masks, and a batch runs until its slowest lane is done.

### 3.2 Why it might win, and why it mostly does not

- **The only gain is padding.** Per puzzle and round, the batch needs 9/N register passes. The per-puzzle front end needs ceil(9/N) registers because its last register is partly empty: 3 against 2.25 with ZMM, 5 against 4.5 with YMM.
- **It is paid for with wasted rounds** on lanes that are already finished:

| dataset | rounds, 1 puzzle | per batch of 2 | per batch of 4 |
|---|---:|---:|---:|
| kaggle | 2.078 | 2.154 | 2.284 |
| 17-clue | 10.2 | 11.4 | 12.5 |
| unbiased | 6.6 | 7.9 | 9.1 |

- **wasm:** N = 1, identical to `fe_w1`; nothing to gain.

### 3.3 Numbers

Instructions per kaggle puzzle, AVX2 build (`out/callgrind-batch.txt`):
- Batch of 2 in YMM: 2,283; per-puzzle `fe_y2`: 2,242. That is 1.02x, no gain.
- Batch of 1 in XMM: 3,845; `fe_x1`: 3,553.

Wall-clock, tuned build, limit 2, `batch` subcommand, n 100,000 (`out/batch-v5.log`), in ns/puzzle.
- Method: lock held, `taskset -c 3`, per-puzzle engines and batches interleaved in one process, best of 7 passes.
- This deviates from the harness `run` rule because the harness has no batch API.
- Validation: all batch outputs were compared with `fe_y2`, with 0 mismatching counts or solutions on every dataset.

| dataset | tdoku_port | fe_y2 | fe_z4 | batch of 1 (XMM) | batch of 2 (YMM) | batch of 4 (ZMM) |
|---|---:|---:|---:|---:|---:|---:|
| 0_kaggle | 790.4 | 195.8 | 174.6 | 305.4 | 176.1 | 142.2 |
| 8_gen_puzzles | 257.5 | 167.7 | 157.6 | 235.8 | 171.2 | 172.0 |
| 2_17_clue (n 49,158) | 2,334.4 | 1,331.3 | 1,317.7 | 2,005.1 | 1,445.7 | 1,360.8 |
| 1_unbiased | 2,302.7 | 1,798.9 | 1,894.7 | 2,346.4 | 2,045.1 | 2,091.1 |

- **kaggle.** The ZMM batch of 4 is 1.23x faster than `fe_z4` (0.180x of `tdoku_port`). The YMM batch of 2 is 1.11x faster than `fe_y2`.
- **Every other dataset.** The batch is slower than the per-puzzle front end.
- **Stuck lanes** are re-solved from scratch by `fe_y2` in this prototype. A real implementation would hand each stuck lane's boards to the back end, which at best brings those rows back to the per-puzzle numbers.

### 3.4 Verdict: KILL for the engine and for the benchmark claim

Strongest evidence: with AVX2 the batch needs 1.02x the instructions of the per-puzzle front end on kaggle, its best case. Only all-easy streams gain (1.23x with ZMM, 1.11x with YMM), and only through a batch API that the benchmark does not have. If a `solve_batch` entry point is ever wanted for kaggle-like streams, `batch.rs` is 190 lines on top of `fe.rs`.

---

## Idea 4: branch-free propagation, table fit, mispredictions, state copy vs trail

### 4.1 What was examined

- (a) Propagation without data-dependent branches.
- (b) Skipping registers that cannot change (a "worklist light").
- (c) Whether the lookup tables fit the L1 cache.
- (d) Copying the state at each branch versus an undo trail.

Sources: tdoku's write-up (2019) for the state layout; no external code.

### 4.2 Numbers

**(a) Mispredictions per puzzle** (simulated, AVX2 build, limit 2):

| dataset | tdoku_port | hydrosudoku | fe_y2 | fes_y2 | feid_y2 |
|---|---:|---:|---:|---:|---:|
| 0_kaggle | 28.7 | 7.8 | 1.0 | 1.0 | 1.0 |
| 2_17_clue | 103.9 | 90.6 | 27.5 | 16.3 | 22.5 |
| 1_unbiased | 97.8 | 81.5 | 56.8 | 17.6 | 42.6 |
| 8_gen_puzzles | 6.2 | 7.7 | 2.6 | 2.3 | 2.2 |
| 7_serg | 85.7 | 78.1 | 83.5 | 80.0 | 68.0 |
| 3_magictour | 294.9 | 371.1 | 287.6 | 278.0 | 266.0 |
| 6_1106 | 2,836 | 3,075 | 2,836 | 2,837 | 2,811 |

At 15–20 cycles per misprediction and the nominal 2.3 GHz:
- kaggle: `tdoku_port`'s 28.7 mispredictions are 430–570 of its ~1,900 cycles (0.83 µs), i.e. 23–30%. The front end has 1.0.
- 1106: the 24.9 per node are 370–500 of ~1,250 cycles per node (0.545 µs), i.e. 30–40%. This is the largest single item left in the search engine, and this work did not attack it (4.4).
- Both are estimates: the counts are simulated and the clock is nominal.

**(b) `SKIP_STABLE`.** Skip a register whose band logic was at a fixpoint and that this round's placements do not touch (`out/callgrind-v4.txt`).

| case | instructions | mispredictions |
|---|---|---|
| 17-clue `fes_y2` | 14,129 → 13,774 (−2.5%) | 16.5 → 78.6 |
| 17-clue `fe_x1` | 19,842 → 17,602 (−11%) | 37.6 → 101.6 |
| kaggle `fe_y2` | 2,263 → 2,362 (+4%) | 1.0 → 3.3 |

One unpredictable branch per register and round costs more than the register pass it saves. Left in the source as `const SKIP_STABLE: bool = false`.

**(c) Tables.** `tdoku_port` about 6.5 KB; `hydrosudoku`'s band engine about 9 KB; the front end none (about 1 KB of constants); the state injection 1.6 KB. All fit a 32–48 KB L1 data cache several times over.

**(d) State copy.** tdoku's `State` is 480 bytes (15 YMM loads and 15 stores per copy). `count_solutions`, including the branch choice and two copies, is 282 of the 4,099 instructions per node on 1106 (6.9%). The copies themselves are at most 60 (1.5%). An undo trail would have to log and replay every box and band write of the ~26 box updates per node, so it cannot cost less than 60 instructions per node. The front-end search copies 3–9 registers per node.

### 4.3 Verdicts

- (a) Branch-free round-based propagation: CONTINUE; it is idea 1 (kaggle: 1.0 against 28.7 mispredictions, 0.22x–0.24x of the time).
- (b) Skip-stable registers: KILL (+62 mispredictions per 17-clue puzzle for −2.5% instructions).
- (c) Table shrinking: KILL (largest table set 9 KB; L1 is 32–48 KB).
- (d) Undo trail instead of state copy: KILL (the copies are at most 1.5% of a node).

### 4.4 Not tried

Making tdoku's own search propagation branch-free (the 24.9 mispredictions per node on 1106).
- Reason: time.
- The round-based formulation is not the way to do it. On serg, where every puzzle needs search, rounds on the front-end state lost 1.2x–1.7x against tdoku's incremental box/band updates before the min-6 rule (1.7).
- The main session's wave-propagation experiment (commit 217d6ce, "rejected for search") is the related attempt.

---

## Idea 5: WebAssembly

### 5.1 Core idea

The same front end with the `W1` back end, in front of `tdoku_port`'s wasm build, with the clue hand-off. `W1` uses 9 v128 registers and wasm simd128 only: no ternary logic, no swizzle in the rounds, no byte popcount, no relaxed-simd.

It is compared in one module with:
- `tdoku_port` (wasm simd128);
- `hydrosudoku`'s scalar band engine compiled to wasm (BSD-2). It has no wasm SIMD path and is a complete solver on its own.

### 5.2 Prototype

`research/simd/wasm/`:
- `src/lib.rs` exports `batch_reserve`, `batch_out_ptr` and `solve_batch(engine, n, limit)`.
- `bench.mjs` loads puzzles, times 7 interleaved passes per engine, takes the best, and compares every solution byte with `tdoku_port`.
- Build and run commands are in the block at the top. Node v22.23.5, `taskset -c 3` under the lock (`out/wasm-v1.log`).

Validation. The harness worker cannot run wasm, so validation here is:
- equal solution counts on every dataset;
- 0 differing solution bytes against `tdoku_port` on all unique-solution datasets.

Differences appear only on gen_puzzles and serg, whose puzzles have several solutions or none, so the "first solution" depends on the search order.

### 5.3 Numbers (ns/puzzle, Node, locked, core 3; ratio to `tdoku_port` wasm in brackets)

| dataset | limit | n | tdoku_port wasm | fe_w1 | fes_w1 | hydrosudoku scalar band engine |
|---|---:|---:|---:|---:|---:|---:|
| 0_kaggle | 2 | 50,000 | 1,398.5 | 478.2 (0.342) | 478.8 (0.342) | 807.7 (0.578) |
| 0_kaggle | 1 | 50,000 | 1,399.8 | 474.7 (0.339) | 476.8 (0.341) | 858.4 (0.613) |
| 2_17_clue | 2 | 49,158 | 3,849.6 | 2,816.0 (0.731) | 2,994.9 (0.778) | 2,808.7 (0.730) |
| 1_unbiased | 2 | 50,000 | 5,071.3 | 3,788.2 (0.747) | 3,507.9 (0.692) | 3,646.0 (0.719) |
| 8_gen_puzzles | 2 | 50,000 | 396.1 | 335.8 (0.848) | 346.1 (0.874) | 333.2 (0.841) |
| 7_serg | 2 | 10,000 | 2,802.1 | 3,251.4 (1.160) | 3,379.6 (1.206) | 2,314.5 (0.826) |
| 6_1106 | 2 | 375 | 92,729.7 | 93,153.7 (1.005) | 93,070.7 (1.004) | 147,352.0 (1.589) |

### 5.4 Verdict: CONTINUE

Strongest evidence: kaggle in Node, 478 ns against 1,399 for `tdoku_port` wasm (0.34x) and 808 for `hydrosudoku`'s scalar engine (0.58x).

Other datasets against `tdoku_port` wasm:
- 17-clue 0.73x, unbiased 0.69x–0.75x, gen 0.85x, 1106 1.005x.
- serg is 1.16x–1.21x with the clue hand-off.
- `hydrosudoku`'s scalar engine is level on 17-clue, unbiased and gen, ahead on serg (0.83x), and far behind on 1106 (1.59x).

What to build:
1. `W1` front end + clue hand-off first (kaggle 0.34x).
2. State injection for serg-like inputs. Natively it uses `pext` and an AVX2 transposition; the wasm version needs a shift-based 9-bit extraction and a v128 transposition. Not built.

Limits of the target: 128-bit registers mean 9 register passes per round instead of 5 or 3; there is no ternary logic; every exit test is `v128.any_true` plus a branch. The same algorithm takes 478 ns in Node against 184–263 ns native.

---

## Idea 6: GPU batch solving (assessment only, nothing built)

Published GPU solvers (scout, `research/literature_scout.md` c.10):
- Evaan2001/GPU-Sudoku-Solver (MIT): 1.75M boards/s on a Quadro K1200, propagation only, 99,959 of 100,000 easy boards solved.
- SergioMEV/sudoku_solver: about 2.7M boards/s (class project, easy boards).
- Grinnell CSC213 lab reference: about 2M boards/s (propagation only).
- nurdymuny/sudoky-energy: 260,042 puzzles/s at batch 65,536 on an RTX 5070 Laptop.

None reports 17-clue or hard sets, and none is a complete solver with a uniqueness proof.

For scale: the front end here solves kaggle at 0.18–0.20 µs per puzzle on one shared core, i.e. 5.0–5.4M puzzles/s per core. fastdoku and hydrosudoku claim 21–23M puzzles/s on 16 threads.

A GPU would run exactly the round structure of ideas 1 and 3, which is branch-free and lane-parallel. A much higher easy-board throughput than the published figures is therefore plausible. This is an estimate, not a measurement. The obstacles:
1. The transfer alone is 81 bytes per puzzle in and 81 out.
2. Puzzles that need search have data-dependent depth. They would have to be compacted and finished on the CPU, or with a much slower GPU DFS.
3. It is a batch-throughput claim like idea 3, not a per-puzzle one.
4. It does not exist in the browser target without WebGPU.

Verdict: KILL for this project. No published GPU number threatens a CPU claim.

---

## Interface the front end needs from the search engine (for integration into `engine/`)

### A. Works today, no engine change: clue hand-off

```rust
// front end (fe.rs), generic over R: Reg with NR registers (Y2/5, Z4/3, X1/9, W1/9)
let s: [X; 5] = fe::slices(puzzle);            // clue cells + 4 bit-slices of the clue value
let mut node = Node::<R, NR>::root(&s);        // all candidates, clues queued
let (outcome, ones, rounds) = node.run();      // Outcome::{Solved, Contradiction, Stuck}; ones = decided cells
// Solved:        node.store(&mut boards); fe::format(&boards, fe::allx(), b'0', solution); return 1
//                (for every limit >= 1: all deductions are forced, so the solution is unique)
// Contradiction: return 0
// Stuck:         node.store(&mut boards); fe::format(&boards, ones, b'0', &mut aug);
//                return engine.solve(&aug, limit, solution);      // any `Solver`
```

- Needed from the engine: only `Solver::solve`.
- Input: any byte other than `'1'..='9'` is a blank. `aug` uses `'0'` for blanks.
- `Stats` of the combination = the engine's, plus the front-end search nodes if the bounded search is enabled.

### B. To be added: state hand-off

Prototype: `Tdoku::solve_boards` in `src/tdoku_instr/mod.rs`, from `CONFIG_ELEMS` to the end of the file.

```rust
/// boards[d][band]: bit (9*r + c) set <=> digit d+1 is still a candidate of the cell in row
/// 3*band + r, column c. boards[d][3] == 0 and boards[9..12] == 0 (64-byte aligned, 192 bytes).
#[repr(C, align(64))]
pub struct Boards(pub [[u32; 4]; 12]);

impl Tdoku {
    /// Count the solutions (up to `limit`) of the candidate grid and write the first one.
    /// direct = false: every box goes through box_restrict (no precondition).
    /// direct = true:  precondition: the boards are a fixpoint of the front end (no empty
    ///                 band word, every cell has a candidate, no pending single).
    pub fn solve_boards(&mut self, boards: &[[u32; 4]; 12], direct: bool,
                        limit: u32, solution: &mut [u8; 81]) -> u32;
}
```

`solve_boards` works on the engine's private `State`. These must stay reachable from wherever it lives: `State::new`, `Band::configurations`, `State::boxen`, `configurations_to_positive_triads`, `positive_triads_to_box_candidates`, `box_restrict`, `count_solutions`, `extract_solution`, and the `V8`/`V16` wrappers.

Steps:
1. `let mut state = State::new();` All `eliminations` stay zero: nothing is pending.
2. **Horizontal bands.** For band b and digit d, with `w = boards[d][b]`, the 9-bit mini-row occupancy is `pext(w | w >> 1 | w >> 2, 0o111_111_111)` (bit 3*row + box).
   - `CFG_BY_ELEM[occ]` is the 6-bit set of configurations whose three mini-rows are all occupied.
   - `acc |= SPREAD6[set] << d` builds the six 9-bit lanes in one u64.
   - `state.bands[0][b].configurations = fields_to_configs(acc)`.
3. **Vertical bands.** The same from the column occupancy `(w | w >> 9 | w >> 18) & 0x1ff` of the three bands (3 bits per band and stack; bit 3*band + column), through `CFG_BY_PEER`, into `state.bands[1][stack].configurations`.
4. **Boxes.** Per band:
   - transpose the 9 words × 27 bits into 27 cell lanes of 9 bits (AVX2: broadcast the word, test against one bit per 16-bit lane, OR in `1 << d`);
   - gather the 9 cells of each box into its 4x4 layout (`BOX_GATHER`);
   - set the 6 triad lanes and lane 15 to `0x1ff`;
   - AND with `positive_triads_to_box_candidates(h_triads_of_this_box, 0)` and `positive_triads_to_box_candidates(v_triads_of_this_box, 1)`.
5. `direct`: `state.boxen[bx] = cand`. Otherwise: `if !box_restrict::<0>(&mut state, bx, cand) { return 0 }`.
6. `self.count_solutions(&mut state)`; if a solution was found, `extract_solution`.

Tables: `CFG_BY_ELEM`, `CFG_BY_PEER` (`[u8; 512]`), `SPREAD6` (`[u64; 64]`), `BOX_GATHER` (`[[u8; 16]; 3]`); 1,584 bytes, all `const fn`-generated. x86 needs BMI2 (`pext`, part of x86-64-v3) and AVX2. A wasm/scalar version of steps 2–4 is still to be written.

The prototype expresses the composition as:

```rust
pub trait Back {
    fn new() -> Self;
    fn solve(&mut self, state: &Boards, ones: X, limit: u32, solution: &mut [u8; 81]) -> u32;
    fn stats(&self) -> Stats;
    fn reset_stats(&mut self);
}
pub struct Fe<R: Reg, const NR: usize, B: Back = ClueBack> { /* budget, max_open, min_new, ... */ }
```

`ClueBack` (A, `src/solver.rs`) and `InjBack<const DIRECT: bool>` (B, `src/main.rs`) are the two implementations.

### C. Notes for the integration

- **Dispatch.** The front end selects its register type at compile time (`cfg(target_feature)`). For one binary with run-time dispatch, instantiate `Fe<Y2, 5, _>` / `Fe<Z4, 3, _>` inside `#[target_feature(enable = ...)]` wrappers. Every function in `fe.rs` is `#[inline(always)]`.
- **Width.** Use the YMM variant in front of the 256-bit back end (1.8).
- **Bounded search.** It needs nothing from the engine: `Node` is `Copy`, and it uses `place`/`remove` + `run`. Parameters: budget 16, at most 50 open cells, at least 6 cells decided beyond the clues (env overrides `FE_BUDGET`, `FE_OPEN`, `FE_MINNEW` exist in the prototype only).
- **Tests.** Add a property test for the direct injection (1.6) and for "solved by rounds implies unique" to the engine's own tests. The harness already covers both on 10 corpora.
- **Still available, not used here:** PGO, and the engine's `volume` branching behind the hand-off.

## Caveats and things not done

- **Timing noise** (see "How to read the numbers"). Several rows are single invocations, and medians on this machine moved by up to 25% between invocations.
- **Search parameters** (16 nodes, 50 open cells, 6 new cells) are tuned in-sample.
- **Direct injection:** its precondition is argued and tested, not proven. It adds 0.1–9.6% nodes (1.6).
- **wasm:** no state injection, no browser run (Node only), and no limit-1 series except kaggle.
- **Batch (idea 3):** stuck lanes are re-solved from scratch. There is no instruction count for the ZMM batch, because valgrind has no AVX-512.
- **Only this CPU.** The 512-bit penalty in 1.8 is specific to it and not isolated.
- **hydrosudoku's back end** is faster than `tdoku_port` on the hard sets (0.82–0.96x of the time; 0.89x of the instructions on 1106). The cause was not investigated.
- **Volume branching** (`engine` feature `volume`) was not combined with the front end.

