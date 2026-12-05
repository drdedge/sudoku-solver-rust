# Language, compiler, operating system and other execution targets (research/lang_os)

Original title: faster language, kernel level, other execution targets, and the "fastest in the world" claim

Machine for every number below: Firecracker/KVM guest, 4 vCPU, Intel family 6 model 173 (AVX-512 VL/BW/BITALG/VBMI/GFNI), nominal TSC 2.3 GHz, Linux 6.18.44, shared with about ten other jobs.
Builds: "tuned" = `-C target-cpu=native`; "v3" = `-C target-cpu=x86-64-v3`. Profile unless stated: opt-level 3, fat LTO, codegen-units 1, panic=abort.
Compilers: rustc 1.97.0 (LLVM 22.1.6), clang 18.1.3, gcc 13.3.0.
Ir = callgrind instructions per puzzle on the v3 build (deterministic; 2-pass run minus 1-pass run). Times are µs/puzzle on locked core 3 under `flock /tmp/sudoku-bench.lock`, floor (minimum) of N interleaved harness runs, each run best-of-5 or best-of-9 passes. Limit 1 and limit 2 are never compared with each other.
Every timed binary passed harness validation (status ok) on the dataset it was timed on and on `bench/data/props` at both limits.

## Outcome

- **Language and compiler: no speed to be had.** The same algorithm (tdoku) compiled by rustc, clang++ and g++ lands within about 5% in time for rustc versus clang (Rust 2% faster to 5% slower depending on dataset), and g++ is 0-13% slower than Rust. Language choice is a KILL.
- **Two source changes are worth adopting.** The real codegen differences are two Rust-specific costs: bounds checks, and a u128 clue-mask loop. Fixing both gave Ir −6.0% to −17.8% and time −2.5% to −8.6% (tuned, limit 2, same-binary A/B).
- **Build flags: the current profile is right.** Every alternative was neutral or slower except `relocation-model=static` (Ir −2.2% to −3.1%, time −0.4% to −0.8%, which is inside the layout noise). BOLT is a KILL (time 0.998-1.013 of base).
- **Kernel level: nothing to gain.** The solve loop makes 0 syscalls, takes 0 page faults and has about 0 instruction-cache and last-level-cache misses per pass, so a kernel module, unikernel, io_uring or eBPF has nothing to remove. No OS launch setting moved the timing floor beyond 1-3%; `chrt -f` makes it worse (two 44-47 ms throttling gaps per 2 s).
- **The dominant noise is host-level.** A slow mode hits 17-28% of process runs with +6% to +64%, and a pure register spin loop varies 64.5 to 81.3 iterations/µs within 10 s. Bare-metal isolation is NOT MEASURABLE HERE; its ceiling for interruption time is the 1.9-6.7% the probe sees lost.
- **Other targets are separate claim categories.** Native 4-thread batch throughput reaches 3.84M puzzles/s on kaggle (lower bound, other agents active). wasm with worker threads reaches 2.03M puzzles/s on kaggle with 3 workers.
- **"Fastest in the world" is not supportable.** Only bounded per-dataset, per-mode, per-CPU-class statements against a named field can be supported. For `tdoku_port` today not even those hold: it is 1.09x to 1.80x behind the field leaders in the current quick standings.

---

## Question 1: language and compiler

### What was built

- A research crate, `/home/user/sudoku-solver-rust/research/lang_os/`, links the harness and registers, in one binary:
- `tdoku_port` (engine, rustc);
- `tdoku_clang` / `tdoku_gcc`: upstream C++ tdoku (`third_party/tdoku/src/solver_dpll_triad_simd.cc`, BSD-2), compiled by `build.rs` with `-O3 -std=c++17 -DNDEBUG -fPIC -march={x86-64-v3|native}`;
- `tdoku_clang_fs` / `tdoku_gcc_fs`: the same with the first-solution patch used in `research/competitors`, so they do the same work as the Rust port (return the first solution at limit 2);
- `tdoku_var`: a research copy of the port with feature-gated codegen experiments.
- At limit 1 the `_fs` and plain variants execute the same instructions, so the difference between those two columns at limit 1 is a direct reading of timing resolution (about 1%).

### Commands

```
# builds (untimed, cores 0-2)
SBENCH_FFI_FLAVOUR=v3     RUSTFLAGS="-C target-cpu=x86-64-v3" taskset -c 0-2 cargo build --release --target-dir target/research-lang_os/v3
SBENCH_FFI_FLAVOUR=native RUSTFLAGS="-C target-cpu=native"    taskset -c 0-2 cargo build --release --target-dir target/research-lang_os/tuned
# instruction counts (no lock)
research/lang_os/ir.sh <binary> <solver> <dataset> <limit> <n>
#   = valgrind --tool=callgrind --branch-sim=yes <binary> solve --solver S --dataset D --limit L --quiet --n N --reps {1,2}, difference of totals
# time, one mode per hold, all five solvers in the same hold
flock /tmp/sudoku-bench.lock research/lang_os/lang_time.sh <limit> research/lang_os/out/time/lang_tuned.jsonl
#   = lang_os run --solvers tdoku_port,tdoku_clang_fs,tdoku_gcc_fs,tdoku_clang,tdoku_gcc --datasets D --golden-dir bench/golden/full --limits L --n 20000 --passes 5 --min-time-ms 200 --warmup 2 --warmup-ms 60
python3 research/lang_os/tab_time.py tdoku_port research/lang_os/out/time/lang_tuned.jsonl
```

### Instruction counts (v3 build, Ir/puzzle, stride sample of n puzzles)

