# Reference solutions (`bench/web/ref/<dataset>.sol`)

One file per dataset of `third_party/tdoku/data`, same base name plus `.sol`.

```
# any number of comment lines starting with '#'
<81 digits: the solution> <space> <number of solutions, capped at 2>
...
```

* Line *i* (comments not counted) belongs to puzzle *i* of the dataset, where the puzzles of a dataset are
  its lines in file order after dropping lines that start with `#` and empty lines, and after stripping a
  trailing `\r` (`puzzles2_17_clue` has CRLF line ends, `puzzles3_magictour_top1465` has one blank line).
  Only the first 81 characters of a puzzle line are the puzzle.
* The solution is the first solution found; for a count of 1 it is *the* solution. A count of 0 would be
  written as 81 dots (does not occur in the five default datasets).
* The count is capped at 2 (`2` means "two or more").

How they were made: `bench/scripts/make_refs.sh` compiles `bench/web/native/ref_solve.cc` together with
tdoku (`third_party/tdoku` @ `af426180dc53aef89b82868e7b3fdfcf42165654`, `clang++ -O3 -march=native`), calls
`TdokuSolverDpllTriadSimd` with limit 1 for the grid and limit 2 for the count, and independently checks
every grid (each row/column/box holds 1..9, every given is kept) before writing it.

| file | puzzles | count == 1 | invalid |
|---|---:|---:|---:|
| `puzzles0_kaggle.sol` | 100000 | 100000 | 0 |
| `puzzles2_17_clue.sol` | 49158 | 49158 | 0 |
| `puzzles3_magictour_top1465.sol` | 1465 | 1465 | 0 |
| `puzzles5_forum_hardest_1905_11+.sol` | 48766 | 48766 | 0 |
| `puzzles6_forum_hardest_1106.sol` | 375 | 375 | 0 |

`SHA256SUMS` lists the five files; `run.mjs` copies those hashes into every result file.

The harness (`run.mjs` -> `/ref/<dataset>?n=`) only needs this format. To switch to golden files produced
elsewhere, write them in this format under the same names (or change `loadRef()` in `bench/web/run.mjs`,
which is the only reader).

How the harness uses them (always outside the timed region): in limit=1 mode a solver's grid must equal
the reference grid (all five datasets are uniquely solvable, so there is exactly one right answer); in
limit=2 mode the count must equal the reference count and, if the solver returns a grid, the grid must
equal the reference grid. At the batch boundary the sum of counts must equal the reference sum and every
grid in the output buffer is compared. One mismatch anywhere makes the cell `wrong`: no time is reported,
only the failing puzzle.
