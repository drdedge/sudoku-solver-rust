# Round 3 profile of `apex`: where the instructions go (callgrind only, no timings)

**Method.**
- I built a line-tables copy of the field harness (`research/competitors`, `--features ffi`, `-C target-cpu=x86-64-v3`, `CARGO_PROFILE_RELEASE_DEBUG=line-tables-only`) into `/tmp/claude-0/s/643369357025/scratchpad/round3/profile/target`.
- It gives the same instruction counts as the shipped `target/field-portable` binary on 2 checks: kaggle L1 n=2000 1,756 = 1,756; serg L2 n=1000 12,875 = 12,875. All 14 apex runs on the shipped binary also match the copy to the instruction.
- Costs were attributed per instruction address through the inline chain (addr2line -i), then mapped to phases by function name and file.
- How often each stage is reached comes from execution counts at specific source lines (mod.rs:302, cells.rs:437, search.rs:199) and from callgrind call counts.
- Every sample is 2n solves (qualification pass plus one pass). The harness's own validation (`grid::solves`) and its timers are excluded.
- Everything ran under `taskset -c 0-1`. I used no lock, took no timings and edited no tracked file.
- **The tuned (AVX-512) build cannot be profiled here:** valgrind stops with "Illegal instruction" on AVX-512. Every number below is the portable build (x86-64-v3).

### 1. Instructions per puzzle by phase (portable, apex default)

Columns:
- **S1**: the front end (rounds or cell-major sweeps, including logic steps).
- **gates**: dispatch and gate code in mod.rs and cells::solve. On the cell-major path this includes `save` (output), about 105 per puzzle: the debug info puts it on the call line cells.rs:430, which I confirmed by disassembly.
- **hand**: Node::store, cells→Boards, jcz `from_boards`, State::new.
- **memcpy**: libc memcpy calls (state copies), with a 49-per-puzzle harness baseline taken off.
- **parse**: shown only for the cell-major path. On the rounds path `slices`/`root` are inlined into S1.