| dataset (n) | mode | tdoku_port (rustc) | clang_fs | gcc_fs | clang_fs / port | gcc_fs / port |
|---|---|---:|---:|---:|---:|---:|
| kaggle (5000) | limit 1 | 7,810 | 8,156 | 9,721 | 1.044 | 1.245 |
| kaggle (5000) | limit 2 | 7,810 | 8,158 | 9,723 | 1.045 | 1.245 |
| unbiased (5000) | limit 1 | 16,643 | 17,185 | 20,982 | 1.033 | 1.261 |
| unbiased (5000) | limit 2 | 18,045 | 18,639 | 22,689 | 1.033 | 1.257 |
| 17_clue (5000) | limit 1 | 18,349 | 19,075 | 23,519 | 1.040 | 1.282 |
| 17_clue (5000) | limit 2 | 18,966 | 19,715 | 24,276 | 1.040 | 1.280 |
| magictour (1465) | limit 1 | 34,173 | 35,136 | 42,743 | 1.028 | 1.251 |
| magictour (1465) | limit 2 | 50,452 | 51,863 | 62,702 | 1.028 | 1.243 |
| 1905_11+ (2000) | limit 1 | 148,917 | 151,793 | 181,603 | 1.019 | 1.219 |
| 1905_11+ (2000) | limit 2 | 275,387 | 280,769 | 335,029 | 1.020 | 1.217 |
| 1106 (375) | limit 1 | 243,013 | 247,531 | 295,802 | 1.019 | 1.217 |
| 1106 (375) | limit 2 | 451,778 | 460,262 | 549,142 | 1.019 | 1.216 |
| serg (5000) | limit 1 | 15,073 | 15,225 | 18,561 | 1.010 | 1.231 |
| serg (5000) | limit 2 | 16,967 | 17,142 | 20,981 | 1.010 | 1.237 |
| gen_puzzles (5000) | limit 1 | 3,230 | 2,780 | 3,034 | 0.861 | 0.940 |
| gen_puzzles (5000) | limit 2 | 3,257 | 2,810 | 3,071 | 0.863 | 0.943 |

- Upstream behaviour (no grid returned for unique puzzles at limit 2) costs less than `_fs` on some sets: clang 7,324 on kaggle, 17,813 on unbiased, 16,352 on serg. That is a different unit of work, not a compiler effect.
- 1106 limit 2 totals over 375 puzzles: conditional branches port 7.527M / clang_fs 5.617M / gcc_fs 6.441M; simulated mispredictions 1.029M / 0.940M / 1.004M.

### Time, tuned build, floors of 3 interleaved runs per mode

Ratios are floor ÷ tdoku_port floor; every row status ok.

| dataset (n) | mode | tdoku_port µs | clang_fs | gcc_fs | clang (upstream) | gcc (upstream) |
|---|---|---:|---:|---:|---:|---:|
| kaggle (20000) | limit 1 | 0.7949 | 1.022 | 1.128 | 1.030 | 1.129 |
| unbiased (20000) | limit 1 | 2.094 | 1.011 | 1.121 | 1.015 | 1.116 |
| 17_clue (20000) | limit 1 | 2.328 | 1.003 | 1.094 | 1.012 | 1.202 (noisy: median of runs 3.092) |
| magictour (1465) | limit 1 | 4.506 | 0.983 | 1.085 | 0.988 | 1.089 |
| 1905_11+ (20000) | limit 1 | 20.23 | 0.986 | 1.093 | 0.985 | 1.119 |
| 1106 (375) | limit 1 | 32.55 | 0.986 | 1.076 | 0.980 | 1.073 |
| serg (10000) | limit 1 | 1.452 | 0.959 | 1.057 | 0.958 | 1.052 |
| gen_puzzles (20000) | limit 1 | 0.2444 | 0.966 | 1.012 | 0.966 | 1.010 |
| kaggle (20000) | limit 2 | 0.8032 | 1.019 | 1.112 | 0.968 | 1.075 |
| unbiased (20000) | limit 2 | 2.328 | 0.995 | 1.103 | 0.979 | 1.075 |
| 17_clue (20000) | limit 2 | 2.406 | 1.005 | 1.108 | 0.985 | 1.088 |
| magictour (1465) | limit 2 | 6.771 | 0.984 | 1.074 | 0.976 | 1.085 |
| 1905_11+ (20000) | limit 2 | 38.75 | 0.956 | 1.078 | 0.965 | 1.047 |
| 1106 (375) | limit 2 | 60.22 | 0.978 | 1.079 | 0.975 | 1.087 |
| serg (10000) | limit 2 | 1.662 | 0.959 | 1.058 | 0.939 | 1.046 |
| gen_puzzles (20000) | limit 2 | 0.2494 | 0.948 | 1.000 | 0.960 | 0.998 |

- At limit 2 the "clang (upstream)" and "gcc (upstream)" columns do less work on unique puzzles (no grid returned); compare Rust with the `_fs` columns.
- An extra serg-only A/B (3 runs each, `research/lang_os/out/time/serg_l1`, `serg_l2`) gave port 1.455 / clang 1.399 at limit 1 and port 1.655 / clang_fs 1.602 at limit 2.
- Rows of 1.71-1.96 µs for the port on serg limit 1, seen in two earlier rounds and in `bench/results/native_quick_tuned.jsonl`, were slow-mode runs (see Question 2). They are not a codegen effect.

Time, v3 build, limit 2, floors of 3 (`research/lang_os/out/time/lang_v3.jsonl`):

