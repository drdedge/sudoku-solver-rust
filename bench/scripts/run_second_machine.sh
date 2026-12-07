#!/bin/bash
# The leading builds and Schoku (three compilations) in three rounds and a fourth with the
# solver order reversed, into bench/results/cpu207/. Run from the repository root after
# bench/scripts/build_schoku.sh and the two field builds of bench/README.md; about two hours.
# Tables: python3 bench/scripts/cpu207_facts.py > bench/results/cpu207_facts.md
set -u
R=${R:-bench/results/cpu207}; S=bench/scripts; mkdir -p "$R"
F="apex,tdoku_port,tdoku,tdoku_cc_fs,tdoku_pr14,tdoku_pr14_fs,hydrosudoku,fastdoku,sudoku_race,schoku,schoku_md,schoku_lib,schoku_clang,schoku_lib_clang,schoku_plain,schoku_lib_plain"
REV=$(echo "$F" | tr ',' '\n' | tac | paste -sd, -)
sha256sum target/field-tuned/release/competitors target/field-portable/release/competitors third_party/build/libschoku_*_sealed.a > "$R/BINARIES.sha256"
for r in "" _r2 _r3 _r4rev; do
  L="$F"; [ "$r" = _r4rev ] && L="$REV"
  OUT=$R/native_quick_tuned$r.jsonl $S/run_native.sh quick tuned "$L"
  PERMUTE=20261205 OUT=$R/native_quick_tuned_permuted$r.jsonl $S/run_native.sh quick tuned "$L"
  OUT=$R/native_quick_portable$r.jsonl $S/run_native.sh quick portable "$L"
done
sha256sum -c "$R/BINARIES.sha256"
