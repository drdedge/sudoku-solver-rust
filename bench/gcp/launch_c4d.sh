#!/bin/bash
# Run the benchmark on a GCP C4D (AMD EPYC Turin, Zen 5) VM, on demand (never Spot: a
# preemption would spoil a timed round). Run from your own machine, with gcloud logged in
# and a default project set (`gcloud config set project ...`). Nothing here holds a secret:
# the repository is public and the VM clones it over HTTPS.
#
#   launch_c4d.sh zones          zones that offer $MACHINE
#   launch_c4d.sh probe          small VM, checks the hardware counters, prints, deletes it
#   launch_c4d.sh run            create the benchmark VM; the job starts at boot
#   launch_c4d.sh status         progress (log tail over ssh, else the serial console)
#   launch_c4d.sh fetch          copy the results to bench/results/$NAME/ (starts a stopped VM)
#   launch_c4d.sh delete         delete the VM and its boot disk
#   launch_c4d.sh verify-empty   list any VM or disk left with this name
#
# Settings (environment):
#   ZONE=us-central1-a           required for everything but `zones`
#   MACHINE=c4d-standard-8       with THREADS_PER_CORE=1: 4 vCPUs, each a whole core; builds use
#                                cores 0-2 and the timed worker core 3, as on the earlier machines
#   THREADS_PER_CORE=1           1 = SMT off, so core 3 has no busy sibling
#   PMU=standard                 --performance-monitoring-unit (architectural|standard|enhanced|none)
#   MIN_CPU=                     --min-cpu-platform if set, e.g. "Intel Granite Rapids" with MACHINE=c4-standard-8
#   JOB=second                   second: run_second_machine.sh + perf_stat.sh (about 4-6 h in all)
#                                perf:   setup + perf_stat.sh only (about 1-2 h)
#                                sweep:  setup + apex settings vs closest rivals, AVX2 build (about 1 h)
#   REF=<current branch>         branch, tag or commit of drdedge/sudoku-solver-rust to run (must be pushed)
#   NAME=sudoku-zen5             VM name; also the results folder
#   MAX_RUN=10h                  hard limit; the VM is then STOPPED (disk and results kept)
#   AUTO_STOP=1                  shut the VM down when the job ends (stops vCPU billing)
#   DISK_TYPE=hyperdisk-balanced DISK_GB=50
#   IMAGE_FAMILY=ubuntu-2404-lts-amd64  (gcc 13.3 and clang 18.1, the compilers of the earlier runs)
#   DRY_RUN=1                    print the gcloud commands instead of running them
set -euo pipefail
HERE="$(cd "$(dirname "$0")" && pwd)"; ROOT="$(cd "$HERE/../.." && pwd)"
MACHINE=${MACHINE:-c4d-standard-8}; THREADS_PER_CORE=${THREADS_PER_CORE:-1}; PMU=${PMU:-standard}
JOB=${JOB:-second}; REF=${REF:-$(git -C "$ROOT" rev-parse --abbrev-ref HEAD)}; NAME=${NAME:-sudoku-zen5}; MAX_RUN=${MAX_RUN:-10h}
AUTO_STOP=${AUTO_STOP:-1}; DISK_TYPE=${DISK_TYPE:-hyperdisk-balanced}; DISK_GB=${DISK_GB:-50}
IMAGE_FAMILY=${IMAGE_FAMILY:-ubuntu-2404-lts-amd64}; IMAGE_PROJECT=${IMAGE_PROJECT:-ubuntu-os-cloud}
REPO=${REPO:-https://github.com/drdedge/sudoku-solver-rust}
log() { echo "[$(date -u +%T)] $*" >&2; }
g() { if [ -n "${DRY_RUN:-}" ]; then printf 'gcloud'; printf ' %q' "$@"; echo; else gcloud "$@"; fi; }
need_zone() { [ -n "${ZONE:-}" ] || { echo "set ZONE (see: $0 zones)" >&2; exit 2; }; }

create() { # name machine job
  local name=$1 machine=$2 job=$3 pmu=() cpu=()
  [ "$PMU" != none ] && pmu=(--performance-monitoring-unit="$PMU")
  [ -n "${MIN_CPU:-}" ] && cpu=(--min-cpu-platform="$MIN_CPU")
  [ -n "${DRY_RUN:-}" ] || g compute machine-types describe "$machine" --zone "$ZONE" --format='value(name)' >/dev/null \
    || { echo "$machine is not offered in $ZONE (see: $0 zones)" >&2; exit 1; }
  log "creating $name ($machine, $ZONE, threads-per-core $THREADS_PER_CORE, PMU $PMU, job $job, ref $REF)"
  g compute instances create "$name" --zone "$ZONE" --machine-type "$machine" \
    --provisioning-model=STANDARD --max-run-duration="$MAX_RUN" --instance-termination-action=STOP \
    --threads-per-core="$THREADS_PER_CORE" "${pmu[@]}" "${cpu[@]}" \
    --image-family="$IMAGE_FAMILY" --image-project="$IMAGE_PROJECT" \
    --boot-disk-size="${DISK_GB}GB" --boot-disk-type="$DISK_TYPE" --boot-disk-auto-delete \
    --labels=purpose=sudoku-bench \
    --metadata=job="$job",ref="$REF",repo="$REPO",auto-stop="$AUTO_STOP" \
    --metadata-from-file=startup-script="$HERE/vm_job.sh"
}

serial() { g compute instances get-serial-port-output "$1" --zone "$ZONE" 2>/dev/null; }

case "${1:-}" in
  zones)
    g compute machine-types list --filter="name=$MACHINE" --format='value(zone)' | sort ;;
  probe)
    need_zone; P="$NAME-probe"
    create "$P" "${PROBE_MACHINE:-$MACHINE}" probe
    [ -n "${DRY_RUN:-}" ] && exit 0
    log "waiting for the probe to finish (a few minutes)"
    for _ in $(seq 120); do
      out=$(serial "$P" || true)
      if grep -q 'SUDOKU-PROBE-END' <<<"$out"; then
        sed -n '/SUDOKU-PROBE-BEGIN/,/SUDOKU-PROBE-END/p' <<<"$out" | sed 's/^.*startup-script[^:]*: //'
        break
      fi
      sleep 10
    done
    grep -q 'SUDOKU-PROBE-END' <<<"$out" || log "no result after 20 minutes; inspect with: gcloud compute instances get-serial-port-output $P --zone $ZONE"
    [ -n "${KEEP:-}" ] || { log "deleting $P"; g compute instances delete "$P" --zone "$ZONE" --quiet; } ;;
  run)
    need_zone
    git -C "$ROOT" ls-remote --exit-code "$REPO" "$REF" >/dev/null 2>&1 || git -C "$ROOT" cat-file -e "$REF^{commit}" 2>/dev/null \
      || { echo "REF $REF is not on $REPO: push it first" >&2; exit 1; }
    create "$NAME" "$MACHINE" "$JOB"
    log "started; the job runs at boot. Check with: ZONE=$ZONE $0 status" ;;
  status)
    need_zone
    st=$(g compute instances describe "$NAME" --zone "$ZONE" --format='value(status)')
    echo "VM $NAME: $st"
    if [ "$st" = RUNNING ] && g compute ssh "$NAME" --zone "$ZONE" --command 'sudo tail -n 25 /var/lib/sudoku-bench/job.log' 2>/dev/null; then :
    else serial "$NAME" | grep -E 'SUDOKU-|startup-script' | tail -n 25; fi ;;
  fetch)
    need_zone
    st=$(g compute instances describe "$NAME" --zone "$ZONE" --format='value(status)')
    if [ "$st" != RUNNING ]; then
      log "VM is $st: starting it to copy the results (the job does not run again)"
      g compute instances start "$NAME" --zone "$ZONE"; sleep 30
    fi
    g compute ssh "$NAME" --zone "$ZONE" --command 'test -f /var/lib/sudoku-bench/DONE && sudo cp /var/lib/sudoku-bench/results.tar.gz /tmp/ && sudo chmod a+r /tmp/results.tar.gz' \
      || { echo "no finished job on $NAME yet (see: $0 status)" >&2; exit 1; }
    mkdir -p "$ROOT/bench/results/$NAME"
    g compute scp --zone "$ZONE" "$NAME:/tmp/results.tar.gz" "$ROOT/bench/results/$NAME/results.tar.gz"
    tar -xzf "$ROOT/bench/results/$NAME/results.tar.gz" -C "$ROOT/bench/results/$NAME"
    log "results in bench/results/$NAME/. Delete the VM when done: ZONE=$ZONE $0 delete" ;;
  delete)
    need_zone; g compute instances delete "$NAME" --zone "$ZONE" --quiet ;;
  verify-empty)
    echo "VMs:";   g compute instances list --filter="name~^$NAME" --format='table(name,zone,status)'
    echo "Disks:"; g compute disks list --filter="name~^$NAME" --format='table(name,zone,sizeGb)' ;;
  *) sed -n '2,30p' "$0"; exit 2 ;;
esac
