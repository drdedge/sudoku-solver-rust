#!/bin/bash
# Which guest-visible interrupts hit CPU 3 while a pinned spin loop runs there for 2 s?
# Compare with the number of gaps the loop itself sees (jitter.c). Call under the bench lock.
J=/home/user/sudoku-solver-rust/target/research-lang_os/jitter
snap() { awk 'NR>1 { name=$1; v=$5; if (v+0>0) print name, v }' /proc/interrupts; awk '/^cpu3 /{print "stat_steal_ticks", $9; print "stat_irq_ticks", $7; print "stat_softirq_ticks", $8}' /proc/stat; awk '/^ctxt/{print "ctxt_all_cpus", $2}' /proc/stat; }
for r in 1 2; do
  snap > /tmp/claude-0/s/643369357025/scratchpad/irq_a.txt
  $J 2 3
  snap > /tmp/claude-0/s/643369357025/scratchpad/irq_b.txt
  join /tmp/claude-0/s/643369357025/scratchpad/irq_a.txt /tmp/claude-0/s/643369357025/scratchpad/irq_b.txt | awk '$3-$2 != 0 {printf "  delta %s %d\n", $1, $3-$2}'
done
cat /proc/sys/kernel/sched_rt_runtime_us /proc/sys/kernel/sched_rt_period_us | tr '\n' ' '; echo "(sched_rt_runtime_us sched_rt_period_us)"