| set (n) | L | parse | clue count | S1 | gates | hand | inject | S2 prop | S2 guess+other | S3 prop (box_restrict + band_eliminate) | S3 chooser | S3 template | S3 other | memcpy | output | adapter | **total** | stuck after S1 | reaches S3 | template runs |
|---|---|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|--:|
| kaggle (20k) | 1 / 2 | 154 | 21 | 1,433 | 152 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | (in gates) | 5 | **1,763 / 1,763** | 0% | 0% | 0% |
| unbiased (10k) | 1 | – | 21 | 4,561 | 262 | 57 | 69 | 3,027 | 266 | 538 | 140 | 0 | 12 | 13 | 100 | 5 | **9,085** | 54.0% | 4.1% | 0 |
| unbiased | 2 | – | 21 | 4,561 | 262 | 57 | 72 | 4,619 | 392 | 732 | 164 | 0 | 13 | 15 | 100 | 5 | **11,029** | 54.0% | 4.2% | 0 |
| 17_clue (10k) | 1 | – | 21 | 7,008 | 216 | 26 | 78 | 1,078 | 112 | 593 | 166 | 0 | 13 | 24 | 138 | 5 | **9,471** | 24.1% | 4.6% | 0 |
| 17_clue | 2 | – | 21 | 7,008 | 216 | 26 | 83 | 1,457 | 148 | 777 | 213 | 0 | 18 | 27 | 138 | 5 | **10,126** | 24.1% | 4.9% | 0 |
| magictour (1,465) | 1 | – | 21 | 2,689 | 252 | 44 | 1,453 | 2,083 | 188 | 17,473 | 6,796 | 136 | 542 | 617 | 129 | 5 | **32,160** | 95.9% | 85.4% | 2.5% |
| magictour | 2 | – | 21 | 2,689 | 250 | 45 | 1,482 | 3,036 | 273 | 26,425 | 9,503 | 136 | 707 | 732 | 131 | 5 | **45,166** | 95.9% | 87.1% | 2.5% |
| 1905 (2k) | 1 | – | 21 | 1,138 | 245 | 37 | 1,696 | 702 | 77 | 43,028 | 18,331 | 6,349 | 1,213 | 1,014 | 139 | 5 | **73,813** | 100% | 99.7% | 91.1% |
| 1905 | 2 | – | 21 | 1,138 | 244 | 37 | 1,702 | 757 | 83 | 78,937 | 31,532 | 6,357 | 1,966 | 1,558 | 139 | 5 | **124,295** | 100% | 100% | 91.2% |
| 1905_11+ (2k) | 1 | – | 21 | 984 | 245 | 37 | 1,702 | 0 | 0 | 60,808 | 25,685 | 7,052 | 1,625 | 1,370 | 139 | 5 | **99,436** | 100% | 100% | 98.6% |
| 1905_11+ | 2 | – | 21 | 984 | 245 | 37 | 1,702 | 0 | 0 | 110,515 | 44,274 | 7,052 | 2,678 | 2,137 | 139 | 5 | **169,550** | 100% | 100% | 98.6% |
| 1106 (375) | 1 | – | 21 | 1,304 | 245 | 37 | 1,702 | 0 | 0 | 77,032 | 35,786 | 7,117 | 2,183 | 2,554 | 139 | 5 | **127,119** | 100% | 100% | 98.9% |
| 1106 | 2 | – | 21 | 1,304 | 245 | 37 | 1,702 | 0 | 0 | 161,488 | 72,262 | 7,117 | 4,239 | 4,058 | 139 | 5 | **251,610** | 100% | 100% | 98.9% |
| serg (5k) | 1 | 154 | 40 | 2,248 (sweeps 995, logic 1,045, consistency 208) | 226 | 480 (cells→Boards 361, from_boards 119) | 0 | 7,418 | 855 | 0 | 0 | 0 | 0 | ≈60 | 38 | 5 | **11,470** | 100% | 0% | 0 |
| serg | 2 | 154 | 40 | 2,248 | 226 | 480 | 0 | 8,682 | 1,034 | 0 | 0 | 0 | 0 | ≈60 | 38 | 5 | **12,916** | 100% | 0% | 0 |
| gen (20k) | 1 | 135 | 21 | 529 | 84 | 0 | 21 | 65 | 8 | 212 | 314 | 8 | 17 | 0 | (in gates) | 5 | **1,439** | 2.5% | 1.3% | 0.2% |
| gen | 2 | 135 | 21 | 529 | 84 | 0 | 21 | 79 | 10 | 224 | 330 | 8 | 18 | 0 | (in gates) | 5 | **1,486** | 2.5% | 1.3% | 0.2% |

Readings:
- **Stage 2 entry and finish rates.**
- magictour: 12.2% of puzzles enter stage 2; 8.8% finish there and 3.4% run out of budget and are redone in stage 3.
- 17_clue: 19.8% enter.
- serg: 100% of puzzles get stuck after stage 1, and 100% finish in stage 2. Stage 2 propagation is 65% of serg L1. That is about 1,330 instructions per guess (7,418 + 855 over 6.22 guesses); Sudoku Race measured about 1,190 in round 2.
- **Hard sets.**
- Stage 3 propagation is 58–64% of the total; the chooser is 25–29%; the template step is 6–9% at limit 1 and 3–5% at limit 2.
- The chooser alone is 28% of 1106 L1 instructions. D28 measured it at 14% of time, so it runs at a high rate of instructions per cycle: its instruction count overstates its time.
- **Easy sets.**
- The front end is 81% of kaggle, 50% of unbiased L1 and 74% of 17_clue L1.
- Stage 3 is reached by only 4–5% of unbiased and 17_clue puzzles but costs 7–9% of their instructions.
- **Other.**
- The harness adapter costs 5 instructions per puzzle.
- `inject` costs 1,450–1,700 per stage-3 entry, the same as round 1's 1,575.

### 2. Weak cells against the closest rival (instructions per puzzle, portable)

