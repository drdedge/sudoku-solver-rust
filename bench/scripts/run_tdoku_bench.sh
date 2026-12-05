#!/usr/bin/env bash
# Run tdoku's own run_benchmark for one or more "phases" and save raw stdout to
# bench/results/raw/tdoku_bench_<compiler>_<arch>[_mode].txt.
#
#   bench/scripts/run_tdoku_bench.sh [phase ...]
#
# phases (default: all, in this order):
#   clang_native        tuned clang build, all solvers, uniqueness mode (limit=2)
#   clang_native_first  tuned clang build, top set, first-solution mode (-f, limit=1)
#   clang_v3            portable clang build (-march=x86-64-v3), top set, uniqueness mode
#   clang_v3_first      portable clang build, top set, first-solution mode
#   gcc_native          tuned gcc build, all solvers, uniqueness mode
#   gcc_native_first    tuned gcc build, top set, first-solution mode
#
# Every timing run is `flock /tmp/sudoku-bench.lock taskset -c 3 <cmd>` (one lock
# acquisition per dataset, so other users of the measurement core can interleave).
# Builds come from bench/scripts/build_tdoku.sh.
set -u
ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
TDOKU=$ROOT/third_party/tdoku
RAW=$ROOT/bench/results/raw
LOCK=/tmp/sudoku-bench.lock
CORE=3
PER_RUN_TIMEOUT=${PER_RUN_TIMEOUT:-1200}   # seconds; guards the shared lock against a hang
mkdir -p "$RAW"
cd "$TDOKU" || exit 1

# tdoku's standard settings (benchmarks/bench.sh): -t15 -w5 -n250000 -e1 -v0
STD="-n250000 -e1 -v0"
TOP=tdoku,jczsolve,sk_bforce2,fsss2,fsss2_locked,rust_sudoku
REST=jsolve,fsss,bb_sudoku,kudoku,zerodoku,fast_solv_9r2,norvig,lhl_sudoku
REST=$REST,_tdev_dpll_triad,_tdev_dpll_triad_scc_i,_tdev_dpll_triad_scc_h,_tdev_dpll_triad_scc_ih
REST=$REST,_tdev_basic,_tdev_basic_heuristic
REST=$REST,minisat_minimal,minisat_natural,minisat_complete,minisat_augmented
GSS=gss,gss1,gss2,gss3,gss4,gss5,gss6,gss7,gss8
ALL_DATA=(data/puzzles*)
FIRST3_DATA=(data/puzzles0_kaggle data/puzzles1_unbiased data/puzzles2_17_clue)

header() { # build_dir label
    local bin=$1/run_benchmark
    echo "##################################################################################################"
    echo "# tdoku run_benchmark raw output: $2"
    echo "##################################################################################################"
    echo "date_utc:      $(date -u +%Y-%m-%dT%H:%M:%SZ)"
    echo "tdoku commit:  $(git rev-parse HEAD)"
    echo "tdoku patches: $(git status --short --untracked-files=no | tr '\n' ';')"
    echo "binary:        third_party/tdoku/$bin sha256=$(sha256sum "$bin" | cut -d' ' -f1)"
    "$bin" -h | grep 'build info'
    echo "pinning:       every run is: flock $LOCK taskset -c $CORE <cmd>   (cwd = third_party/tdoku)"
    echo "kernel:        $(uname -srm)"
    echo
    echo "##################################################################################################"
    echo "# CPU INFO (lscpu)"
    echo "##################################################################################################"
    lscpu
    echo
}

run_one() { # build_dir dataset args...
    local bin=$1/run_benchmark data=$2; shift 2
    flock "$LOCK" timeout "$PER_RUN_TIMEOUT" taskset -c "$CORE" "$bin" "$@" "$data"
}

section() { # build_dir title solvers "<args>" dataset...
    local dir=$1 title=$2 solvers=$3 args=$4; shift 4
    echo "##################################################################################################"
    echo "# SECTION: $title"
    echo "# CMD: flock $LOCK taskset -c $CORE $dir/run_benchmark $args -s $solvers <dataset>"
    echo "##################################################################################################"
    local data rc s
    for data in "$@"; do
        # shellcheck disable=SC2086
        run_one "$dir" "$data" $args -s "$solvers"; rc=$?
        if [ $rc -ne 0 ]; then
            echo "# NOTE: exit status $rc on $data (solver set aborted); re-running each solver separately"
            for s in ${solvers//,/ }; do
                # shellcheck disable=SC2086
                run_one "$dir" "$data" $args -s "$s" || echo "# FAILED: solver=$s dataset=$data exit=$?"
            done
        fi
    done
    echo
}

phase() {
    case $1 in
    clang_native|gcc_native)
        local dir=build_${1%_native} out=$RAW/tdoku_bench_${1%_native}_native.txt
        {
            header "$dir" "$1, mode = UNIQUENESS (default, limit=2)"
            section "$dir" "top set, tdoku standard settings, mode=uniqueness(limit=2)" \
                "$TOP" "-t15 -w5 $STD" "${ALL_DATA[@]}"
            section "$dir" "other solvers, REDUCED time (-t3 -w1), mode=uniqueness(limit=2)" \
                "$REST" "-t3 -w1 $STD" "${ALL_DATA[@]}"
            section "$dir" "gss (9 configurations), REDUCED time (-t2 -w1), first 3 datasets only, mode=uniqueness(limit=2)" \
                "$GSS" "-t2 -w1 $STD" "${FIRST3_DATA[@]}"
        } > "$out" 2>&1 ;;
    clang_native_first|gcc_native_first)
        local c=${1%_native_first}
        {
            header "build_$c" "$1, mode = FIRST SOLUTION (-f, limit=1)"
            section "build_$c" "top set, REDUCED time (-t5 -w2), mode=first-solution(-f, limit=1)" \
                "$TOP" "-f -t5 -w2 $STD" "${ALL_DATA[@]}"
        } > "$RAW/tdoku_bench_${c}_native_first.txt" 2>&1 ;;
    clang_v3)
        {
            header build_clang_v3 "$1 (portable, -march=x86-64-v3), mode = UNIQUENESS (default, limit=2)"
            section build_clang_v3 "top set, REDUCED time (-t10 -w3), mode=uniqueness(limit=2)" \
                "$TOP" "-t10 -w3 $STD" "${ALL_DATA[@]}"
        } > "$RAW/tdoku_bench_clang_x86-64-v3.txt" 2>&1 ;;
    clang_v3_first)
        {
            header build_clang_v3 "$1 (portable, -march=x86-64-v3), mode = FIRST SOLUTION (-f, limit=1)"
            section build_clang_v3 "top set, REDUCED time (-t5 -w2), mode=first-solution(-f, limit=1)" \
                "$TOP" "-f -t5 -w2 $STD" "${ALL_DATA[@]}"
        } > "$RAW/tdoku_bench_clang_x86-64-v3_first.txt" 2>&1 ;;
    *) echo "unknown phase $1" >&2; return 1 ;;
    esac
    echo "phase $1 done at $(date -u +%H:%M:%SZ)"
}

[ $# -eq 0 ] && set -- clang_native clang_native_first clang_v3 clang_v3_first gcc_native gcc_native_first
for p in "$@"; do phase "$p"; done
