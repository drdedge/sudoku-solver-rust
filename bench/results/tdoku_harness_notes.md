# tdoku `run_benchmark` — harness semantics

Source read: `third_party/tdoku/src/run_benchmark.cc`, `src/all_solvers.h`, `src/util.{h,cc}`,
the wrappers in `other/other_solvers.cc`, `other/other_minisat.cc`, `other/other_gss.c`, and
tdoku's own solvers (BSD-2-Clause). tdoku commit `af426180dc53aef89b82868e7b3fdfcf42165654`.
Line numbers refer to that commit. For solvers whose licence forbids or does not allow porting
(see `third_party/LICENSES.md`) only the wrapper function and the lines around each
guess-counter increment were looked at; the "observed" columns come from the black-box probe
`bench/scripts/compsolvers_probe.cc` (output in section 9).

## 1. Command line (`main`, run_benchmark.cc:371-477)

`run_benchmark <options> puzzle_file_1 [...]`; with no file it uses `data/puzzles1_unbiased`.
Option string is `"abc::e:fhn:pr::s:t:v::w:z::"` (`::` = optional argument, must be attached:
`-v0`, not `-v 0`).

| flag | meaning | real default | notes |
|---|---|---|---|
| `-a` | "rating" mode instead of benchmark mode (section 8) | off | |
| `-b` | in rating mode, rate by guesses instead of time | off | |
| `-c[0\|1]` | CSV output instead of the markdown table | 0 | CSV rows also carry compiler id, version, flags, dataset |
| `-e <seed>` | RNG seed; 0 = seed from `std::random_device` | 0 | re-applied at the start of every dataset (`Test`, line 260) |
| `-f` | **first-solution mode**: timed calls use `limit=1` instead of `limit=2` | off (= uniqueness mode) | **not listed in the `-h` text**; see section 4 |
| `-h` | usage, solver list and the `build info:` line | | |
| `-n <size>` | size of the in-memory test set built from the file | 100000 | `-h` text says 2500000 (stale) |
| `-p` | input is 729-char pencilmark puzzles | off | |
| `-r[0\|1]` | randomly permute puzzles (section 3) | 1 | |
| `-s a,b,...` | solvers to run, **in the order given** | all, in `GetAllSolvers()` order | unknown names are silently dropped |
| `-t <secs>` | target measured time per solver | 10 | `-h` text says 20 (stale) |
| `-v[0\|1]` | validate solutions during warm-up | 1 | |
| `-w <secs>` | warm-up time per solver | 4 | `-h` text says 10 (stale) |
| `-z` | accepted by the option string but not handled: prints usage and exits 0 | | |

tdoku's published settings (`benchmarks/bench.sh`): `-t15 -w5 -n250000 -e1 -v0`, one process
per dataset, default solver list, **no `-f`** — i.e. every published tdoku table is
uniqueness mode (`limit=2`). Upstream's published builds (`BENCH.sh`) also include `-Ofast`
and PGO variants; ours are plain `-O3`, no PGO, no LTO.

## 2. What is inside the timed region (`Test`, lines 259-318)

Per solver, in this order: warm-up (untimed for the result) → measurement.

Timed region = `steady_clock` read before the loop → last read after the loop. Inside it, for
every puzzle:

1. the call `solver.Solve(puzzle, limit, puzzle_output, &puzzle_guesses)` — an indirect call
   through a `SolverFn*` plus the per-solver wrapper. Everything the wrapper and solver do is
   timed: **parsing the 81-char text** (every call starts from the ASCII string; there is no
   pre-parsed form), any input conversion in the wrapper (fsss/fsss2 convert chars to 0..9
   bytes; bb_sudoku `memcpy`s 81 bytes; rust_sudoku does `CStr::from_ptr` + UTF-8 check +
   `from_str_line`), the search up to `limit`, and **writing the solution if that solver
   writes one** (section 5 — not all do, so this part is not equal across solvers);
