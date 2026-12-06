# Round 3: the merged engine against the round 2 engine

Measured 2026-12-06 by the coordinator after merging the four round 3 tracks.

- **Before:** `apex` in the round 2 benchmark binary (engine sources of commit `7944d92`).
- **After:** `apex` in the binary built from the merge (commit `ae3abc9`).
- **Protocol:** per dataset and build, the two binaries were run alternately, 3 rounds; each invocation also ran Sudoku Race and tdoku + PR #14 (fast-start variant). 20,000-puzzle stride samples, fastest pass in µs per puzzle, every answer validated (216 invocations, 0 rows not ok).
- **Hardware:** 4-vCPU KVM guest, Intel Xeon family 6 model 173 (AVX-512), one pinned core, while the correctness gates ran on the other three cores. AVX2 flags are measured on this AVX-512 CPU.
- **Reading:** "after / before" is the ratio of the two floors; differences under 4% are a tie on this machine. limit 1 (first solution) and limit 2 (uniqueness proof) are separate workloads.
- `cv1 / default` is the round 3 chooser kernel (variant `apex_rw120_cv1`) against the default in the same invocation, per round (D43).
- The rival column is the closer of Sudoku Race (single-threaded kernel; count only at limit 2) and tdoku + PR #14, as timed in the "after" invocations.

## AVX-512 flags (`-C target-cpu=native`)

| dataset | limit | before, rounds 1 / 2 / 3 | after, rounds 1 / 2 / 3 | after / before | cv1 / default | closest rival | rival time / apex time |
|---|--:|---|---|--:|---|---|---|
| kaggle | 1 | 0.130 / 0.130 / 0.130 | 0.121 / 0.120 / 0.119 | 0.916 | 0.98 / 0.97 / 0.99 | sudoku_race | 1.13 / 1.13 / 1.13 |
| kaggle | 2 | 0.130 / 0.130 / 0.127 | 0.120 / 0.120 / 0.116 | 0.910 | 1.00 / 0.99 / 1.02 | sudoku_race* | 1.06 / 1.03 / 1.07 |
| unbiased | 1 | 0.941 / 0.941 / 0.925 | 0.927 / 0.943 / 0.920 | 0.995 | 1.02 / 0.95 / 0.99 | sudoku_race | 1.06 / 1.07 / 1.05 |
| unbiased | 2 | 1.171 / 1.188 / 1.151 | 1.154 / 1.159 / 1.162 | 1.003 | 0.97 / 1.00 / 0.98 | sudoku_race* | 1.48 / 1.45 / 1.41 |
| 17_clue | 1 | 0.939 / 0.951 / 0.899 | 0.913 / 0.939 / 0.913 | 1.015 | 1.00 / 1.00 / 0.98 | sudoku_race | 1.02 / 1.02 / 1.00 |
| 17_clue | 2 | 1.029 / 1.042 / 0.981 | 0.972 / 1.032 / 0.997 | 0.990 | 1.00 / 1.00 / 1.03 | sudoku_race* | 1.16 / 1.14 / 1.14 |
| magictour_top1465 | 1 | 3.691 / 3.778 / 3.763 | 3.623 / 3.716 / 3.675 | 0.981 | 1.00 / 1.00 / 0.99 | tdoku_pr14_fs | 1.07 / 1.08 / 1.09 |
| magictour_top1465 | 2 | 5.453 / 5.468 / 5.383 | 5.269 / 5.428 / 5.379 | 0.979 | 1.01 / 0.99 / 1.00 | tdoku_pr14_fs | 1.02 / 1.00 / 0.98 |
| forum_hardest_1905 | 1 | 9.092 / 9.142 / 8.663 | 9.047 / 8.738 / 8.949 | 1.009 | 1.00 / 0.99 / 0.99 | tdoku_pr14_fs | 1.32 / 1.37 / 1.30 |
| forum_hardest_1905 | 2 | 15.60 / 15.56 / 15.36 | 15.30 / 15.39 / 15.03 | 0.979 | 1.01 / 1.00 / 1.00 | tdoku_pr14_fs | 1.37 / 1.30 / 1.36 |
| forum_hardest_1905_11+ | 1 | 11.83 / 11.74 / 11.74 | 11.52 / 11.31 / 11.85 | 0.964 | 1.03 / 0.99 / 0.99 | tdoku_pr14_fs | 1.31 / 1.30 / 1.28 |
| forum_hardest_1905_11+ | 2 | 21.06 / 20.86 / 21.06 | 20.42 / 20.83 / 20.82 | 0.979 | 1.01 / 1.00 / 1.00 | tdoku_pr14_fs | 1.34 / 1.28 / 1.30 |
| forum_hardest_1106 | 1 | 15.03 / 15.03 / 14.30 | 14.69 / 14.97 / 14.62 | 1.023 | 1.02 / 1.00 / 0.99 | sudoku_race | 1.48 / 1.46 / 1.46 |
| forum_hardest_1106 | 2 | 30.09 / 29.58 / 28.70 | 29.94 / 30.04 / 30.03 | 1.043 | 1.00 / 0.98 / 0.98 | tdoku_pr14_fs | 1.36 / 1.35 / 1.34 |
| serg_benchmark | 1 | 1.083 / 1.075 / 1.081 | 1.036 / 1.020 / 1.008 | 0.938 | 1.00 / 1.00 / 1.02 | sudoku_race | 1.09 / 1.07 / 1.10 |
| serg_benchmark | 2 | 1.270 / 1.257 / 1.272 | 1.217 / 1.211 / 1.192 | 0.948 | 1.01 / 1.01 / 0.98 | tdoku_pr14_fs | 1.76 / 1.73 / 1.79 |
| gen_puzzles | 1 | 0.116 / 0.117 / 0.118 | 0.110 / 0.109 / 0.110 | 0.943 | 1.00 / 1.00 / 0.97 | sudoku_race | 1.18 / 1.18 / 1.14 |
| gen_puzzles | 2 | 0.122 / 0.122 / 0.124 | 0.115 / 0.115 / 0.111 | 0.909 | 0.99 / 0.96 / 0.99 | sudoku_race* | 1.12 / 1.09 / 1.17 |

