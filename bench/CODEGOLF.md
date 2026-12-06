# Code Golf Stack Exchange: "The Fastest Sudoku Solver" (question 190727)

Status 2026-12-06, engine sources at commit `ae3abc9` (round 3 engine; every row below was
measured on it). This is a different protocol from the
rest of this repository's benchmark: the whole process is timed (start-up, reading the file,
solving, writing the output), one file, first solution only, threads allowed by the entries'
own reading of the rules. Its numbers must not be mixed with the in-memory tables of
`RESULTS.md`.

## What the challenge asks (verified against the question text, 2026-12-05)

The question page cannot be fetched from this environment; the repository owner pasted its
full text on 2026-12-05 and the points below are taken from it.

- **Input:** a file whose first line is the number of puzzles, then one puzzle per line, 81
  characters, `0` for an unknown cell. The program takes the file name as an argument or
  reads the file from standard input. Scored file: `all_17_clue_sudokus.txt`, 49,151
  puzzles with 17 clues.
- **Output:** the number of puzzles, then one line `puzzle,solution` per puzzle, with a
  single trailing newline. The output is verified by checksum and inspected by hand:
  MD5 `41704fd7d8fd0723a45ffbb2dbbfa488`,
  SHA-256 `0bc8dda364db7b99f389b42383e37b411d9fa022204d124cb3c8959eba252f05`.
- **Score:** the time of the entire program, which must produce the output file during the
  timed run. Close entries are run several times and averaged; averages within 2% are a
  draw.
- **Official machine:** Dell XPS 9560, Intel Core i7-7700HQ (4 cores, 8 threads, 2.8 GHz,
  3.8 GHz boost), 16 GB, Ubuntu 19.04. This CPU has AVX2 and no AVX-512, so of our two
  builds the AVX2 one (`x86-64-v3` row below) is the one that predicts an official run.
- **Not allowed:** hard-coded solutions, a non-deterministic program (a fixed seed is fine),
  external resources at run time. Any language is allowed.
- **Threads:** the question text does not mention them. In a 2021 comment the question's
  author wrote that he could not remember the verdict on parallelisation. Every entry with
  an official score is single-threaded as far as its text shows; the multi-threaded entries
  are all unofficial.
- **Second test set:** `hard_sudokus.txt` (10,000 puzzles, called "easier" in the question)
  is offered for checking only, it is not scored. Its published MD5 is
  `3cb465ef6077c4fcab5bd6ae3bc50d62`. The SHA-256 printed next to it in the question is a
  copy of the 17-clue one; the published solutions file actually hashes to
  `b3df4de0e6f9d94b923ff2474db4da792c37e17ed4ad8dca2537fb4d65d35c83`.
- **State of the challenge:** the question was last edited on 2020-08-09 and declares tdoku
  the winner ("I'll still benchmark new submissions when I have time"). The newest answer
  with an official score dates from June 2020. The four answers posted since (April 2021,
  September 2021, July 2024, June 2025) are all unofficial; the author's promise to time the
  September 2021 entry has no visible result.

Our entry against these rules: reads standard input, writes the required format, uses no
random numbers, no tables of solutions and nothing outside the Rust standard library. With
several threads the output is assembled from fixed chunks, so it is the same on every run.

## Our entry

`engine/examples/codegolf.rs` (std only, about 80 lines around the engine). The engine is
`apex`, so the entry contains code ported from tdoku and tdoku pull request #14 (triad
search), hydrosudoku (band-word search) and Sudoku Race (cell-major front end, template
kernel), under their BSD-2-Clause and MIT licences (`engine/README.md`). Two of the
programs it is timed against below are therefore among its sources.

```bash
RUSTFLAGS="-C target-cpu=native" cargo build --release -p sudoku-engine --example codegolf
target/release/examples/codegolf < all_17_clue_sudokus.txt > out.txt      # one thread
target/release/examples/codegolf 4 < all_17_clue_sudokus.txt > out.txt    # four threads
target/release/examples/codegolf 4 all_17_clue_sudokus.txt out.txt        # file names instead of < and >
sha256sum out.txt
```

