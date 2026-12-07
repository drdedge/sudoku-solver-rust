Review of the second-machine run and the wording that rests on it, commit 1f9abb1, 2026-12-07

Reviewer: the same independent reviewer as `research/red_team/SCHOKU_GSS.md`. No part in the
timing or in the documents. Nothing under `third_party/codegolf/schoku-src` was read. No
benchmark was run, nothing was committed, no file other than this report and the scripts in
`research/red_team/second_machine/` was written.

Conventions: ratio = rival time ÷ `apex` time from the same file; a round = its fastest pass
(`best_us`); A = AVX-512 flags, T = the same on transformed puzzles, 2 = AVX2 flags; "first
machine" = model 173, "second machine" = model 207 (`bench/results/cpu207/`).

## Summary

- Recomputation: about 683 values of `bench/results/cpu207_facts.md` checked (591 table
  cells and list items compared by script, about 92 values in running text by eye):
  **0 mismatches**.
- Hygiene: clean. 3,456 rows, all `ok`, all model 207, binaries still match
  `BINARIES.sha256`, the three Schoku compilations differ as described.
- The numbers in sentence A are all correct. The weaknesses are in what is selected: one
  robustness check stops one round short of the data on disk and its "none" does not
  survive the fourth round (finding 1); "level" on the second machine covers comparisons the
  run could not decide, and sentence A gives the favourable single-round range for Schoku
  but not the unfavourable one for the closest rival (finding 2); several first-machine
  figures stand unlabelled next to a "two machines" claim (finding 3).
- I would not sign sentence A as it stands. Wording I would sign is at the end.

## Findings, most serious first

### 1. The "fastest pass" check uses three of the four rounds on disk; with the fourth, one comparison is more than 4% against `apex`

