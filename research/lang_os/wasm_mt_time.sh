#!/bin/bash
# wasm + workers batch throughput (separate category; all four vCPUs, unpinned). Call under the bench lock.
ROOT=/home/user/sudoku-solver-rust; cd "$ROOT"; D=third_party/tdoku/data; G=bench/golden/full
date +"start %T load=$(cut -d' ' -f1-3 /proc/loadavg)" >&2
node research/lang_os/wasm_mt.mjs $D/puzzles0_kaggle $G/puzzles0_kaggle.sol 0 7 1,2,3,4 2
node research/lang_os/wasm_mt.mjs $D/puzzles2_17_clue $G/puzzles2_17_clue.sol 0 7 1,2,3,4 2
node research/lang_os/wasm_mt.mjs "$D/puzzles5_forum_hardest_1905_11+" "$G/puzzles5_forum_hardest_1905_11+.sol" 5000 5 1,2,3,4 2
node research/lang_os/wasm_mt.mjs $D/puzzles6_forum_hardest_1106 $G/puzzles6_forum_hardest_1106.sol 0 9 1,2,3,4 2
date +"end %T load=$(cut -d' ' -f1-3 /proc/loadavg)" >&2
