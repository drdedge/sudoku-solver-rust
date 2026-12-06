# Round 2 engine: three benchmark rounds against the leading solvers

Generated 2026-12-06 from `bench/results/round2/native_quick_{tuned,tuned_permuted,portable}{,_r2,_r3}.jsonl` (moved there on 2026-12-06 when the round 3 engine was measured).

- **Engine:** `apex` at commit `7944d92` (engine sources; later commits up to the run change comments and licence notices only).
- **Hardware:** 4-vCPU KVM guest, Intel Xeon family 6 model 173 (AVX-512), one pinned core. AVX2 flags are measured on this AVX-512 CPU, not on an AVX2-only CPU.
- **Datasets:** tdoku's nine benchmark files, 20,000-puzzle stride sample each (whole file where smaller).
- **Number shown:** fastest pass, µs per puzzle, one value per round. Every answer validated against the golden solutions (all rows below `ok`).
- **Modes:** limit 1 = first solution, limit 2 = uniqueness proof. They are separate workloads and are never compared with each other.
- **Tie rule:** a difference under 4% is a tie on this machine. "ahead" below means more than 4% faster in all three rounds; "behind" likewise; everything else is "level".
- **`*`** marks a rival whose limit 2 answer the harness can validate by count only (it returns no solution in that mode, or not reliably through the interface we call); `apex` also writes the solution.
- **What `apex` contains:** its stages include code ported from tdoku and tdoku PR #14 (triad search), hydrosudoku (band-word search) and Sudoku Race (cell-major front end, template kernel), all under their licences (`bench/LICENSES.md`). Sudoku Race is measured as its single-threaded kernel; its two-core mode was not measured.
- **Load during the runs:** round 1 ran beside one untimed job; rounds 2 and 3 ran while instruction-count profiling and then compiler jobs used the other three cores.
- **Rival = the solver with the lowest floor over the three rounds** among tdoku, tdoku + PR #14 (both with and without its fast-start variant), hydrosudoku, fastdoku and Sudoku Race. The remaining solvers (JCZSolve, fsss2, SK_BFORCE2, `sudoku` crate and others) were run in round 1 only and are further behind in every cell; their rows are in the round 1 files.

## AVX-512 flags (`-C target-cpu=native`)

| dataset | limit | apex, rounds 1 / 2 / 3 | closest rival | rival, rounds 1 / 2 / 3 | rival time / apex time | verdict |
|---|--:|---|---|---|---|---|
| kaggle | 1 | 0.128 / 0.129 / 0.130 | sudoku_race | 0.137 / 0.131 / 0.133 | 1.07 / 1.02 / 1.02 | level |
| kaggle | 2 | 0.126 / 0.123 / 0.124 | sudoku_race* | 0.123 / 0.127 / 0.120 | 0.98 / 1.03 / 0.97 | level |
| unbiased | 1 | 0.945 / 0.944 / 0.914 | sudoku_race | 1.013 / 1.032 / 0.985 | 1.07 / 1.09 / 1.08 | ahead |
| unbiased | 2 | 1.163 / 1.197 / 1.126 | sudoku_race* | 1.682 / 1.716 / 1.629 | 1.45 / 1.43 / 1.45 | ahead |
| 17_clue | 1 | 0.890 / 0.942 / 0.939 | sudoku_race | 0.917 / 0.959 / 0.918 | 1.03 / 1.02 / 0.98 | level |
| 17_clue | 2 | 1.035 / 0.985 / 1.031 | sudoku_race* | 1.114 / 1.159 / 1.141 | 1.08 / 1.18 / 1.11 | ahead |
| magictour_top1465 | 1 | 3.570 / 3.669 / 3.661 | tdoku_pr14 | 4.028 / 3.826 / 4.034 | 1.13 / 1.04 / 1.10 | ahead |
| magictour_top1465 | 2 | 5.167 / 5.316 / 5.477 | tdoku_pr14* | 5.072 / 5.147 / 5.405 | 0.98 / 0.97 / 0.99 | level |
| forum_hardest_1905 | 1 | 8.966 / 8.834 / 9.135 | tdoku_pr14_fs | 12.06 / 11.48 / 11.75 | 1.35 / 1.30 / 1.29 | ahead |
| forum_hardest_1905 | 2 | 15.46 / 15.50 / 15.52 | tdoku_pr14_fs | 21.09 / 20.20 / 21.26 | 1.36 / 1.30 / 1.37 | ahead |
| forum_hardest_1905_11+ | 1 | 11.25 / 11.80 / 11.91 | tdoku_pr14_fs | 14.78 / 14.52 / 15.41 | 1.31 / 1.23 / 1.29 | ahead |
| forum_hardest_1905_11+ | 2 | 20.07 / 20.08 / 20.87 | tdoku_pr14* | 27.00 / 26.98 / 26.77 | 1.35 / 1.34 / 1.28 | ahead |
| forum_hardest_1106 | 1 | 14.33 / 15.03 / 14.31 | sudoku_race | 21.84 / 21.43 / 21.83 | 1.52 / 1.43 / 1.53 | ahead |
| forum_hardest_1106 | 2 | 30.08 / 30.09 / 30.07 | tdoku_pr14* | 38.72 / 40.41 / 40.57 | 1.29 / 1.34 / 1.35 | ahead |
| serg_benchmark | 1 | 1.020 / 1.033 / 1.079 | sudoku_race | 1.132 / 1.073 / 1.128 | 1.11 / 1.04 / 1.05 | level |
| serg_benchmark | 2 | 1.241 / 1.175 / 1.263 | hydrosudoku* | 1.596 / 1.440 / 1.524 | 1.29 / 1.23 / 1.21 | ahead |
| gen_puzzles | 1 | 0.117 / 0.117 / 0.116 | sudoku_race | 0.126 / 0.130 / 0.129 | 1.08 / 1.11 / 1.11 | ahead |
| gen_puzzles | 2 | 0.122 / 0.122 / 0.122 | sudoku_race* | 0.130 / 0.127 / 0.133 | 1.07 / 1.04 / 1.09 | level |

