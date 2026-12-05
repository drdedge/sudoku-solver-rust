# bench — the benchmark harness

One timing boundary for every solver: our Rust engines, C/C++ solvers through tdoku's
benchmark ABI, and Rust rivals through small adapters. `BENCHMARK.md` at the repository root
holds the current standings; this file says how they are produced and how to reproduce them.

## Reproduce everything

```bash
bench/scripts/fetch_data.sh            # tdoku @ af42618 into third_party/, datasets, sha256 check
bench/scripts/build_tdoku.sh           # tdoku's own run_benchmark (gcc, clang, clang x86-64-v3) + comparison-solver archives
bench/scripts/fetch_competitors.sh     # hydrosudoku, fastdoku, tdoku PR #14 at pinned commits
cargo build --release -p sbench        # the harness alone (our engines only)
bench/scripts/make_golden.sh           # golden answers for every dataset; verifies frozen hashes
bench/scripts/build_field.sh all       # whole-field binary, tuned and portable flavours
bench/scripts/differential.sh          # every puzzle, both modes, vs C++ tdoku and rivals
bench/scripts/run_native.sh full tuned top      # native tables (see the script header for sets)
PERMUTE=20261205 bench/scripts/run_native.sh full tuned top
bench/scripts/run_native.sh full portable top
bench/scripts/run_tdoku_bench.sh       # the same solvers in tdoku's own harness, for cross-checking
bench/scripts/setup_web.sh && bench/scripts/run_web_all.sh   # browser tables (bench/web/TOOLCHAIN.md)
python3 bench/scripts/report.py bench/results/native_full_tuned.jsonl   # markdown tables
```

Everything under `third_party/` is fetched, never committed. The comparison archives contain
GPL, AGPL, non-commercial and unlicensed code (`third_party/LICENSES.md`): they are linked
into local benchmark binaries only.

## What is measured

- **Unit of work**: one call `solve(puzzle, limit)` on an 81-character ASCII puzzle, returning
  the number of solutions found up to `limit` and (where the solver supports it) the first
  solution as 81 ASCII digits. Parsing the string and writing the solution are inside the
  timed region for every solver, as in tdoku's `run_benchmark`.
- **Two modes, never compared with each other**: `limit 1` = first solution; `limit 2` =
  uniqueness proof (find a solution and prove there is no second one). Every table is one
  mode.
- **"Returns solution"** is recorded per row. Upstream tdoku, hydrosudoku and fastdoku return
  no grid at limit 2 for a puzzle with exactly one solution; our engines always return the
  first solution. Rivals are run the way their own benchmark binaries run them.
- **Metrics**: µs/puzzle and puzzles/s from whole passes over the puzzle list: median and
  best of N timed passes (default 15, at least 1 s in total) after a qualification pass and
  3 warm-up passes. The qualification pass also times every puzzle on its own, giving the
  per-puzzle p50/p90/p99/max stored in each row (single-puzzle latency).
- **Guesses, two ways**: `branch_nodes` (search nodes at which the solver had to branch;
  tdoku's `num_guesses`) and `candidates_tried` (alternatives explored; engine.js's
  `guesses`). Foreign solvers report their own counter; its definition is in the row
  (`guess_def`) and in `bench/ffi/solvers.txt`.

## How a row is produced

`sbench run` starts one child process per (solver, dataset, mode); a crash, a hang or an
`abort()` in one solver costs one row. The child (`sbench worker`):

1. pins itself to one core (default 3; nothing else is scheduled there by convention, and
   every timing command in this repository takes `flock /tmp/sudoku-bench.lock` first);
2. loads the puzzles and the golden answers into memory (stride sample if `--n` caps the set,
   so hard and easy regions of a file are represented in proportion);
