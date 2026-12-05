// What does the kernel + hypervisor take away from a pinned, compute-bound thread?
// Spin reading the TSC for <seconds>; every gap between two consecutive reads that is much
// longer than the loop itself is time during which this thread was not running (timer tick,
// other interrupt, preemption by another task, or the vCPU being descheduled by the host).
// Output: gap histogram and the total fraction of wall time lost.
#define _GNU_SOURCE
#include <sched.h>
#include <stdio.h>
#include <stdlib.h>
#include <stdint.h>
#include <time.h>
#include <x86intrin.h>
static double now(void) { struct timespec t; clock_gettime(CLOCK_MONOTONIC, &t); return t.tv_sec + t.tv_nsec * 1e-9; }
int main(int argc, char **argv) {
    double secs = argc > 1 ? atof(argv[1]) : 2.0; int cpu = argc > 2 ? atoi(argv[2]) : 3;
    cpu_set_t s; CPU_ZERO(&s); CPU_SET(cpu, &s); sched_setaffinity(0, sizeof s, &s);
    double t0 = now(); uint64_t c0 = __rdtsc(); while (now() - t0 < 0.05) {} 
    double tsc_hz = (__rdtsc() - c0) / (now() - t0);
    uint64_t thr[5] = {(uint64_t)(tsc_hz * 1e-6), (uint64_t)(tsc_hz * 1e-5), (uint64_t)(tsc_hz * 1e-4), (uint64_t)(tsc_hz * 1e-3), (uint64_t)(tsc_hz * 1e-2)};
    uint64_t n[5] = {0}, lost = 0, maxgap = 0, iters = 0, mingap = ~0ull;
    uint64_t start = __rdtsc(), prev = start, end = start + (uint64_t)(secs * tsc_hz);
    while (prev < end) {
        uint64_t t = __rdtsc(), d = t - prev; prev = t; iters++;
        if (d < mingap) mingap = d;
        if (d >= thr[0]) { lost += d; if (d > maxgap) maxgap = d; for (int i = 0; i < 5; i++) if (d >= thr[i]) n[i]++; }
    }
    double total = (double)(prev - start);
    printf("{\"cpu\":%d,\"secs\":%.2f,\"tsc_ghz\":%.3f,\"loop_min_cycles\":%llu,\"gaps_ge_1us\":%llu,\"gaps_ge_10us\":%llu,\"gaps_ge_100us\":%llu,\"gaps_ge_1ms\":%llu,\"gaps_ge_10ms\":%llu,\"max_gap_us\":%.1f,\"lost_pct\":%.4f,\"gaps_per_sec\":%.1f,\"loop_iters_per_us_while_running\":%.3f}\n",
           cpu, total / tsc_hz, tsc_hz / 1e9, (unsigned long long)mingap, (unsigned long long)n[0], (unsigned long long)n[1], (unsigned long long)n[2],
           (unsigned long long)n[3], (unsigned long long)n[4], maxgap / tsc_hz * 1e6, 100.0 * lost / total, n[0] / (total / tsc_hz), iters / ((total - lost) / tsc_hz * 1e6));
    return 0;
}
