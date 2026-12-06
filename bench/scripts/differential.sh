#!/bin/bash
# Differential test: every puzzle of every dataset (3.3M puzzles, plus the mixed and property
# corpora), both modes, for our engines against C++ tdoku and the 2026 rivals. Each worker
# checks, per puzzle: solution count == frozen golden count (clamped to the limit), and, when
# the solver returns a grid, that the independent referee accepts it and (for puzzles with a
# unique solution) that it equals the golden grid. Not a timing run: it uses a non-timing core.
#   differential.sh [solvers] [core]     -> bench/results/differential.jsonl + summary on stdout
#   OUT=<file>  other output file
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"; cd "$ROOT"
BIN=target/field-tuned/release/competitors
OURS="$("$BIN" solvers | grep -E '^(faithful|tdoku_port|apex.*)$' | paste -sd, -)"
solvers="${1:-$OURS,tdoku,tdoku_cc_fs,tdoku_pr14_fs,hydrosudoku,fastdoku,sudoku_race}"
core="${2:-1}"
OUT="${OUT:-bench/results/differential.jsonl}"; : > "$OUT"
for f in third_party/tdoku/data/puzzles* bench/data/mixed bench/data/props; do
  name=$(basename "$f")
  for s in ${solvers//,/ }; do
    # faithful is ~10x slower: cap it on the two multi-million-puzzle files
    n=""; [ "$s" = faithful ] && case "$name" in puzzles1_unbiased|puzzles4_forum_hardest_1905) n="--n 100000";; esac
    for limit in 1 2; do
      "$BIN" worker --solver "$s" --dataset "$f" --name "$name" --golden "bench/golden/full/$name.sol" \
        --limit "$limit" $n --cpu "$core" --warmup 0 --warmup-ms 0 --passes 1 --min-time-ms 0 --max-passes 1 \
        --timeout-ms 20000 2>/dev/null | tail -1 >> "$OUT" || echo "{\"solver\":\"$s\",\"dataset\":\"$name\",\"limit\":$limit,\"status\":\"crash\"}" >> "$OUT"
    done
  done
done
python3 - "$OUT" <<'PY'
import json, sys, collections
rows = [json.loads(l) for l in open(sys.argv[1]) if l.startswith('{')]
bad = [r for r in rows if r.get('status') != 'ok']
tot = collections.Counter()
for r in rows:
    if r.get('status') == 'ok': tot[r['solver']] += r.get('n', 0)
print('puzzle-solves validated per solver (both modes):')
for s, n in tot.items(): print(f'  {s:16s} {n:,}')
print(f'{len(rows)} runs, {len(bad)} not ok')
for r in bad: print('  NOT OK:', r.get('solver'), r.get('dataset'), 'limit', r.get('limit'), r.get('status'), str(r.get('detail', ''))[:200])
sys.exit(1 if bad else 0)
PY
