#!/bin/bash
# cg.sh BIN(portable|tuned|dbg) solver dataset limit n
P=/tmp/claude-0/s/643369357025/scratchpad/round3/profile; R=/home/user/sudoku-solver-rust
case $1 in portable) B=$R/target/field-portable/release/competitors;; tuned) B=$R/target/field-tuned/release/competitors;; dbg) B=$P/target/release/competitors;; esac
F=$3; OUT=$P/cg/$1_$2_${F}_L$4_n$5.cg
cd $R
taskset -c 0-1 valgrind --tool=callgrind --callgrind-out-file=$OUT --dump-instr=yes $B worker --solver $2 --dataset third_party/tdoku/data/$F --name $F --golden bench/golden/full/$F.sol --limit $4 --cpu 0 --warmup 0 --warmup-ms 0 --passes 1 --min-time-ms 0 --max-passes 1 --n $5 > $OUT.json 2> $OUT.err
n=$(python3 -c "import json;print(json.load(open('$OUT.json'))['n'])")
inc=$(callgrind_annotate --inclusive=yes $OUT 2>/dev/null | grep -m1 'BenchSolver>::solve' | awk '{gsub(",","",$1);print $1}')
python3 -c "import json;r=json.load(open('$OUT.json'));print('$1 $2 $F L$4',r['status'],'n',r['n'],'instr/puzzle',round($inc/(2*$n)),'nodes',r['guesses_per_puzzle'])"