## AVX-512 flags, randomly transformed puzzles (`--permute`)

| dataset | limit | apex, rounds 1 / 2 / 3 | closest rival | rival, rounds 1 / 2 / 3 | rival time / apex time | verdict |
|---|--:|---|---|---|---|---|
| kaggle | 1 | 0.130 / 0.124 / 0.131 | sudoku_race | 0.139 / 0.132 / 0.140 | 1.07 / 1.07 / 1.07 | ahead |
| kaggle | 2 | 0.127 / 0.124 / 0.130 | sudoku_race* | 0.126 / 0.121 / 0.126 | 1.00 / 0.97 / 0.96 | level |
| unbiased | 1 | 0.992 / 0.933 / 0.993 | sudoku_race | 1.056 / 1.045 / 1.063 | 1.06 / 1.12 / 1.07 | ahead |
| unbiased | 2 | 1.154 / 1.140 / 1.183 | sudoku_race* | 1.620 / 1.625 / 1.718 | 1.40 / 1.43 / 1.45 | ahead |
| 17_clue | 1 | 0.891 / 0.899 / 0.958 | sudoku_race | 0.948 / 0.954 / 0.951 | 1.06 / 1.06 / 0.99 | level |
| 17_clue | 2 | 1.041 / 1.040 / 1.028 | sudoku_race* | 1.173 / 1.202 / 1.203 | 1.13 / 1.15 / 1.17 | ahead |
| magictour_top1465 | 1 | 3.495 / 3.678 / 3.524 | tdoku_pr14_fs | 3.814 / 3.952 / 3.720 | 1.09 / 1.07 / 1.06 | ahead |
| magictour_top1465 | 2 | 5.465 / 5.454 / 5.445 | tdoku_pr14* | 5.271 / 5.452 / 5.397 | 0.96 / 1.00 / 0.99 | level |
| forum_hardest_1905 | 1 | 8.686 / 9.165 / 9.160 | tdoku_pr14_fs | 11.48 / 11.60 / 12.02 | 1.32 / 1.27 / 1.31 | ahead |
| forum_hardest_1905 | 2 | 15.41 / 15.70 / 15.26 | tdoku_pr14* | 20.28 / 20.96 / 20.39 | 1.32 / 1.34 / 1.34 | ahead |
| forum_hardest_1905_11+ | 1 | 11.81 / 11.97 / 11.90 | tdoku_pr14 | 14.81 / 14.44 / 15.31 | 1.25 / 1.21 / 1.29 | ahead |
| forum_hardest_1905_11+ | 2 | 21.08 / 21.11 / 20.55 | tdoku_pr14_fs | 26.23 / 26.20 / 27.35 | 1.24 / 1.24 / 1.33 | ahead |
| forum_hardest_1106 | 1 | 15.15 / 15.20 / 15.55 | tdoku_pr14 | 21.02 / 22.02 / 21.99 | 1.39 / 1.45 / 1.41 | ahead |
| forum_hardest_1106 | 2 | 29.88 / 31.89 / 30.13 | tdoku_pr14* | 39.39 / 40.31 / 41.29 | 1.32 / 1.26 / 1.37 | ahead |
| serg_benchmark | 1 | 1.167 / 1.148 / 1.161 | sudoku_race | 1.219 / 1.255 / 1.224 | 1.04 / 1.09 / 1.05 | ahead |
| serg_benchmark | 2 | 1.324 / 1.345 / 1.321 | fastdoku* | 1.620 / 1.537 / 1.613 | 1.22 / 1.14 / 1.22 | ahead |
| gen_puzzles | 1 | 0.114 / 0.114 / 0.119 | sudoku_race | 0.128 / 0.130 / 0.124 | 1.12 / 1.14 / 1.04 | level |
| gen_puzzles | 2 | 0.122 / 0.122 / 0.125 | sudoku_race* | 0.130 / 0.133 / 0.134 | 1.06 / 1.09 / 1.07 | ahead |

