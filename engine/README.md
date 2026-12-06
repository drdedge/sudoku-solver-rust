# engine — Sudoku solvers in Rust, native and WebAssembly

One trait, four engines (`src/lib.rs`):

| name | what | where it is built |
|---|---|---|
| `apex` | the fastest of the four engines of this crate. Stage 1: a SIMD front end, either whole-board rounds of singles and locked candidates on band bitboards (`apex/front.rs`; packed into 4 registers of 256 bits on x86-64 and 8 of 128 bits in wasm) or, on x86-64 for puzzles with 30 or more clues, cell-major naked-single sweeps (`apex/cells.rs`). Stage 2: an incremental band-word search on the stuck state (`apex/jcz.rs`). Stage 3: tdoku-style triad search started from the front end's candidates, with a gated branch-volume rule (native builds; the wasm build branches by tdoku's rule, see `research/round4/WASM_MAGICTOUR.md`) and a root template-elimination step (`tdoku/template.rs`) | x86-64 with AVX2, wasm32 with simd128 |
| `tdoku_volume` | `tdoku_port` with the branching rule of tdoku PR #14 | same |
| `tdoku_port` | Rust port of tdoku (`solver_dpll_triad_simd`), SSE2/SSSE3/AVX2/AVX-512, wasm simd128 and scalar paths | everywhere |
| `faithful` | port of the app's `engine.js` solver, kept as the baseline | everywhere |

Measured results are in [`RESULTS.md`](../RESULTS.md); what may be claimed from them is in
[`CLAIM.md`](../CLAIM.md); why the engine is built this way is in
[`DECISIONS.md`](../DECISIONS.md).

## Rust API

```rust
use sudoku_engine::{by_name, solve_batch, Solver, BEST};

let mut solver = by_name(BEST).unwrap();        // "apex" where the SIMD tier exists
let puzzle: &[u8; 81] = b"..............3.85..1.2.......5.7.....4...1...9.......5......73..2.1........4...9";
let mut solution = [0u8; 81];
let count = solver.solve(puzzle, 2, &mut solution);   // limit 2 = uniqueness proof
assert_eq!(count, 1);                                  // solution holds 81 ASCII digits

// batch: n puzzles back to back, n*81 solution bytes and n counts out
let mut out = vec![0u8; 81];
let mut counts = vec![0u8; 1];
solve_batch(solver.as_mut(), puzzle, 1, &mut out, &mut counts);
```

- Input: 81 bytes; `b'1'..=b'9'` are clues, any other byte is a blank.
- `limit`: stop after this many solutions. `1` = first solution, `2` = uniqueness proof.
- The first solution is always written when the count is at least 1, in both modes.
- No heap allocation in `solve`, no state carried from one puzzle to the next.
- `stats()` gives the search effort two ways: `branch_nodes` (tdoku's "guesses") and
  `candidates_tried` (engine.js's "guesses").

## Build

```bash
cargo build --release -p sudoku-engine                          # baseline x86-64: tdoku_port, faithful
RUSTFLAGS="-C target-cpu=x86-64-v3" cargo build --release ...   # portable AVX2 build: adds apex, tdoku_volume
RUSTFLAGS="-C target-cpu=native"    cargo build --release ...   # tuned build
engine/build_wasm.sh                                            # engine/npm/*.wasm (simd128 and scalar); needs the wasm32-unknown-unknown target
```

`build.rs` sets `cfg(wide_simd)` when the target has AVX2 or wasm simd128; the SIMD paths
use `std::arch` only. The workspace release profile is `opt-level=3`, fat LTO, one codegen
unit, `panic=abort`.

## Tests

```bash
RUSTFLAGS="-C target-cpu=x86-64-v3" cargo test --release -p sudoku-engine   # golden, property, hand-over tests
cd engine/npm && node test.mjs                                               # both wasm builds against the golden files
cargo run --release -p sudoku-engine --example solve -- <81 characters> [limit]
```

Golden files: `bench/golden/` (10,502 generated property puzzles and 11,840 benchmark
puzzles, both modes). The differential test over every benchmark puzzle is
`bench/scripts/differential_apex.sh`.

## JavaScript package

[`npm/`](npm/): `solve(puzzle81, {limit}) -> {solution, count, nodes}`; see
[`npm/README.md`](npm/README.md).

## Licence and attribution

`src/tdoku/` is a translation of tdoku (Copyright (c) 2019 Tom Dillon, BSD-2-Clause) and,
in `volume.rs`, of the branch-volume heuristic of tdoku pull request #14 (TonyCongqianWang,
BSD-2-Clause). The licence text is in [`LICENSE-tdoku`](LICENSE-tdoku) and must accompany
source and binary distributions, including the `.wasm` files.

Three more files carry ported or re-implemented code, each with its notice in the file header:

| file | from | licence | licence text |
|---|---|---|---|
| `src/apex/jcz.rs` | hydrosudoku `subband.rs` (band-word search) | BSD-2-Clause | [`LICENSE-hydrosudoku`](LICENSE-hydrosudoku) |
| `src/apex/cells.rs` | Sudoku Race `packed_cells.hpp`, `gridwave_bridge.cpp` (cell-major front end), commit `aeb16ba` | MIT + BSD-2-Clause | [`LICENSE-sudoku-race`](LICENSE-sudoku-race) |
| `src/tdoku/template.rs`, modules `avx2` and `simd128` | Sudoku Race `compact.hpp`, `ternary.hpp` (per-digit template filter, re-implemented) | MIT + BSD-2-Clause | [`LICENSE-sudoku-race`](LICENSE-sudoku-race) |

`jcz.rs` and the simd128 template kernel are compiled into the SIMD `.wasm` module, so
`LICENSE-hydrosudoku` and `LICENSE-sudoku-race` ship with the npm package; `cells.rs` and the
AVX2 template kernel are x86-64 only. Everything else in the crate is under the MIT licence
([`LICENSE`](LICENSE)), so the crate as a whole is `MIT AND BSD-2-Clause`.