| cell | apex | rival | phase against phase | work we do that the rival does not |
|---|--:|--:|---|---|
| kaggle L2 vs sudoku_race | 1,763 | 1,774 | apex: parse 154, sweeps 1,433, clue count 21, gates ≈47, output 105. SR (`grid_count_frontier` 1,685 + count 20 + adapter ≈43): the same sweeps, about 122 for load + clue count, **no output** | We write the solution (105, the API contract); SR at limit 2 returns a count only. Parse costs about 30–50 more. The 21-instruction clue count exists only for the front-end switch. Instructions are equal and SR is 2% faster with AVX-512 flags, so the gap is per-instruction rate plus the 105 output, not extra work. |
| magictour L2 vs tdoku_pr14_fs | 45,166 | 46,787 | Stage 3 propagation 26,425 vs ≈33,600 (BoxRestrict 24.4k + BandEliminate 9.6k); chooser 9,503 vs 9,426 (Choose + Half); entry 1,869 vs our S1 2,689 + inject 1,482 + gates 250 + stage 2 3,309 + memcpy 732 | Stage 2 attempts on the 12.2% that enter cost about 27k per entering puzzle; 3.4% of all puzzles abort, about 700–900 per puzzle wasted. Inject costs 1,482; state copies go through a libc memcpy call (11.6 calls per puzzle). The front end saves about 7k of propagation. Net about −3.5%, yet time is level, so our stage-3 instructions run slower. Not resolvable without cycle counts (see section 5). |
| 17_clue L1 vs sudoku_race (AVX-512 flags weak) | 9,471 | 12,355 | front end 7,008 rounds (+ gates 216) vs `grid_construct` 10,117; tail: ours about 2,100 vs its about 2,000 (full_update 1,466 + other) | We already run 23% fewer instructions and are only 3% faster. The packed rounds are limited by dependency chains (round-2 llvm-mca model: IPC 2.44 vs 3.32 for SR's sweeps). An instruction cut will not move this cell; fewer or shorter dependency chains will. |
| gen L2 vs sudoku_race (AVX2 flags weak) | 1,486 | 1,519 | front end: parse 135 + sweeps 389 + rounds 134 + clue count 21 + gates 84 ≈ 763 vs SR 784; tail: ours 714 vs SR about 520 (triad ≈ 300, filter/ternary ≈ 160) | On the 1.3% of puzzles that reach stage 3, the **volume chooser is 330 per puzzle (≈ 25k per entering puzzle) against 224 for propagation**. The volume rule is on for every gen root (weight ≥ 120). Also, invalid puzzles with 30+ clues take the cell-major path, which D37 timed slower than the rounds with AVX2 flags. |

### 3. Seams from the merge

1. **Clue count computed twice** on the cell-major path for stuck puzzles: once in `solve` for the switch, once in cells.rs:437 for `back.clues` (serg: 40 instead of 21 per puzzle). Passing it through saves about 20 per stuck puzzle with 30+ clues.
2. **Two-step hand-over on the cell-major path.** cells → `Boards` (`to_boards` + `decided_words`, 361) → `jcz::State::from_boards` (119) costs 480 per serg puzzle (4.2% of serg L1). The jcz state is the same 27-bit band words. Sudoku Race's equivalent hand-over (`from_stable`) is 40. `Boards` is also zeroed (48 words) before every store.
3. **Duplicated stuck path.**
 - cells.rs::solve (lines 429–466) and mod.rs (lines 299–339) are the same gate logic in two inlined copies.
 - Both copies keep the old round-based stage 2 (`self.search`, `descend`, `Node::load`), which is unreachable on the default config (`jcz = true`, `jcz_open = 0`).
 - The `min_new` clue count, `reprop`, `template_hi`, hybrid (`front == 4`), naked (`front == 1`) and `cmu` are all runtime branches, because `Config` is a runtime field. All of them are compiled into one `ApexWith::solve`.
 - The rounds-path gates cost 245–262 per puzzle on unbiased and the hard sets (2.9% of unbiased L1). Part of that is `let mut root = node` and the Boards zeroing for a path that is not taken; how much is not separated.
4. **State copies go through libc memcpy.** 14.9 calls per puzzle on 1905 L1 cost ≈ 1,014 instructions (1.4%); 1106 L2 ≈ 4,058 (1.6%). D30's inline copy was never resolved. Separately, `found` copies the whole State at the first solution.
5. **State::new followed by inject** overwrites it: 20–24 per stage-3 entry, negligible.
6. **The cell-major output (`save`) is 105 instructions** and reads rows spilled to the stack (`vpmullw 0x80(%rsp)`). Sudoku Race's save is about 78.
7. **Nothing found that is done per puzzle but could be done once**, apart from the clue count in item 1. Tables are static.
8. **Inlining:** everything from the front end to stage 2 is inlined into one `solve` symbol. Its code size and i-cache effect are not measured.

### 4. Ranked optimisation candidates

| # | change | moves (instructions per puzzle, portable) | will time follow? | effort | risk | threshold? |
|---|---|---|---|---|---|---|
| 1 | **Incremental stage-3 chooser**: cache per-band volume scores and recompute only bands changed since the parent (choices identical, so node counts identical) | chooser is 25–29% of the hard sets: 1106 L1 35.8k, L2 72.3k; 1905 18.3k / 31.5k; magictour 6.8k / 9.5k; gen 330. If half the band recomputations are avoided: −8 to −14% instructions on hard sets and about −15% on gen L2's stage-3 tail | Only partly. D28 puts the chooser at 14% of time on 1106, so expect about −4 to −7% time on hard sets. Node counts are a hard check of correctness. | 1.5–2 days | medium | none |
| 2 | **Direct cell-major → jcz hand-over** (write the band words from the cell masks, skip `Boards` and `from_boards`), and pass the clue count through | serg −300 to −400 of 11,470 (−3%); every stuck puzzle with 30+ clues | Yes: it is straight-line conversion code with no dependency-chain effect | 3–5 h | low (differential test) | none |
| 3 | **Cheaper `inject`** (1,453–1,702 per stage-3 entry; target ≈ 600 by building configurations from band words with fewer table lookups) | hard sets −1.0k (−0.4% 1106 L2 to −1.4% 1905 L1); magictour −0.9k (−2 to −3%); unbiased and 17_clue −40 | Likely; serial table lookups | 4–8 h | low | none |
| 4 | **Template step cost on many-solution inputs** (D38: +4 to +13%). No gate separates the two kinds (D25 c, D26). Without a threshold: (a) an AVX-512 kernel for the 216-permutation enumeration (tuned only); (b) reuse `known` across calls; (c) a simd128 kernel for wasm (see 8) | template is 6.3–7.1k per hard puzzle (≈ 7.3k per call, AVX2); halving the kernel saves 3–3.5k (−3 to −5% at L1) on the hard sets and halves the many-solution penalty (h1106m1 +10–13% → about +5%) | Kernel shuffles are throughput-bound: time should follow. Not measurable here (valgrind cannot run AVX-512). | 1 day (AVX-512 kernel) | medium | none |
| 5 | **Inline state copy instead of the memcpy call** (redo D30 with a forced 4×/8× vector copy, plus the State copy in `found`) | −1.4 to −1.6% instructions on the hard sets | D30 saw ±2%, unresolved: call overhead is cheap when well predicted. Low value. | 2 h | low | none |
| 6 | **Clue-switch cost on many-solution and invalid inputs with 30+ clues** (D37/D39: +5 to +17%; gen AVX2 +12%) | gen: cell-major sweeps 389 against rounds that refute invalid grids in fewer cycles. The only cheap fix without a threshold is the `cmu` duplicate-clue test before the first sweep (conflict puzzles 1,900 → 742; kaggle +6.9% in D36). Not recommended. | Instruction counts are a poor guide here: the cell-major front end is faster with more instructions. Needs timing. | – | – | – |
| 7 | **512-bit packed front end for AVX-512 builds** (`Z4`, 3 registers, already a variant `_z4`) | 17_clue L1 / unbiased: S1 is 74% / 50% of instructions; one-register-fewer kind of gain, perhaps −20 to −25% of S1 instructions | **Instruction counts say nothing here.** mod.rs records a 512-bit front end as 8–12% faster on puzzles it finishes alone, while the 256-bit search behind it ran 6–24% slower (research/simd/REPORT.md section 1.8). Likely cause: AVX-512 frequency or port-1 effects on the following 256-bit code (hypothesis). Worth a retest only with `Z4` restricted to puzzles that do not reach stage 3, and that is unknowable before the work is done. | 1 day to retest | high | implicitly yes |
| 8 | **WebAssembly simd128 ports**, judged from the x86 numbers | (a) **template kernel**: scalar 15.6k → AVX2 7.3k per call on x86. A 128-bit port might reach about 10k, i.e. −5k per hard puzzle (−7% 1905 L1, −4% 1106 L1); highest value, no threshold. (b) **packed layout 9 → 8 registers**: 11% fewer front-end register operations (x86 5 → 4 gave −10 to −27% on easy sets). Expect up to about −8% on unbiased, 17_clue and kaggle in wasm. (c) **cell-major front end**: a row needs two v128 and `whole()` must be redone. x86 gain was kaggle −19 to −22% with more instructions (an IPC effect); whether simd128 engines keep that IPC is unknown. | Order: (a), then (b), then (c). | (a) 1 day, (b) 1–2 days, (c) 1–2 weeks | (a) low, (b) medium, (c) high | (c) needs the clue switch, i.e. a threshold |
| 9 | Small items: drop the `Boards` zeroing before `store`, trim the cell-major `save` (rows spilled to the stack), parse 154 → ≈ 120 | kaggle −40 to −70 (−2 to −4%); covers the whole kaggle L2 gap to SR in instructions | Probably; short straight-line code | 3 h | low | none |
| 10 | Make `Config` a const generic so dead paths (old stage 2, hybrid, naked, `min_new`) are compiled out | unknown; fewer branches on the gate path (245–262 per puzzle) | Code-size / i-cache effect, cannot be judged by instructions | 4 h | low | none |

For the weak cells specifically:
- **kaggle L2:** #9 only. The rest is the solution we write and SR does not.
- **magictour L2:** #1, #3 and #5 together are about −11k instructions (−25%).
- **17_clue L1 AVX-512:** only an IPC change will move it (#7, or fewer dependent operations per round). Instruction cuts will not.
- **gen L2 AVX2:** #1 (chooser on the stage-3 tail) and #6.

Not recommended without new evidence: a threshold on stage-2 entry for magictour. 3.4% of its puzzles abort and waste about 800 per puzzle, but D22 and D23 show that gate tuning is in-sample.

### 5. Not determined, and how to settle it

- **Cycles and IPC:** the VM has no PMU, so I could not measure them. Settle with `perf stat` on bare metal, or timed A/B runs on the benchmark core.
- **The tuned build:** valgrind cannot run AVX-512, so there are no tuned instruction counts. Settle with `sde64 -mix` (Intel SDE) or perf on hardware.
- **Why magictour L2 is level in time while we run 3.5% fewer instructions than PR #14:** needs per-phase cycles, e.g. `perf record` with LBR, or timing PR #14 and apex with stage 2 off (`_nob`).
- **The many-solution sets** (h1106m1, magm1, bin30–40) were not profiled; I did not regenerate them. Running `cg.sh` on them would give the instruction split for #4 and #6.
- **Rival breakdowns are by function only:** the C++ has no line tables. SR's entries are mostly one inlined function (`grid_construct`, `grid_count_frontier`).
- **Gate cost split:** the 245–262 per puzzle of gate code on the rounds path is not broken down further (dead stage-2 setup vs Boards zeroing vs counting).
- **Code-size and i-cache effect** of the single inlined `solve`: not measured.

### Files

Scripts are in `research/round3/profile/` (copied from the scratch directory the analysis ran in; raw callgrind outputs and the line-tables build stayed in scratch and are not in the repository):
- `cg.sh`: one callgrind run.
- `attr2.py`: address costs and inline chains to a pickle.
- `phase2.py`: phase table for one run.
- `lines.py`: executions per source line.
- `calls.py`: call counts.
- `table.py` and `table.md`: the table in section 1.
- `cg/`: all raw callgrind outputs and pickles, for apex on 9 sets × 2 limits, and for the rivals: sudoku_race (kaggle L1/L2, 17_clue L1, gen L1/L2) and tdoku_pr14_fs (magictour L2).
- `phases_all.txt`: full phase listings.
- `target/`: the line-tables harness build.
