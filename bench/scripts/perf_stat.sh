#!/bin/bash
# Hardware counters per (solver, dataset, mode) on the timing core, to explain the "level"
# comparisons (D51: magictour limit 2, 17_clue limit 1) by cycles rather than instructions.
# Needs a machine whose PMU is visible to perf (bench/gcp/README.md). Prerequisites:
# build_field.sh tuned, fetch_data.sh.
#
#   perf_stat.sh [solvers] [datasets...]
#     solvers  comma-separated, default apex,tdoku_pr14,sudoku_race,tdoku
#     datasets default: all nine of tdoku's benchmark
#   OUT=<file.csv>  REPS=<passes per run, default 5>  N=<puzzles per dataset, default 20000>
#   CORE=<cpu, default 3>  BIN=<binary, default target/field-tuned/release/competitors>
#
# Each run is the plain `solve --quiet` driver: load the stride sample, solve it REPS times.
# A second run with --reps 0 (load only) is subtracted, so the counts are for solving alone.
# One CSV line per run and event: solver,dataset,limit,puzzles,event,count,per_puzzle.
# Where perf offers AMD's top-down groups (PipelineL1, PipelineL2), they are recorded too,
# as lines with event = metric:<name> and the value perf prints (a share of slots).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"; cd "$ROOT"
SOLVERS="${1:-apex,tdoku_pr14,sudoku_race,tdoku}"; shift $(( $# > 0 ? 1 : 0 ))
D=third_party/tdoku/data
ALL="puzzles0_kaggle puzzles1_unbiased puzzles2_17_clue puzzles3_magictour_top1465 puzzles4_forum_hardest_1905 puzzles5_forum_hardest_1905_11+ puzzles6_forum_hardest_1106 puzzles7_serg_benchmark puzzles8_gen_puzzles"
DATASETS="${*:-$ALL}"
OUT=${OUT:-bench/results/perf_stat.csv}; REPS=${REPS:-5}; N=${N:-20000}; CORE=${CORE:-3}
BIN=${BIN:-target/field-tuned/release/competitors}
EVENTS=cycles,instructions,branches,branch-misses,L1-icache-load-misses,L1-dcache-load-misses
[ -x "$BIN" ] || { echo "build first: bench/scripts/build_field.sh tuned" >&2; exit 1; }
perf stat -e cycles -- true >/dev/null 2>&1 || { echo "perf cannot count cycles here" >&2; exit 1; }
MG=$(perf list metricgroups 2>/dev/null || true); TD=""
grep -q -w PipelineL1 <<<"$MG" && TD=PipelineL1
grep -q -w PipelineL2 <<<"$MG" && TD="${TD:+$TD,}PipelineL2"
mkdir -p "$(dirname "$OUT")"
echo "solver,dataset,limit,puzzles,event,count,per_puzzle" > "$OUT"
tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT

count() { # file event -> value (empty if absent)
  awk -F, -v e="$2" '$3 == e || $3 ~ "^"e"(:u)?$" {print $1; exit}' "$1"
}
for s in ${SOLVERS//,/ }; do
  for ds in $DATASETS; do
    f=$D/$ds; [ -f "$f" ] || { echo "missing $f" >&2; exit 1; }
    for lim in 1 2; do
      run() { taskset -c "$CORE" perf stat -x, -e "$EVENTS" -o "$1" -- "$BIN" solve --solver "$s" --dataset "$f" --limit $lim --quiet --n "$N" --sample stride --reps "$2" 2>/dev/null; }
      run "$tmp/load" 0; run "$tmp/solve" "$REPS"
      n=$(( $(grep -v '^#' "$f" | grep -c -E '^.{81}' | awk -v n="$N" '{print ($1 < n || n == 0) ? $1 : n}') * REPS ))
      for e in ${EVENTS//,/ }; do
        a=$(count "$tmp/solve" "$e"); b=$(count "$tmp/load" "$e")
        # an event the VM does not expose can read 0 rather than "<not supported>"
        if [[ "$a" =~ ^[0-9]+$ && "$b" =~ ^[0-9]+$ && "$a" != 0 ]]; then
          awk -v s="$s" -v d="$ds" -v l=$lim -v n=$n -v e="$e" -v a="$a" -v b="$b" \
            'BEGIN { c = a - b; printf "%s,%s,%s,%d,%s,%d,%.1f\n", s, d, l, n, e, c, c / n }' >> "$OUT"
        else
          echo "$s,$ds,$lim,$n,$e,not-counted," >> "$OUT"
        fi
      done
      if [ -n "$TD" ]; then
        taskset -c "$CORE" perf stat -x, -M "$TD" -o "$tmp/td" -- "$BIN" solve --solver "$s" --dataset "$f" --limit $lim --quiet --n "$N" --sample stride --reps "$REPS" 2>/dev/null || true
        # metric lines end with value,"unit name" (perf adds a column on some lines, so count from the end)
        awk -F, -v s="$s" -v d="$ds" -v l=$lim -v n=$n 'NF >= 7 && $NF ~ /[a-z]/ && $(NF-1) ~ /^[0-9.]+$/ {m = $NF; gsub(/^[%[:space:]]+/, "", m); gsub(/[[:space:]]+/, "_", m); printf "%s,%s,%s,%d,metric:%s,%s,\n", s, d, l, n, m, $(NF-1)}' "$tmp/td" >> "$OUT"
      fi
      echo "$(date -u +%T) $s $ds limit $lim" >&2
    done
  done
done
echo "wrote $OUT" >&2
