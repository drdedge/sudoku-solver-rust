# RESEARCH.md — every Phase C idea, its evidence and its verdict

Eight research tracks ran in parallel against the shared harness (`bench/`). Each idea had to
state its source, why it might beat tdoku and on which datasets, show a prototype measured in
the harness, and end in a verdict: **CONTINUE** (worth engine work) or **KILL** (cannot beat
our best engine on at least one dataset within one to two days of work). This file is the
index; the full reports, with every command and raw output path, are linked per track.

## How to read the numbers

- **Machine**: one 4-vCPU KVM guest, Intel Xeon (family 6, model 173; AVX-512, GFNI, BMI2),
  2.3 GHz nominal, Linux 6.18. Timing runs hold `/tmp/sudoku-bench.lock` and are pinned to
  core 3. The machine was shared between the tracks: the same binary moved by up to 18-25%
  between invocations, so ratios come from solvers measured in the same invocation, by best
  of passes, and are backed by instruction counts where the margin is small.
- **Builds**: "tuned" = `rustc -C target-cpu=native`, release profile with fat LTO;
  "portable" = `-C target-cpu=x86-64-v3`. Instruction counts are callgrind on the portable
  build (valgrind has no AVX-512) and are deterministic.
- **Modes**: limit 1 (first solution) and limit 2 (uniqueness proof) are never compared with
  each other. A ratio is always against `tdoku_port` (our Rust port of tdoku) in the same
  mode unless the line names another reference; below 1 is faster.
- **Datasets**: tdoku's files, named by their suffix (kaggle, unbiased, 17_clue, magictour,
  1905, 1905_11+, 1106, serg, gen_puzzles), plus `mixed` and `props` (`bench/README.md`).
  Sample sizes are in each report.