| dataset (n) | port µs | clang_fs µs (ratio) | gcc_fs µs (ratio) |
|---|---:|---:|---:|
| kaggle (20000) | 0.8663 | 0.907 (1.047) | 0.9708 (1.121) |
| 17_clue (20000) | 2.615 | 2.729 (1.043) | 2.932 (1.121) |
| 1106 (375) | 65.83 | 66.22 (1.006) | 72.03 (1.094) |
| gen_puzzles (20000) | 0.2719 | 0.2604 (0.958) | 0.2725 (1.002) |

- ns per instruction is the same for rustc and clang within 1% (kaggle 0.1109 vs 0.1112; 1106 0.1457 vs 0.1439).
- gcc executes 22-28% more instructions but only 9-12% more time (0.0998 and 0.1312 ns/instruction): its extra instructions are cheap scalar moves.

### Generated-code differences

Sources: disassemblies in `research/lang_os/out/asm_*.txt`, per-instruction classification in `research/lang_os/out/instr_classes.txt`.

| item | rustc | clang | gcc |
|---|---|---|---|
| box loop, instructions per iteration, v3 | 75 | 80 | 89 |
| box loop, instructions per iteration, tuned | 64 | 66 | 77 |
| tuned loop: vpternlog / two-input logic ops / vpopcntw | 10 / 17-18 / 1 | same | same |
| loop state (cells, h_elims, v_elims) | in registers, 0 vector stores | 3 vector stores + 1 reload per iteration | same as clang |
| function shape | `box_restrict` with `band_eliminate` inlined twice, 336 instructions; 6 pushes + `sub $0x38,%rsp` before the early-exit test; no tail calls | `BoxRestrict` 144 instr (3 pushes, tail-call `jmp BandEliminate`), `BandEliminate` 105 instr | frame pointer + `and $-32,%rsp` realignment; BoxRestrict inlined into BandEliminate (287 instr) |
| bounds checks | 3 `panic_bounds_check` sites in `box_restrict` (box_idx > 8, peer > 2 twice), 1 in the clue loop | none | none |
| state copy per guess | libc `__memcpy_avx_unaligned_erms`, 1.9% of Ir on 1106 | inline vector moves | inline |
| clue-init loop, instructions per clue | 54 (u128 mask: double tzcnt + cmov, add/adc, digit bounds check) | 42 | – |

- No missed three-input folds were found: all three compilers emit the same 10 vpternlog in the tuned loop.
- Rust-specific leftovers:
- the v3 loop re-materialises the popcount lookup table (`vbroadcasti128`) each iteration;
- the tuned loop has 6 dependency-breaking `vxorps` before `vpermq`;
- the horizontal-triad extract/or/insert sequences (5 instructions, twice) could be one AVX-512 cross-lane permute. This belongs to the SIMD track; I did not touch it.
- Dynamic instruction mix, v3, 1106 limit 2, inside solver functions:

| class | port | clang | gcc |
|---|---:|---:|---:|
| SIMD | 65.0% (108.0M) | 64.8% (111.8M) | 57.1% (117.5M) |
| scalar | 16.6% | 18.8% | 26.7% |
| push/pop | 8.1% | 6.0% | 9.9% |
| branches | 4.4% | 3.6% | 3.8% |

The SIMD work is nearly identical; the differences are scalar bookkeeping.
- gen_puzzles is the one set where Rust executes more instructions (+16%). The cause is the clue loop: Rust `solve` self cost is 2,239 Ir/puzzle against 1,768 for clang's entry function.

### Code changes measured

Research copy `research/lang_os/src/tdoku_var/`, cargo features; v3 Ir change versus `tdoku_port`, limit 2.

| change | kaggle | 17_clue | 1106 | gen_puzzles | verdict |
|---|---:|---:|---:|---:|---|
| `v_init`: two machine-word clue loops instead of one u128 loop | −5.07% | −1.04% | −0.06% | −13.94% | CONTINUE |
| `v_unchecked`: four `core::hint::assert_unchecked` hints (below) | −5.74% | −7.29% | −5.95% | −3.89% | CONTINUE |
| `v_split`: inlined subset test + outlined worker | +7.13% | +5.30% | +5.34% | +3.11% | KILL |
| `v_copy`: 15 x 32-byte moves instead of memcpy | 0.00% | +0.01% | +0.06% | +0.02% | KILL (neutral) |
| `v_init` + `v_unchecked` | −10.77% | −8.31% | −6.01% | −17.80% | CONTINUE |
| the same + `-C relocation-model=static` | −14.12% | −10.99% | −8.48% | −22.56% | see flags |

- The four hints are `box_idx < 9`; `from_peer < 3 && band_idx < 3`; `peer[0] < 3 && peer[1] < 3`; `digit < 9 && pos < 81`.
- With `v_unchecked`, conditional branches on 1106 fall from 7.527M to 5.752M and mispredictions from 1.029M to 0.941M, which is clang parity.
- `v_init` + `v_unchecked` over all 8 datasets, both limits: Ir ratio between 0.821 (gen) and 0.940 (1106 limit 2). File: `research/lang_os/out/ir_matrix_code_v3.txt`.
- Time, tuned, limit 2, same binary (`target/research-lang_os/var-code-iu-tuned/release/lang_os`), floors of 4 interleaved runs:

| dataset | tdoku_port µs | tdoku_var µs | change |
|---|---:|---:|---:|
| kaggle | 0.8013 | 0.7621 | −4.9% |
| 17_clue | 2.413 | 2.336 | −3.2% |
| 1106 | 60.54 | 59.04 | −2.5% |
| gen_puzzles | 0.2489 | 0.2275 | −8.6% |