3. qualification pass: solves every puzzle once, timing each, and **validates every answer**:
   the count must equal the golden count clamped to the limit; a returned grid must pass an
   independent referee (`engine/src/grid.rs`: each row, column and box a permutation, clues
   respected) and, for puzzles with exactly one solution, equal the golden grid. A watchdog
   thread on another core kills the worker if one puzzle exceeds `--timeout-ms` (default 2 s):
   the row is reported as `timeout` with the puzzle index, not silently dropped;
4. warm-up passes, then timed passes. The clock brackets the whole pass and nothing else;
   outputs are validated again after the clock stops, on every pass;
5. prints one JSON line: timings of every pass, per-puzzle percentiles, guess statistics,
   whether solutions were returned, and the environment (CPU model and flags, kernel, rustc,
   RUSTFLAGS, cargo profile, target features, build tag, git commit and dirty flag, FFI
   compiler flags).

Any status other than `ok` (`wrong`, `timeout`, `crash`, `unsupported`) blocks that row from
every table: correctness gates results.

`--permute <seed>` applies a random validity-preserving transformation to every puzzle (digit
relabelling, row/column permutations within bands/stacks, band/stack permutations, transpose)
and the same transformation to its golden answer. It answers "is this solver tuned to the
orientation of the benchmark files?"

## Datasets

tdoku's files, unchanged, checked against `bench/data/SHA256SUMS`:

| file | puzzles | content |
|---|---:|---|
| puzzles0_kaggle | 100,000 | easy, unique solution, no guessing needed |
| puzzles1_unbiased | 1,000,000 | uniformly sampled minimal puzzles, unique |
| puzzles2_17_clue | 49,158 | all known 17-clue puzzles, unique |
| puzzles3_magictour_top1465 | 1,465 | hard, unique |
| puzzles4_forum_hardest_1905 | 2,135,371 | hard, unique |
| puzzles5_forum_hardest_1905_11+ | 48,766 | hardest subset of the above, unique |
| puzzles6_forum_hardest_1106 | 375 | hardest, unique |
| puzzles7_serg_benchmark | 10,000 | all have several solutions |
| puzzles8_gen_puzzles | 500,000 | 486,451 with no solution, 763 unique, 12,786 with several |

plus two of ours, committed with their golden answers:

- `bench/data/mixed` (11,840 unique puzzles): 2,000 stride-sampled from each of datasets
  0, 1, 2, 4, 5 and all of 3 and 6 (seed 20261205). One number for "typical mixed load".
- `bench/data/props` (10,502 puzzles; kinds in `props.kinds`, generator `src/props.rs`):
  1,500 each of `unique` (random valid grid, clues removed while the solution stays unique),
  `loose` (random grid with k random clues kept), `conflict` (two equal clues in one unit),
  `deep0` (a unique puzzle with one clue changed so that it has no solution but no direct
  conflict), `full` (81 clues), `fullbad` (complete but invalid grid), and 1,502 `multi`
  (several solutions, including the empty grid). By answer: 3,714 with no solution, 3,469
  unique, 3,319 with several. Used by the golden tests.

Golden answers (`bench/golden/`): `<81-char solution or zeros> <count with limit 2>` per
puzzle, produced by the `faithful` engine, cross-checked by the referee, frozen by hash
(`bench/golden/SHA256SUMS`), and confirmed by `differential.sh` against C++ tdoku.

## Layout

- `src/lib.rs` — the harness (`sbench` library + `main.rs`); subcommands `run`, `worker`,
  `golden`, `props`, `mix`, `solve`, `env`, `solvers`. Research crates link it and register
  extra engines with `sbench::cli_main` / `cli_main_with` (`research/template`).
- `src/ffi.rs`, `ffi/solvers.txt`, `build.rs` — C/C++ solvers behind tdoku's signature.
- `scripts/` — fetch, build, run, report. `scripts/patches/` — the two benchmark-only
  patches applied to copies of tdoku sources.
- `web/` — the browser harness (`web/TOOLCHAIN.md`, `web/COMPETITORS.md`).
- `results/` — raw JSON lines and logs; `results/tdoku_harness_notes.md` documents what
  tdoku's own `run_benchmark` measures.