`bench/scripts/codegolf_rivals.sh` builds this entry in both flavours together with the two
rival programs timed below, downloads the input, runs each once and checks the hashes.

The output matches the published MD5 and SHA-256 with 1, 3 and 4 threads, with
`-C target-cpu=native` and with `-C target-cpu=x86-64-v3`
(`bench/results/raw/codegolf/threads_hash_check.log`). On `hard_sudokus.txt` the
output is byte-identical to the published `hard_sudokus_solved.txt` (MD5 as published) in
both builds.

## Timings on our machine

4-vCPU KVM guest, Intel Xeon family 6 model 173 (AVX-512), Linux; wall time of the whole
process measured from outside (`bench/scripts/codegolf_time.py`), output to a RAM file, 15
interleaved runs per program, two such sets per row (the lower minimum and the lower median
of the two sets are shown), every set under the benchmark lock. Single-thread runs are
pinned to one core. Four-thread runs use all four cores; an untimed build of another task
may have run on three of them during those sets, so the four-thread rows are upper bounds
on time. Every program's output was checked against the published SHA-256 before timing
(solution lines, after normalising the line format for tdoku and Schoku). tdoku's program
reads a file prepared outside the timed run (dots for empty cells, no count line), as its
own answer prepares it with `sed`; ours and Schoku read the published file. Raw outputs of
the four sets and the hash checks: `bench/results/raw/codegolf/`; per-set ratios:
`bench/results/round3_claim_facts.md`, section 7.

| program | build | threads | min ms | median ms |
|---|---|---:|---:|---:|
| ours (`apex`) | rustc 1.97.0, `-C target-cpu=native` | 1 | 54.5 | 56.4 |
| ours (`apex`) | rustc 1.97.0, `-C target-cpu=x86-64-v3` | 1 | 61.7 | 63.2 |
| Schoku v1.0.2 (`speed` branch), `-t1` | g++ 13.3, flags of its answer (`-O3 -mavx2 -mbmi -mbmi2 -mlzcnt -fopenmp`) | 1 | 107.5 | 111.6 |
| tdoku `example/solve.c`, as in its answer (`./solve 1`) | clang 18.1.3 `-O3 -march=native` | 1 | 124.7 | 126.0 |
| tdoku `example/solve.c` | clang 18.1.3 `-O3 -march=x86-64-v3` | 1 | 136.0 | 140.6 |
| ours (`apex`) | `-C target-cpu=native` | 4 | 20.4 | 20.9 |
| ours (`apex`) | `-C target-cpu=x86-64-v3` | 4 | 22.5 | 23.1 |
| Schoku v1.0.2, `-t4` | as above | 4 | 30.1 | 30.6 |

Notes: Schoku is also timed one puzzle per call in the main harness since 2026-12-06
(`bench/results/gss_schoku_facts.md`); this section is the whole-process protocol. Schoku writes the same solution lines as ours but no count line. Schoku is GPL-3.0
and was run as a black box (built with `-include cerrno`, which its source needs on g++ 13);
none of its code was read for this engine. tdoku's example prints `puzzle:count:solution`.

## Where that would rank

Scores on the page, as pasted on 2026-12-05 (13 answers):

| entry | score as stated | status |
|---|---:|---|
| tdoku (C++, 53x15) | 0.201 s | official, declared winner |
| ngn (C) | 1.690 s | official |
| maxb (Java) | 4.056 s | official |
| Arnauld (Node.js) | 6.735 s | official |
| 53x15 (C++ with Minisat) | 11.735 s | official |
| Hugh Williams (Python 3) | 2 min 1.0 s | official |
| Jonathan Allan (Python 3, dlx) | 4 min 46.9 s | official |
| tsh (Python 3, Z3) | 10 min 45.7 s | official |
| ngn (C, first version) | 12 min 28.4 s | official |
| Schoku (C++, Martin F Schulz) | 0.021 s on 8 threads, 0.113 s on 1 thread | unofficial, Ryzen 7 4700U, answer edited 2026-10-29 |
| Mirage (C, OpenMP) | 0.045 s on 12 threads | unofficial, i7-9750H |
| Mustafa Dokumacı (Zig) | 0.050 s | unofficial, machine and thread count not stated in the answer |
| Ruben Artmann (TypeScript) | 22 min 12 s | unofficial |