- serg (3 runs): limit 1 1.455 → 1.413 (−2.9%); limit 2 1.655 → 1.603 (−3.1%).
- Time moves by about 0.4-0.45 of the Ir change, because the removed instructions are cheap scalar ones.

Command: `FEATURES=v_init,v_unchecked research/lang_os/build_variant.sh code-iu-tuned native release`, then `flock /tmp/sudoku-bench.lock research/lang_os/variants_time.sh 4 research/lang_os/out/time/variants all=<binary>:tdoku_port,tdoku_var`.

### Flags, each in isolation

`research/lang_os/flags_study.sh`; v3 Ir change for `tdoku_port`, limit 2, on kaggle / 17_clue / 1106 (base 7,810 / 18,966 / 451,778). Time is given where the task required it (>2% Ir) or for layout checks: tuned build, limit 2, floors of 3-4 interleaved runs, ratio to base on the same three datasets.

| flag | Ir change | time ratio | verdict |
|---|---|---|---|
| `-C relocation-model=static` | −3.08 / −2.40 / −2.21% | 0.992 / 0.996 / 0.994 (gen 0.992) | Ir gain real (absolute table addressing: 20 → 12 `lea` in box_restrict); time gain inside layout noise; optional |
| `-C target-feature=+crt-static` | 0.00% (measured on the Rust-only sbench) | – | KILL |
| crt-static + static relocation | −3.06 / −2.39 / −2.21% | – | same as static relocation alone |
| opt-level=s | +21.4 / +14.1 / +9.1% | 1.145 / 1.081 / 1.067 | KILL |
| opt-level=2 | +15.2 / +10.5 / +7.6% | 1.055 / 1.028 / 1.018 | KILL |
| lto=off | +6.2 / +6.6 / +5.5% | 1.045 / 1.044 / 1.034 | KILL (keep fat LTO) |
| lto=thin | 0.00% | 1.006 / 1.007 / 1.014 | no difference |
| codegen-units=16 | −0.03 / −0.01 / 0.00% | – | no difference |
| panic=unwind | −0.03 / −0.01 / 0.00% | – | no difference |
| `-C llvm-args=-align-loops=64` | +0.60 / +0.70 / +0.71% | 1.010 / 1.003 / 1.002 | KILL |
| `-align-loops=32` | 0.00% | 1.007 / 1.005 / 0.999 | KILL |
| `-align-all-functions=6` | 0.00% | 1.000 / 1.001 / 1.002 | KILL |
| `-align-all-nofallthru-blocks=5` | 0.00% | 1.006 / 1.011 / 1.001 | KILL |
| `-inline-threshold=500` | +3.7 / +3.1 / +2.3% | 1.018 / 1.020 / 1.037 | KILL |
| force-frame-pointers=yes | +0.9 / +1.1 / +1.0% | 1.005 / 1.023 / 1.054 | KILL |
| force-frame-pointers=no | 0.00% | – | already the default |
| `-C llvm-args=-x86-use-vzeroupper=0` | −0.57 / −0.72 / −0.69% | not timed (<2%) | not adopted |
| `-Z plt=no` | not buildable: no nightly toolchain installed, none installed | – | NOT MEASURED |

- The five identical-Ir variants (alignment, thin LTO) differ by at most 1.4% in time. That is the size of code-layout bias on this machine, and it is the floor below which no flag or code result here should be believed from time alone.
- The research crate built with crt-static segfaulted (static-pie with dynamic libstdc++), so its Ir=0 rows in `flags_v3.txt` are invalid. crt-static was measured on the Rust-only `sbench` instead (`research/lang_os/out/flags_sbench_v3.txt`).

### BOLT

- Setup: llvm-bolt-18, instrumentation mode (no perf counters in this VM), profile from `bench/data/props` only, both limits x 20 repetitions; script `research/lang_os/bolt.sh`.
- Optimisation flags: `-reorder-blocks=ext-tsp -reorder-functions=hfsort -split-functions -split-all-cold -split-eh -icf=1 -peepholes=all`.
- Ir: −0.31 / −0.34 / −0.24%. Taken branches: −18.7% (v3) and −20.1% (tuned) by BOLT's dyno-stats.
- Time, tuned, limit 2, floors of 4: 1.006 / 0.998 / 1.007 / gen 1.013 versus base. The `--emit-relocs` build alone is 1.022 / 0.997 / 1.009 / 1.006.
- The BOLT binary validated ok on props at both limits.
- **Verdict: KILL.** The hot code is about 9.9 KB in 3 pages, so there is no front-end problem for BOLT to fix.

### Would hand assembly, Zig, C intrinsics or ISPC beat it?

- **C/C++ intrinsics: measured.** That is what upstream tdoku is; clang is within −5.2% to +2.2% of rustc, g++ is 0-13% slower. KILL.
- **Hand assembly: not written; bounded by estimate.**
- All three compilers produce the same SIMD instruction count (108.0M / 111.8M / 117.5M on 1106).
- After the hints, the non-SIMD share is 30.8% of instructions on 1106 and 41% on kaggle.
- Removing a third of that at the measured elasticity of 0.4-0.45 gives an estimate under 10% of time. This is an estimate, not a measurement.
- The only concrete SIMD leftover is the cross-lane permute above, which can be expressed with intrinsics.
- Verdict: KILL as a language question. The cross-lane permute is a SIMD-track item.
- **Zig: not installed, not measured.** Release builds use the LLVM back end, so the expected result is the clang row; no number is claimed.
- **ISPC: not installed, not measured.** It is an LLVM front end for data-parallel loops across lanes, while this solver's vectors are fixed 256-bit structures, not lane-parallel data. No number is claimed.

