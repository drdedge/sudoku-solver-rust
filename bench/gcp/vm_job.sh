#!/bin/bash
# Startup script of the benchmark VM (bench/gcp/launch_c4d.sh puts it in the VM's metadata).
# Runs as root at boot, once: a marker stops it on any later boot, so `fetch` can start a
# stopped VM without re-running the job. Settings come from instance metadata:
#   job = probe | second | perf | sweep     ref = git ref     repo = clone URL     auto-stop = 1 | 0
#   sweep: apex settings ($SWEEP below) against the closest rivals, AVX2 build only (about 1 h)
# Output: /var/lib/sudoku-bench/job.log; at the end results.tar.gz and DONE in the same folder.
set -uo pipefail
STATE=/var/lib/sudoku-bench; mkdir -p "$STATE"
LOG=$STATE/job.log
exec > >(tee -a "$LOG") 2>&1
if [ -f "$STATE/started" ]; then echo "SUDOKU-JOB already ran on this disk; nothing to do"; exit 0; fi
touch "$STATE/started"
md() { curl -fs -H 'Metadata-Flavor: Google' "http://metadata.google.internal/computeMetadata/v1/instance/attributes/$1"; }
JOB=$(md job || echo probe); REF=$(md ref || echo main)
REPO=$(md repo || echo https://github.com/drdedge/sudoku-solver-rust); AUTO_STOP=$(md auto-stop || echo 1)
log() { echo "SUDOKU-$(date -u +%T) $*"; }
export DEBIAN_FRONTEND=noninteractive HOME=/root
ENV=$STATE/environment.txt

install_perf() {
  apt-get update -q
  apt-get install -y -q "linux-tools-$(uname -r)" linux-tools-gcp linux-tools-common >/dev/null \
    || apt-get install -y -q linux-tools-generic >/dev/null || true
  sysctl -q kernel.perf_event_paranoid=-1 kernel.nmi_watchdog=0 || true   # NMI watchdog holds a counter
}

machine_facts() {
  { echo "== date"; date -u; echo "== uname"; uname -a; echo "== lscpu"; lscpu
    echo "== SMT siblings"; grep . /sys/devices/system/cpu/cpu*/topology/thread_siblings_list
    echo "== flags (avx512 and friends)"; grep -m1 -o -w -E 'avx512[a-z_0-9]*|gfni|vaes|vpclmulqdq|bmi2|movdir64b' /proc/cpuinfo | sort -u | paste -sd' '
    echo "== perf"; perf --version 2>&1
    echo "== frequency driver"; cat /sys/devices/system/cpu/cpu0/cpufreq/scaling_driver 2>/dev/null || echo none
  } > "$ENV" 2>&1
}

pmu_check() { # prints a verdict; returns 0 if cycles and instructions are counted
  local t; t=$(mktemp)
  perf stat -x, -e cycles,instructions,branches,branch-misses -o "$t" -- bash -c 'i=0; while [ $i -lt 300000 ]; do i=$((i+1)); done'
  cat "$t"
  if grep -q -E '<not (supported|counted)>' "$t" || ! grep -q -E '^[0-9]+,,cycles' "$t"; then
    echo "PMU: NOT AVAILABLE (cycles or instructions not counted)"; return 1
  fi
  echo "PMU: OK"
  echo "top-down metric groups offered by perf:"; perf list metricgroups 2>/dev/null | grep -i -E 'pipeline|topdown' | head -5 || true
  perf stat -M PipelineL1 -- sleep 0.2 2>&1 | tail -n 12 || true
  return 0
}

finish() {
  log "packing results"
  cd /opt/sudoku 2>/dev/null && tar -czf "$STATE/results.tar.gz" -C /opt/sudoku bench/results/zen5 -C "$STATE" environment.txt job.log 2>/dev/null \
    || tar -czf "$STATE/results.tar.gz" -C "$STATE" environment.txt job.log
  touch "$STATE/DONE"; log "SUDOKU-JOB-END ($1)"
  if [ "$AUTO_STOP" = 1 ]; then sync; shutdown -h +1 "benchmark finished"; fi
  exit 0
}

if [ "$JOB" = probe ]; then
  echo "SUDOKU-PROBE-BEGIN"
  install_perf; machine_facts; cat "$ENV"
  pmu_check || true
  echo "SUDOKU-PROBE-END"
  exit 0
fi

log "job $JOB, ref $REF"
install_perf
apt-get install -y -q build-essential clang cmake unzip git python3 minisat zlib1g-dev curl ca-certificates >/dev/null || { log "apt failed"; finish apt-failed; }
machine_facts
curl -fsSL https://sh.rustup.rs | sh -s -- -y -q --profile minimal --default-toolchain 1.97.0 || finish rustup-failed
. "$HOME/.cargo/env"
rm -rf /opt/sudoku && git clone -q "$REPO" /opt/sudoku && cd /opt/sudoku && git checkout -q "$REF" || finish clone-failed
{ echo "== repository"; git rev-parse HEAD; echo "== rustc"; rustc --version; echo "== cc"; gcc --version | head -1; clang --version | head -1; } >> "$ENV"
pmu_check >> "$ENV" 2>&1; PMU_OK=$?
mkdir -p bench/results/zen5
S=bench/scripts
step() { log "step: $*"; "$@" || { log "FAILED: $*"; finish "failed: $1"; }; }
step taskset -c 0-2 cargo build --release -q -p sbench
step $S/fetch_data.sh
step $S/build_tdoku.sh
step $S/fetch_competitors.sh
step $S/build_schoku.sh
step $S/make_golden.sh
step $S/build_field.sh all
if [ "$JOB" = sweep ]; then   # no differential test: the harness validates every answer anyway
  # sweep 1 (2026-12-19, bench/results/sudoku-zen5-sweep/): apex,apex_rw120_cc0,apex_cm,apex_rw120_cc25,
  # apex_rw120_cc35,apex_rw120_cv1,apex_rw120_y2,apex_rw120_te140,apex_rw120_te999,apex_rw100,apex_rw140,
  # apex_rw120_b8,apex_rw120_b32,apex_rw120_o40,apex_rw120_o60,apex_rw120_cc0_cv1 + the three rivals
  # sweep 2 (bench/results/sudoku-zen5-sweep2/): apex,apex_cm,apex_cm_cv1,apex_cm_b32,apex_cm_cv1_b32,
  # apex_cm_o52,apex_cm_o55,apex_cm_cv1_b32_o52,apex_cm_cv1_b32_o55 + the three rivals
  # sweep 3: `_l<n>` (max_open at limit 1 only) needs a ref with Config::max_open_l1
  SWEEP="apex,apex_cm_cv1_b32,apex_cm_cv1_b32_l52,apex_cm_cv1_b32_l55,apex_cm_cv1_b32_l58,apex_cm_cv1_b32_l60,sudoku_race,tdoku_pr14,hydrosudoku"
  REV=$(echo "$SWEEP" | tr ',' '\n' | tac | paste -sd, -)
  for r in "" _r2 _r3 _r4rev; do
    L="$SWEEP"; [ "$r" = _r4rev ] && L="$REV"
    OUT=bench/results/zen5/sweep_portable$r.jsonl step $S/run_native.sh quick portable "$L"
  done
  finish ok
fi
OUT=bench/results/zen5/differential_apex.jsonl step $S/differential_apex.sh
if [ "$JOB" = second ]; then
  R=bench/results/zen5 step $S/run_second_machine.sh   # tables later, on your machine (bench/gcp/README.md)
fi
if [ ! -x $S/perf_stat.sh ]; then log "perf_stat.sh is not in $REF: counter pass skipped"
elif [ "$PMU_OK" = 0 ]; then OUT=bench/results/zen5/perf_stat.csv step $S/perf_stat.sh
else log "no hardware counters on this VM: perf_stat.sh skipped"; fi
finish ok
