# The benchmark on a GCP C4D VM (AMD Zen 5)

`launch_c4d.sh` runs the second-machine benchmark (`bench/scripts/run_second_machine.sh`)
and a hardware-counter pass (`bench/scripts/perf_stat.sh`) on one C4D VM. C4D is
GCP's 5th-generation EPYC (Turin, Zen 5). Run it from your own machine: it needs `gcloud`,
logged in, with a default project. The VM clones this public repository over HTTPS, so no
key or token goes onto it.

The design follows the Spot harness of `drdedge/monostable-polyhedra`
(`research/monostable-9-through-13/gcp-spot-harness/`). There are three differences, all
for timing:

- **On demand, never Spot.** A preemption in the middle of a round leaves a round that
  cannot be compared with the others.
- **SMT off** (`--threads-per-core=1`). On `c4d-standard-8` this leaves 4 vCPUs, each a
  whole core. The builds use cores 0 to 2 and the timed worker uses core 3, as on the
  earlier machines. Core 3 then has no sibling thread doing other work.
- **The VM stops itself** when the job ends (`AUTO_STOP=1`). At `MAX_RUN` (default 10 h)
  the VM is stopped, not deleted. The disk, and the results on it, are kept until you
  delete the VM.

## Order of use

```bash
bench/gcp/launch_c4d.sh zones
```

```bash
ZONE=us-central1-a bench/gcp/launch_c4d.sh probe
```

The probe is a VM of the same shape that installs `perf`, prints the CPU, its flags and a
`perf stat` test, then deletes itself. **Run it first.** GCP's documentation of the PMU
(the hardware counters) did not list C4D when this was written, and that could not be
checked from the session that wrote these scripts. If the probe says
`PMU: NOT AVAILABLE`, the timing rounds still work, but the cycle counts, which were the
point of the run, do not. Then try `PMU=none` (does the VM start at all?) or
another provider's bare-metal Zen 5 (AWS `m8a`/`c8a` metal sizes).

```bash
ZONE=us-central1-a bench/gcp/launch_c4d.sh run
```

`REF` defaults to your current branch and must be pushed: the VM clones it from GitHub.
The counter pass needs a ref that has `bench/scripts/perf_stat.sh`.

```bash
ZONE=us-central1-a bench/gcp/launch_c4d.sh status
```

```bash
ZONE=us-central1-a bench/gcp/launch_c4d.sh fetch
```

```bash
ZONE=us-central1-a bench/gcp/launch_c4d.sh delete
```

```bash
bench/gcp/launch_c4d.sh verify-empty
```

`fetch` copies `results.tar.gz` into `bench/results/sudoku-zen5/` and unpacks it. It
starts the VM again if it has stopped itself; the job does not run a second time (a marker
on the disk prevents it). `verify-empty` should list no VM and no disk once you are done.

## What the job does (`vm_job.sh`, the VM's startup script)

1. It installs `perf`, the compilers and MiniSat. Ubuntu 24.04 gives gcc 13.3 and
   clang 18.1, the compilers of the earlier runs. It also installs rustc 1.97.0.
2. It records the machine in `environment.txt`: lscpu, SMT siblings, AVX-512 flags, the
   commit, the compiler versions and the PMU test.
3. It runs the setup of `bench/scripts/reproduce.sh`: data, tdoku, the rivals, Schoku,
   the golden answers and both field builds.
4. It runs the differential test of the final engine (`differential_apex.sh`). If that
   fails, nothing is timed.
5. `JOB=second` (default) runs `run_second_machine.sh` with `R=bench/results/zen5`: the
   leading builds and Schoku in three rounds, plus a fourth with the order reversed.
   `JOB=perf` skips the timing rounds.
6. If the PMU works, it runs `perf_stat.sh` (cycles, instructions, branches, mispredicts
   and L1 misses), plus AMD's top-down groups `PipelineL1`/`PipelineL2` where `perf`
   offers them. This covers apex, tdoku + PR #14, Sudoku Race and tdoku, all nine
   datasets and both modes.
7. It packs `bench/results/zen5/`, `environment.txt` and `job.log`.

Tables from the timing rounds, on your machine after `fetch`:

```bash
python3 bench/scripts/cpu207_facts.py bench/results/sudoku-zen5/bench/results/zen5/
```

That script's text describes the earlier second machine (`cpu207`). Its numbers come from
the directory it is given, but the descriptions need editing for a Zen 5 report.

## Not tested

The scripts were checked with `bash -n` and shellcheck. `launch_c4d.sh` was checked with
`DRY_RUN=1`, and the two `perf` paths with a stand-in `perf`. No VM was created: the session
that wrote them had no GCP credentials. These are unverified:

- that `c4d-standard-8` exists in your zone (`zones` and the launcher check this first);
- that C4D takes `--threads-per-core=1`, `--performance-monitoring-unit` and a
  `hyperdisk-balanced` boot disk;
- the run time (about 4 to 6 hours with the setup; `MAX_RUN` allows 10).

Check C4D's price for the shape before the full run.