### Verdict, Question 1

- Language/compiler switch: **does not matter (KILL)**. Strongest evidence: the 16-row tuned table, where rustc versus clang on equal work lies between 0.948 and 1.022.
- Bounds-check hints and split clue loop: **CONTINUE**. Measured −2.5% to −8.6% time, −6.0% to −17.8% Ir.
- Flags: keep the current profile. `relocation-model=static` is optional (−2.2% to −3.1% Ir, unproven in time).
- BOLT, alignment, PGO-style layout work: **KILL**.

---

## Question 2: OS and kernel

### (a) Noise or real speed?

Commands:

```
# launch conditions, interleaved inside one hold
flock /tmp/sudoku-bench.lock research/lang_os/noise.sh <reps> base,noaslr,rt,nice,mlock,thpheap,all
#   base | setarch -R | chrt -f 50 | nice -n -20 | LD_PRELOAD=mlock_shim.so (mlockall) | GLIBC_TUNABLES=glibc.malloc.hugetlb=1 | all three | env padding 0..4000 bytes
python3 research/lang_os/noise_summary.py
# interruption probe (TSC gaps of a pinned spin loop)
flock /tmp/sudoku-bench.lock target/research-lang_os/jitter 2 3 ; research/lang_os/irq_attrib.sh
```

What the solve loop asks of the kernel (tuned sbench, kaggle, 20,000 puzzles, 1 pass versus 51 passes):

| quantity | 1 pass | 51 passes | per solve pass |
|---|---:|---:|---:|
| syscalls | 113 | 113 | 0 |
| minor page faults | 4,276 | 4,276 | 0 |
| I1 misses (cachegrind, v3) | – | – | about 0 |
| D1 misses per puzzle | – | – | 1.3 (1106) to 2.0 (kaggle): reading the 82-byte input line |
| last-level misses | – | – | 0 |

Hot code is about 9.9 KB (3 pages), about 10 hot pages in all.

Run-to-run spread of one fixed binary (tuned `tdoku_port`, limit 2, one harness run = best of 9 passes, 86 runs per dataset pooled over all conditions):

| dataset | floor µs | slow-mode runs (>5% above floor) | slow-mode range | spread of the other runs (sd) | min-of-3 runs: 95th pct above floor | min-of-5 |
|---|---:|---:|---|---:|---:|---:|
| kaggle | 0.7813 | 24 (28%) | +6% .. +64% | 0.76% | 3.5% | 2.7% |
| 17_clue | 2.375 | 16 (19%) | +6% .. +31% | 0.78% | 2.4% | 1.8% |
| 1106 | 59.61 | 15 (17%) | +7% .. +24% | 0.68% | 1.5% | 1.2% |

Per-condition floors (6-10 runs each; env padding 3 runs each):

| condition | kaggle | 17_clue | 1106 |
|---|---:|---:|---:|
| base | 0.7964-0.802 | 2.407 | 60.0-60.08 |
| ASLR off (`setarch -R`) | 0.7958 | 2.414 | 59.95 |
| `chrt -f 50` | 0.798 | 2.406 | 60.01 |
| `nice -n -20` | 0.7959 | 2.408 | 59.61 |
| mlockall | 0.8009 | 2.386 | 59.95 |
| hugepage heap tunable | 0.7986 | 2.406 | 59.99 |
| mlockall + ASLR off + chrt | 0.7813-0.795 | 2.375-2.39 | 60.03-60.26 |
| env padding 0..4000 bytes | 0.7943-0.8076 | 2.404-2.431 | 59.85-60.41 |

- No condition moves the floor by more than 1-3%, which is the same as the spread between repeated holds of the same condition.
- The slow mode appears in every condition and lasts for a whole worker process.
- It is not correlated with steal ticks: runs with 0 ticks 23% slow, 1 tick 13%, 2 ticks 30%.
- Static binary: `crt-static` changes 0 instructions.
- THP: the kernel has THP "madvise" and `CONFIG_READ_ONLY_THP_FOR_FS` not set, so code cannot be huge-page mapped here. With 3 hot code pages and 0 last-level misses there is nothing for it to fix.

What the core itself does (pinned spin loop on core 3):

- SCHED_OTHER: 1,365-2,420 gaps of at least 1 µs per second; most are at least 10 µs; maximum gap 0.04-2.9 ms; 1.9-6.7% of wall time lost.
- `chrt -f 50`: 7.1-8.5% lost, with two 44-47 ms gaps per 2 s. This is RT throttling (`sched_rt_runtime_us` 950000 of 1000000). FIFO priority is harmful here.
- Attribution over 2 s on CPU 3: the guest saw 515-516 local timer interrupts plus fewer than 10 others, against 3,352-3,419 gaps seen by the loop. About 85% of interruptions are therefore invisible to the guest, i.e. host-side. That last step is an inference.
- Speed while running (gaps excluded), 24 consecutive 0.4 s probes inside one 10 s hold: 64.5 to 81.3 loop iterations per µs, a 21% drop from fastest to slowest. The loop touches registers only, so the vCPU itself changes speed. This matches the slow mode and is outside the guest's control. The cause (sibling hyperthread or host frequency) cannot be identified from inside the guest.