- **Nodes** are branch nodes per puzzle (tdoku's "guesses").
- **Commit**: prototypes live under `research/<track>/` and were measured against the engine
  as it stood on 2026-12-05 on branch `claude/ecstatic-hawking-jdqwoj` (before `apex`); each
  report names its binary and command lines. Prototype numbers are evidence for a verdict,
  not published results: the published tables are in `RESULTS.md`.

## What the research changed in the engine

| finding | from | now in `engine/` | decision log |
|---|---|---|---|
| Round-based SIMD front end: all of kaggle solved without search in 2.08 rounds, 2,242 instructions per puzzle against 7,811 (tdoku_port) and 4,493 (hydrosudoku) | SIMD track | `apex/front.rs` (stage 1) | D11, D12 |
| Hand the front end's candidates to the triad search without initialising from the clues again | SIMD track | `tdoku/inject.rs` | D13 |
| A few guesses on the front-end state before the triad search | SIMD track | `apex/mod.rs` (stage 2) | D14 |
| Branch-volume rule of tdoku PR #14 (found by the literature scout): about half the nodes on hard puzzles | scout, heuristics track | `tdoku/volume.rs` | D7, D9 |
| Pay for that rule only where branches fail: at root weight >= 120 or after the first failed branch | heuristics track and Phase B, independently | `tdoku/search.rs` | D15 |
| Assert the smaller-volume arm first on two-configuration digits: 4-7% fewer nodes at limit 1 on hard sets | heuristics track | `tdoku/volume.rs` | D16 |
| The chooser must not be inlined into the recursion (0.82x instead of 0.67x on 1106) | heuristics track | `tdoku/search.rs` | D15 |
| Range hints against bounds checks, and two machine-word clue loops | language track | `tdoku/mod.rs` | D17 |
| Benchmark rule: no state between puzzles, enforced by per-puzzle random symmetry transforms; unpermuted files favour tdoku's tie-breaking by 4-6% of nodes | combinatorics track | `--permute`, permuted tables in `RESULTS.md` | - |

Everything else below was killed, with the measurement that killed it.

---

## 1. SAT / CP techniques — [`research/sat_cp/REPORT.md`](research/sat_cp/REPORT.md)

Question: does anything from modern SAT or constraint programming pay on top of tdoku's
triad propagation? Ratios are limit 2 against `tdoku_port`.

| idea | source | evidence | verdict |
|---|---|---|---|
| Clause learning / nogood recording (oracle bound) | CDCL (Marques-Silva and Sakallah 1996; MiniSat) | nodes 0.575x on 1106 and 0.708x on 1905_11+ with a perfect oracle; no cheap implementation; MiniSat itself 39x slower | KILL |
| Lazy global unit nogoods | this project | time 0.934-0.946x on 1106, 1.00-1.05x elsewhere, with tdoku's rule. Re-tested on top of the volume rule: nodes -2.4%, instructions -0.27% on 1106 (D10) | KILL after composition test |
| Failed-literal probing, restricted forms | lookahead solvers (march, kcnfs) | time 1.19x at best (1106) | KILL |
| Root-only probing | same | propagations 1.24x (1106), 1.37x (17_clue) | KILL |
| Dilemma rule | Stålmarck | propagations 1.63x (scope 1), 3.02x (scope 2) | KILL |
| Naked/hidden pairs at every node | CP folklore | nodes 0.829x, instructions 3.56x (1106) | KILL |
| Pairs, root-only | same | nodes 0.783x, instructions 1.093x, time 1.15x (magictour) | KILL |
| All-different GAC | Régin 1994 | nodes 0.793x on 1106: 4% beyond pairs | KILL |
| SCC / 2-SAT reasoning | tdoku's own dev solvers | guesses 0.61x of tdoku on 1106 at 73x the time | KILL |
| Backjumping (oracle bound) | Prosser 1993 | nodes 0.848x on 1106 | KILL |
| wdeg / VSIDS-style weights | Boussemart et al. 2004 | nodes 1.035x (1106), 1.158x (1905_11+), 0.876x (magictour) | KILL |
| Randomised restarts, limit 1 | Gomes et al. 1998 | nodes 1.57-1.88x on 1106 | KILL |
| Alternative encodings | - | the triad encoding is the strongest of the four compared | KILL |
| GF(2) parity reasoning | - | nodes 0.946x on 1106 at more than 100x the cost of a node | KILL |

Why the family fails here: a tdoku node costs about 4,100 instructions and the hardest
puzzles need 55-110 of them. Anything that learns, probes or strengthens propagation must
recoup its cost within a tree that small.

## 2. Combinatorics — [`research/combinatorics/REPORT.md`](research/combinatorics/REPORT.md)

Question: can Sudoku's structure (templates, bands, symmetry) beat generic propagation?

| idea | source | evidence | verdict |
|---|---|---|---|
| Band-level template elimination (`tmple`): delete band configurations on no live single-digit template | pattern overlay method (players' forum, 2005-06); 46,656 templates = 6^6 | limit-2 nodes 0.45x (1106), 0.51x (1905_11+). Time 0.96x on 1106 at limit 2 (5 of 5 invocations), 1.03-1.54x everywhere else | KILL (narrow win, below the real bar) |
| The same on top of the volume rule | - | nodes 0.64-0.68x of the volume rule; time 1.04-1.58x slower in 8 of 8 comparisons; instructions 1.06-1.07x | KILL unless the elimination gets about 2x cheaper |
| Cell-level template closure, pairwise template intersection | same | nodes 0.44x / 0.40x on 1106; time 1.14x at best; 932M pair tests per 375 puzzles | KILL |
| Exact template counts as the branching score | - | 1.4-3.3x the nodes of the PR #14 rule | KILL |
| Exact cover (dancing links, dancing cells, bitset X) | Knuth, TAOCP 4B (2022) | 2.7-9.2x more nodes than tdoku; real implementations 7-14x slower in tdoku's harness | KILL |
| Choosing or racing orientations | Russell and Jarvis 2006 (symmetry group) | oracle over 8 orientations: 0.75-0.83x nodes at limit 2; racing two: 1.78-1.85x. The spread is tie-breaking, so no predictor exists | KILL |
| Separate uniqueness proof after the first solution | McGuire, Tugemann, Civario 2012 (unavoidable sets) | best guided restart needs 1.36x the nodes and 2.1x the propagations of simply continuing | KILL |
| Caching by canonical form or by solution grid | - | at most 0.07% of any file is equivalent puzzles; canonical form costs 195-243 µs | KILL; benchmark rule adopted |
| ZDD/BDD compilation, hitting sets, band-class tables | Felgenhauer and Jarvis 2005 | not built; cost arguments in the report | KILL |

Facts kept: tdoku's band state already is the product form of the 46,656 templates; 40-49%
of limit-2 time on the hard sets is the uniqueness proof; orientation changes node counts by
a median factor of 1.35-1.40 per hard puzzle at limit 2.

## 3. Systems and SIMD — [`research/simd/REPORT.md`](research/simd/REPORT.md)

Question: how much machine-level speed is left, especially on puzzles that need no search?

| idea | evidence (limit 2, tuned, locked) | verdict |
|---|---|---|
| Round-based SIMD front end | kaggle 0.184-0.201 µs against 0.827 (tdoku_port) and 0.713 (hydrosudoku); 17_clue 1.26-1.40 against 2.81 and 1.66; unbiased 1.48-1.54 against 3.06 and 2.09 | CONTINUE: stage 1 of `apex` |
| State injection into the triad search | 1106: 60.52 µs against 60.33 (no loss on hard puzzles); adds 0.1-9.6% nodes | CONTINUE: in `apex` |
| Bounded search on the front-end state | 17_clue and unbiased rows above; parameters tuned on the benchmark datasets | CONTINUE: stage 2 of `apex` |
| 512-bit front end | 8-12% faster where it finishes alone; the 256-bit search behind it 6-24% slower on this CPU | not the default (D12) |
| Bit-slicing across puzzles (batch SIMD) | measured; a different claim category (throughput of a batch, not per-puzzle solving) | KILL for the engine |
| Skip-stable registers, undo trail instead of state copy, smaller tables | each measured slower or neutral | KILL |
| WebAssembly simd128 front end | builds and validates; indicative Node timings in the report | CONTINUE: in the wasm package |
| GPU batch solving | assessment only: published GPU figures top out near 2.7M easy boards/s, below multi-threaded CPU solvers | KILL; separate claim category |

## 4. Branching heuristics and learning — [`research/heuristics/REPORT.md`](research/heuristics/REPORT.md)

Question: is there a better or cheaper branching rule than PR #14's, and when should it run?

| idea | evidence (tuned; time ratio by min of best) | verdict |
|---|---|---|
| PR #14 volume rule, always | reproduced exactly: 1106 limit-2 nodes 110.44 -> 54.56, time 0.67x; but serg 1.30x, props 1.12x, gen 1.06x | CONTINUE as base rule, not alone |
| Ablation of its formula | the gain is the normalised crossing term over both arms, searched over all bands; the four fitted constants are worth at most ±5% of nodes | simplification possible, not needed |
| Cheaper rules (W rule, count-only, band-restricted) | W: 0.72x on 1106, slower than PR #14 on every hard set, serg still 1.25x; count-only rules need more nodes than tdoku | KILL natively |
| Tdoku's rule until the first failed branch, then volume | 1106 0.77x, 1905_11+ 0.80x, magictour 0.92x; serg 1.00-1.05x, gen and props 1.00-1.01x | CONTINUE (no-regression variant) |
| Volume at root weight >= 120, or after the first failure | 1106 0.68x, 1905_11+ 0.72x, magictour 0.82x, mixed 0.73x at limit 2; 0.63x / 0.71x / 0.89x at limit 1; serg 1.02-1.05x, gen 1.04-1.06x, props 1.07-1.09x | CONTINUE: the engine's policy |
| First-K-nodes, depth and per-node-weight policies | dominated in nodes at equal or larger use of the expensive rule | KILL |
| Smaller-volume arm first on two-configuration digits | 1106 limit 1: 0.633x against 0.676x without | CONTINUE: in the engine |
| Learned linear scores (least squares, soft-min policy; 8,988 training states) | one-step gain over PR #14: 1%; end to end 3-10% more nodes | KILL |
| Classic CP rules (dom, most-constrained) | best 116.6 nodes against tdoku's 110.4 on 1106 | KILL |
| AVX-512 back end for the chooser | 42.54 against 42.67 µs on 1106; slower on serg | KILL |

Open headroom, not reachable by the features tried: an oracle that always picks the best
split would cut one-step subtree size from 31.5 to 20.3 on 1106.

## 5. Literature scout — [`research/literature_scout.md`](research/literature_scout.md)

Question: who could undercut a "fastest Sudoku solver" claim? Searched 2026-12-05.

- **Native is contested.** Between 2026-03 and 2026-12 four self-published projects claim to
  beat tdoku (hydrosudoku, fastdoku, Schoku, autoresearch-sudoku) and one open pull request
  on tdoku (PR #14) claims 1.45-1.63x on hard puzzles. None publishes all nine datasets in
  both modes. Reproduced here: hydrosudoku and fastdoku lead tdoku on easy sets (1.3-1.8x)
  but not on hard ones; PR #14 leads on hard sets (1.13-1.50x) and loses on serg and
  gen_puzzles; Schoku (GPL-3.0, stateful) leads on kaggle only; autoresearch-sudoku's claim
  compares its limit 1 with tdoku's limit 2 and was not reproduced.
- **Consequence for the benchmark** (D3): the field was widened to hydrosudoku, fastdoku and
  tdoku + PR #14 at pinned commits, all BSD-2-Clause, and the engine combines what none of
  them combines: an easy-puzzle front end and the volume rule.
- **The web is open.** No browser benchmark of any top native solver was found; the highest
  published npm figure is 49,237 puzzles/s. The real bar is the rivals' scalar engines
  compiled to wasm32 (424K puzzles/s on 17_clue in Node, preliminary), so the browser harness
  measures those too (`bench/web/adapters/rival-*.js`).
- **GPU**: no published GPU solver threatens a CPU claim.
- Licences of everything read or linked: `bench/LICENSES.md`.

## 6. Recent mathematics and theory — [`research/math/REPORT.md`](research/math/REPORT.md)

Question (from the owner): do recent results in mathematics (P vs NP, the Riemann
hypothesis, new proofs in combinatorics) give a faster way through the search space?

Answer: no. 25 areas were examined; none yields a mechanism for a fixed 9x9 instance, and
the three that had one were measured and killed.

| idea | source | evidence | verdict |
|---|---|---|---|
| P vs NP; claimed refutations of the exponential-time hypothesis; VP vs VNP claims (2026, unreviewed, from secondary sources) | Clay problem; preprints | asymptotic statements; one preprint puts the crossover near 2^(8.6·10^9) variables; a 9x9 puzzle has 729 | KILL |
| Riemann hypothesis (2026 Lean announcement, unverified; Guth and Maynard 2024) | - | about zeros of zeta and primes; no link to constraint search | KILL |
| Symmetry breaking on 4-cell unavoidable rectangles (a rigorous "unique rectangle" rule, correct on multi-solution puzzles) | McGuire et al. 2012; Bogaerts et al. 2023 | prototype validated on every dataset, both limits: -6 to -14% nodes under tdoku's rule, -0.3 to -2.4% under the volume rule, about 2,400 instructions per scan | KILL |
| #SAT-style component decomposition | SharpSAT-TD 2021-23 | 0.5-0.8% of search nodes on hard sets lie under a node whose problem splits | KILL |
| Dynamic programming over bands, transfer matrices, tensor networks | Felgenhauer and Jarvis 2005; Kourtis et al. 2019 | enumerating the two smallest bands of an 1106 puzzle costs at least 437K instructions; the whole solve costs 359-452K | KILL |
| Belief / survey propagation, solution-density branching | Braunstein et al. 2005; Pesant et al. 2012 | one sweep costs more than a node; PR #14 is the cheap member of this family | KILL |
| Bounded variable addition, proof-complexity counting arguments | Haberlandt et al. 2023; Haken 1985 | triads and band configurations already are the auxiliary variables; the counting step is all-different GAC (track 1) | KILL |
| AlphaDev, FunSearch, AlphaEvolve, neural branching | DeepMind 2022-25; Gasse et al. 2019 | inference costs far more than a 1,000-2,000-instruction decision; machine-assisted search of heuristics is how PR #14 was found, and track 4 measured the headroom left | KILL for this project |
| Gröbner bases, quantum backtracking, Ramsey / sunflower / Latin-square results, phase transitions | various | seconds per puzzle, no hardware, or existence statements | KILL / context |

## 7. Language, compiler and operating system

Full report: [`research/lang_os/REPORT.md`](research/lang_os/REPORT.md). Question (from
the owner): is there a faster language, or anything at kernel level, that would make the
solver faster? Compilers: rustc 1.97.0 (LLVM 22.1.6), clang 18.1.3, gcc 13.3.0. Times are
floors of 3-4 interleaved runs, tuned build, measured on `tdoku_port` (the same algorithm in
every language).

| idea | evidence | verdict |
|---|---|---|
| Another language or compiler for the same algorithm | upstream C++ tdoku doing the same work: clang 0.948-1.022x of the Rust port over 8 datasets and both modes; g++ 1.00-1.13x. All three compilers emit the same SIMD work (108.0M / 111.8M / 117.5M instructions on 1106); the difference is scalar bookkeeping | KILL: language does not matter |
| Remove Rust's leftover bounds checks (four range hints) and the 128-bit clue loop | instructions -6.0% to -17.8%; time -4.9% kaggle, -3.2% 17_clue, -2.5% 1106, -8.6% gen_puzzles (limit 2, same-binary A/B) | CONTINUE: adopted (D17) |
| Hand-written assembly | not written; bounded by estimate under 10% of time, since the SIMD instruction count is already compiler-independent | KILL as a language question |
| Zig, ISPC | not installed, not measured; Zig release builds use LLVM, like clang | not measured |
| Build flags: opt-level 2 / s, no LTO, thin LTO, codegen units, panic strategy, loop / function / block alignment, inline threshold, frame pointers, static CRT | each neutral or slower: opt-level s +6.7-14.5% time, opt-level 2 +1.8-5.5%, no LTO +3.4-4.5%; five variants with identical instruction counts differ by up to 1.4% in time (code-layout bias) | keep opt-level 3, fat LTO, 1 codegen unit, panic=abort |
| `-C relocation-model=static` | instructions -2.2% to -3.1%; time 0.992-0.996x, inside the layout bias | optional, not adopted (not applicable to the library or wasm) |
| BOLT post-link optimisation | time 0.998-1.013x of base; the hot code is about 9.9 KB in 3 pages | KILL |
| Kernel module, unikernel, io_uring, eBPF | the solve loop makes 0 system calls and takes 0 page faults (113 syscalls and 4,276 faults with 1 pass and with 51 passes); about 0 instruction-cache and last-level-cache misses. There is nothing for the kernel to remove; eBPF has no SIMD | KILL |
| OS launch settings: ASLR off, real-time priority, nice, mlockall, huge-page heap | none moves the timing floor by more than 1-3% (the spread of repeated runs); `chrt -f` is harmful here (two 44-47 ms throttling gaps per 2 s) | KILL as speed levers |
| Bare-metal isolation (isolcpus, nohz_full, turbo and SMT control) | not measurable in this guest; interruptions cost 1.9-6.7% of wall time here, which bounds what isolation could return | not measured |
| Multi-thread batch throughput, native (separate claim category) | `tdoku_port`, limit 2, 4 threads: 3.84M puzzles/s on kaggle, 1.31M on 17_clue, 51,112 on 1106 (lower bounds: other jobs were running); 2.95-3.23x of one thread | CONTINUE as its own category; rivals not run in it |
| wasm worker threads (separate category) | Node 22, simd128, 3 workers: 2.03M puzzles/s on kaggle, 0.76M on 17_clue | CONTINUE as its own category |
| Relaxed SIMD, wasm tail calls, WebGPU | not measured; relaxed SIMD is behind a flag in Safari, the recursion is not in tail position, GPU is a batch category | not measured |
| FPGA / ASIC | published designs exist; none found that beats a tuned CPU solver on a public dataset (sources not fully verified) | different category |

Two findings shape the benchmark protocol rather than the engine:

- **The machine's noise is host-level.** 17-28% of process runs are 6-64% slow for their
  whole duration, and a pure register spin loop varied between 64.5 and 81.3 iterations/µs
  within 10 s. Single runs are unreliable; margins under about 3.5% (kaggle), 2.5% (17_clue)
  and 1.5% (1106) are not resolved even from the minimum of 3 runs.
- **"Fastest in the world" is not a sentence the evidence can carry.** What can be supported
  is: on dataset D, in mode M, single thread, on CPU class C with flags F, the engine is
  faster than each named solver at its pinned version by a margin above the measured
  resolution. Private solvers, other CPUs, bare metal, GPUs and dedicated hardware are
  outside any such statement. `CLAIM.md` follows this form.

## 8. In-house experiments outside the tracks (decision log)

| experiment | evidence | verdict |
|---|---|---|
| Naive lookahead branching (D4) | fewer nodes, more propagations than it saves | KILL |
| Worklist ("wave") propagation (D5) | slower in search; superseded at the root by the SIMD front end | KILL |
| Profile-guided optimisation of the tdoku port (D6) | no measurable effect; BOLT (section 7) confirms there is no code-layout problem to fix | not adopted |
| Lazy unit nogoods on top of the volume rule (D10) | instructions -0.27% on 1106 | KILL |
| Volume rule after k failures / after k nodes; node-weight gates; root-weight band (D15) | 11-13% more instructions on 1106, or no better on easy sets | KILL in favour of the root-weight gate |

## 9. Red-team audit

This section records the audit of the first deliverable (engine `8143eb1`). Its verdict table
is history: the engine of rounds 2 and 3 is behind in no cell, and the current verdicts are
in `CLAIM.md`.

Ran last, independently, on the published tables and raw files (2026-12-05, HEAD c7ab8a5);
full report: [`research/red_team/REPORT.md`](research/red_team/REPORT.md). It recomputed all
72 native headline cells from the raw rows with its own scripts (0 arithmetic
disagreements) and reached these verdicts:

| statement | verdict | deciding evidence |
|---|---|---|
| "fastest Sudoku solver in the world" | not supported | behind on serg in both modes (1.08, 1.10); behind on 4 datasets with AVX2 flags; one machine; no ARM back end; Schoku and others outside the harness |
| "fastest Sudoku solver on the web" | not supported | on magictour the wasm build is level with tdoku's and 6-18% slower than our own tdoku port; 5 of 9 datasets; no Safari, ARM or mobile; rival wasm builds are ours |
| "fastest or tied on N of 9 datasets, against the solvers in our harness" | supported with limits | AVX-512: 8 (limit 1), 6 (limit 2); AVX2 flags: 7 and 5 |
| versus `engine.js` | supported with limits | browser: 4.4x to 12.4x by median |
| versus npm packages | supported with limits | 26 packages; fastest correct one 10x to 31x slower by median |

Findings that changed files: the "by median" column of the headline divided by the wrong
rival (fixed); a one-round artefact in the larger-sample table (rounds added, thin cells
marked); the commit list of the environment section was incomplete (fixed); the README
overstated how rivals are run (fixed); the wasm package had no full differential (added:
`bench/scripts/differential_wasm.mjs`). Findings that stay as caveats: one shared VM,
in-sample tuning, rivals built by us without PGO and with a string conversion their own
benchmarks do not pay, hard-set parity with tdoku PR #14 by construction. The audit also
checked whether the floor statistic favours `apex`: by floor the tuned win/tie/loss count is
5/3/1 (limit 1) and 4/2/3 (limit 2); by median 6/2/1 and 4/3/2; by 25th percentile 7/1/1 and
4/4/1. The floor is the least favourable of the three on the tuned build.

The claim wording that survives, the caveats and the list of what would upgrade each
statement are in [`CLAIM.md`](CLAIM.md).

### Audit of the round 3 claims (2026-12-06, commit 3da7057)

A second independent review, of the claim documents written for the round 3 engine; full
report: [`research/red_team/ROUND3.md`](research/red_team/ROUND3.md), scripts and outputs in
`research/red_team/round3/`.

| checked | result |
|---|---|
| 585 values typed in `CLAIM.md`, `STATUS.md`, `SUMMARY.md`, `bench/CODEGOLF.md` | 0 mismatches with the raw files |
| native verdicts (54 cells; full-size 18) | 42 / 12 / 0 and 15 / 3 / 0 recompute |
| browser verdicts (25 comparisons; batch) | 22 / 3 / 0 and 24 / 1 / 0 recompute |
| 12 other statistics and thresholds for the native verdict | "ahead" between 39 and 49 of 54; "behind" 0 in all |
| any solver faster than `apex` in any cell of any raw file | none |
| engine sources across the commits of the rows | identical apart from comment lines |
| sentence A as written | not signable: "every solver we could build and validate" was not true of gss and Schoku; 42 of 54 was quoted beside two of the three conditions |

27 findings: 4 wrong numbers (25 "builds" that are 25 solvers in 28 builds; a correctness
statement that held for `apex` only; an instruction count from before D17; a level cell
missing from `SUMMARY.md`), 7 unsupported statements, 5 undisclosed choices, 5 on wording, 6
notes. None changed a verdict count. All were applied; `CLAIM.md`, section 8, lists what
changed for each. Three had consequences beyond wording:

- The derived numbers of the claim documents are now generated
  (`bench/scripts/claim_facts.py` -> `bench/results/round3_claim_facts.md`).
- The raw outputs of the Code Golf protocol runs are committed
  (`bench/results/raw/codegolf/`).
- A fourth native round with the solver order reversed was measured (D48): no effect of
  the position; 41 ahead, 13 level, 0 behind if all four rounds must agree.

## 10. Round 2 (2026-12-05): serg, AVX2-only builds, earlier pruning, a new rival

Goal set by the repository owner: win serg and the AVX2 build, find a better way to cut
search trees early, and place the engine on the Code Golf Stack Exchange challenge. Method:
an advisor critiqued the option lists before work started ([`research/advisor/PHASE1.md`](research/advisor/PHASE1.md)),
two literature scouts ran in parallel, an analyst dissected the new rival, then four
engineers worked in separate worktrees. Decisions: `DECISIONS.md` D20 to D37. All timing
figures below are floors in µs per puzzle from the reports named, on the shared 4-vCPU
Xeon; the regenerated tables of `RESULTS.md` are the reference.

| track | idea | measured | verdict |
|---|---|---|---|
| scout: sorting and selection ([`research/sorting/REPORT.md`](research/sorting/REPORT.md)) | sorting networks, AlphaDev, vqsort, learned sorts, heap results applied to the chooser | selection is about 70 of the chooser's 1,840 instructions per decision (4%) | KILL: nothing to sort |
| | branch-free chooser tail | simulated mispredicts 2.16 → 0.43 per decision; 0% to 2.7% time, inside code-layout noise | not adopted (D30) |
| | reorder puzzles inside a batch; secondary tie-break keys | ±1.5% of a random shuffle; nodes −0.6% to +1.0% | KILL |
| scout: equivalent problems ([`research/equivalents/REPORT.md`](research/equivalents/REPORT.md)) | remove band configurations on no single-digit template, at the root only | nodes on forum_hardest_1106 0.708x (limit 2) under the PR #14 rule; deeper application costs 3x to 36x more calls for at most 4% more | BUILT (D25) |
| | dancing links / cells, ZDD, DSATUR, restarts, backbones, vivification, lookahead, Régin, IP, GPU, FPGA | previously measured or ruled out for 9x9 | KILL |
| | discovery: Sudoku Race, published the same day | faster than the round 1 engine on 5 of 9 datasets at limit 1 | added to the field (D20) |
| analyst ([`research/round2/SUDOKU_RACE_DISSECTION.md`](research/round2/SUDOKU_RACE_DISSECTION.md)) | where the rival's speed comes from | a cell-major front end with naked-single sweeps (higher instructions per cycle, not fewer instructions) and a scalar band engine entered for 255 instructions against our 1,575; its routing trees are worth at most 3.3% | port the two kernels, not the routing |
| serg ([`research/round2/SERG.md`](research/round2/SERG.md)) | band-word search (port of hydrosudoku's, BSD-2) as stage 2, started from the stuck front-end state | serg 0.74 / 0.74 of the old time (AVX-512 flags), 0.69 / 0.67 (AVX2 flags); unbiased 0.88 / 0.85 | BUILT, default (D21) |
| | wider gate; old stage 2 for some puzzles; second solution by digit-pair swap | hard sets +10% to +27%; slower; +13.8% instructions | rejected (D22 to D24) |
| prune ([`research/round2/PRUNE.md`](research/round2/PRUNE.md)) | root template elimination with gates (root weight ≥ 150, ≥ 21 clues) and an AVX2 kernel | forum_hardest_1106 0.724 / 0.714, forum_hardest_1905 0.801 / 0.730 of the time without it; easy sets within 3% | BUILT, default (D25) |
| | other gates, restart gate, re-propagation, runner-up reuse, top-K, no early exits | see D26 to D31 | rejected |
| avx2 ([`research/round2/AVX2.md`](research/round2/AVX2.md)) | packed 4-register front end, root empty-cell test, cheaper "exactly one of three" | AVX2 flags: kaggle 0.236 → 0.173, unbiased 1.223 → 1.015, 17_clue 1.353 → 1.042 (limit 1) | BUILT, default (D32, D33) |
| | skip stable registers, non-ternary closures, duplicate-clue exit | see D34 | rejected |
| front ([`research/round2/FRONT.md`](research/round2/FRONT.md)) | naked singles first inside the round front end | kaggle −23%, little elsewhere | superseded (D35) |
| | cell-major front end ported from Sudoku Race (MIT) | kaggle −18% to −23% against the packed front end; unbiased, 17_clue, serg +1% to +6% | BUILT (D36), used for puzzles with ≥ 30 clues (D37) |
| coordinator | hybrid: cell-major sweeps to the first stall, then packed rounds | equal on kaggle, worse than both elsewhere | rejected (D36a) |
| | clue-count switch between the two front ends | kaggle −19% to −22%; serg +3% to +6%; gen_puzzles +12% with AVX2 flags; property corpus +1% to +4% | default, with those costs (D37) |

What did not transfer, in one line each: recent sorting and selection results target sizes
this engine does not have; exact-cover and decision-diagram methods lose to bitboard
propagation at 9x9; inference deeper than the root costs more than it saves; a cheap
"second solution" shortcut for many-solution puzzles was not found.

Three thresholds in the engine were chosen on the benchmark datasets (root weight 150 and 21
clues for the template step, 30 clues for the front-end switch). Out-of-sample checks: the
mixed and property corpora (`bench/data`) and, after the advisor's second review, held-out
and freshly generated puzzles (D38, D39: both thresholds kept; costs of 4% to 17% on inputs
with several solutions stated there).

Code Golf placement: [`bench/CODEGOLF.md`](bench/CODEGOLF.md).

## 11. Round 3 (2026-12-06): where the merged engine spends its instructions, and the seams

Goal set by the repository owner: keep the ported parts with attribution and optimise
further. Method: profile first ([`research/round3/PROFILE.md`](research/round3/PROFILE.md):
instructions per puzzle by phase for nine datasets and both limits, AVX2 build under
callgrind, plus the closest rival phase against phase on the four level cells), then four
engineers in separate worktrees on the profile's candidates, then the coordinator's check of
the merge against the round 2 binaries. Decisions: `DECISIONS.md` D40 to D47. No change in
this round alters the path a puzzle takes or the branch the search picks (node counts
identical), so no threshold was added.

| track | idea | measured | verdict |
|---|---|---|---|
| profile | where the instructions go (AVX2 build, first solution) | kaggle: front end 81%; 17_clue: front end 74%; serg: band-word search 72%; forum_hardest_1106: triad propagation 61%, chooser 28%, template step 6% | basis for the tracks |
| | level cells against the rival | kaggle limit 2: 1,763 vs 1,774 instructions (Sudoku Race writes no solution); 17_clue limit 1: 9,471 vs 12,355 with only 3% less time; magictour limit 2: 45,166 vs 46,787 with equal time | instruction cuts cannot move 17_clue and magictour |
| hand ([`research/round3/HAND.md`](research/round3/HAND.md)) | direct hand-over from the cell-major front end to the band-word search, cheaper parse and output, rare paths out of line | instructions: kaggle −6.5%, gen_puzzles −5.0%, serg −3.9%; time (AVX-512 flags, limit 1 / 2): kaggle −5.3% / −7.5%, gen_puzzles −5.2% / −2.3%, serg −2.0% / −2.0% | BUILT, default (D40, D41) |
| | AVX-512 kernels for that parse and hand-over | fewer instructions, kaggle +10.8% time | rejected (D45) |
| inject ([`research/round3/INJECT.md`](research/round3/INJECT.md)) | AVX2 injection into the triad search (1,700 → 490 instructions per entry), inline state copies | instructions: magictour −2.9% to −3.8%, hard sets −1.3% to −2.3%; time 0% to −3% | BUILT, default (D42) |
| | propagation call shapes (inlined pending test, PR #14's shape, `vpermd` peers) | fewer instructions and slower, or more instructions | rejected (D46) |
| | why magictour limit 2 is level with tdoku + PR #14 | identical tree, 5% fewer instructions, same or up to 5% more time; not mispredicts, not call structure | open: needs cycle counters |
| chooser ([`research/round3/CHOOSER.md`](research/round3/CHOOSER.md)) | same choices with a cheaper kernel | chooser instructions −11.4% to −11.9% (AVX2 flags); time ratio 0.946 to 1.060, no consistent sign | variant `_cv1` (D43) |
| | incremental chooser | 35% to 51% of boxes reusable; estimated −2.6% instructions (AVX2 flags), none with AVX-512 flags | not built (D43) |
| kernel ([`research/round3/KERNEL.md`](research/round3/KERNEL.md)) | simd128 template kernel for wasm | Node: hard sets −5% to −14%, held-out many-solution sets −6% to −18% | BUILT, wasm default (D44) |
| | packed 8-register front end for wasm | Node: kaggle −11% to −14%, 17_clue −9% to −10%, unbiased −6% to −7%, gen_puzzles −5% to −7% | BUILT, wasm default (D44) |
| | AVX-512 template kernel | ±5%, mixed sign, 6 datasets × 2 limits × 3 invocations | variant `_t5` (D45) |
| | simd128 cell-major front end | estimate only: 36 live vectors on 16 registers | not built (D46) |
| coordinator ([`research/round3/MERGED_AB.md`](research/round3/MERGED_AB.md)) | merged engine against the round 2 binaries, 3 alternating rounds | kaggle 0.916 / 0.910, gen_puzzles 0.943 / 0.909, serg 0.938 / 0.948 of the old time (AVX-512 flags); other sets within 4% | default kept as merged (D47) |

### Round 4: why `apex` was weak on magictour in WebAssembly (2026-12-06, D49)

Full report: [`research/round4/WASM_MAGICTOUR.md`](research/round4/WASM_MAGICTOUR.md).

| idea | measured | verdict |
|---|---|---|
| wasm build branches by tdoku's rule instead of the gated volume rule | Node, shipping builds: magictour 0.894 (limit 1) and 0.969 (limit 2) of the old time; 1106 0.959 and 0.856; kaggle and 17_clue within 1%; Firefox 17_clue limit 2 up to 2.4% slower | kept (D49) |
| volume rule only at nodes with at least 140 band configurations (`apex_w140`) | magictour limit 1: 0.920 Node, 0.928 Chromium, 0.957 Firefox; no slower cell | not chosen: smaller gain, threshold fitted on the benchmark sets |
| round 3 chooser kernel as wasm default | 0.953 | not chosen |
| root-weight gates 140 to 999; volume after k failures or k nodes | no variant better than the plain switch | rejected |
| chooser kernel rewritten for V8 | within 3% | tie, rejected |
| stage 2, hand-over, template step, front end as the cause | each moves magictour by less than 3% | ruled out |