2. `if (!allow_zero_ && !solutions) ExitError(...)` (abort when a solver reports 0 solutions,
   unless the file has a `# ... ALLOWZERO` comment — only `puzzles8_gen_puzzles` has one);
3. `total_guesses += puzzle_guesses; total_no_guess += (puzzle_guesses == 0);`

Not timed: reading the file, sampling/permutation, the warm-up, printing.
**No validation in the timed region**: `ValidateSolution` runs only in warm-up, only when `-v1`,
and only for solvers flagged as returning a solution. With the standard `-v0` nothing is ever
validated; the only check is "solution count != 0". The returned count is not compared with
the expected 1, so a solver that wrongly reported 2 would go unnoticed.

Two measurement procedures (chosen from the warm-up rate, line 274:
`fast = puzzles_per_second * t * 2 > n`):

- **fast path** (rate > n/(2t) puzzles/s; with `-t15 -n250000` that is > 8 333 puzzles/s, i.e.
  < 120 µs/puzzle): whole passes over the test set **in storage order**, repeated until
  elapsed ≥ `t` s. The clock is read once per pass, so the result always covers an integer
  number of passes over the same n puzzles (every solver sees exactly the same multiset) and
  the run overshoots `t` by up to one pass.
- **slow path**: one puzzle at a time in a fixed random order (`perm`, drawn once per dataset
  and shared by all slow solvers), until elapsed ≥ **2·t** s; the clock is read after every
  puzzle (that `steady_clock::now()` is inside the timed region; negligible at these speeds).
  Slow solvers therefore see only a prefix of the permuted set — a random sample, but not the
  same puzzles as the fast solvers.

## 3. Warm-up and dataset construction

Warm-up (`WarmupAndEstimateRate`, lines 185-208): for `-w` seconds, solve puzzles drawn
**uniformly at random with replacement** from the test set, always with **`limit=1`**
(regardless of `-f`), validating if `-v1`. Its only outputs are warm caches/predictors and the
rate estimate used to choose fast vs slow path. Consequence: in uniqueness mode the code path
warmed up (limit 1) is not exactly the one measured (limit 2); for tdoku these are even two
different solver instantiations (section 5).

Dataset (`Load`, lines 95-163), executed once per file, before any solver runs:

- lines starting with `#` and empty lines are skipped; a line counts if it has ≥ 81 chars; only
  the first 81 chars are used; each puzzle is stored in a zero-filled 96-byte slot (so
  `input[81] == 0`, which tdoku, fsss2 and minisat rely on, and the string is NUL-terminated,
  which rust_sudoku relies on);
- file has **more** than n puzzles → reservoir-style sampling down to n (each later puzzle
  replaces a uniformly chosen slot with probability n/k);
- file has **≤ n** puzzles → all are loaded in file order, then whole extra copies of the file
  are appended while they fit (`loaded + N < n`), then the remainder is filled by sampling
  loaded puzzles uniformly with replacement;
- **permutation — confirmed**: with `-r1` (the default) *every* stored puzzle, including every
  replicated or sampled copy, gets an independent random validity-preserving transformation
  (`Util::PermuteSudoku`, util.cc:46-81): a random relabelling of the 9 digits, a random
  permutation of the 3 bands and of the rows inside each band, and the same for stacks/columns.
  **No transposition** (so 9!·6⁸ of the 2·9!·6⁸ symmetries). `-r0` disables it, and then
  replicated copies are byte-identical repeats. The flag is `-r`; the seed is `-e`;
- puzzle order in the test set is file order for the first copy (hard/easy clustering of the
  file is preserved in the fast path).

With `-e1` the RNG (`std::mt19937_64`) is reseeded to 1 at the start of each dataset, so the
test set depends only on (file, n, r, seed, C++ standard library). gcc and clang both use
libstdc++ here, so all our builds see identical test sets. Warm-up draws consume RNG state but
happen after `Load` and `perm`, so they do not change the data.