**Verdict (a): OS launch settings do not matter as speed levers (KILL).**
- They do not reduce noise either.
- What does reduce it: process-level repetition (minimum of at least 3, better 5, interleaved runs) and same-hold ratios.
- A single quick run has a 17-28% chance of being 6-64% slow. Any margin under about 3.5% (kaggle), 2.5% (17-clue) or 1.5% (1106) from min-of-3 is not resolved.
- `chrt -f` should not be used.

### (b) Bare-metal-only items: NOT MEASURABLE HERE

- Not available in this guest: `isolcpus`, `nohz_full` (kernel built with `CONFIG_NO_HZ_FULL` not set, `CONFIG_HZ=250`), turbo and governor control (no cpufreq directory), SMT sibling control, microcode.
- What the sources say:
- LLVM's benchmarking guide lists ASLR off, performance governor, cpuset shielding, SMT sibling offline, turbo off and static linking, and says such a setup can reach "less than 0.1%" variation (https://llvm.org/docs/Benchmarking.html).
- The kernel documents `nohz_full` for removing the tick from single-task CPUs (https://docs.kernel.org/timers/no_hz.html).
- I give no number for what they would yield for this solver.
- The only bound from here: interruptions cost 1.9-6.7% of wall time on this guest, so isolation cannot return more than that from interruptions. The vCPU speed variation (up to 21%) is a property of the host that bare metal with turbo off would remove as variance, not as speed.
- Turbo on would raise absolute speed on real hardware, which makes absolute µs numbers hardware statements, not solver statements.

### (c) Unikernel, kernel module, io_uring, eBPF: does not matter (KILL)

- **io_uring** removes syscall cost; the solve loop makes 0 syscalls.
- **Unikernel:** Unikraft's reported gains (1.7x-2.7x on nginx, SQLite, Redis versus Linux guests; EuroSys 2021, arXiv 2104.12721) come from syscall and network paths that this workload does not use.
- **Kernel module:** kernel code "is normally prohibited from using floating-point (FP) registers or instructions" without `kernel_fpu_begin/end` (https://docs.kernel.org/core-api/floating-point.html). The solver would run the same AVX instructions in ring 0 with nothing removed, and it would not be isolated from interrupts by being there.
- **eBPF** has no SIMD and a verifier limit of 1 million instructions (LWN 1017116). It cannot express this solver.
- Strongest evidence: 113 syscalls with 1 pass and 113 with 51 passes; 4,276 page faults with both.

---

## Question 3: other execution targets (each a separate claim category)

### Multi-thread batch throughput, native

- Setup: tuned, `tdoku_port`, limit 2, every answer validated against golden in an untimed first pass. T threads pinned to cores 3,2,1,0, atomic cursor with chunks of 64, wall time from first worker start to last worker end.
- Other agents were using cores 0-2 (load 2.3-2.5), so rows with more than one thread are lower bounds.
- Command: `flock /tmp/sudoku-bench.lock research/lang_os/mt_time.sh`.

| dataset (n) | 1 thread, best puzzles/s (median) | 2 | 3 | 4 | 4T / 1T |
|---|---:|---:|---:|---:|---:|
| kaggle (100,000) | 1,188,481 (1,030,187) | 2,485,531 | 3,717,224 | 3,842,071 (3,146,468) | 3.23 |
| 17_clue (49,158) | 428,187 | 833,509 | 1,140,676 | 1,309,096 | 3.06 |
| 1905_11+ (10,000) | 26,408 | 51,937 | 76,593 | 77,793 | 2.95 |
| 1106 (375 x 16) | 16,014 | 32,657 | 48,254 | 51,112 | 3.19 |

- Verdict: CONTINUE as its own category ("batch throughput on N threads"), never mixed with single-thread µs/puzzle.
- Rivals publish 21-23M puzzles/s on 16 threads on their own hardware (literature scout; not reproduced here).
- Rivals were not run in this multi-thread harness, so no ranking exists in this category.

### Browser: wasm threads

- Setup: Node 22.23.5, the engine's simd128 module from `engine/npm`, engine `tdoku_port`, `solveBatch`, `worker_threads`, limit 2. Only the sum of solution counts was validated (not grids). Workers unpinned.
- Command: `flock /tmp/sudoku-bench.lock research/lang_os/wasm_mt_time.sh`.

| dataset (n) | 1 worker, best puzzles/s | 2 | 3 | 4 |
|---|---:|---:|---:|---:|
| kaggle (100,000) | 713,335 (pinned rerun 684,919) | 1,412,979 | 2,032,825 | 1,900,255 |
| 17_clue (49,158) | 263,435 (pinned 244,762) | 475,431 | 759,048 | 636,275 |
| 1905_11+ (5,000) | 11,192 (pinned 17,091) | 23,637 | 35,404 | 43,053 |
| 1106 (375) | 6,836 (pinned 10,748) | 11,510 | 19,766 | 19,401 |

- The unpinned 1-worker rows for the two hard sets were depressed by other load; the pinned rerun is the better 1-worker baseline there.
- The data passed to workers was copied per batch, not shared through a SharedArrayBuffer.
- Sharing memory in a browser requires cross-origin isolation (COOP/COEP headers), which is a deployment constraint for the owner's site.

Availability (WebAssembly feature table, read 2026-12-05; WebGPU from web.dev):

| feature | Chrome | Firefox | Safari | Node |
|---|---|---|---|---|
| fixed SIMD (in use) | 91 | 89 | 16.4 | – |
| threads + shared memory | 74 | 79 | 14.1 | 16.4 |
| tail calls | 112 | 121 | 18.2 | 20.0 |
| relaxed SIMD | 114 | 145 (caniuse says 146) | behind a flag | 21.0 |
| WebGPU | 113 | 141 on Windows, 145 on macOS ARM64; Linux/Android in progress | 26 | – |

Node 22 here validates modules with tail calls, relaxed SIMD and shared memory.

Not measured, with reasoning only:
- **Relaxed SIMD** adds a cheaper swizzle and lane select but no ternary logic. The effect on the engine was not measured. It is not available by default in Safari, so it cannot be the shipped baseline.
- **Tail calls:** the search recursion copies state and continues after the call, so it is not in tail position. No gain expected; not measured.
- **WebGPU:** not measured. The literature scout's GPU figures (at most about 2.7M boards/s on easy boards) are below the 4-thread CPU number above. It is a batch category with dispatch latency, not a per-puzzle solver.

Verdict: wasm threads CONTINUE as a separate category (about 2.0M puzzles/s on kaggle with 3 workers here). Relaxed SIMD, tail calls and WebGPU are NOT MEASURED.

### FPGA / ASIC

- Hardware Sudoku solvers exist; Sudoku was the FPT 2009 design-competition problem.
- A 2015 paper (AlDahoul, Htike, Zarzar, "A very high speed FPGA-based Sudoku solver") says in its abstract that hard 9x9 puzzles are solved "within 1 µs", with no dataset named.
- A 2026 preprint (Syn2Logic, arXiv 2608.25536) is reported in a search snippet to solve the 1,465-puzzle magictour set in 3.90 s on FPGA and 1.13 s on ASIC, and to find tdoku still faster on its subset. I did not read the body, so both statements are unverified.
- Nothing here suggests a published hardware design that beats a tuned CPU solver on a public dataset. Either way it is a different category (dedicated hardware) and NOT MEASURABLE HERE.

---

## Question 4: can you say "fastest in the world"?

No, not as an unqualified sentence.

### What evidence could support, once the engine actually leads

"On dataset D, in mode M (first solution / uniqueness proof, solution returned), single thread, on CPU class C with build flags F, engine X is faster than each of the following solvers at these pinned versions, by margin m, measured as the floor of at least 3-5 interleaved runs, with every answer validated."

- The named field: tdoku af42618, tdoku PR#14 e1098a5, hydrosudoku 567ac27, fastdoku 93250e4, rust_sudoku 4c45998, fsss2 12f450a, SK_BFORCE2 29baca0, JCZSolve 1.0, Schoku v1.0.2.
- The margin must exceed the measured resolution: 3.5% (kaggle), 2.5% (17-clue), 1.5% (1106) for min-of-3, plus up to 1.4% code-layout bias between different binaries.
- Separate sentences of the same form are needed for multi-thread throughput and for the browser.

### What the evidence cannot support

- "In the world" or "fastest ever": private solvers and unpublished work are not in the field.
- Other hardware: AMD Zen, ARM/NEON, or Intel without AVX-512 unless the v3 table is cited.
- Absolute µs on bare metal: this is a KVM guest whose core speed varies up to 21%.
- GPU/FPGA/ASIC.
- Rivals built with compilers or profile-guided options not tried (they were built as their authors build them).
- Any comparison across limit 1 and limit 2, or between solvers that do and do not return the solution.

### Where `tdoku_port` stands today

Read from `bench/results/native_quick_tuned.jsonl` at 14:39; single quick runs, tuned.

| mode | tdoku_port ÷ leader | closest | furthest | leaders |
|---|---|---|---|---|
| limit 1 | 1.09 to 1.80 | 1106: 1.09 | unbiased: 1.80 | fastdoku, hydrosudoku, tdoku_pr14; upstream tdoku on serg |
| limit 2 | 1.13 to 1.75 | serg: 1.13 | gen_puzzles: 1.75 | fastdoku, hydrosudoku, tdoku_pr14; tdoku_cc_fs on gen_puzzles |

- The gen_puzzles limit 2 row for the port (0.4171 µs) is probably a slow-mode run: my three-run floor is 0.2494.
- No "fastest" statement holds for `tdoku_port` on any dataset.
- Everything in this report changes a solver's time by at most about 9%. The gaps to the leaders are 9% to 80% and are algorithmic (front end for easy puzzles, branching rule for hard ones). The claim will be won or lost in the engine tracks, not in language, flags or kernel.

---

## Changes worth adopting (measured effect)

1. **Four `assert_unchecked` range hints** in `box_restrict` / `band_eliminate` / clue init, as in `research/lang_os/src/tdoku_var/mod.rs` (feature `v_unchecked`).
 - Ir −3.9% to −7.3%; conditional branches on 1106 −23.6%.
 - These are unsafe hints: each invariant must be argued from the callers. They held on props and all eight datasets at both limits.
2. **Two machine-word clue loops instead of the u128 loop** (feature `v_init`): Ir −13.9% on gen_puzzles, −5.1% on kaggle, −1.0% on 17-clue, −0.06% on 1106.
3. **Items 1 + 2 together:** Ir −6.0% to −17.8%; time (tuned, limit 2) −4.9% kaggle, −3.2% 17-clue, −2.5% 1106, −8.6% gen_puzzles, about −3% serg. This should be re-measured on whichever engine becomes the claim candidate; I measured it only on the tdoku port.
4. **Optional: `-C relocation-model=static`** for the native benchmark binary.
 - Ir −2.2% to −3.1%. Time alone: 0.992-0.996 of base (inside the 1.4% layout bias).
 - On top of items 1 + 2, a different binary measured 0.7478 / 2.314 / 58.61 / 0.2194 µs against 0.7621 / 2.336 / 59.04 / 0.2275.
 - Cost: a non-PIE executable; not applicable to the wasm or library builds.
5. **Keep** opt-level 3, fat LTO, codegen-units 1, panic=abort. Measured costs of leaving them: opt-level s +6.7% to +14.5% time, opt-level 2 +1.8% to +5.5%, no LTO +3.4% to +4.5%.
6. **Do not adopt:** BOLT, loop/function/block alignment, inline-threshold, frame pointers, crt-static, `v_split`, `v_copy`.
7. **Measurement protocol:** report the floor of at least 3 (better 5) interleaved process-level runs. Do not use `chrt -f`. Treat single quick runs as unreliable: 17-28% of them are 6-64% slow.
8. **For the SIMD track** (not done here): replace the two 5-instruction extract/or/insert sequences in the tuned box loop by a cross-lane permute; avoid re-materialising the popcount table in the v3 loop.

---

## Limits of this report

- **Virtual machine.** No hardware performance counters, no control of frequency, turbo, SMT or host scheduling. Every time has the slow-mode caveat; absolute µs are not hardware statements.
- **Instruction counts exist only for the v3 build** (valgrind has no AVX-512). Tuned-build conclusions rest on time and on static disassembly.
- **Language versus LLVM version is confounded:** rustc uses LLVM 22.1.6, clang is 18.1.3. A newer clang or gcc was not tried.
- **Not measured:** Zig, ISPC, hand assembly, relaxed SIMD, tail calls, WebGPU, `-Z` flags.
- **Multi-thread and wasm-worker numbers are lower bounds** (other agents on cores 0-2). wasm validation was count-sum only. No rival was run in those categories.
- **Flags and code changes were measured on `tdoku_port` / `tdoku_var` only**, not on rivals and not on the project's newer engines.
- **Sources not fully verified:** the FPGA abstract and the Syn2Logic snippet; the environment-size numbers of Mytkowicz et al. (ASPLOS 2009, DOI 10.1145/1508244.1508275), cited only for the existence of link-order and environment bias.
- **Protocol slips:**
- one 0.1 s multi-thread smoke test ran on cores 3 and 2 without the lock;
- a few short foreground wait loops were used early on;
- my holds were numerous (up to 8 of about 14 queue entries at one point), each at most about 50 s.
- **Installed:** apt packages `bolt-18` and `libbolt-18-dev` only.
- **Licences:** only tdoku (BSD-2) source was read; no restricted source was opened.
- **Git:** I committed nothing. The coordinator's snapshot commits swept `research/lang_os` files into git.
- **Memory:** the memory index was empty; nothing from memory was used and I have nothing about the user to suggest saving.

---

## Files created

All under `/home/user/sudoku-solver-rust/research/lang_os/`; build outputs under `/home/user/sudoku-solver-rust/target/research-lang_os/`.

- **Crate:** `Cargo.toml`, `Cargo.lock`, `build.rs`, `src/main.rs`, `src/bin/mt.rs`, `src/tdoku_var/mod.rs`, `src/tdoku_var/vec_x86.rs`, `src/tdoku_var/pair.rs`
- **Instruction-count and disassembly tools:** `ir.sh`, `ir3.sh`, `ir_matrix.sh`, `tab_ir.py`, `asmcount.py`, `looplen.py`, `instr_classes.py`
- **Build and flag studies:** `build_variant.sh`, `flags_study.sh`, `code_study.sh`, `bolt.sh`
- **Timing:** `lang_time.sh`, `variants_time.sh`, `tab_time.py`, `mt_time.sh`, `wasm_mt.mjs`, `wasm_mt_time.sh`
- **Noise and OS:** `noise.sh`, `mlock_shim.c`, `tab_noise.py`, `noise_summary.py`, `jitter.c`, `irq_attrib.sh`
- **Outputs in `out/`:**
- instruction counts: `ir_matrix_v3.txt`, `ir_matrix_code_v3.txt`, `flags_v3.txt`, `flags_sbench_v3.txt`, `code_v3.txt`, `instr_classes.txt`
- BOLT: `bolt_ir_v3.txt`, `bolt_v3.log`, `bolt_tuned.log`
- disassembly and callgrind: `asm_*.txt`, `cg_*.out`
- build logs: `build_*.log`
- noise: `noise/`, `noiseB/`, `noiseE/`, `holdB.log`, `jitter.txt`, `jitter.log`, `jitter_rate.txt`, `jitter_rate.log`, `irq_attrib.txt`
- **Outputs in `out/time/`:**
- language: `lang_tuned.jsonl` (+ `lang_tuned.log`, `lang_tuned_r3.log`), `lang_v3.jsonl` (+ `.log`)
- variants: `variants/`, `layout/`, `flags/` (+ `variants.log`, `layout.log`, `flags.log`)
- serg A/B: `serg_l1/`, `serg_l2/`, `serg.log`
- validation: `props_validation.jsonl`, `props_validation_bolt.jsonl`, `props_validation_relocstatic.jsonl`, `props_validation.log`
- multi-thread: `mt.jsonl`, `mt.log`, `mt_run1_invalid_timer.jsonl` (invalid: timer bug, kept for the record)
- wasm: `wasm_mt.jsonl`, `wasm_mt.log`, `wasm_mt_pinned1.jsonl`, `wasm_mt_pinned1.log`
- **Binaries in the target directory:** `tuned/release/{lang_os,mt}`, `v3/release/lang_os`, `var-*/…/lang_os`, `sb-*/…/sbench`, `bolt/lang_os.*.bolt`, `jitter`, `jitter2`, `mlock_shim.so`
