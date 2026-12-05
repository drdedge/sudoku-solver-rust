# Research track "math": modern mathematics and theory for 9x9 Sudoku search

Machine clock 14:00 to 14:17 on 2026-12-05. No benchmark-lock holds were used, because nothing improved in instructions. All web sources were fetched on 2026-12-05.

## 1. Outcome

Nothing from recent mathematics or theoretical computer science makes the current engine faster; every idea is a KILL, three of them with new measurements.

- **Headline results give no mechanism.** Recent results on P vs NP, the Riemann hypothesis, Ramsey numbers, 3-progressions, sunflowers and Latin squares are asymptotic bounds, existence statements, or algorithms that only win at astronomically large sizes.
- **Three ideas had a concrete mechanism, so I measured them:**
  - **Symmetry breaking on 4-cell unavoidable rectangles** (a rigorous "unique rectangle" rule that stays correct on multi-solution puzzles). Validated on every dataset at both limits. It removes 6-14% of branch nodes under tdoku's rule but only 0.3-2.4% under the PR #14 volume rule, and costs about 2,400 instructions per scan. KILL.
  - **#SAT-style component decomposition.** Only 0.5-0.8% of search nodes on the hard sets lie under a node whose residual problem splits. KILL.
  - **Dynamic programming over bands.** Hard puzzles have a median of about 2,000 completions per band at the root. Enumerating the two smallest bands alone takes about 44,000 search steps, which already matches the cost of the whole current solve. KILL.
- **The one thing that has worked is already in the engine.** PR #14's branching rule was written with an AI coding assistant; that kind of machine-assisted heuristic search is the only "recent method" with a measured payoff here.

## 2. Every idea considered