## AVX2 flags (`-C target-cpu=x86-64-v3`)

| dataset | limit | before, rounds 1 / 2 / 3 | after, rounds 1 / 2 / 3 | after / before | cv1 / default | closest rival | rival time / apex time |
|---|--:|---|---|--:|---|---|---|
| kaggle | 1 | 0.154 / 0.152 / 0.155 | 0.147 / 0.145 / 0.144 | 0.951 | 1.00 / 0.99 / 0.97 | sudoku_race | 1.11 / 1.12 / 1.09 |
| kaggle | 2 | 0.156 / 0.151 / 0.156 | 0.148 / 0.142 / 0.144 | 0.941 | 1.00 / 1.01 / 1.00 | sudoku_race* | 1.02 / 1.05 / 1.02 |
| unbiased | 1 | 1.046 / 1.033 / 1.030 | 0.989 / 1.044 / 1.053 | 0.960 | 1.00 / 1.00 / 0.99 | sudoku_race | 1.10 / 1.10 / 1.08 |
| unbiased | 2 | 1.269 / 1.468 / 1.240 | 1.257 / 1.247 / 1.269 | 1.005 | 0.97 / 1.03 / 0.99 | sudoku_race* | 1.50 / 1.51 / 1.45 |
| 17_clue | 1 | 1.030 / 1.120 / 1.063 | 1.063 / 1.087 / 1.088 | 1.031 | 0.97 / 1.00 / 1.00 | sudoku_race | 1.08 / 1.07 / 1.06 |
| 17_clue | 2 | 1.119 / 1.161 / 1.177 | 1.151 / 1.176 / 1.181 | 1.029 | 0.97 / 1.00 / 1.00 | sudoku_race* | 1.15 / 1.18 / 1.18 |
| magictour_top1465 | 1 | 4.272 / 4.245 / 4.219 | 4.178 / 4.188 / 4.150 | 0.984 | 0.99 / 0.99 / 0.98 | tdoku_pr14_fs | 1.08 / 1.11 / 1.07 |
| magictour_top1465 | 2 | 6.154 / 6.243 / 5.884 | 5.944 / 6.133 / 5.846 | 0.994 | 1.00 / 1.00 / 1.00 | tdoku_pr14_fs | 1.05 / 1.03 / 1.02 |
| forum_hardest_1905 | 1 | 10.40 / 9.927 / 9.871 | 10.29 / 10.27 / 10.28 | 1.040 | 1.00 / 1.00 / 1.00 | sudoku_race | 1.32 / 1.32 / 1.31 |
| forum_hardest_1905 | 2 | 17.69 / 16.72 / 17.07 | 17.54 / 17.29 / 16.68 | 0.997 | 0.99 / 1.01 / 1.02 | tdoku_pr14_fs | 1.39 / 1.41 / 1.42 |
| forum_hardest_1905_11+ | 1 | 13.89 / 13.04 / 13.46 | 13.36 / 13.40 / 13.10 | 1.004 | 1.00 / 0.99 / 1.02 | sudoku_race | 1.25 / 1.28 / 1.30 |
| forum_hardest_1905_11+ | 2 | 23.86 / 23.85 / 23.89 | 23.67 / 23.79 / 23.92 | 0.993 | 1.01 / 1.00 / 0.99 | tdoku_pr14_fs | 1.32 / 1.33 / 1.30 |
| forum_hardest_1106 | 1 | 17.19 / 17.03 / 16.50 | 17.18 / 17.04 / 17.26 | 1.033 | 1.00 / 1.00 / 0.99 | sudoku_race | 1.37 / 1.29 / 1.32 |
| forum_hardest_1106 | 2 | 34.31 / 34.28 / 34.12 | 34.33 / 34.21 / 34.55 | 1.002 | 1.00 / 1.00 / 1.00 | tdoku_pr14_fs | 1.40 / 1.39 / 1.38 |
| serg_benchmark | 1 | 1.127 / 1.103 / 1.124 | 1.056 / 1.093 / 1.082 | 0.957 | 1.01 / 1.01 / 0.98 | sudoku_race | 1.09 / 1.08 / 1.09 |
| serg_benchmark | 2 | 1.313 / 1.307 / 1.310 | 1.245 / 1.271 / 1.240 | 0.948 | 1.00 / 1.00 / 1.02 | sudoku_race* | 1.74 / 1.75 / 1.78 |
| gen_puzzles | 1 | 0.136 / 0.133 / 0.138 | 0.130 / 0.128 / 0.132 | 0.967 | 0.97 / 0.98 / 0.99 | sudoku_race | 1.02 / 1.06 / 1.06 |
| gen_puzzles | 2 | 0.146 / 0.139 / 0.138 | 0.182 / 0.137 / 0.135 | 0.978 | 0.93 / 0.97 / 1.04 | sudoku_race* | 0.80 / 1.03 / 1.02 |

`*` returns only a count at limit 2.

## Notes

- The rival column covers only the two rivals run in these invocations. On unbiased and serg
  at limit 2 the closest rivals in the full field are hydrosudoku and fastdoku (see the
  benchmark matrix); they were not run here.
- forum_hardest_1106, limit 2, AVX-512 flags shows after / before 1.043 above. That comes
  from one fast "before" pass (28.70). Five more alternating pairs of invocations
  (`apex` and tdoku + PR #14 only) gave floors of 29.28 before and 29.30 after at limit 2
  (per invocation 29.28 / 30.01 / 30.08 / 30.09 / 30.33 before, 29.30 / 30.25 / 29.94 /
  29.67 / 30.06 after) and 14.34 before, 14.28 after at limit 1: level.
- gen_puzzles, limit 2, AVX2 flags: the first "after" pass (0.182) is an outlier of that
  invocation; rounds 2 and 3 give 0.137 and 0.135 against 0.139 and 0.138 before.
