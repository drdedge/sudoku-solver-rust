# Research brief (shared by all Phase C prototypes)

Goal of the project: the fastest 9x9 Sudoku solver, natively and in the browser (wasm),
proven on an open benchmark. Reference: tdoku (BSD-2). Every claim needs measured numbers.

## What exists (read before writing code)

- `engine/` — Rust crate `sudoku-engine`. `engine/src/lib.rs`: the `Solver` trait
  (`solve(&mut self, puzzle:&[u8;81], limit:u32, solution:&mut [u8;81]) -> u32` counts solutions
  up to `limit` and writes the first one; `Stats { branch_nodes, candidates_tried }`).
  Engines: `faithful` (port of our JS engine: per-cell masks, singles + locked candidates),
  `tdoku_port` (`engine/src/tdoku/mod.rs`: line-for-line port of tdoku's SIMD DPLL-triad
  solver; read its header comment and tdoku's write-up for the representation).
- `engine/src/tdoku/lab.rs` (feature `lab`): `LabState`, a public handle on tdoku's
  propagation state (build from puzzle, read cell candidates / band configurations, apply a
  band decision or a cell restriction with full propagation, at full speed).
- `bench/` — harness `sbench` (library + binary). `research/template/` shows how a standalone
  crate registers its own engines with the harness; they are then timed and validated exactly
  like the built-in ones.
- Data: `third_party/tdoku/data/puzzles{0_kaggle,1_unbiased,2_17_clue,3_magictour_top1465,
  4_forum_hardest_1905,5_forum_hardest_1905_11+,6_forum_hardest_1106,7_serg_benchmark,
  8_gen_puzzles}` (0-6 unique-solution; 7 all multi-solution; 8 mostly no-solution), plus
  `bench/data/mixed` (11,840 unique puzzles) and `bench/data/props` (property corpus: unique /
  multi / no-solution / contradictory). Golden answers: `bench/golden/full/<name>.sol`.

## Rules

1. Work ONLY inside your own directory `research/<your-topic>/` (copy `research/template`).
   Never edit `engine/`, `bench/`, another topic's directory, or anything under `third_party/`.
   Do not git commit or push. Use your own cargo target dir: `--target-dir
   /home/user/sudoku-solver-rust/target/research-<your-topic>`.
2. Correct before fast. A prototype result counts only if `sbench`'s worker validated it
   (status "ok") — at minimum on `bench/data/props` (both limits) and on the dataset measured.
3. Two modes, never compared with each other: `--limit 1` (first solution) and `--limit 2`
   (uniqueness proof). Default to reporting limit 2; add limit 1 where relevant.
4. Report nodes and time separately. `branch_nodes` must mean binary/n-ary decision nodes;
   `candidates_tried` alternatives explored (or propagations, if you say so).
5. Machine etiquette (4 shared cores, several agents): builds and all non-timing work under
   `taskset -c 0-2`. Timing only as
   `flock /tmp/sudoku-bench.lock <your-binary> run --solvers a,b --datasets name=path,... --limits 2 --n <cap> --passes 5 --min-time-ms 300 --out <file.jsonl>`
   (the worker pins itself to core 3). Hold the lock for at most ~60 s per invocation (use
   `--n`, fewer datasets) and expect to queue. ALWAYS include `tdoku_port` in the same
   invocation so both numbers come from the same minute on the same core: the machine is
   noisy and only same-run ratios mean anything.
   For iteration prefer deterministic measures that need no lock: node counts
   (`<binary> solve --solver X --dataset D --limit 2 --quiet [--n N]` prints total solutions and
   (branch_nodes, candidates_tried)) and instruction counts
   (`valgrind --tool=callgrind --branch-sim=yes <binary built with -C target-cpu=x86-64-v3> solve ... --quiet --n N`;
   valgrind here has no AVX-512, and hardware perf counters are not available in this VM).
6. Builds: tuned = `RUSTFLAGS="-C target-cpu=native"` (this CPU has AVX2 and AVX-512
   F/BW/VL/BITALG/VPOPCNTDQ/VBMI/VBMI2/GFNI); portable = `-C target-cpu=x86-64-v3`. State which.
   The browser target is wasm32 with simd128 only (128-bit, no ternary logic, swizzle, byte
   popcount): say whether your idea survives there.
7. Licences. You may read and port from tdoku (BSD-2, `third_party/tdoku/src`,
   `third_party/tdoku/LICENSE`) with attribution and from other permissively licensed code
   (MIT/BSD/Apache; record the licence). Do NOT open the source of JCZSolve, fsss2, fsss,
   SK_BFORCE2, rust_sudoku (Emerentius `sudoku` crate), bb_sudoku, zerodoku or gss: they are
   unlicensed, non-commercial or (A)GPL (`third_party/LICENSES.md`). Ideas from papers, forum
   posts and write-ups are fine; implement them clean-room and cite the source and its date.
8. Time box: about 2 hours of wall-clock. Kill criterion: an idea that cannot beat `tdoku_port`
   on at least one dataset (same harness, same run) within the time box is KILLED — say so
   plainly; a well-evidenced kill is a good result. Do not polish a loser.

## Baseline to beat (sbench, tuned build, this machine, preliminary and noisy)

| dataset | mode | tdoku_port µs/puzzle | branch nodes/puzzle |
|---|---|---:|---:|
| puzzles0_kaggle | limit 2 | 0.80 | 0 |
| puzzles2_17_clue | limit 2 | 2.4 | 0.55 |
| puzzles3_magictour_top1465 | limit 2 | 6.8 | 8.9 |
| puzzles5_forum_hardest_1905_11+ | limit 2 | 40-45 | 61.6 |
| puzzles6_forum_hardest_1106 | limit 2 | 60.5 | 110.4 |
| puzzles6_forum_hardest_1106 | limit 1 | 32.5 | 59.8 |

Other solvers on this machine (tdoku's own harness, uniqueness mode, µs/puzzle): kaggle:
fsss2 0.69, tdoku 0.92, sk_bforce2 0.95, rust_sudoku 1.02; 17-clue: rust_sudoku 2.5, tdoku 2.7,
sk_bforce2 2.9; magictour: tdoku 6.8, rust_sudoku 11.3; forum_hardest_1905: tdoku 33.6,
sk_bforce2 60.4.

### The real bar: three 2026 rivals (found by the literature scout, `research/literature_scout.md`)

tdoku is no longer the fastest on every dataset. All three below are BSD-2-Clause, so you MAY
read and port from them with attribution. Sources (pinned) are in `third_party/competitors/`;
`research/competitors/` registers them with the harness (binary
`target/competitors-tuned/release/competitors`, solver names `hydrosudoku`, `fastdoku`,
`tdoku_cc` (upstream C++ tdoku), `tdoku_pr14`, plus `tdoku_port`; it accepts the same
subcommands as sbench).

- **hydrosudoku** (2026-12, Rust) and **fastdoku** (2026-08, Rust): a scalar band-bitboard
  engine in the JCZSolve style (27 subband masks, singles + locked candidates to a fixpoint)
  solves easy puzzles outright and hands puzzles that still need real search to a tdoku-style
  triad DPLL engine. Scout's measurements here, time relative to upstream tdoku: kaggle 0.56-0.63x,
  unbiased and 17-clue 0.66-0.75x, gen_puzzles 0.74x, serg 0.87-0.93x; hard sets 0.90x-1.16x
  (no real gain). No AVX-512, no wasm build.
- **tdoku PR #14** (2026-11, C++; `third_party/competitors/tdoku-pr14/src/solver_dpll_triad_simd.cc`,
  namespace `branch_volume`): replaces tdoku's branching rule with "smallest estimated search
  volume" over all 6 bands x 9 digits x 6 configurations, scored in 8-bit log arithmetic in
  AVX2/GFNI. Guesses per puzzle at limit 2: 1106 110.4 -> 54.6, 1905_11+ 61.7 -> 34.1,
  magictour 8.9 -> 5.1, 17-clue 0.57 -> 0.35. Time relative to upstream tdoku: magictour
  0.80x, 1905_11+ 0.70-0.88x, 1106 0.67-0.69x; BUT serg 1.33x (slower) and gen_puzzles
  1.07-1.41x (slower); kaggle and 17-clue unchanged. About 400 cycles per decision versus 72.

So the bar per dataset is min(tdoku_port, hydrosudoku, tdoku_pr14): roughly 0.57x of tdoku_port
on kaggle, 0.67-0.75x on unbiased/17-clue, 0.68-0.80x on the hard sets. An idea still counts as
alive if it beats `tdoku_port` AND composes with these two known wins (a front end for easy
puzzles, a better branching rule for hard ones); say explicitly whether yours composes.
Nobody has yet combined the two, used AVX-512 in the front end, or shipped either in wasm.

Known facts about tdoku_port (callgrind, AVX2 build): ~15,100 instructions per kaggle puzzle
(no guesses: all of it is clue initialisation plus the propagation cascade); on
forum_hardest_1106 ~4,090 instructions, ~26 box updates (about 10 doing real work) and ~25
simulated branch mispredictions per branch node; ~0.55 µs per node.
Lookahead experiment (`lab_la*` engines in lab.rs; 375 puzzles of forum_hardest_1106, limit 2):
tdoku's rule 41,416 nodes / 82,832 propagations; probing the 2-configuration digits of the
chosen band 11,141 / 121,262; probing every 2-configuration (band, digit) 2,835 / 246,056;
probing every option 1,756 / 430,240. Nodes fall up to 23x but propagations rise: naive
lookahead does not pay, a cheaper proxy or smarter reuse of probe results might.

## Deliverable: `research/<your-topic>/REPORT.md`

For EACH idea you examined:
1. Core idea, with sources (papers, forum threads, code; URL and date) and licence of any code read.
2. Why it might beat tdoku, on which datasets, by what mechanism (and whether it survives wasm simd128).
3. Prototype: path, exact build and run commands.
4. Measured numbers: dataset, mode, n, build flags; nodes/puzzle and µs/puzzle next to
   `tdoku_port` from the same run; instruction counts if you used them.
5. Verdict: KILL or CONTINUE, the single strongest piece of evidence, and (if CONTINUE) what
   exactly should be built into the engine and the expected gain per dataset.
End with a 10-line summary table of all ideas (idea, datasets helped, best measured ratio vs
tdoku_port, verdict).
