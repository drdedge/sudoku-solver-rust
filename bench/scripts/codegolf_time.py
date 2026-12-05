#!/usr/bin/env python3
"""Wall time of whole processes, interleaved, for the Code Golf protocol (bench/CODEGOLF.md).

usage: codegolf_time.py <runs> <cpu list> <input> <label>=<command> [<label>=<command> ...]

  <cpu list>  logical CPUs the timed processes may use, e.g. "3" or "0-3,8"; the timer
              restricts itself to them and the children inherit that (Linux and Windows).
  <input>     file given to each command on stdin; a command may name its own input with
              "<command> < <file>". In a command, {in} and {out} are replaced by the input
              and output file names, for programs that take file names instead of stdin
              and stdout.
Output goes to a scratch file (RAM-backed on Linux). The programs are run in turn, <runs>
times each, and the min / median / max of the wall time are printed per label.
"""
import os, shlex, statistics, subprocess, sys, tempfile, time


def cpu_set(text):
    cpus = set()
    for part in text.split(','):
        lo, _, hi = part.partition('-')
        cpus.update(range(int(lo), int(hi or lo) + 1))
    return cpus


def pin(cpus):
    if hasattr(os, 'sched_setaffinity'):
        os.sched_setaffinity(0, cpus)
    elif os.name == 'nt':
        import ctypes
        k = ctypes.WinDLL('kernel32', use_last_error=True)
        k.GetCurrentProcess.restype = ctypes.c_void_p
        k.SetProcessAffinityMask.argtypes = [ctypes.c_void_p, ctypes.c_size_t]
        if not k.SetProcessAffinityMask(k.GetCurrentProcess(), sum(1 << c for c in cpus)):
            raise ctypes.WinError(ctypes.get_last_error())
    else:
        sys.exit('no way to set CPU affinity on this system')


def main():
    if len(sys.argv) < 5:
        sys.exit(__doc__)
    runs, cpus, inp = int(sys.argv[1]), cpu_set(sys.argv[2]), sys.argv[3]
    cmds = [a.split('=', 1) for a in sys.argv[4:]]
    pin(cpus)
    scratch = '/dev/shm' if os.path.isdir('/dev/shm') else tempfile.gettempdir()
    out = os.path.join(scratch, 'codegolf_out.txt')
    res = {label: [] for label, _ in cmds}
    for _ in range(runs):
        for label, cmd in cmds:  # interleaved
            cmd_in = inp
            if ' < ' in cmd:
                cmd, cmd_in = cmd.split(' < ')
            argv = [a.replace('{in}', cmd_in).replace('{out}', out) for a in shlex.split(cmd, posix=os.name != 'nt')]
            # a program that writes {out} itself gets another file as stdout (two writers
            # on one file are refused on some systems)
            sink = out + '.stdout' if '{out}' in cmd else out
            with open(cmd_in, 'rb') as fi, open(sink, 'wb') as fo:
                t = time.perf_counter()
                subprocess.run(argv, stdin=fi, stdout=fo, check=True)
                res[label].append(time.perf_counter() - t)
    for label, _ in cmds:
        v = sorted(res[label])
        print(f'{label}: min {v[0]*1000:.1f} ms, median {statistics.median(v)*1000:.1f} ms, max {v[-1]*1000:.1f} ms, runs {len(v)}')


if __name__ == '__main__':
    main()