| # | Area | Source, year | Mechanism that could transfer | Verdict | Strongest evidence |
|---|---|---|---|---|---|
| 1 | P vs NP | Clay; Wikipedia | none | KILL | Still open; a proof either way gives no algorithm for a fixed 729-variable instance |
| 2 | ETH refutation claims | OpenAI, Anthropic, Oct 2026 (unreviewed) | subexponential 3-SAT | KILL | Called "galactic"; one preprint puts the crossover near 2^(8.6·10^9) variables |
| 3 | VP ≠ VNP claims | OpenAI, Anthropic, Nov 2026 (unverified) | none | KILL | A lower bound on algebraic circuits, not an algorithm |
| 4 | Riemann hypothesis | Lean proof announced Nov 2026; Guth-Maynard 2024 | none | KILL | Concerns zeros of zeta and prime distribution; no link to constraint search |
| 5 | NP-completeness of n²×n² Sudoku | Yato and Seta 2003 | none | context | Asymptotic statement; 9x9 is one finite size |
| 6 | Knuth exact cover, MRV, dancing links | TAOCP 4B (2023), Fascicle 7 (2025) | better data structure or ordering | KILL | Combinatorics track's `xc` engine covers it; tdoku's triad encoding is stronger than plain exact cover |
| 7 | Band DP / transfer matrix / treewidth | Felgenhauer-Jarvis 2005; this report | replace search by enumerating band completions | KILL (measured) | 1106: enumeration of two bands ≥ 437K instructions against 359K-452K for the whole solve |
| 8 | Unavoidable sets, 17-clue machinery | McGuire, Tugemann, Civario 2012-14 | lex-leader symmetry breaking on U4 | KILL (prototype) | −0.3% nodes under the volume rule; 1.5x-2x instructions under tdoku's rule |
| 9 | #SAT, component caching, d-DNNF | SharpSAT-TD 2021-23 | independent components counted separately | KILL (measured) | 0.79% of nodes under a split node on 1106 |
| 10 | Tensor-network contraction | Kourtis et al. 2019; Gray and Kourtis 2021 | count by contraction | KILL | Exponential in width; residuals are one 46-cell component and band interfaces hold ~2,000 states |
| 11 | SBVA / bounded variable addition | Haberlandt, Green, Heule 2023 | auxiliary variables strengthen propagation | KILL | Triads and band configurations are already hand-made auxiliaries; SAT/CP found no stronger encoding |
| 12 | Certified symmetry breaking | Bogaerts et al. 2023 | same as #8 | KILL | See #8 |
| 13 | Proof complexity (pigeonhole) | Haken 1985 | counting arguments beat resolution | KILL | The counting step is all-different GAC: 0.79x nodes, killed on cost by SAT/CP |
| 14 | Belief / survey propagation | Braunstein, Mézard, Zecchina 2005 | marginals as a branching score | KILL | Built for huge random instances; one sweep costs more than a 4,100-instruction node |
| 15 | Counting-based search (maxSD) | Pesant, Quimper, Zanarini 2012 | branch by solution density | owned by heuristics track | PR #14 is a cheap member of this family |
| 16 | Knuth tree-size estimator | Knuth 1975 (not fetched) | sample to pick a rule or orientation | KILL | One probe is 5+ propagations; the whole tree is ~109 |
| 17 | Branching theory (tau function) | Kullmann 2009/2021 (not fetched) | better way to combine the two arms | KILL | PR #14's sum of arm volumes is already the standard form; the estimate, not the combiner, is the bottleneck |
| 18 | AlphaDev | DeepMind 2023 | superoptimise the propagation kernel | KILL for this project | Saved one instruction per small sort at large compute cost |
| 19 | AlphaTensor, FunSearch, AlphaEvolve | 2022, 2023, 2025 | evolve a branching score against node count | not prototyped here | Same family as PR #14 (AI-assisted); heuristics track measures the remaining headroom |
| 20 | Neural branching | Gasse et al. 2019 | learned policy | KILL | Network inference costs far more than a 1,000-2,000-instruction decision |
| 21 | Gröbner bases | Hinkelmann and Arnold 2010 | algebraic solving | KILL | Seconds for 4x4; over 10 s per 9x9 puzzle reported |
| 22 | Quantum backtracking | Montanaro 2015 | √T speed-up | context | T ≈ 55 nodes; no hardware |
| 23 | Ramsey, Kelley-Meka, sunflowers | 2023, 2023, 2019 | none | KILL | Bounds and existence statements |
| 24 | Latin squares: Montgomery; thresholds; Sudoku completion | 2023; 2022; 2023-24 | none | KILL | "Sufficiently large n" or random-model statements |
| 25 | Phase transitions (quasigroup with holes) | Achlioptas et al. 2000; Ansótegui et al. 2006/11 | none | context | Explains where hard instances are; gives no algorithm |

## 3. Details

### 3.1 P vs NP and neighbours

