import subprocess, sys, time, statistics, os
# usage: time_runs.py <runs> <cpu list> <input> <label>=<cmd...> ...   (wall time of the whole process, output to /dev/null on tmpfs file)
runs=int(sys.argv[1]); cpus=sys.argv[2]; inp=sys.argv[3]
cmds=[a.split('=',1) for a in sys.argv[4:]]
res={l:[] for l,_ in cmds}
out='/dev/shm/codegolf_out.txt'
for r in range(runs):
    for l,c in cmds:   # interleaved
        ci=inp
        if ' < ' in c: c,ci=c.split(' < ')
        with open(ci,'rb') as fi, open(out,'wb') as fo:
            t=time.perf_counter(); subprocess.run(['taskset','-c',cpus]+c.split(), stdin=fi, stdout=fo, check=True); res[l].append(time.perf_counter()-t)
for l,_ in cmds:
    v=sorted(res[l]); print(f'{l}: min {v[0]*1000:.1f} ms, median {statistics.median(v)*1000:.1f} ms, max {v[-1]*1000:.1f} ms, runs {len(v)}')
