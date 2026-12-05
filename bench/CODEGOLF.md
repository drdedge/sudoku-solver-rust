# Code Golf Stack Exchange: "The Fastest Sudoku Solver" (question 190727)

Status 2026-12-05, engine sources at commit `8143eb1`. This is a different protocol from the
rest of this repository's benchmark: the whole process is timed (start-up, reading the file,
solving, writing the output), one file, first solution only, threads allowed by the entries'
own reading of the rules. Its numbers must not be mixed with the in-memory tables of
`RESULTS.md`.

## What the challenge asks (as far as we could verify)

The question page could not be fetched from this environment; the following comes from a
mirror of the answers and from the answers' own text, so treat it as the entries' practice,
not as quoted rules.

- Input: first line the number of puzzles, then one puzzle per line, 81 characters, `0` for
  an empty cell. Scored file: `all_17_clue_sudokus.txt`, 49,151 puzzles with 17 clues.
- Output: the number of puzzles, then one line `puzzle,solution` per puzzle. Published
  SHA-256 of the correct output for that file:
  `0bc8dda364db7b99f389b42383e37b411d9fa022204d124cb3c8959eba252f05`.
- Score: wall time of the whole run on the question author's machine ("official"); entries
  not re-timed there are listed as "unofficial" with their own machine.

## Our entry

`engine/examples/codegolf.rs` (std only, about 80 lines around the engine):

```bash
RUSTFLAGS="-C target-cpu=native" cargo build --release -p sudoku-engine --example codegolf
target/release/examples/codegolf < all_17_clue_sudokus.txt > out.txt      # one thread
target/release/examples/codegolf 4 < all_17_clue_sudokus.txt > out.txt    # four threads
sha256sum out.txt
```

The output matches the published SHA-256 with one thread, with several threads, with
`-C target-cpu=native` and with `-C target-cpu=x86-64-v3`.

## Timings on our machine

4-vCPU KVM guest, Intel Xeon family 6 model 173 (AVX-512), Linux; wall time of the whole
process measured from outside (`bench/scripts/codegolf_time.py`), output to a RAM file, 15
interleaved runs per program; single-thread runs pinned to one core under the benchmark
lock. The four-thread runs were taken while other jobs used three of the four cores, so
they are upper bounds on time.

| program | build | threads | min ms | median ms |
|---|---|---:|---:|---:|
| ours (`apex`) | rustc 1.97.0, `-C target-cpu=native` | 1 | 64.0 | 65.8 |
| ours (`apex`) | rustc 1.97.0, `-C target-cpu=x86-64-v3` | 1 | 82.2 | 84.8 |
| Schoku v1.0.2 (`speed` branch), `-t1` | g++ 13.3, flags of its answer (`-O3 -mavx2 -mbmi -mbmi2 -mlzcnt -fopenmp`) | 1 | 110.6 | 112.8 |
| tdoku `example/solve.c`, as in its answer (`./solve 1`) | clang 18.1.3 `-O3 -march=native` | 1 | 125.8 | 128.0 |
| tdoku `example/solve.c` | clang 18.1.3 `-O3 -march=x86-64-v3` | 1 | 140.3 | 142.7 |
| ours (`apex`) | `-C target-cpu=native` | 4 | 35.1 | 38.8 |
| ours (`apex`) | `-C target-cpu=x86-64-v3` | 4 | 38.4 | 48.2 |
| Schoku v1.0.2, `-t4` | as above | 4 | 48.0 | 58.2 |

Notes: Schoku writes the same solution lines as ours but no count line. Schoku is GPL-3.0
and was run as a black box (built with `-include cerrno`, which its source needs on g++ 13);
none of its code was read for this engine. tdoku's example prints `puzzle:count:solution`.

## Where that would rank

- **Official list:** the fastest official score we could find is tdoku's 0.201 s. On our
  machine, under the same protocol, our entry takes 0.51x of tdoku's time single-threaded
  (64.0 vs 125.8 ms) and 0.59x with AVX2-only flags (82.2 vs 140.3 ms). If the official
  machine scaled the same way, that would be about 0.10 to 0.12 s. This is an estimate, not
  a score: only the question's author can produce an official time, and our engine needs a
  CPU with AVX2 (without it the package falls back to the tdoku port, i.e. tdoku's speed).
- **Unofficial claims on the page:** Schoku 0.113 s single-threaded and 0.021 s on 8 threads
  (Ryzen 7 4700U); Mustafa Dokumacı's entries 0.045 s (C, 12 threads, i7-9750H), 0.070 s
  (Zig), 0.150 s (Rust). Measured here side by side, our entry is 1.7x faster than Schoku on
  one thread (64.0 vs 110.6 ms) and ahead on four threads (35.1 vs 48.0 ms, noisy). We have
  no 8- or 12-core machine, so the multi-threaded claims of others cannot be compared.
- **Single-threaded, we would be first among the entries we could run. Multi-threaded
  ranking depends on the core count of the machine and is open.** About 10 ms of our run is
  start-up and file I/O that threads do not shorten.

## How to get ranked

1. Publish the repository (the answer must contain or link the full source and the build
   command) and decide the licence.
2. Post an answer on the question with: language and build line, the run line, the SHA-256
   of the output, the machine and the measured time, marked "unofficial" like the other
   recent entries, plus the single-thread and multi-thread figures separately.
3. Ask the question's author in a comment to time it officially. The most recent entries on
   the page are all "unofficial", so an official time may not come.
4. For a multi-threaded figure that can stand next to Schoku's and Dokumacı's, run all three
   on one machine with 8 or more physical cores.