## AVX2 flags (`-C target-cpu=x86-64-v3`)

| dataset | limit | apex, rounds 1 / 2 / 3 | closest rival | rival, rounds 1 / 2 / 3 | rival time / apex time | verdict |
|---|--:|---|---|---|---|---|
| kaggle | 1 | 0.154 / 0.154 / 0.152 | sudoku_race | 0.162 / 0.165 / 0.158 | 1.05 / 1.07 / 1.04 | ahead |
| kaggle | 2 | 0.149 / 0.155 / 0.149 | sudoku_race* | 0.147 / 0.148 / 0.152 | 0.99 / 0.95 / 1.02 | level |
| unbiased | 1 | 1.061 / 1.047 / 1.053 | sudoku_race | 1.136 / 1.119 / 1.140 | 1.07 / 1.07 / 1.08 | ahead |
| unbiased | 2 | 1.238 / 1.286 / 1.298 | hydrosudoku* | 1.706 / 1.702 / 1.699 | 1.38 / 1.32 / 1.31 | ahead |
| 17_clue | 1 | 1.038 / 1.078 / 1.060 | sudoku_race | 1.125 / 1.152 / 1.123 | 1.08 / 1.07 / 1.06 | ahead |
| 17_clue | 2 | 1.144 / 1.188 / 1.148 | sudoku_race* | 1.316 / 1.325 / 1.356 | 1.15 / 1.12 / 1.18 | ahead |
| magictour_top1465 | 1 | 4.258 / 4.216 / 4.247 | tdoku_pr14_fs | 4.609 / 4.640 / 4.387 | 1.08 / 1.10 / 1.03 | level |
| magictour_top1465 | 2 | 5.874 / 6.196 / 5.843 | tdoku_pr14* | 6.019 / 6.187 / 5.902 | 1.02 / 1.00 / 1.01 | level |
| forum_hardest_1905 | 1 | 10.38 / 10.37 / 10.25 | tdoku_pr14_fs | 13.81 / 13.25 / 14.05 | 1.33 / 1.28 / 1.37 | ahead |
| forum_hardest_1905 | 2 | 16.82 / 17.24 / 17.33 | tdoku_pr14* | 24.38 / 23.34 / 23.72 | 1.45 / 1.35 / 1.37 | ahead |
| forum_hardest_1905_11+ | 1 | 12.83 / 13.49 / 13.43 | sudoku_race | 16.56 / 17.08 / 16.66 | 1.29 / 1.27 / 1.24 | ahead |
| forum_hardest_1905_11+ | 2 | 23.09 / 23.89 / 23.65 | tdoku_pr14_fs | 30.56 / 30.98 / 31.99 | 1.32 / 1.30 / 1.35 | ahead |
| forum_hardest_1106 | 1 | 16.36 / 17.21 / 17.28 | sudoku_race | 21.51 / 22.02 / 21.46 | 1.31 / 1.28 / 1.24 | ahead |
| forum_hardest_1106 | 2 | 34.49 / 33.90 / 32.83 | tdoku_pr14* | 47.15 / 47.38 / 46.26 | 1.37 / 1.40 / 1.41 | ahead |
| serg_benchmark | 1 | 1.080 / 1.121 / 1.122 | sudoku_race | 1.185 / 1.186 / 1.189 | 1.10 / 1.06 / 1.06 | ahead |
| serg_benchmark | 2 | 1.251 / 1.313 / 1.310 | hydrosudoku* | 1.398 / 1.479 / 1.486 | 1.12 / 1.13 / 1.13 | ahead |
| gen_puzzles | 1 | 0.132 / 0.138 / 0.139 | sudoku_race | 0.141 / 0.140 / 0.140 | 1.06 / 1.01 / 1.00 | level |
| gen_puzzles | 2 | 0.145 / 0.143 / 0.146 | sudoku_race* | 0.146 / 0.145 / 0.138 | 1.01 / 1.01 / 0.95 | level |

Cells over the three tables: 39 ahead, 15 level, 0 behind.