- **Status.** The Clay Mathematics Institute lists P vs NP as "Unsolved" (https://www.claymath.org/millennium/p-vs-np/). Wikipedia calls it "a major unsolved problem" and reports polls with 88% of respondents believing P ≠ NP in 2018 (https://en.wikipedia.org/wiki/P_versus_NP_problem).
- **VP vs VNP (November 2026).** The same Wikipedia page says OpenAI and Anthropic both published proposed AI-aided proofs of VP ≠ VNP in November 2026, "neither having been independently verified". This is an algebraic cousin of P vs NP and does not settle it.
- **Exponential Time Hypothesis (October 2026).** Both labs claim algorithms that solve 3-SAT in subexponential time.
  - Wikipedia gives the claimed bound as 2^O(n log log n / log n), says both papers came with Lean formalisations, says the claim "has not gone through academic review" as of November 2026, and calls both "galactic algorithms" (https://en.wikipedia.org/wiki/Exponential_time_hypothesis).
  - TechCrunch (2026-10-27) reports Ryan Williams organising the community check (https://techcrunch.com/2026/10/27/frontier-ai-labs-say-their-models-refuted-the-exponential-time-hypothesis-what-does-that-mean/).
  - arXiv 2610.41622 (Majdoddin, 2026-10-30) estimates the size at which the algorithm starts to win for general 3-SAT at 2^(2.2·10^12) variables, lowered to 2^(8.6·10^9) (https://arxiv.org/abs/2610.41622).
  - arXiv 2611.02650 ("ETH is Dead, Long Live SH", MIT Hardness Group, 2026-11-02) treats the refutation as given and proposes a weaker hypothesis (https://arxiv.org/abs/2611.02650).
  - The sources disagree on the exact exponent (a search snippet quoted √log n rather than log n). I could not open the original preprints.
- **What Yato and Seta (2003) means.** Deciding solvability of n²×n² Sudoku is NP-complete, and it is ASP-complete, so finding "another solution" is as hard (via https://en.wikipedia.org/wiki/Mathematics_of_Sudoku; the paper itself was not fetched).
  - It does imply that, unless P = NP, no method scales polynomially as the board grows, and that proving uniqueness has no general shortcut over search.
  - It does not say anything about one fixed size. A 9x9 puzzle has 729 Boolean variables; the engine finishes in 0 to about 55 branch nodes.
  - The combinatorics track's `after1.txt` agrees with the ASP side: knowing the first solution did not make the uniqueness proof cheaper in propagations (ratios 2.1x-7.9x on the hard sets).
- **Transfer: none.** A proof of P ≠ NP would be a lower bound. The claimed subexponential algorithms only pay off at sizes far beyond any physical instance.

### 3.2 Riemann hypothesis

- **Status as reported today.** I cannot verify any of this independently.
  - Wikipedia says Levent Alpöge posted a formal Lean proof on 20 November 2026, developed with Claude, and that the Lean FRO and Mathlib Initiative endorsed it the next day. It also says mathematicians do not yet fully understand the proof, and lists the problem as "Active (claimed proof)" (https://en.wikipedia.org/wiki/Riemann_hypothesis).
  - TechCrunch (2026-11-20) reports independent compilation by several people, including Andrew Sutherland, and no human-readable proof yet (https://techcrunch.com/2026/11/20/ai-claimed-a-solution-to-the-167-year-old-riemann-hypothesis-and-a-human-did-too/). It also reports a separate, unformalised, human-only claimed proof of the generalised hypothesis by Alessandro Masullo, too early to judge.
  - A secondary article says the certification covers RH only, not the generalised hypothesis (https://www.neoteo.com/en/the-lean-fro-and-mathlib-initiative-certified-the-riemann-hypothesis-proof).
  - The Clay page shows a status line of "Active" and no award (https://www.claymath.org/millennium/riemann-hypothesis/).
  - Uncontested earlier progress: Guth and Maynard (2024) improved bounds on large values of Dirichlet polynomials; it does not claim RH (https://arxiv.org/abs/2405.20552).
- **Bearing on constraint search: none.** RH is about the zeros of the zeta function and the error term in counting primes. Its algorithmic consequences are number-theoretic (primality, prime gaps). Sudoku has no arithmetic structure for it to act on: digits are nine interchangeable labels. Proven or not, it changes nothing in this engine.

### 3.3 Knuth, TAOCP 4B and later

- Knuth's page lists Volume 4B (2023, 714 pp.) and Volume 4 Fascicle 7, "Constraint Satisfaction" (2025, 281 pp., errata updated 2026-11-07) (https://www-cs-faculty.stanford.edu/~knuth/taocp.html).
- Dancing links, exact cover with colours and the MRV rule are the 4B material. "Dancing cells" (sparse-set structures) is from memory, not fetched.
- Transfer: these are data structures and ordering rules for generic exact cover. tdoku's state is 480 bytes copied per node with no undo, so there is nothing for a sparse-set structure to save. The combinatorics track's `xc` engine (exact cover with MRV over 324 items) covers the node-count question. I found no Sudoku timing from Knuth in the microsecond range (not fetched).

### 3.4 Structure theory of Sudoku

- **Sources.** 6,670,903,752,021,072,936,960 grids and 5,472,730,538 essentially different grids (Russell and Jarvis, 2005-06) from the Wikipedia page above. The 416 band classes appear in a Cornell write-up surfaced by search, not opened. The 17-clue minimum: McGuire, Tugemann, Civario, by exhaustive search with a new hitting-set enumerator (https://arxiv.org/abs/1201.0749).
- **Transfer of the 17-clue machinery.** It enumerates clue sets for a fixed solution grid. It is not a solver. The one piece that moves is the unavoidable set, tested in 4.1.
- **Band tables and dynamic programming.** Measured in 4.3. The Sudoku graph's treewidth: a search found no published value, and I did not compute it. The band measurement answers the practical question directly.

### 3.5 Counting and knowledge compilation

- SharpSAT-TD won six first places in the Model Counting Competitions 2021-23, using tree decompositions to guide variable choice (https://arxiv.org/abs/2308.15819).
- These solvers win when the formula splits into independent components that can be counted separately and cached. 4.2 shows that Sudoku residuals almost never split on the hard sets.
- The SAT/CP track's oracle bounds already cap what any such reuse could give: backjumping 0.848x nodes and learning 0.575x on 1106, both killed on cost.
- "Prove exactly one solution" is not easier by counting here: at limit 2 the search stops at the second solution, which is already the cheapest possible counting.

### 3.6 SAT theory since 2019

- **SBVA** (Haberlandt, Green, Heule, SAT 2023, https://arxiv.org/abs/2307.01904) adds auxiliary variables to shrink formulas. tdoku's triads and band configurations are exactly such variables, found by hand in 2019. The SAT/CP track measured the triad encoding as the strongest of four. I did not run SBVA on a Sudoku CNF, so whether it finds something beyond triads is untested.
- **Certified symmetry breaking** (Bogaerts, Gocht, McCreesh, Nordström, JAIR 2023, https://arxiv.org/abs/2203.12275) motivated prototype 4.1.
- **Proof complexity.** Resolution needs exponential size for the pigeonhole principle (Haken 1985, https://en.wikipedia.org/wiki/Proof_complexity). Cutting planes prove it in polynomial size (from memory, not fetched). For Sudoku this predicts what SAT/CP measured: unit propagation is weak on all-different, a counting propagator is stronger (0.79x nodes), and with only nine holes the gap is a constant that does not pay for itself.

### 3.7 Statistical physics

- Survey propagation targets random K-SAT near the threshold (https://arxiv.org/abs/cs/0212002). Tensor-network counting wins on specific sparse counting problems (https://arxiv.org/abs/1805.00475); contraction-order search gave over 10,000x on quantum-circuit simulation (https://arxiv.org/abs/2002.01935).
- Transfer: none. Message passing is incomplete and needs many sweeps over about 730 variables. Contraction cost is exponential in the width of the network, and the residual puzzle is one connected 46-cell component.

### 3.8 Machine-discovered algorithms

- **AlphaDev** (Nature 2023) saved one instruction per small fixed-size sort (search results; DeepMind blog not opened). **AlphaTensor** (2022) found 4x4 matrix multiplication in 47 multiplications mod 2 (https://en.wikipedia.org/wiki/AlphaTensor). **FunSearch** (2023) evolved programs with a language model plus an evaluator (https://deepmind.google/discover/blog/funsearch-making-new-discoveries-in-mathematical-sciences-using-large-language-models/). **AlphaEvolve** (2025) extended that to whole algorithms (https://arxiv.org/abs/2506.13131). Gasse et al. (2019) learned branching for integer programming with graph networks (https://arxiv.org/abs/1906.01629).
- **Transfer.** The FunSearch recipe fits this project exactly: a program-valued score, a deterministic evaluator (branch nodes and callgrind instructions), a correctness gate. PR #14 is already an AI-assisted instance of it.
- **Headroom.** The heuristics track's `out_q5_fit.txt` shows a one-step oracle at about 0.65x of PR #14's subtree size on 1106, with linear fits on 15 features not beating PR #14. So there is room, but it will not come from simple features.
- A neural policy at inference time is ruled out by cost. A superoptimiser run on the box-update kernel is out of reach in this time box.

### 3.9 Algebra and quantum

- Boolean Gröbner bases: 4.1 s for 4x4 Shidoku; another implementation over 10 s per 9x9 puzzle (search results for arXiv 1010.2669, not opened). Seven or more orders of magnitude too slow.
- Montanaro (2015): quantum backtracking in O(√T · n^1.5 · log n) tests for a tree of T nodes (https://arxiv.org/abs/1509.02374). With T around 55 there is nothing to gain.

### 3.10 Recent combinatorics headlines

Each is a bound or existence statement, not an algorithm:

- **Diagonal Ramsey:** R(k) ≤ (4−ε)^k, Campos, Griffiths, Morris, Sahasrabudhe 2023 (https://arxiv.org/abs/2303.09521).
- **3-progressions:** Kelley and Meka 2023 (https://arxiv.org/abs/2302.05537).
- **Sunflowers:** Alweiss, Lovett, Wu, Zhang 2019 (https://arxiv.org/abs/1908.08483).
- **Ryser-Brualdi-Stein:** every Latin square of sufficiently large order n has a transversal of n−1 cells, Montgomery 2023 (https://arxiv.org/abs/2310.19779).
- **Thresholds for Latin squares in random hypergraphs:** Jain and Pham 2022 (https://arxiv.org/abs/2212.06109).
- **Fractional completion of large sparse Sudoku:** Dukes and Nimegeers 2023-24 (https://arxiv.org/abs/2310.15279).
- **Quasigroup-with-holes phase transition and balanced Sudoku hardness:** search results only, not opened. They explain why the forum-hardest sets are hard and give no algorithm.

### 3.11 Search theory and the volume rule

- Knuth's 1975 estimator (AMS page returned 403; from memory, not fetched) estimates tree size by random root-to-leaf probes. One probe costs at least a path of 5+ propagations, and the whole tree under the volume rule is about 109 propagations on 1106. Sampling cannot be cheaper than solving.
- Kullmann's theory of branching (Handbook of Satisfiability; bibliographic record found, text not fetched) ranks a branch by combining the two arms' progress. PR #14's "smallest sum of the two arms' estimated volumes" is that form already.
- The arm-order and score-fit experiments are the heuristics track's (`out_q4_l2.txt`, `out_q5_fit.txt`); I did not repeat them.

## 4. Prototype results

Build and validation commands, from the repository root:

```
cd research/math && RUSTFLAGS="-C target-cpu=native" taskset -c 0-2 cargo build --release \
    --target-dir /home/user/sudoku-solver-rust/target/research-math
RUSTFLAGS="-C target-cpu=x86-64-v3" taskset -c 0-2 cargo build --release \
    --target-dir /home/user/sudoku-solver-rust/target/research-math/v3     # for callgrind
research/math/validate.sh m_base,m_ur1,m_ur                                 # all 9 datasets, both limits
research/math/validate.sh vu_td,vu_td_ur1,vu_td_ur,vu_vol,vu_vol_ur1,vu_vol_ur
research/math/icount.sh 2 tdoku_port,vu_td,vu_td_ur1 third_party/tdoku/data/puzzles6_forum_hardest_1106 0
target/research-math/release/research-math comp  --dataset third_party/tdoku/data/puzzles6_forum_hardest_1106 --n 0 --limit 2
target/research-math/release/research-math bands --dataset third_party/tdoku/data/puzzles6_forum_hardest_1106 --n 0 --cap 2000000
```

All 162 validation rows (9 engines, 9 datasets including `bench/data/props`, both limits) have status ok. Samples: 1905_11+ 3,000; 17-clue 5,000; gen 50,000; kaggle and unbiased 20,000; the rest full files.

### 4.1 Lex-leader symmetry breaking on unavoidable rectangles

- **Idea.** Take four clue-free cells forming a rectangle in two boxes. If they hold (a, b / b, a), swapping gives another solution. The lexicographically smallest solution never has the larger digit top-left, so that pattern can be forbidden without losing solvability.
- **Limit 2 repair.** If the restricted search finds exactly one solution S, the puzzle has a second solution exactly when S contains a clue-free rectangle. This is what makes the human "unique rectangle" rule safe on multi-solution input (the rule itself: https://hodoku.sourceforge.net/en/tech_ur.php).
- **Engines.**
  - `m_base`, `m_ur1`, `m_ur` on `LabState`.
  - `vu_*` on a vendored copy of the engine (`src/tdoku/`, copied from the heuristics track, with `ur.rs` added), under tdoku's rule (`vu_td*`) or PR #14's rule (`vu_vol*`).
  - `ur1` forbids the pattern once three corners are solved (fast path: solved-cell masks, then only candidate rectangles). `ur` is a reference closure by enumeration over small domains.
- **Cross-checks.** `vu_td` equals `tdoku_port` (41,416 nodes on 1106). `vu_vol` equals the engine's volume rule (20,458). The fast path equals the slow one (39,028).

Branch nodes per puzzle, limit 2 (ratio to the rule's baseline):

| dataset | tdoku rule | + ur1 | + ur | volume rule | + ur1 | + ur |
|---|---:|---:|---:|---:|---:|---:|
| forum_hardest_1106 | 110.443 | 104.075 (0.942) | 103.019 (0.933) | 54.555 | 54.397 (0.997) | 54.197 (0.993) |
| forum_hardest_1905_11+ | 62.136 | 59.131 (0.952) | 58.586 (0.943) | 33.672 | 33.618 (0.998) | 33.542 (0.996) |
| magictour | 8.945 | 7.843 (0.877) | 7.689 (0.860) | 5.047 | 4.986 (0.988) | 4.926 (0.976) |
| 17-clue | 0.541 | 0.502 (0.928) | 0.495 (0.915) | 0.331 | 0.328 (0.991) | 0.325 (0.984) |
| serg | 7.045 | 7.457 (1.059) | 6.346 (0.901) | 6.454 | 7.240 (1.122) | 5.942 (0.921) |
| gen_puzzles | 0.298 | 0.299 (1.003) | 0.272 (0.911) | 0.242 | 0.270 (1.115) | 0.236 (0.976) |
| unbiased | 1.113 | 1.088 (0.978) | 1.079 (0.970) | 0.870 | 0.869 | 0.870 |
| kaggle | 0 | 0 | 0 | 0 | 0 | 0 |

Branch nodes per puzzle, limit 1:

| dataset | tdoku rule | + ur1 | + ur | volume rule | + ur1 | + ur |
|---|---:|---:|---:|---:|---:|---:|
| forum_hardest_1106 | 59.760 | 56.843 | 56.336 | 30.480 | 30.397 | 30.211 |
| magictour | 6.072 | 5.404 | 5.315 | 3.838 | 3.801 | 3.765 |
| serg | 6.403 | 6.284 | 5.646 | 5.875 | 5.947 | 5.181 |

Instructions per puzzle (callgrind, x86-64-v3 build):

| dataset, mode | tdoku_port | `vu_td` | `vu_td_ur1` | ratio |
|---|---:|---:|---:|---:|
| 1106, limit 2 | 451,782 | 454,619 | 693,486 | 1.53 |
| 1106, limit 1 | 243,017 | 244,563 | 377,628 | 1.54 |
| magictour, limit 2 | 50,455 | 50,686 | 99,256 | 1.96 |
| serg (n=3000), limit 2 | 16,992 | 17,190 | 104,140 | 6.06 |

- **Cost.** On 1106 the fast scan costs about 2,360 instructions (42,079 scans, 15.5 rectangle checks each). Break-even would need about 230 instructions per scan under tdoku's rule and about 19 under the volume rule; computing the nine solved-cell masks alone is about 54.
- **Verdict: KILL.** The volume rule already avoids almost all of the subtrees this rule prunes (0.3% left on 1106). Timing was not run because instructions rose.
- **Not measured.** `vu_vol*` could not run under callgrind: the vendored chooser uses GFNI instructions unconditionally and valgrind rejects them. The volume-rule cost claim rests on the scan count (55.7 per puzzle on 1106) and the scan cost measured under tdoku's rule.
- **Wasm.** The fast path uses AVX2 and BMI2 in its mask extraction, and is dead on cost regardless.

### 4.2 Component decomposition of the residual problem

`comp` walks tdoku's search tree and, at each branch node, computes the connected components of the unsolved cells (joined when they share a unit and a candidate).

| dataset, limit 2 | nodes/puzzle | nodes with ≥2 components | nodes at or below a split node |
|---|---:|---:|---:|
| forum_hardest_1106 | 110.44 | 0.43% | 0.79% |
| forum_hardest_1905_11+ | 62.14 | 0.33% | 0.49% |
| magictour | 8.94 | 1.41% | 2.08% |
| 17-clue | 0.54 | 1.37% | 4.03% |
| serg | 7.04 | 12.63% | 19.68% |

- No puzzle is split at the root. Limit 1 figures are within 0.5 points of these.
- On serg the second component has exactly 4 cells in 7,741 of 8,895 split nodes: these are detached deadly rectangles. That corroborates the combinatorics track's rectangle shortcut for multi-solution input; it does not add a new one.
- **Verdict: KILL.** The last column caps what component handling could ever save. On serg the cap is about 1.4 nodes per puzzle, less than the cost of detecting components at 7 nodes.

### 4.3 Dynamic programming over bands

`bands` counts, at the root after propagation, the completions of each band and stack and the distinct interface states (which three digits each column receives).

| dataset | completions per band, median (p90, max) | two smallest bands, median | steps to enumerate them, mean |
|---|---:|---:|---:|
| forum_hardest_1106 (375) | 2,016 (9,268; 47,440) | 2,424 | 43,662 |
| forum_hardest_1905_11+ (300) | 1,288 (4,420; 24,674) | 1,600 | 28,503 |
| magictour (300) | 224 (1,344; 19,096) | 272 | 7,595 |
| 17-clue (300) | 1 (16; 26,992) | 2 | 1,364 |
| kaggle (300) | 1 | 2 | 56 |

- The state counts are far smaller than the 1680³ ceiling, so the idea is not absurd. It still loses.
- At an optimistic 10 instructions per step, enumerating two bands costs at least 437K instructions on 1106. The whole solve is 451,782 for `tdoku_port` and about 358,900 with the volume rule (DECISIONS D9). On 1905_11+ it is 285K against 278K; on magictour 76K against 50K.
- The join of the two bands and the check of the third come on top, and limit 1 cannot stop early.
- **Verdict: KILL.** The step count is for row-major cell order; a better order could lower it, but not by the 3x or more needed. No full meet-in-the-middle solver was built.

## 5. Plain-language answer for the owner

- **P vs NP.** Still unsolved as of today. Two AI labs published claimed proofs of a related algebraic statement in November 2026; neither is verified, and it would not settle P vs NP. Even a full answer would not speed this solver up. "Sudoku is NP-complete" is about what happens as boards grow without limit. A 9x9 board is one small fixed size, and the engine already solves the hardest known ones in about 55 guesses.
- **The October 2026 "faster SAT" claims.** If they hold, they are a real theoretical breakthrough. The algorithms are slower than existing ones until the problem has more variables than could ever be written down. A Sudoku has 729.
- **Riemann hypothesis.** A machine-checked proof was announced on 20 November 2026 and endorsed by the proof-checker's maintainers; mathematicians are still working to understand it. It is about prime numbers. Sudoku digits are just nine labels with no arithmetic, so it has no bearing on this problem, proven or not.
- **Other recent proofs** (Ramsey numbers, arithmetic progressions, sunflowers, Latin squares). These say that something exists or bound how large something can be, usually only for very large sizes. None is a procedure to run.
- **What does help.** Not theorems, but the method behind several recent results: let a machine propose many candidate rules and keep the one that measures best. PR #14's branching rule, which halved the search tree, was made that way. The remaining headroom is in a better estimate of how large each branch will be, which the heuristics track is measuring.
- **What I tried from the theory.** Three ideas with a real mechanism: forbidding mirror-image solutions, splitting the puzzle into independent parts, and replacing search by enumerating band fillings. All three lose to the current engine, with numbers.

## 6. Limits of this report

- **Late-2026 claims.** The RH proof, VP ≠ VNP and ETH refutation post-date my own knowledge. I report them from Wikipedia, TechCrunch, two arXiv abstracts and one secondary site. I did not open the primary repositories or statements, and Wikipedia pages on events two weeks old can be wrong.
- **Fetched as abstracts or summaries only.** Most arXiv items; the full papers were not read.
- **From memory or search snippets only.** Knuth 1975; Kullmann's chapter; cutting-planes proofs of pigeonhole; "dancing cells"; the Gröbner timings; the quasigroup-with-holes papers; the 416 band classes; the AlphaDev details. The Yato-Seta result is via Wikipedia, and PR #14's details are via `research/literature_scout.md`.
- **Fetches that failed (403).** Axios, Notebookcheck, fourweekmba, the AMS page for Knuth 1975, and the two Nature pages.
- **Prototype scope.**
  - The rectangle rule covers only 4-cell unavoidable sets; larger sets would trigger less often at higher cost, and were not tried.
  - The component measurement is on tdoku's rule only.
  - The band measurement is a lower-bound argument, not a solver.
- **No timings.** Every conclusion rests on node and instruction counts.
- **Repository state.** I did not commit. `git status` shows some `research/math` files as modified against HEAD, so something else is snapshotting the tree.
- **Memory.** Nothing from memory was used; the store was empty. Worth saving if wanted: the 4.1-4.3 verdicts, and that the vendored heuristics chooser cannot run under valgrind because of GFNI.

## 7. Files created

All under `/home/user/sudoku-solver-rust/research/math/`:

- `Cargo.toml`, `Cargo.lock`
- `src/main.rs`: engines `m_base`, `m_ur1`, `m_ur`; subcommands `comp`, `bands`; registration of the `vu_*` engines.
- `src/tdoku/ur.rs`: new; the integrated rectangle rule under either branching rule.
- `src/tdoku/{mod.rs,fast.rs,heur.rs,pair.rs,vec_scalar.rs,vec_wasm.rs,vec_x86.rs}`: copied from `research/heuristics/src/tdoku/` (port of tdoku and of PR #14, both BSD-2). Two edits: `pub mod ur;` in `mod.rs`, and a fallback module at the end of `fast.rs` so it compiles without AVX-512.
- `src/tdoku/LICENSE-tdoku`
- `validate.sh`, `icount.sh`
- `out/validate_all.txt`, `out/validate_vu.txt`, `out/icount.txt`, `out/icount2.txt`, `out/comp.txt`, `out/bands.txt`, `out/build.log`

Build outputs are in `/home/user/sudoku-solver-rust/target/research-math/` (tuned) and `/home/user/sudoku-solver-rust/target/research-math/v3/` (portable). Nothing outside these two trees was written.