- **Against the official list:** the official machine has no AVX-512, so the AVX2 rows
  apply. On our machine, under the challenge's protocol, our entry takes 0.45 to 0.46 of
  tdoku's time (inside each of the two sets, by minimum; 0.44 to 0.45 by median; lower
  minima 61.7 vs 136.0 ms, both built for `x86-64-v3`, one thread). If the official machine
  scaled the same way, tdoku's 0.201 s would correspond to about 0.09 s for our entry,
  single-threaded. That is an estimate, not a score. It would be first on the official
  list by more than the 2% draw margin, but only the question's author can produce an
  official time, and he has not timed any entry since 2020.
- **Against the unofficial entries we could run:** Schoku is the only one. Built with the
  flags of its answer (AVX2) and run side by side here, one thread: ours 61.7 ms with AVX2
  flags and 54.5 ms with AVX-512, Schoku 107.5 ms. Inside each set, by minimum, ours takes
  0.57 to 0.59 of Schoku's time with AVX2 flags and 0.50 to 0.51 with AVX-512 flags. On
  four threads ours 22.5 ms (AVX2 flags) vs Schoku 30.1 ms (0.73 to 0.75 by minimum, 0.76
  to 0.78 by median), on a machine with four virtual cores that may not have been idle.
- **Not compared:** Mirage's C entry and Dokumacı's Zig entry were not built here. Their
  stated times come from machines with more cores than ours (12 and an unstated number of
  threads) and include no single-thread figure, so they cannot be set against our numbers.
- **Summary:** single-threaded, our entry is first among the entries we could run, on both
  instruction sets. Multi-threaded ranking depends on the core count of the machine and is
  open: about 10 ms of our run is start-up and file I/O that threads do not shorten, and
  Schoku's stated 0.021 s on 8 threads (its author's Ryzen 7 4700U) is about equal to our
  4-thread time on this 4-vCPU machine; the two were never run on one machine with 8 cores.
- **A close rival that is not on the page.** Sudoku Race (commit `aeb16ba`, published
  2026-12-05) is level with `apex` on the 17-clue set in the in-memory benchmark, first
  solution: 0.911 vs 0.886 µs per puzzle with AVX-512 flags (its time is 1.01 to 1.03 times
  ours over three rounds) and 1.091 vs 1.026 µs with AVX2 flags (1.03 to 1.13 times); see
  `bench/results/round3_quick_summary.md`. It has not been run under the challenge's
  whole-process protocol here, and its two-core race mode was not measured at all.
- The tdoku answer names the Rust `sudoku` crate (a JCZSolve derivative) as possibly 5 to
  25% faster than tdoku on 17-clue puzzles. That crate is in our in-memory benchmark as a
  black box; see the `17_clue` rows of `RESULTS.md` (a different protocol from this page).

## How to get ranked

1. Publish the repository (the answer must contain or link the full source and the build
   command) and decide the licence.
2. Post an answer on the question with: language and build line, the run line, the SHA-256
   of the output, the machine and the measured time, marked "unofficial" like the other
   recent entries, plus the single-thread and multi-thread figures separately. The answer
   must say that the solver is built on tdoku, tdoku pull request #14, hydrosudoku and
   Sudoku Race, with links: tdoku is the current winner on that page.
3. Ask the question's author (maxb) in a comment to time it officially. No entry has been
   timed officially since June 2020, so an official time may not come; state in the answer
   that the official machine needs the AVX2 build.
4. For a multi-threaded figure that can stand next to Schoku's and Dokumacı's, run all three
   on one machine with 8 or more physical cores.