Dataset sizes vs `-n250000`: kaggle 100 000 (2 full copies + 50 000 sampled), unbiased
1 000 000 (sampled), 17_clue 49 158 (5 copies + rest), magictour 1 466, forum_hardest_1905
2 135 371 (sampled), 1905_11+ 48 766, 1106 375, serg 10 000, gen_puzzles 500 000 (sampled;
`ALLOWZERO`).

## 4. `limit`: first solution vs uniqueness

- Measured calls use `limit = first_solution ? 1 : 2` (lines 289, 303). **There is a switch:
  `-f`** (first solution, `limit=1`). Default = `limit=2` = "find up to two solutions", i.e.
  solve *and prove uniqueness* (for a unique puzzle the search must exhaust the tree).
- Warm-up always uses `limit=1`; rating mode (`-a`) always uses `limit=1`; `run_tests` uses 100000.
- What `limit` means inside each wrapper differs (wrapper code + probe, section 9):

| solver | how `limit` is used |
|---|---|
| tdoku | honoured for any value. `limit==1` (or `configuration>0`) selects the instantiation that stores a solution; `limit>=2` with `configuration==0` selects the one that only counts |
| jczsolve, jsolve, kudoku, fast_solv_9r2, norvig, lhl_sudoku, rust_sudoku, minisat_*, _tdev_* | honoured for any value (count up to limit) |
| **sk_bforce2** | **ignored** — the wrapper always calls `CheckValidityQuick` (returns 0, 1 or 2). `-f` does not change what it does: its "first-solution" numbers are still uniqueness checks |
| fsss | only `limit>1` vs not: mode "unique check" (returns ≤ 2) or "any solution" |
| fsss2, fsss2_locked | `limit==1` → `hasAnySolution`, otherwise `getSingleSolution` (returns ≤ 2) |
| bb_sudoku | 1 and 2 honoured; in the probe `limit=5` returned the total number of solutions (15 971 259) |
| zerodoku | may overshoot (returned 7 for `limit=5`) |
| gss* | returns `limit+1` on a multi-solution puzzle (2 for limit 1, 3 for limit 2) |

## 5. Is a solution produced inside the timed call?

`solution` is documented as an 81-byte buffer; run_benchmark passes `char[81]`.

| solver | limit=1 | limit=2 (default mode) | note |
|---|---|---|---|
| tdoku (`configuration=0`, as benchmarked) | written | **not written** | in uniqueness mode tdoku's timed work contains no solution extraction |
| tdoku (`configuration=1`) | written | **garbage** for a unique puzzle | it stores the solution only when the count reaches `limit` (solver_dpll_triad_simd.cc:568), so with limit 2 a unique puzzle leaves the stored state untouched (stale/uninitialised) and that is what gets extracted |
| jczsolve, jsolve | written | written | also write a NUL at `solution[81]` → 82 bytes |
| bb_sudoku | written | written | writes 2 bytes past the 81 (83 bytes needed) |
| kudoku, _tdev_dpll_triad* | written | written | |
| norvig, fsss, minisat_* | written | not written | |
| _tdev_basic* | written | buffer left with a non-solution | uses `solution` as scratch |
| gss* | written | written | also writes `solution[81]=0` |
| sk_bforce2, fsss2*, rust_sudoku, lhl_sudoku, zerodoku, fast_solv_9r2 | never | never | count only |

So "solve" does not mean the same deliverable for every row of a tdoku table: some rows
include producing the 81-char solution, some only count. Our own harness must fix one
definition for all solvers.

Bug in the harness itself: jczsolve, jsolve, gss (1 byte) and bb_sudoku (2 bytes) write past
the `char[81]` buffers `puzzle_output` (line 276) and `output` (line 186) — a small stack
overflow (undefined behaviour) in upstream run_benchmark. Give these solvers ≥ 83 bytes.

## 6. The `configuration` argument

Third argument of `SolverFn` (named `flags` in the typedef), fixed per benchmark entry in
`GetAllSolvers()` (all_solvers.h:149-221) and passed unchanged on every call:

| entry | function | configuration | meaning |
|---|---|---|---|
| `tdoku` | `TdokuSolverDpllTriadSimd` | 0 | 0: count only when limit>1; >0: "return last solution" variant (see section 5) |
| `_tdev_dpll_triad`, `_scc_i`, `_scc_h`, `_scc_ih` | `TdokuSolverDpllTriadScc` | 0,1,2,3 | bit 0: SCC inference, bit 1: SCC heuristic |
| `_tdev_basic`, `_tdev_basic_heuristic` | `TdokuSolverBasic` | 0,1 | >0: min-candidates cell selection |
| `fsss2`, `fsss2_locked` | `OtherSolverFsss2` | 0,1 | >0: enable locked candidates |
| `minisat_minimal`, `_natural`, `_complete`, `_augmented` | `OtherSolverMiniSat` | 0,1,2,3 | which CNF encoding (index into four pre-built solver objects; `config % 4`) |
| `gss`, `gss1`..`gss8` | `OtherSolverGss` | 0, 1..8 | passed to gss's `Solve` as an int (strategy level; not investigated, GPL) |
| all others | | 0 | ignored by the wrapper |

## 7. "Guesses" per solver, and how the columns are computed

`guesses/puzzle = Σ num_guesses / calls`; `%no_guess = 100 · #(calls with num_guesses == 0) / calls`
(both over the timed calls only, so in uniqueness mode they describe the limit=2 search).
The counters are **not comparable across solver families**: three different things are counted.

