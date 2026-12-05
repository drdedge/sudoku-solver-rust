#!/usr/bin/env bash
# Run tdoku's own run_benchmark for one or more "phases" and save raw stdout to
# bench/results/raw/tdoku_bench_<compiler>_<arch>[_mode].txt.
#
#   bench/scripts/run_tdoku_bench.sh [phase ...]                  # run whole phases (new raw file each)
#   bench/scripts/run_tdoku_bench.sh --append <phase> <section#> [dataset ...]
#                                                                 # append one section (optionally only
#                                                                 # some datasets) to the phase's raw file
#
# "top set" = tdoku,jczsolve,sk_bforce2,fsss2,fsss2_locked,rust_sudoku
# phases (default: clang_native_first clang_v3 gcc_native):
#   clang_native        tuned clang build, uniqueness mode (limit=2):
#                         section 1: top set, tdoku's standard -t15 -w5, all datasets
#                         section 2: 18 other solvers, -t3 -w1
#                         section 3: gss (9 configurations), -t2 -w1, first 3 datasets
#                       AS RECORDED on 2026-12-05: section 1 complete; section 2 only for
#                       puzzles0..2; section 3 not run (the shared measurement core was
#                       needed by other jobs).
#   clang_native_first  tuned clang build, top set, first-solution mode (-f, limit=1), -t5 -w2
#   clang_v3            portable clang build (-march=x86-64-v3), top set, uniqueness mode, -t5 -w2
#   gcc_native          tuned gcc build, top set, uniqueness mode, -t5 -w2
#
# Lock etiquette: every timing run is pinned to the measurement core and serialised with the
# shared lock, ONE ACQUISITION PER DATASET (a top-set hold at -t5 -w2 is about 45-90 s):
#   flock /tmp/sudoku-bench.lock taskset -c 3 <cmd>
# Builds come from bench/scripts/build_tdoku.sh. Do not rebuild while this is running.
set -u
ROOT=$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)
TDOKU=$ROOT/third_party/tdoku
RAW=$ROOT/bench/results/raw
LOCK=/tmp/sudoku-bench.lock
CORE=3
PER_RUN_TIMEOUT=${PER_RUN_TIMEOUT:-600}   # seconds per run_benchmark process; guards the shared lock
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
ALL_DATA="$(echo data/puzzles*)"
FIRST3_DATA="data/puzzles0_kaggle data/puzzles1_unbiased data/puzzles2_17_clue"

# phase -> raw file, build dir, label, and sections "title|solvers|args|datasets"
phase_def() {
    SECTIONS=()
    case $1 in
    clang_native)
        DIR=build_clang; OUTFILE=$RAW/tdoku_bench_clang_native.txt
        LABEL="$1, mode = UNIQUENESS (default, limit=2)"
        SECTIONS+=("top set, tdoku standard settings, mode=uniqueness(limit=2)|$TOP|-t15 -w5 $STD|$ALL_DATA")
        SECTIONS+=("other solvers, REDUCED time (-t3 -w1), mode=uniqueness(limit=2)|$REST|-t3 -w1 $STD|$ALL_DATA")
        SECTIONS+=("gss (9 configurations), REDUCED time (-t2 -w1), first 3 datasets only, mode=uniqueness(limit=2)|$GSS|-t2 -w1 $STD|$FIRST3_DATA") ;;
    clang_native_first)
        DIR=build_clang; OUTFILE=$RAW/tdoku_bench_clang_native_first.txt
        LABEL="$1, mode = FIRST SOLUTION (-f, limit=1)"
        SECTIONS+=("top set, REDUCED time (-t5 -w2), mode=first-solution(-f, limit=1)|$TOP|-f -t5 -w2 $STD|$ALL_DATA") ;;
    clang_v3)
        DIR=build_clang_v3; OUTFILE=$RAW/tdoku_bench_clang_x86-64-v3.txt
        LABEL="$1 (portable, -march=x86-64-v3), mode = UNIQUENESS (default, limit=2)"
        SECTIONS+=("top set, REDUCED time (-t5 -w2), mode=uniqueness(limit=2)|$TOP|-t5 -w2 $STD|$ALL_DATA") ;;
    gcc_native)
        DIR=build_gcc; OUTFILE=$RAW/tdoku_bench_gcc_native.txt
        LABEL="$1, mode = UNIQUENESS (default, limit=2)"
        SECTIONS+=("top set, REDUCED time (-t5 -w2), mode=uniqueness(limit=2)|$TOP|-t5 -w2 $STD|$ALL_DATA") ;;
    *) echo "unknown phase $1" >&2; return 1 ;;
    esac
}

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

section() { # build_dir "title|solvers|args|datasets" [dataset override...]
    local dir=$1 title solvers args datasets data rc s
    IFS='|' read -r title solvers args datasets <<< "$2"; shift 2
    [ $# -gt 0 ] && datasets="$*"
    local bin=$dir/run_benchmark
    echo "##################################################################################################"
    echo "# SECTION: $title"
    echo "# CMD: flock $LOCK taskset -c $CORE $dir/run_benchmark $args -s $solvers <dataset>"
    echo "# started $(date -u +%Y-%m-%dT%H:%M:%SZ); one lock acquisition per dataset; datasets: $datasets"
    echo "##################################################################################################"
    for data in $datasets; do
        # shellcheck disable=SC2086
        flock "$LOCK" timeout "$PER_RUN_TIMEOUT" taskset -c "$CORE" "$bin" $args -s "$solvers" "$data"; rc=$?
        if [ $rc -ne 0 ]; then
            echo "# NOTE: exit status $rc on $data (solver set aborted); re-running each solver separately"
            for s in ${solvers//,/ }; do
                # shellcheck disable=SC2086
                flock "$LOCK" timeout "$PER_RUN_TIMEOUT" taskset -c "$CORE" "$bin" $args -s "$s" "$data" ||
                    echo "# FAILED: solver=$s dataset=$data exit=$?"
            done
        fi
    done
    echo
}

if [ "${1:-}" = --append ]; then   # --append <phase> <section#> [dataset ...]
    phase_def "$2" || exit 1
    sec=${SECTIONS[$(($3 - 1))]}; shift 3
    [ -f "$OUTFILE" ] || header "$DIR" "$LABEL" > "$OUTFILE" 2>&1
    {
        echo "# NOTE: section appended by a separate invocation at $(date -u +%Y-%m-%dT%H:%M:%SZ)"
        section "$DIR" "$sec" "$@"
    } >> "$OUTFILE" 2>&1
    echo "appended to $OUTFILE at $(date -u +%H:%M:%SZ)"
    exit 0
fi

[ $# -eq 0 ] && set -- clang_native_first clang_v3 gcc_native
for p in "$@"; do
    phase_def "$p" || exit 1
    {
        header "$DIR" "$LABEL"
        for sec in "${SECTIONS[@]}"; do section "$DIR" "$sec"; done
    } > "$OUTFILE" 2>&1
    echo "phase $p done at $(date -u +%H:%M:%SZ)"
done
