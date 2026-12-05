# Branching heuristics (research/heuristics)

All numbers: this machine, tuned build (`RUSTFLAGS="-C target-cpu=native"`), limit 2 unless stated. Dataset columns are always 1106 (n=375) / 1905_11+ (n=3000) / magictour (n=1465) / 17-clue (n=5000) / serg (n=10000) / gen (n=50000). Nodes are `branch_nodes` per puzzle (binary decision nodes) and are deterministic. Times are µs/puzzle from `sbench`'s `run`, with `tdoku_port` in the same invocation.

The machine was very noisy: identical code differed by up to 25% between runs. I therefore give the minimum of `best_us` over 1-7 runs, the ratio of those minima, and in brackets the range of same-run median ratios where it matters.

## Prototype, build, run

- Crate: `/home/user/sudoku-solver-rust/research/heuristics/` (copy of the template; `src/tdoku/{mod,pair,vec_*}.rs` are verbatim copies of the engine's port, so the rules run inside the real solver).
- `src/tdoku/heur.rs`: scalar rule laboratory. It holds the exact 8-bit replica of PR #14 (`choose_pr8`), the float version with ablation switches (`choose_fl`), cheap rules, classic CP rules, linear models, policies and value orders.
- `src/tdoku/fast.rs`: SIMD implementations (`choose_vol` is PR #14's GFNI/AVX2 chooser translated to Rust; `choose_w`; an AVX-512 back end in `mod z`) and the `Fast` solver with policies.
- Licence: PR #14 code and tdoku are BSD-2-Clause; the translated parts carry attribution in the file headers. No forbidden source was opened.

Build:
```
cd research/heuristics && RUSTFLAGS="-C target-cpu=native" taskset -c 0-2 cargo build --release --target-dir /home/user/sudoku-solver-rust/target/research-heuristics
```
Node counts (no lock needed):
```
H=target/research-heuristics/release/research-heuristics
taskset -c 0-2 $H exp --specs 'td@a=td;pr@a=pr;fail1@a=pr,b=td,pol=fails:1' --sets 1106,1905,magic,17,serg,gen --limit 2 [--permute 7]
```
Timing: `research/heuristics/time1.sh`, `time2.sh`, `time3.sh` (each line is one `flock /tmp/sudoku-bench.lock $H run --solvers tdoku_port,... --passes 5|7 --min-time-ms 300`). Aggregate with `python3 research/heuristics/agg.py research/heuristics/results/*.jsonl`; the result is in `results/aggregate.txt`. Exclude `t1.jsonl`, which predates the inlining fix.

Engine names used below:
- `f_pr`: PR #14 rule always.
- `f_pr_fail1`: tdoku's rule until the first failed arm, PR #14 after.
- `f_pr2`: PR #14 with smaller-volume-first on n=2.
- `f_pr2_fail1`, `f_pr2_w120f`: the two recommended variants.
- `f_w*`: W rule. `f_pz*`: AVX-512 back end.

Raw node outputs are in `out_q1a..c.txt`, `out_q2a..c.txt`, `out_q3_l1/l2.txt`, `out_q4_l1/l2.txt`, `out_q5_*.txt`, `out_q6.txt`.

## Idea 1: PR #14 "smallest estimated search volume" (reproduction and ablation)

**Core idea.** Source: tdoku PR #14 (2026-11, BSD-2), `third_party/competitors/tdoku-pr14/src/solver_dpll_triad_simd.cc`, namespace `branch_volume`. For every band b, digit d and configuration c still possible, consider the binary split {c} | C\{c}. Score it as

s = ln( n^-β · P+ + ((n-1)/n)^β · P- ) + g(n) + gR · R

where P± = Π over the 3 crossing bands of (k±/n_j)^α. Here k± is the number of the crossing band's configurations of d that survive each arm, n_j is that band's current count, n = |C| and R is the band's total configuration count. Constants: α 1.1, β 0.6, g(2)=0, g(3)=−0.25, g(≥4)=−0.1, gR 0.015. The minimum-s split is chosen.

**Why it might win.** It chooses among up to 324 splits instead of tdoku's "band with fewest configurations, then a 2-configuration digit, first configuration". In wasm only the arithmetic survives (see the wasm section).

**Reproduction.** The scalar replica and the SIMD translation give exactly the C++ guess counts and solution counts:

| rule | 1106 | 1905_11+ | magictour | 17-clue | serg | gen |
|---|---:|---:|---:|---:|---:|---:|
| tdoku (`td`) | 110.443 | 62.136 | 8.945 | 0.541 | 7.045 | 0.298 |
| PR #14 8-bit (`pr`, = `f_pr` = C++ `tdoku_pr14`) | 54.555 | 33.672 | 5.047 | 0.331 | 6.454 | 0.242 |
| same formula in f32 | 54.480 | 33.614 | 5.085 | 0.332 | 6.423 | 0.243 |

On 1106, PR #14 picks n=2 in 15,084 of 20,458 decisions, n=3 in 3,576 and n≥4 in 1,798. It picks tdoku's band 34% of the time and tdoku's band and digit 8% of the time.

**Ablation** (nodes/puzzle, limit 2):

| variant | 1106 | 1905_11+ | magictour | 17-clue | serg | gen |
|---|---:|---:|---:|---:|---:|---:|
| α = 0 (no crossing term) | 483.1 | 263.5 | 26.97 | 1.830 | 6.896 | 0.214 |
| raw k instead of k/n | 590.1 | 213.1 | 15.41 | 0.955 | 6.420 | 0.247 |
| V+ only | 197.6 | 123.2 | 24.81 | 2.200 | 5.005 | 0.153 |
| P- = 1 | 92.26 | 55.53 | 8.473 | 0.584 | 5.840 | 0.192 |
| P+ = 1 | 75.77 | 45.36 | 6.519 | 0.471 | 7.204 | 0.312 |
| product of arms instead of sum | 91.60 | 58.44 | 11.24 | 0.760 | 5.505 | 0.172 |
| max of arms | 62.37 | 39.05 | 5.289 | 0.337 | 6.591 | 0.276 |
| β = 0 | 55.17 | 33.64 | 5.588 | 0.349 | 6.453 | 0.223 |
| g = 0 | 53.32 | 33.80 | 5.197 | 0.327 | 6.661 | 0.263 |
| gR = 0 | 55.00 | 34.01 | 4.960 | 0.342 | 6.149 | 0.227 |
| β = g = gR = 0 | 54.29 | 34.27 | 5.229 | 0.347 | 6.200 | 0.220 |
| α = 1, no constants at all | 53.94 | 34.15 | 5.268 | 0.348 | 6.183 | 0.219 |
| restricted to tdoku's band | 92.94 | 54.45 | 8.008 | 0.518 | 6.777 | 0.250 |
| restricted to tdoku's band and digit | 110.25 | 62.01 | 8.939 | 0.541 | 7.049 | 0.297 |
| only digits with the globally smallest n | 57.21 | 35.97 | 5.668 | 0.320 | 6.981 | 0.294 |
| first configuration of each digit only | 56.04 | 34.90 | 5.374 | 0.327 | 6.654 | 0.255 |

Findings:
- **The gain is the normalised crossing term summed over both arms, searched over all bands.** Removing the crossing term, the normalisation or either arm destroys it.
- **The four fitted constants are worth at most ±5%.** Without them nodes are −1% on 1106, +1.4% on 1905_11+, +4% on magictour, +5% on 17-clue, −4% on serg and −10% on gen.
- **Choosing the configuration within tdoku's (band, digit) is worth nothing.** The value lies in choosing the band and digit globally.

**Verdict: CONTINUE as the base rule.** Strongest evidence: 1106 limit 2, `f_pr` 40.32 µs against `tdoku_port` 59.80 µs (0.674x) at 54.56 against 110.44 nodes. C++ `tdoku_pr14` against `tdoku_cc` in my harness run: 40.70 against 58.91 µs (0.69x). It must not be the sole policy; see ideas 3 and Q3.

## Idea 2: a much cheaper rule

Clean-room, mine.

- **W rule:** S(b,d) = Σ over c in C of Π_p k_p(c)/n_p; choose the (b,d) with the smallest S and split off the configuration with the smallest product. It needs no per-arm log-sum-exp.
- **Count-only rules:** `cheap5..8` use only the n counts, no crossing sets.
- **Band-restricted rules:** `cheap0/1`.

| rule | 1106 | 1905_11+ | magictour | 17-clue | serg | gen |
|---|---:|---:|---:|---:|---:|---:|
| W (scalar, min-product config) | 58.15 | 37.18 | 5.670 | 0.354 | 6.052 | 0.235 |
| W SIMD (`f_w`) | 59.03 | 37.59 | 5.644 | 0.344 | 6.104 | 0.235 |
| W on n=2 digits only (`f_w2`) | 59.28 | 37.42 | 5.545 | 0.320 | 6.134 | 0.241 |
| cheap2: all bands, n=2 digits, raw products | 58.18 | 36.81 | 5.532 | 0.323 | 6.934 | 0.295 |
| cheap1: tdoku's band, n=2, raw products | 94.67 | 56.28 | 8.011 | 0.519 | 7.086 | 0.298 |
| cheap0: tdoku's (band, digit), best config | 110.32 | 62.04 | 8.944 | 0.541 | 6.487 | 0.262 |
| cheap6 / 7 / 8 (counts only) | 146.4 / 130.1 / 311.8 | 91.8 / 69.6 / 131.1 | 13.3 / 9.3 / 12.9 | 1.26 / 0.55 / 0.70 | ~7.0 | ~0.30 |
| cheap5 (counts only, smallest crossing product) | 741.2 | 280.5 | 23.77 | 1.414 | 7.159 | 0.312 |

Chooser micro-benchmark (`$H bench-choose --set 1106|serg`, TSC cycles per call over real search states, three runs):

| chooser | cycles/call |
|---|---:|
| tdoku's | 54-66 (24.5 ns) |
| PR #14 SIMD | 210-288 on 1106, 178-265 on serg (91 ns) |
| W SIMD | 171-198 (74 ns) |
| shared front end alone (crossing-compatible sets) | 52-60 |
| scalar replica | 4,378 |

Findings:
- **W is only 19-30% cheaper per call and costs 8-12% more nodes.** Timed: `f_w` 1106 limit 2 43.32 µs (0.724x) against `f_pr` 40.32 (0.674x); serg 2.02 against 2.11 µs, still 1.25x of `tdoku_port`.
- **Anything that avoids the crossing sets is no better than tdoku's rule.** Count-only and band-restricted rules sit at or above tdoku's node count.
- **The cost sits in the per-configuration back end, not the front end.** This corrects an earlier working assumption of mine.

**Verdict: KILL natively.** W is slower than `f_pr` on every hard set and does not fix serg; count-only rules lose on nodes. W remains the first candidate for wasm simd128 because it has no 8-bit log-sum table lookups, but that is unmeasured.

## Idea 3: adaptive policies (when to pay for the expensive rule)

Mine. A "failed arm" is a branch arm whose propagation returns a contradiction. "Root weight" W is the total number of band-configuration bits over the 6 bands after clue initialisation (maximum 324). Its p5-p95 ranges: 1106 157-169, 1905_11+ 151-165, magictour 105-154, 17-clue 66-150, unbiased 71-121, serg 99-117, gen 64-189.

Nodes/puzzle, limit 2:

| policy | 1106 | 1905_11+ | magictour | 17-clue | serg | gen |
|---|---:|---:|---:|---:|---:|---:|
| tdoku | 110.44 | 62.14 | 8.945 | 0.541 | 7.045 | 0.298 |
| PR #14 always | 54.56 | 33.67 | 5.047 | 0.331 | 6.454 | 0.242 |
| PR #14 for the first 1 / 8 / 64 nodes, then tdoku | 59.50 / 64.62 / 85.22 | 35.99 / 40.01 / 56.84 | 5.92 / 7.45 / 8.84 | 0.39 / 0.48 / 0.54 | 6.44 / 7.04 / 7.05 | 0.25 / 0.27 / 0.30 |
| PR #14 while depth < 4 / < 8, then tdoku | 89.64 / 57.92 | 48.00 / 34.38 | 5.41 / 5.10 | 0.34 / 0.33 | 6.56 / 6.44 | 0.28 / 0.26 |
| tdoku while depth < 2 / < 4, then PR #14 | 63.52 / 73.34 | 38.05 / 45.17 | 6.70 / 8.04 | 0.44 / 0.49 | 6.46 / 6.75 | 0.25 / 0.26 |
| PR #14 when node weight ≥ 90 / 100 / 120 | 55.25 / 58.30 / 75.93 | 34.13 / 35.58 / 44.38 | 5.32 / 5.65 / 7.21 | 0.36 / 0.40 / 0.46 | 6.68 / 6.90 / 7.05 | 0.26 / 0.27 / 0.28 |
| **fail1**: tdoku until the first failed arm, then PR #14 | 63.93 | 39.05 | 6.549 | 0.434 | 7.034 | 0.297 |
| after 2 / 8 failed arms | 64.28 / 66.08 | 39.35 / 41.10 | 6.80 / 7.64 | 0.45 / 0.49 | 7.04 / 7.05 | 0.30 / 0.30 |
| PR #14 at the root only, then fail1 | 59.97 | 37.13 | 5.783 | 0.351 | 7.088 | 0.294 |
| **root W ≥ 120 or fail1** | 54.56 | 33.67 | 5.271 | 0.405 | 7.034 | 0.248 |
| root W ≥ 140 or fail1 | 54.56 | 33.67 | 6.173 | 0.423 | 7.034 | 0.253 |

Share of decisions that use the expensive chooser:
- fail1: 1106 91%, magictour 65%, serg 10.7%, gen 4.7%.
- root W ≥ 120 or fail1: 1106 100%, magictour 92%, serg 10.7%, gen 75%.

Limit-2 times (min best µs; ratio; same-run median ratio range in brackets):

| dataset | tdoku_port | PR #14 always (`f_pr`) | fail1 (`f_pr_fail1`) | root W ≥ 120 or fail1, smaller-first (`f_pr2_w120f`) |
|---|---:|---:|---:|---:|
| 1106 | 59.80 | 40.32, 0.674 (0.61-0.72) | 46.15, 0.772 (0.70-1.15) | 40.46, 0.677 (0.62-0.81) |
| 1905_11+ | 37.80 | 26.97, 0.713 (0.61-0.85) | 30.25, 0.800 (0.67-0.82) | 27.15, 0.718 (0.61-0.72) |
| magictour | 6.662 | 5.256, 0.789 (0.68-0.80) | 6.124, 0.919 (0.77-0.92) | 5.487, 0.824 (0.69-0.81) |
| mixed (11,840) | 15.49 | 11.21, 0.724 | 12.78, 0.825 (0.85-0.86) | 11.28, 0.728 (0.72-0.73) |
| 17-clue | 2.364 | 2.293, 0.970 | 2.329, 0.985 | 2.315, 0.979 |
| unbiased (20,000) | 2.297 | 2.287, 1.00 (0.90-1.08) | 2.312, 1.01 (0.90-0.98) | 2.312, 1.01 (0.90-1.20) |
| kaggle | 0.802 | 0.807, 1.01 | 0.808, 1.01 | 0.797, 0.99 |
| serg | 1.620 | 2.112, 1.304 (1.24-1.54) | 1.701, 1.050 (1.00-1.08) | 1.688, 1.042 (1.03-1.26) |
| gen | 0.258 | 0.274, 1.063 | 0.257, 1.00 (1.00-1.05) | 0.273, 1.04 (1.04-1.05) |
| props (10,502) | 1.242 | 1.394, 1.12 | 1.253, 1.01 | 1.340, 1.08 |

Limit-1 times (the fail1 column here is the smaller-first variant where marked):

| dataset | tdoku_port | `f_pr` | fail1 | `f_pr2_w120f` |
|---|---:|---:|---:|---:|
| 1106 | 32.48 | 21.97, 0.676 | 25.08, 0.772 | 20.55, 0.633 |
| 1905_11+ | 20.31 | 14.97, 0.737 | 17.15, 0.844 | 14.36, 0.707 |
| magictour | 4.487 | 3.791, 0.845 | 4.229, 0.942 | 3.975, 0.886 |
| serg | 1.438 | 1.849, 1.286 | 1.430, 0.995 (1.01-1.08) | 1.467, 1.020 (0.99-1.02) |
| gen | 0.255-0.259 | 0.273, 1.06-1.07 | 0.256, 1.00-1.04 | 0.274, 1.04-1.06 |
| props | 1.175 | 1.321, 1.12 | 1.186, 1.01 (`f_pr2_fail1`) | 1.275, 1.085 |
| unbiased | 2.105 | 2.129, 1.01 | 2.120, 1.01 (`f_pr2_fail1`) | 2.163, 1.03 |

An early single run showed unbiased at 0.90x for all variants. Two later runs gave 1.00-1.02x, so unbiased is neutral; the 0.90 came from a slow `tdoku_port` sample.

**Verdicts:**
- **fail1: CONTINUE.** It removes the regression: gen and props at 1.00-1.01x, serg at 1.00-1.05x. It keeps about two thirds of the hard-set gain: 1106 0.77x, 1905_11+ 0.80x, magictour 0.92x, mixed 0.83x.
- **Root W ≥ 120 or fail1: CONTINUE, recommended.** It keeps the full PR #14 gain on 1106, 1905_11+ and mixed (0.68 / 0.72 / 0.73x) and holds serg at about 1.02-1.05x. It pays +4-6% on gen and +7-9% on props, where it costs time but still saves nodes.
- **No threshold separates gen from the hard sets.** Gen puzzles that survive initialisation have root weights up to 189, above 1106's.
- **First-K, depth and per-node-weight policies: KILL.** Each is dominated in nodes at an equal or larger expensive share by fail1 or the root test. Only `f_pr_first8` was timed, on props, at 1.04x.
- **Restart at the root with PR #14 after the first failed arm: KILL without building.** Estimated from node counts at 60.5 on 1106 and 7.7 on magictour, no better than "root only, then fail1".

Unvalidated wall-clock check on synthetic sparse sets (clues removed from hard puzzles; `results/sparse.txt`, not via the harness lock, minimum of 3):

| set | tdoku_port | `f_pr` | fail1 | W ≥ 120 or fail1 |
|---|---:|---:|---:|---:|
| sparse12 (ms per 20 reps) | 524 | 607 | 478 | 551 |
| hard_minus2 (ms per 20 reps) | 223 | 260 | 237 | 274 |

On multi-solution inputs derived from hard puzzles the root test is a 5-23% loss and fail1 is safer.

## Q3: why PR #14 loses on serg and gen

1. **It is not node count.** PR #14 has fewer nodes on both sets at both limits. Serg limit 1 / limit 2: tdoku 6.403 / 7.045, PR #14 5.875 / 6.454. Gen: 0.285 / 0.298 against 0.227 / 0.242. Nodes to the first solution on gen's solvable puzzles: 10.03 against 7.96.
2. **It is decision cost with nothing to amortise it.** Failed arms are 3.7-4.1% of arms on serg and about 1.2% on gen, against about 50% on 1106. A better split cannot prune what does not fail; it can only shorten the path to a solution by about 8%. Meanwhile each decision costs about 67-74 ns more: `f_pr` on serg limit 2 is +0.43-0.48 µs over `tdoku_port` for 6.45 decisions. Isolated, the chooser is 91 ns against 24.5 ns.
3. **PR #14's nodes are also heavier.** This is derived, not directly measured: on 1106, (time − chooser time) / nodes is about 670 ns against 525 ns, because the chosen splits trigger more propagation per node.
4. **The C++ gen regression at limit 1 is not the rule.** `tdoku_pr14` against `tdoku_cc` was 0.333 against 0.245 µs. In gen only 1,424 of 50,000 sampled puzzles survive initialisation and 1,361 need a guess; my Rust `f_pr` pays only +6-7% there. At limit 2 the same C++ pair measured 0.343 against 0.314. The extra roughly 90 ns/puzzle on puzzles that never branch looks like a build or code-layout artefact of the PR's solver instantiation, analogous to the inlining effect below. That is an inference; I did not profile the C++.

## Idea 4: value ordering

Clean-room; the standard "most promising value first" idea for limit 1 and "fail first" for limit 2.

| order (rule PR #14 unless stated) | limit | 1106 | 1905_11+ | magictour | 17-clue | serg | gen |
|---|---|---:|---:|---:|---:|---:|---:|
| tdoku, assert first | 1 | 59.76 | 34.24 | 6.072 | 0.456 | 6.403 | 0.285 |
| tdoku, negate first | 1 | 58.12 | 34.49 | 6.031 | 0.425 | 6.575 | 0.295 |
| assert chosen config first (PR #14 default) | 1 | 30.48 | 19.51 | 3.838 | 0.301 | 5.875 | 0.227 |
| negate first | 1 | 30.49 | 19.83 | 3.767 | 0.308 | 7.988 | 0.415 |
| larger-volume arm first | 1 | 34.26 | 20.83 | 3.992 | 0.311 | 8.567 | 0.484 |
| smaller-volume arm first | 1 | 26.71 | 18.51 | 3.614 | 0.298 | 5.426 | 0.208 |
| smaller-first on n=2 digits only (`f_pr2`) | 1 | 28.04 | 18.51 | 3.676 | 0.300 | 5.382 | 0.207 |
| assert first | 2 | 54.56 | 33.67 | 5.047 | 0.331 | 6.454 | 0.242 |
| smaller-first on n=2 only | 2 | 54.56 | 33.67 | 5.047 | 0.331 | 6.056 | 0.224 |
| larger-first | 2 | same | same | same | same | 8.859 | 0.489 |

- **Smaller-volume-first on n=2 is free.** For a 2-configuration digit the two configurations give the same split, so the rule just returns the one whose assert arm has the smaller estimated volume. No extra work is needed.
- **Limit 1 gains 5-8% nodes on the hard sets.** Timed on 1106 limit 1: `f_pr2` 20.55 µs (0.633x) against `f_pr` 21.97 (0.676x). On 1905_11+ limit 1: 14.35 against 14.97.
- **Limit 2 on unique puzzles is unchanged**, as it must be; multi-solution sets gain 6-7% nodes.

**Verdict: CONTINUE** (the n=2 form). Negate-first and larger-first: KILL.

## Idea 5: learned heuristics and generalisation

**Generalisation of PR #14's fitted rule.** Its gain holds on permuted puzzles and on sets it was presumably not tuned on:

| setting | rule | 1106 | 1905_11+ | magictour | 17-clue | serg | gen |
|---|---|---:|---:|---:|---:|---:|---:|
| `--permute 7` | tdoku | 113.59 | 65.69 | 9.100 | 0.577 | 7.118 | 0.298 |
| `--permute 7` | PR #14 | 54.93 | 33.77 | 5.054 | 0.335 | 6.503 | 0.242 |
| `--permute 7` | no constants | 54.58 | 34.29 | 5.278 | 0.341 | 6.293 | 0.219 |
| `--permute 20261205` | tdoku | 116.19 | 65.23 | 9.201 | 0.565 | 7.109 | 0.299 |
| `--permute 20261205` | PR #14 | 54.95 | 33.67 | 5.045 | 0.337 | 6.475 | 0.240 |

Other sets (forum_hardest_1905 n=3000 / mixed / unbiased n=20000): tdoku 52.61 / 24.20 / 1.113; PR #14 26.30 / 12.77 / 0.870; no constants 26.39 / 12.84 / 0.866.

The gain is not over-fitting. The node ratio is 0.48-0.53 everywhere hard, and the constant-free version does the same.

**Learned models** (`probe` subcommand; fitting scripts in the scratchpad, `py/fit.py` and `py/fit2.py`).
- Data: exact subtree sizes for every candidate split at sampled states. 8,988 training states from slices of 1905_11+ and forum_hardest_1905, about 133 candidates per state. Test on a disjoint 1905_11+ slice and on 1106, magictour and 17-clue, which were never trained on.
- Features: 15 from the volume rule's ingredients (log terms, n, R, counts) plus 6 cell-consequence features.
- Models: linear, fitted by least squares on per-state-centred ln(nodes) and by a soft-min policy objective.

One-step mean subtree size:

| chooser | train | test 1905_11+ | 1106 | magictour | 17-clue |
|---|---:|---:|---:|---:|---:|
| random | 20.39 | 23.03 | 36.18 | 5.04 | 2.28 |
| tdoku | 18.88 | 21.02 | 34.55 | 4.67 | 1.89 |
| PR #14 | 17.17 | 19.58 | 31.50 | 3.92 | 1.58 |
| LS, 15 features | 17.17 | 19.52 | 31.98 | 4.03 | 1.67 |
| soft-min, 15 features | 16.96 | 19.36 | 31.45 | 3.97 | 1.62 |
| soft-min, 15 + 6 cell features | 16.94 | 19.41 | 31.39 | 3.97 | 1.61 |
| oracle (best candidate) | 11.62 | 13.23 | 20.32 | 2.07 | 1.08 |

End to end, limit-2 nodes: soft-min 58.23 / 34.85 / 5.533 / 0.370 / 7.355 / 0.299; LS 58.60 / 34.89 / 6.181 / 0.412 / 6.572 / 0.210. Both are worse than PR #14 (54.56 / 33.67 / 5.047 / 0.331) on every hard set.

**Verdict: KILL** learned linear scores over these features. The best model's one-step gain over PR #14 is 1% and it loses 3-10% end to end. It would cost at least as much as PR #14 at inference, since it uses the same features plus a dot product. The oracle gap (31.5 → 20.3 on 1106) shows headroom exists, but not in features computable from counts. Non-linear models were not tried.

## Idea 6: classic CP heuristics

Textbook dom / most-constrained-variable rules, clean-room.

| rule | 1106 | 1905_11+ | magictour | 17-clue | serg | gen |
|---|---:|---:|---:|---:|---:|---:|
| dom (cell with fewest candidates) | 260.1 | 128.5 | 13.02 | 0.822 | 6.567 | 0.302 |
| dom with configuration-count tie-break | 334.1 | 154.6 | 15.89 | 0.947 | 8.436 | 0.340 |
| globally smallest n (band, digit) | 174.3 | 95.47 | 11.53 | 0.785 | 7.031 | 0.307 |
| most constrained digit | 829.7 | 310.3 | 25.70 | 1.441 | 7.178 | 0.299 |
| bivalue cell, else tdoku | 238.6 | 120.7 | 12.99 | 0.800 | 6.567 | 0.309 |
| smallest n, then smallest R | 116.6 | 63.51 | 8.949 | 0.520 | 7.045 | 0.302 |

**Verdict: KILL all.** None gets below tdoku's own node count on the hard sets; the best is 116.6 against 110.4 on 1106. None was timed.

## Engineering findings

- **The chooser must be `#[inline(never)]`.** Inlined into the recursive `count_solutions`, every recursion frame carries about 170 vector spills: `f_pr` on 1106 was 49.87 µs (0.82x) inlined and 40.3-41.5 µs (0.67-0.69x) through a non-inlined wrapper. Any engine integration must keep the chooser out of the recursive frame.
- **AVX-512 single-register back end: KILL as built.** `fast.rs` `mod z`, `f_pz*`: identical nodes; microbench 245.7 against 267.0 cycles on 1106 but 194.7 against 177.8 on serg; timed 1106 limit 2 42.54 against 42.67 µs in the same run; serg slower, 2.37 against 2.11.

## wasm simd128

Nothing was measured in wasm.

- **Survives unchanged:** the policy (fail counter, root popcount) and the value order are scalar.
- **Does not survive as written:** the chooser uses GFNI, 256-bit registers and byte popcount. A simd128 version needs table lookups via swizzle and 2-4 vectors per step. My estimate, not a measurement, is 2.5-4x the native decision cost. That would shrink the hard-set gain and make the policy gate (fail1) more important there.
- **First thing to try in wasm:** the W rule (no log-sum table, 0.72x natively).

## LabState

I did not use `LabState`; I copied the port into my crate, because the rules need raw band and box vectors. Accessors that would have made it sufficient:
- `decide_config(band, digit, config, assert) -> bool`
- `band_configurations_raw(band) -> __m128i`
- `box_raw(box) -> __m256i`

## Recommended rule: specification

**State inputs.**
- `cfg[b][d]`: 6-bit set of configurations of digit d in band b (b = 0-2 horizontal, 3-5 vertical); n = popcount.
- `R[b]`: total configuration bits of band b.
- `E[b][p][e][d]`: for band b, peer box p (0-2) and mini-row/element e (0-2), the 3-bit set of positions where d is still possible in that mini-row.
- The crossing band of b at peer p is `3+p` for b < 3, else `p`.
- The executable definition is `choose_pr8_key` in `/home/user/sudoku-solver-rust/research/heuristics/src/tdoku/heur.rs` (lines 179-237); the SIMD form is `choose_vol` in `fast.rs`.

**Score** (8-bit negative-log units, about 34.5 per nat; larger key is better).

Tables:
- `Q = [255,68,42,26,15,7,0]`
- `QN = [0,68,42,26,15,7,0]`
- `FP = [0,0,14,23,29,33,37]`
- `FM = [0,0,14,8,6,5,4]`
- `G = [0,0,9,0,5,5,5]`
- `CORR = [22,19,16,13,11,9,7,6,5,4,3,2,2,2,1,1]`
- `K_ELEM = [[0,1,2],[1,2,0],[2,0,1],[2,1,0],[0,2,1],[1,0,2]]`
- `K_PARTNER = [[4,3,5],[5,4,3],[3,5,4],[2,0,1],[0,1,2],[1,2,0]]`

For each (b, d) with n ≥ 2:
1. `B = sat( Σ_p QN[n of d in crossing band p] + G[n] + (R[b]*8 >> 4) )`. The QN sum wraps; the other additions saturate.
2. Per peer p and element e: `m[e] = E[b][p][e][d]` if some configuration in `cfg` uses element e at peer p, else 0.
 - `qp[p][e] = Q[popcount(E[b][p][e][d])]`
 - `qx[p][e] = Q[popcount(union of m over the other two elements)]`
 - `qt[p] = Q[popcount(m0|m1|m2)]`
 - For p = 0 only, add (saturating) `FP[n]` to `qp` and `FM[n]` to `qx` and `qt`.
3. For each configuration c in `cfg`, with `e = K_ELEM[c][p]`:
 - `up = sat Σ_p qp[p][e]`
 - `um = sat Σ_p min(qx[p][e], partner configuration K_PARTNER[c][p] in cfg ? qt[p] : 255)`
 - `L = min(up,um) − (|up−um| < 128 ? CORR[|up−um| >> 3] : 0)`, saturating at 0
 - `key = max(1, (L + 255 − B + 1) >> 1)`
4. Choose the maximum key. Ties go to the lowest band, then the lowest digit, then the lowest configuration (strict `>` in that iteration order). If no (b, d) has n ≥ 2, the state is a solution.

**Branch.** Assert the chosen configuration (arm 1), then eliminate it (arm 2).

**Value order.** If the chosen digit has n = 2, return of its two configurations the one with the larger `up` (smaller estimated volume) so that it is asserted first. For n ≥ 3 there is no change.

**Policy** (per puzzle, per `solve` call).
- Compute W = total configuration bits of the 6 bands after clue initialisation; keep `fails = 0`.
- At each decision node use the volume rule if `fails ≥ 1 || W ≥ W0`; otherwise use tdoku's `choose_band_and_value_to_branch` and its first-configuration split.
- Increment `fails` whenever an arm's propagation returns a contradiction.
- **W0 = 120 is the recommended default** (engine `f_pr2_w120f`). **W0 = ∞** (`f_pr2_fail1`) is the no-regression variant.
- Call the chooser through a non-inlined function.

**Expected nodes/puzzle:**

| variant | limit | 1106 | 1905_11+ | magictour | 17-clue | serg | gen |
|---|---|---:|---:|---:|---:|---:|---:|
| tdoku_port | 2 | 110.443 | 62.136 | 8.945 | 0.541 | 7.045 | 0.298 |
| W0 = 120 | 2 | 54.555 | 33.672 | 5.271 | 0.405 | 7.023 | 0.233 |
| W0 = ∞ | 2 | 63.925 | 39.046 | 6.549 | 0.434 | 7.023 | 0.297 |
| tdoku_port | 1 | 59.760 | 34.238 | 6.072 | 0.456 | 6.403 | 0.285 |
| W0 = 120 | 1 | 28.043 | 18.508 | 3.842 | 0.365 | 6.412 | 0.216 |
| W0 = ∞ | 1 | 35.240 | 23.101 | 4.725 | 0.389 | 6.412 | 0.283 |

Expected time against `tdoku_port`:
- **W0 = 120:** limit 2: 1106 0.68x, 1905_11+ 0.72x, magictour 0.82x, mixed 0.73x, 17-clue 0.98x, unbiased/kaggle 1.00x, serg 1.02-1.05x, gen 1.04-1.06x, props 1.07-1.09x. Limit 1: 1106 0.63x, 1905_11+ 0.71x, magictour 0.89x.
- **W0 = ∞:** limit 2: 1106 0.77x, 1905_11+ 0.80x, magictour 0.92x, mixed 0.83x, serg 1.00-1.05x, gen/props 1.00-1.01x.

**Composition.** It composes with a hydrosudoku-style front end: puzzles the front end solves never reach a decision. The policy state is two integers.

## Summary table

| idea | datasets helped | best measured ratio vs tdoku_port (same runs) | verdict |
|---|---|---|---|
| PR #14 volume rule, always on | 1106, 1905_11+, magictour, mixed | 0.67x on 1106 limit 2; but serg 1.30x, props 1.12x, gen 1.06x | CONTINUE as base rule, not as sole policy |
| Same rule without fitted constants | same sets, nodes within ±5% | not timed (same cost) | CONTINUE as a simplification option |
| W rule (cheaper SIMD) | hard sets | 0.72x on 1106; slower than PR #14 everywhere; serg 1.25x | KILL native; wasm candidate, unmeasured |
| Count-only / band-restricted cheap rules | none (nodes ≥ tdoku, or equal cost to PR #14) | not timed | KILL |
| fail1 policy | 1106, 1905_11+, magictour, mixed; easy sets neutral | 0.77x on 1106; serg 1.00-1.05x; gen/props 1.00-1.01x | CONTINUE |
| Root W ≥ 120 or fail1 | 1106, 1905_11+, magictour, mixed | 0.68x on 1106, 0.73x mixed; serg 1.04x; gen 1.04x; props 1.08x | CONTINUE (recommended default) |
| First-K / depth / per-node-weight policies | dominated in nodes by the two above | only `f_pr_first8` on props: 1.04x | KILL |
| Smaller-volume-first on n=2 | limit 1 on hard sets; multi-solution limit 2 | 0.63x on 1106 limit 1 (vs 0.68x without) | CONTINUE |
| Learned linear score | none | nodes 58.2 vs 54.6 on 1106; not timed | KILL |
| Classic CP rules (dom, most-constrained) | none | nodes 116.6 at best vs 110.4 on 1106; not timed | KILL |
| AVX-512 back end; restart on first fail | none | 42.54 vs 42.67 µs on 1106; restart estimated only | KILL |

## Caveats

- **Timing noise.** Ratios within about ±3% are not resolved. The serg +2-5% of the gated variants and the unbiased result fall in or near that band.
- **1905_11+ baseline.** Its `tdoku_port` sample varied between 37.8 and 49.9 µs across runs.
- **Not done:** wasm build or measurement, callgrind instruction counts, non-linear learned models, profiling of the C++ gen limit-1 anomaly.
- **Sparse-set timings** are wall-clock, outside the harness and unvalidated.
- **Repository state.** Only `target/research-heuristics` remains; the two extra target directories I used for queued timing binaries are deleted. `git status` shows some of my results files as modified tracked files, so another session committed an earlier state of this directory; I did not.