| solver | what one "guess" is | kind |
|---|---|---|
| tdoku | +1 per `BranchOnBandAndValue` (solver_dpll_triad_simd.cc:545): one binary decision "assign this configuration, else exclude it"; the second arm is not counted | binary branch nodes |
| _tdev_dpll_triad* | +1 per `BranchOnLiteral` (binary: literal, else its negation) | binary branch nodes |
| jsolve | +1 per `Guess()` (JSolve.c:775, counter added by tdoku's patch): pushes the state, tries the lowest candidate of the chosen cell; the alternative "not that digit" is taken on backtrack without counting | binary branch nodes |
| fsss2, fsss2_locked | `nTrials++` once per saved context (fsss2.cpp:1118) | branch nodes (per pushed guess) |
| fast_solv_9r2 | +1 each time the chosen DLX column has > 1 row (fast_solv_9r2.c:235), however many rows are then tried | n-ary branch nodes |
| bb_sudoku | calls to `MakeGuess()` minus 1 (`GCnt - 1` in the wrapper) | guess calls − 1 |
| jczsolve | +1 each time a candidate is tried on a pushed state (2 sites added by `JCZSolve.c.diff`): bivalue cell → the first value only (second is applied in place, uncounted); otherwise once per candidate tried | hybrid: branch nodes for bivalues, candidates otherwise |
| rust_sudoku | same two kinds of site as jczsolve (`solver.rs:397,453`); the probe gives the same counts as jczsolve on the unique and the unsolvable puzzle (17/57/77), different ones on the multi-solution puzzle | same as jczsolve |
| sk_bforce2 | +1 at 4 sites in `Zhn_cpp.h` (two `GuessGo` functions, two "start next guess" sites); not analysed further (GPL) | per guess step; not directly comparable |
| kudoku | +1 for every row (candidate) tried at a constraint with > 1 options (kudoku.c:173) | candidates tried |
| zerodoku, norvig, lhl_sudoku, fsss, _tdev_basic* | +1 for every candidate tried in a cell while at least one other candidate of that cell remains (i.e. all but the last candidate) | candidates tried, minus the last per cell |
| minisat_* | MiniSat `decisions` accumulated over all `solve()` calls for the puzzle, minus the number of models found (other_minisat.cc:262-265) | SAT decisions |
| gss* | `gss_num_guesses`; **was 0 in every probe call**, including a multi-solution puzzle | counter not functional → `%no_guess` = 100 % is meaningless |

Timing columns (`OutputResult`, lines 225-251): `usec/puzzle = total_usec / calls`,
`puzzles/sec = 10⁶ · calls / total_usec`, with `total_usec` = (last − first `steady_clock`
reading), truncated to whole microseconds, covering all passes. It is an arithmetic **mean
over puzzles and passes** — no minimum, median or spread — so on mixed sets it is dominated by
the hard tail. `usec/puzzle` is printed with one decimal only; below ~2 µs use the
`puzzles/sec` column (our summary recomputes µs from it).

## 8. Rating mode (`-a`), for completeness

For each puzzle line: build n randomly permuted copies of that one puzzle, and for each solver
time one pass over them with `limit=1`; print mean µs (or mean guesses with `-b`) per solver,
tab-separated, one line per input puzzle, no header.

## 9. Other things to know before comparing against these numbers

- Solvers run one after another in the same process, on the same in-memory test set, single
  thread; several keep global state between puzzles (minisat keeps learned clauses and is only
  rebuilt every 20 counting calls, so its time for a puzzle depends on the puzzles before it).
- Solver order = `-s` order; the default list ends with tdoku.
- Input must use `.` for empty cells ("Do not pass '0'", all_solvers.h). Probe: with `0`
  the `_tdev_dpll_triad*` solvers crash, minisat and `_tdev_basic*` return 0; the others
  happened to work.
- `bb_sudoku`'s wrapper reports `GCnt - 1` as a `size_t`; if `GCnt` were ever 0 this would
  wrap to 2⁶⁴−1 (not observed).
- Probe output (tuned clang objects; cell = `return/guesses`, `/S` valid solution written,
  `/badS` something else written, `/OVERRUNn` n bytes written past `solution[80]`; puzzles:
  a unique one, the same with 3 clues removed, the same with a contradictory extra clue):

```
cell format: return_value/num_guesses, then /S if a valid solution was written, /badS if something else was written, /OVERRUNn if n bytes past solution[80] were written
solver                  | unique: lim1 lim2 | multi: lim1 lim2 lim5 | none: lim2 | '0' blanks: lim2
gss1                    | 1/0/S/OVERRUN1 1/0/S/OVERRUN1 | 2/0/S/OVERRUN1 3/0/S/OVERRUN1 6/0/S/OVERRUN1 | 0/0/OVERRUN1 | 1/0/S/OVERRUN1
gss2                    | 1/0/S/OVERRUN1 1/0/S/OVERRUN1 | 2/0/S/OVERRUN1 3/0/S/OVERRUN1 6/0/S/OVERRUN1 | 0/0/OVERRUN1 | 1/0/S/OVERRUN1
gss3                    | 1/0/S/OVERRUN1 1/0/S/OVERRUN1 | 2/0/S/OVERRUN1 3/0/S/OVERRUN1 6/0/S/OVERRUN1 | 0/0/OVERRUN1 | 1/0/S/OVERRUN1
gss4                    | 1/0/S/OVERRUN1 1/0/S/OVERRUN1 | 2/0/S/OVERRUN1 3/0/S/OVERRUN1 6/0/S/OVERRUN1 | 0/0/OVERRUN1 | 1/0/S/OVERRUN1
gss5                    | 1/0/S/OVERRUN1 1/0/S/OVERRUN1 | 2/0/S/OVERRUN1 3/0/S/OVERRUN1 6/0/S/OVERRUN1 | 0/0/OVERRUN1 | 1/0/S/OVERRUN1
gss6                    | 1/0/S/OVERRUN1 1/0/S/OVERRUN1 | 2/0/S/OVERRUN1 3/0/S/OVERRUN1 6/0/S/OVERRUN1 | 0/0/OVERRUN1 | 1/0/S/OVERRUN1
gss7                    | 1/0/S/OVERRUN1 1/0/S/OVERRUN1 | 2/0/S/OVERRUN1 3/0/S/OVERRUN1 6/0/S/OVERRUN1 | 0/0/OVERRUN1 | 1/0/S/OVERRUN1
gss8                    | 1/0/S/OVERRUN1 1/0/S/OVERRUN1 | 2/0/S/OVERRUN1 3/0/S/OVERRUN1 6/0/S/OVERRUN1 | 0/0/OVERRUN1 | 1/0/S/OVERRUN1
gss                     | 1/0/S/OVERRUN1 1/0/S/OVERRUN1 | 2/0/S/OVERRUN1 3/0/S/OVERRUN1 6/0/S/OVERRUN1 | 0/0/OVERRUN1 | 1/0/S/OVERRUN1
minisat_minimal         | 1/416/S 1/414 | 1/381/S 2/397 5/502 | 0/157 | 0/0
minisat_natural         | 1/69/S 1/268 | 1/102/S 2/136 5/247 | 0/172 | 0/0
minisat_complete        | 1/71/S 1/75 | 1/27/S 2/52 5/195 | 0/86 | 0/0
minisat_augmented       | 1/4/S 1/49 | 1/24/S 2/46 5/140 | 0/16 | 0/0
_tdev_dpll_triad        | 1/10/S 1/55/S | 1/18/S 2/19/S 5/22/S | 0/26 | CRASH
_tdev_dpll_triad_scc_i  | 1/7/S 1/32/S | 1/18/S 2/19/S 5/22/S | 0/9 | CRASH
_tdev_dpll_triad_scc_h  | 1/8/S 1/13/S | 1/32/S 2/32/S 5/34/S | 0/9 | CRASH
_tdev_dpll_triad_scc_ih | 1/7/S 1/11/S | 1/32/S 2/32/S 5/34/S | 0/7 | CRASH
_tdev_basic             | 1/5178987/S 1/6059572/badS | 1/204/S 2/222/S 5/252/S | 0/1308205/badS | 0/0/badS
_tdev_basic_heuristic   | 1/579/S 1/1637/badS | 1/45/S 2/46/S 5/52/S | 0/467/badS | 0/0/badS
lhl_sudoku              | 1/230 1/508 | 1/32 2/32 5/35 | 0/843 | 1/508
zerodoku                | 1/121 1/243 | 1/20 2/20 7/25 | 0/76 | 1/0
fast_solv_9r2           | 1/65 1/112 | 1/22 2/23 5/25 | 0/85 | 1/112
kudoku                  | 1/56/S 1/151/S | 1/27/S 2/27/S 5/28/S | 0/97/badS | 1/151/S
norvig                  | 1/65/S 1/112 | 1/21/S 2/21 5/23 | 0/85 | 1/112
bb_sudoku               | 1/12/S/OVERRUN2 1/60/S/OVERRUN2 | 1/12/S/OVERRUN2 2/16/S/OVERRUN2 15971259/32710600/S/OVERRUN2 | 0/56/badS/OVERRUN2 | 1/60/S/OVERRUN2
fsss                    | 1/135/S 1/211 | 1/13/S 2/16 2/16 | 0/61 | 1/211
jsolve                  | 1/9/S/OVERRUN1 1/30/S/OVERRUN1 | 1/13/S/OVERRUN1 2/16/S/OVERRUN1 5/19/S/OVERRUN1 | 0/28 | 1/30/S/OVERRUN1
fsss2                   | 1/80 1/132 | 1/20 2/20 2/20 | 0/65 | 1/132
fsss2_locked            | 1/10 1/43 | 1/22 2/22 2/22 | 0/33 | 1/43
jczsolve                | 1/17/S/OVERRUN1 1/57/S/OVERRUN1 | 1/31/S/OVERRUN1 2/31/S/OVERRUN1 5/33/S/OVERRUN1 | 0/77 | 1/57/S/OVERRUN1
sk_bforce2              | 1/106 1/106 | 2/24 2/24 2/24 | 0/22 | 1/106
rust_sudoku             | 1/17 1/57 | 1/18 2/18 5/21 | 0/77 | 1/57
tdoku                   | 1/29/S 1/50 | 1/22/S 2/22 5/24 | 0/31 | 1/50
tdoku(configuration=1)  | 1/29/S 1/50/badS | 1/22/S 2/22/S 5/24/S | 0/31/badS | 1/50/badS
```
