#!/bin/bash
# Differential test of the final engine: every puzzle of every dataset, both modes, validated
# against the golden answers (count and grid), for apex, tdoku_port and tdoku_volume in the
# tuned and the portable build, and for apex with every puzzle randomly transformed.
# One untimed pass per run on core 1 (not the timing core). Writes one JSON line per run to
# bench/results/differential_apex.jsonl and exits non-zero if any run is not ok.
# Prerequisites: build_field.sh all, make_golden.sh.
#   DATASETS="path ..."  restrict the datasets     OUT=<file>  other output file
set -uo pipefail
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"; cd "$ROOT"
OUT="${OUT:-bench/results/differential_apex.jsonl}"; : > "$OUT"
DATASETS="${DATASETS:-$(ls third_party/tdoku/data/puzzles*) bench/data/mixed bench/data/props}"
for flav in tuned portable permuted; do
  BIN=target/field-tuned/release/competitors; P=""
  [ $flav = portable ] && BIN=target/field-portable/release/competitors
  [ $flav = permuted ] && P="--permute 20261205"
  for f in $DATASETS; do
    name=$(basename "$f")
    for s in apex tdoku_port tdoku_volume; do
      [ $flav = permuted ] && [ $s != apex ] && continue
      for limit in 1 2; do
        $BIN worker --solver $s --dataset "$f" --name "$name" --golden "bench/golden/full/$name.sol" --limit $limit $P \
          --cpu 1 --warmup 0 --warmup-ms 0 --passes 1 --min-time-ms 0 --max-passes 1 --timeout-ms 20000 2>/dev/null | tail -1 \
          | python3 -c "import sys,json; r=json.loads(sys.stdin.read()); [r.pop(k,None) for k in ('puzzle_ns','pass_ns','warmup_ns')]; r['flavour']='$flav'; print(json.dumps(r))" >> "$OUT" \
          || echo "{\"solver\":\"$s\",\"dataset\":\"$name\",\"limit\":$limit,\"status\":\"crash\",\"flavour\":\"$flav\"}" >> "$OUT"
      done
    done
  done
done
python3 - "$OUT" <<'PY'
import json, sys, collections
rows = [json.loads(l) for l in open(sys.argv[1])]
bad = [r for r in rows if r.get('status') != 'ok']
tot = collections.Counter()
for r in rows:
    if r.get('status') == 'ok':
        tot[(r['flavour'], r['solver'])] += r.get('n', 0)
for k, v in tot.items():
    print(k, f'{v:,}')
print(len(rows), 'runs', len(bad), 'not ok')
for r in bad:
    print('NOT OK', r.get('flavour'), r.get('solver'), r.get('dataset'), r.get('limit'), r.get('status'), str(r.get('detail', ''))[:200])
sys.exit(1 if bad else 0)
PY