Where: `bench/results/cpu207_facts.md:46-47`; `CLAIM.md:275-277` (caveat 1: "By the fastest
pass over three rounds, `apex` is more than 4% faster in 48 comparisons on the first and 42
on the second, and more than 4% slower in none on either"); `CLAIM.md:550-552`;
`docs/results.md:70`; `DECISIONS.md:986-987`.

What is wrong: this is the check the documents offer as the noise-robust reading of the
second machine. It is computed over rounds 1 to 3 although a fourth round is in the same
directory and is used elsewhere in the same file. Over all four rounds:

| reading (second machine, closest rival) | range | above 1.04 | within 4% | below 1/1.04 |
|---|---|---|---|---|
| fastest pass of rounds 1 to 3 (as published) | 0.967 to 1.57 | 42 | 12 | 0 |
| fastest pass of rounds 1 to 4 | 0.914 to 1.50 | 44 | 9 | **1** |
| median of the four rounds' pass medians | 0.940 to 1.43 | 43 | 8 | **3** |
| median of the four same-round ratios | | | | **2** |

- Fastest pass of four rounds, the one comparison: magictour limit 2 (A), count-only
  tdoku + PR #14 6.335 µs (round 4) against `apex` 6.931 µs = 0.914. Same-round ratios
  there: 0.994, 0.973, 1.100, 0.889.
- Median of pass medians, the three: gen_puzzles limit 2 (2) 0.940, 17_clue limit 1 (T)
  0.944, gen_puzzles limit 1 (2) 0.952.
- Median of four same-round ratios, the two: 17_clue limit 1 (A) 0.935 (0.86, 0.88, 0.99,
  1.14); kaggle limit 2 (T) 0.953 (0.96, 1.15, 0.73, 0.95).
- The first machine by the same readings: fastest pass of four rounds 0.998 to 1.45,
  49 / 5 / 0; median of four same-round ratios below 1 in none.

The readings disagree about which comparisons, which is what noise looks like; but "more
than 4% slower in none" is true only for the reading and the rounds that were chosen.

Fix: compute the fastest-pass line over all four rounds as well and print both, in the
facts file and in each of the four copies; replace "more than 4% slower in none on either"
by "in none over three rounds; over all four rounds in one on the second machine
(magictour, uniqueness proof, AVX-512 flags, count-only tdoku + PR #14, 0.91)".

### 2. On the second machine "level" means "not decided", and sentence A gives the single-round range for Schoku but not for the closest rival

Where: `CLAIM.md:90-112` (sentence A), `CLAIM.md:129-133` (short form), `README.md:15`,
`README.md:132`, `STATUS.md:231`, `DECISIONS.md:1000-1002`.

Evidence:

- Single-round ratio against the closest rival: 0.73 to 1.97 on the second machine (limit 1:
  0.75 to 1.65; limit 2: 0.73 to 1.97); 0.95 to 1.51 on the first. Sentence A prints the
  corresponding range for Schoku (1.10 to 5.04) and omits this one.
- `apex`'s own fastest pass moves by 11% between rounds in the median comparison. A rule
  that needs more than 4% in the same direction in every round can hardly return "behind"
  at that spread, and it returns "ahead" less often for the same reason. "0 behind" is
  therefore weak evidence there.
- Same-round timings in which a rival row is faster than `apex`: 44 of 3,024 over four
  rounds (Sudoku Race 20, tdoku + PR #14 10, its solution-returning build 5, fastdoku 4,
  hydrosudoku 3, tdoku's solution-returning build 2); on the first machine 3 of 1,134 over
  three rounds. Concentrated in two workloads: 17_clue limit 1, Sudoku Race faster in 7 of
  12 same-round timings; magictour limit 2, count-only tdoku + PR #14 faster in 8 of 12.
- 17_clue limit 1 is not only noise: the fastest-pass ratio against Sudoku Race is lower on
  the second machine in all three conditions (0.979, 0.975, 0.989 against 1.029, 1.037,
  1.063 on the first; 1.071, 0.975, 0.999 over four rounds).
- Only 29 of the 54 comparisons are "ahead" on both machines (27 with the fourth rounds);
  44 on at least one (43); 10 level on both (11). No document states the intersection.
- In favour of the claim, and also missing: in the 17_clue (A) comparison the fourth round
  went the other way (1.140; `apex` was 30%, 21% and 9% above its own four-round floor in
  rounds 1 to 3), and with the fourth round no rival row is faster in every round in any
  comparison. Across all comparisons the lead is not systematically smaller on the second
  machine: closest-rival fastest-pass ratio there ÷ on the first, median 1.002 (range 0.91
  to 1.12, below 1 in 25 of 54).

What holds: by the stated rule nothing is "behind" on either machine, also when the rule is
applied to each of the 14 rival rows separately (723 ahead, 33 level, 0 behind of 756 over
three rounds; 717 / 39 / 0 over four). Every Schoku row is ahead in every one of the four
rounds, lowest 1.104.

Fix: in sentence A give the closest rival's single-round range on both machines, the number
of comparisons ahead on both, and say in words that "in between" on the second machine
includes comparisons in which the rival was faster. Wording below.

### 3. First-machine figures stand unlabelled beside "on two machines"

Where and what:

- `README.md:7`, chart alt text "Native: 42 comparisons ahead, 12 level, 0 behind of 54":
  first machine only, not said. `bench/scripts/make_readme_charts.py:52` asserts (42, 12, 0),
  so the chart cannot show the second machine's count. `CLAIM.md:182-183` says the chart is
  "of the count on the first machine"; the page does not.
- `README.md:11` and `README.md:13`, chart alt texts "closest rival 1.01 to 1.51" and "0.95
  to 1.45": first machine. On the second machine the same ranges are 0.75 to 1.65 and 0.73 to
  1.97. The "Native charts" line of the small print (`README.md:138`) gives the conditions
  but not the machine, although `CLAIM.md:200` requires "the conditions of every chart".
- `README.md:15`, directly under those charts: "ahead of or level with every solver ... on
  two Intel Xeon (AVX-512) virtual machines".
- `README.md:79`: "12 of the 54 native comparisons are level" without "on the first machine";
  the next bullet says "On a second machine".
- `CLAIM.md:78` (section 1, verdict row for sentence A): gives 42 ahead of 54 and no
  second-machine count.
- `CLAIM.md:129-133` (short form): "level in the rest" for 23 comparisons of which two had
  the rival faster in every round. Sentence A says so; the short form does not.

Sentence A itself, the small print (`README.md:131-132`), `STATUS.md:129-138`,
`SUMMARY.md:6` and `:13` and `docs/results.md:70` give both counts side by side in the same
terms; that part is fair. The first machine is put first; it was measured first and the
threshold was set on it, and the text says so (`CLAIM.md:273-274`).

Fix: add "first machine" to the three alt texts, to `README.md:79` and to the small print's
chart line; add the second-machine count to `CLAIM.md:78`; in the short form replace "level
in the rest" by "not separated by that rule in the rest (on the second machine the closest
rival was faster in every round in two of them)".

### 4. CLAIM.md says section 8 describes how the last change was checked; it does not

Where: `CLAIM.md:118-122` ("section 8 says how that last change was checked");
`CLAIM.md:816-817` ("gave the wording it would sign. That wording is in sentence A now").

Evidence: section 8 (`CLAIM.md:806-831`) contains the review of commit 84e78e9 only. Nothing
in it concerns the second-machine count or the three compilations as results; the string
"second machine" does not occur in the section. Sentence A was rewritten after that review
(the second-machine sentences are new), so "that wording is in sentence A now" was not true
at 1f9abb1: the wording in place had been reviewed by nobody.

Fix: state in section 8 what was and was not reviewed at each commit, and add the outcome of
this review.

### 5. "by 1% to 14%" uses a different convention from the rule in the same sentence

Where: `CLAIM.md:102`, `CLAIM.md:714`, `README.md:80`, `README.md:132`.

Evidence: the documents define the ratio as rival time ÷ our time and "more than 4% faster"
as that ratio above 1.04 (`CLAIM.md:28`, `:32`). By that convention Sudoku Race on 17_clue
limit 1 (A) was faster by 1% to 16% (our time ÷ its time: 1.162, 1.133, 1.012). "14%" is
1 − 0.861, the other convention. For tdoku + PR #14 both give 2%. Caveat 1
(`CLAIM.md:280`) and the facts file avoid the problem by saying "its time is 0.86 to 0.99
of ours".

Fix: use "its time was 0.86 to 0.99 of ours" everywhere, or "1% to 16%".

### 6. Stale or contradicting text in other documents

- `CLAIM.md:77`, `STATUS.md:230`, `docs/results.md:65`: "One virtual machine, one CPU model
  ... 12 of 54 ... level" as the reasons against the unqualified claim. Two machines and two
  models now; `SUMMARY.md:13` has the updated text ("12 level cells on one machine and 23
  on the other").
- `STATUS.md:189`: "Not built or measured: ... any second CPU". Contradicted by
  `STATUS.md:129-138`.
- `docs/results.md:31`: "These measurements come from one shared virtual machine (the second
  one: see the limits below)". Reads as if the measurements came from the second machine;
  they come from the first.
- `bench/LICENSES.md:45`: lists four Schoku rows (`schoku`, `schoku_md`, `schoku_regular`,
  `schoku_lib`); `bench/ffi/solvers_schoku.txt` has eight, and `CLAIM.md:35-36` points to
  `bench/LICENSES.md` for the list of the 45 builds.
- `BENCHMARK.md:9-11`, `RESULTS.md:6-8`: mention Schoku and gss on a second CPU model and
  `gss_schoku_facts.md`, not the second-machine count or `cpu207_facts.md`.
- Not found any more: "41 builds" (only `DECISIONS.md:962`, as history), "28 builds", "not
  timed yet", "being timed" (only as history in D50 and in section 8's table).

### 7. "median 16%" in the first Schoku facts file is not the median as the new file defines it

Where: `bench/results/gss_schoku_facts.md:96`, `CLAIM.md:502`, `DECISIONS.md:959`.

Evidence: the 54 spreads of that run have median 15.3% (mean of the two middle values); the
printed 16% is the upper middle value (15.9%). `cpu207_facts.md` uses the ordinary median
(11%). Fix: 15%, or one definition in both generators.

### 8. Provenance: the reason given for the `dirty` rows is incomplete

Where: `bench/results/cpu207_facts.md:15`, `DECISIONS.md:997-998` ("documents and scripts
were edited and committed during the run").

Evidence: 125 rows say `dirty`, all in `native_quick_tuned.jsonl`: 39 at 84e78e9 and 86 at
c911b56. The binaries and archives were built at 22:57:23 to 22:57:51 and the first rows
were written while `bench/scripts/build_schoku.sh` and `bench/ffi/solvers_schoku.txt`,
inputs of those binaries, were still uncommitted (committed in c911b56 at 22:58:26). So the
first 39 rows come from binaries built from an uncommitted tree, not only from a tree with
edited documents. `BINARIES.sha256` (written 22:58:05, before the first row) covers this and
still verifies; rows still carry no binary hash (`ffi_build` is empty in all 3,456).

Fix: say that the binaries were built before the build script was committed and that the
hash file, not the commit id in the rows, identifies them.

### 9. Coverage a hostile reader would ask about

- Not in the second-machine run: `schoku_md` built with clang or without hardening,
  `schoku_regular`, and gss (still one round on 5,000-puzzle samples from the earlier run).
  `CLAIM.md:106-110` says "Schoku ... was timed on the second machine in three rounds in
  every condition"; true for seven of its eight rows.
- "g++ without hardening" (`third_party/build/SCHOKU_BUILD.txt`) is still position-independent
  code (`_GLOBAL_OFFSET_TABLE_` references remain); the removed hardening was small in the
  default object (two `__stack_chk_fail` call sites, `__printf_chk`, six `endbr64`), which
  fits the measured 0.99 to 1.01.
- The clang object uses no zmm registers where the g++ object built with native flags has 53
  such instructions; the clang build is still the fastest Schoku row in 38 of 54 comparisons.
  None of this changes a verdict.
- One "level" verdict sits on the threshold: kaggle limit 1 (T), Sudoku Race, round 2 ratio
  1.0397. It is counted against `apex`, correctly.

### 10. Rounding

Using `min(pass_ns) / n` instead of the stored `best_us` changes 15 printed last digits and
no verdict or count.

## Recomputation

Script: `research/red_team/second_machine/recompute.py` (written from the rule in
`CLAIM.md`, not from `cpu207_facts.py`). Every table of the five sections was parsed from
the facts file and compared with values computed from the raw files: 591 cells and list
items, 0 mismatches. Checked by eye against the same script's output, about 92 further
values, all equal, among them: 31 / 23 / 0 and 29 / 25 / 0; first machine 42 / 12 / 0;
per-round range 0.73 to 1.97; closest rival Sudoku Race 28, tdoku + PR #14 20, hydrosudoku 4,
tdoku 1, fastdoku 1; 15 differing verdicts (13 ahead to level, 2 level to ahead); fastest
pass 0.967 to 1.57 with 42 / 12 / 0, first machine 48 / 6 / 0, same class in 48 of 54; the
two "faster in each of three rounds" comparisons; 32 of 2,268 single timings; Schoku 54 / 0
/ 0 for each compilation, 1.10 to 5.04, 1.28 to 4.16, round 4 1.12 to 4.10; fastest
compilation clang 38, g++ default 9, g++ without hardening 7; spread 11%, 61%, 28 of 54
against 3%, 7%, 0.

## Data hygiene

Script: `research/red_team/second_machine/hyg.py`.

- 12 files × 288 rows = 3,456 rows, all `status: ok`; 16 solvers × 9 datasets × 2 limits per
  file, no duplicates, no row without a time.
- Every row: family 6 model 207 stepping 2, 4 vCPUs, pinned to CPU 3.
- Samples: 20,000 puzzles, or the whole file (magictour 1,465, 1106 375, serg 10,000);
  transformed files all carry seed 20261205; at least 5 passes in every row.
- No ratio in the facts file mixes limit 1 and limit 2.
- Reversed-order files are exactly reversed (`schoku_lib_plain` first, `apex` last).
- `sha256sum -c bench/results/cpu207/BINARIES.sha256`: all four files OK today. The hash
  file predates the first result row.
- Schoku objects (symbols and disassembly of the archives, not the source): the default g++
  object has `__stack_chk_fail`, `__printf_chk` and `endbr64`; the "plain" object has none of
  them; the clang object has none and no zmm instructions. Object hashes equal those in
  `third_party/build/SCHOKU_BUILD.txt`; the adapter hash equals the current
  `bench/ffi/schoku_adapter.cc`.
- Noise is spread over all 12 files; no single file or period is an outlier that would
  justify dropping a round.
- Contradictions between files and text: none beyond findings 1, 5 and 8.

## Statements, one by one

| statement | supported by the data? |
|---|---|
| "27 solvers, 45 builds" | Yes (28 + 8 Schoku + 9 gss). |
| First machine "42 ... none ... 12; a fourth round ... moves one" | Yes. |
| Second machine "31, 0 and 23 (29, 0 and 25 with the fourth round)" | Yes. |
| "whose timings vary more from round to round" | Yes, but unquantified here: 11% against 3% in the median comparison. |
| "in two of its level comparisons the closest rival was faster in each of the three rounds" | Yes; also true against every rival row, not only the closest. Missing: the fourth round reversed both (1.14 and 1.03). |
| "Sudoku Race by 1% to 14%" | Numbers right (0.861 to 0.988); convention inconsistent, finding 5. |
| "tdoku + PR #14, which only counts there, by 2%" | Yes (0.976, 0.983, 0.984). |
| "seven builds ... three rounds in every condition on both machines; 21 other builds in one round on the first ... at least 1.39" | Yes. |
| Schoku "more than 4% faster than its fastest build in every round of all 54 comparisons (1.10 to 5.04; 1.28 to 4.16)" | Yes; also in the fourth round (1.12 to 4.10) and against every row. |
| gss "at least 13.5 times" | Yes (data unchanged; not repeated in this run). |
| Caveat 1 "more than 4% slower in none on either" (fastest pass) | Only for rounds 1 to 3; finding 1. |
| Caveat 1 "cannot tell how much ... is the spread and how much is the CPU model" | Fair. The data lean to spread overall (median shift 1.002) and to a real difference on 17_clue limit 1. |
| Short form "level in the rest" | Understated; finding 3. |

## Is "ahead of or level with every solver timed" still an honest headline?

By the rule the project fixed beforehand it is true on both machines, against the closest
rival and against every rival row. It is honest only together with the definition of
"level", because on the second machine "level" includes two comparisons where the rival won
every one of three rounds, one where the rival's best time over four rounds is 9% lower, and
two workloads where the rival won more same-round timings than it lost (7 of 12 and 8 of
12). Sentence A names the first of these three things. Read alone, "level" suggests a tie;
what the second machine shows for 23 comparisons is that the run could not separate the two
solvers, and for 17_clue first solution against Sudoku Race and magictour uniqueness proof
against count-only tdoku + PR #14 the evidence leans to the rival. The headline may stay if
the sentence under it says that.

## Are the two machines' counts presented fairly?

In sentence A, the small print, `STATUS.md`, `SUMMARY.md` and `docs/results.md`: yes, both
counts in the same terms, the worse one not hidden, the fourth-round counts given for both.
Missing there: the intersection (29 ahead on both) and the closest rival's single-round
range. In the README's chart texts and "Limits", in `CLAIM.md` section 1 and in the short
form: no, finding 3.

## Would I sign sentence A?

Not as it stands, for findings 1, 2 and 5. I would sign this (first and last parts
unchanged):

> Our solver is ahead of or level with every solver timed in our benchmark harness (27
> solvers, 45 builds; Schoku and gss counted once each), on samples of up to 20,000 puzzles
> of all nine datasets of tdoku's benchmark, for both first solution and uniqueness proof:
> single-threaded, on two Intel Xeon (AVX-512) virtual machines, built with AVX-512 and with
> AVX2 compiler flags. "Ahead" means more than 4% faster in every round, "level" means
> neither that nor more than 4% slower in every round. On the first machine, against the
> closest rival of each of 54 comparisons (...), it is ahead in 42, behind in none and level
> in 12; a fourth round with the solver order reversed moves one comparison from the 42 to
> the 12. On the second machine, another Xeon model on which our fastest pass differs
> between rounds by 11% in the median comparison (3% on the first), the same counts are 31,
> 0 and 23 (29, 0 and 25 with the fourth round); 29 comparisons are ahead on both machines
> (27 with the fourth rounds). There "level" is not a tie: single-round ratios against the
> closest rival run from 0.73 to 1.97 (0.95 to 1.51 on the first machine), and in two
> comparisons the closest rival was faster in each of the three rounds: Sudoku Race on the
> 17-clue puzzles for first solution with AVX-512 flags (its time was 0.86 to 0.99 of ours;
> in the fourth round ours was 0.88 of its time) and tdoku + PR #14, which only counts
> there, on magictour for uniqueness proof with AVX2 flags (0.98 of ours; 1.03 in the fourth
> round). By the fastest pass of all four rounds no rival is more than 4% faster than our
> solver in 53 comparisons; in one (magictour, uniqueness proof, AVX-512 flags) count-only
> tdoku + PR #14 takes 0.91 of our time. The seven builds ... [unchanged to the end].

Scripts: `research/red_team/second_machine/recompute.py` (recomputation, `--passns` for the
rounding check), `hyg.py` (hygiene), `adversary.py` (other readings, findings 1 and 2),
`both.py` (both machines), `noise.py` (noise by file, first machine by the same readings),
`shift.py` (shift of the lead between machines). Run from the repository root with
`python3`; they only read `bench/results/`.
