import json,glob,collections,sys,os
R='bench/results/'
files=sorted(glob.glob(R+'native_quick_*schoku*.jsonl'))+[R+'native_quick_tuned_gss.jsonl']
for f in files:
    rows=[json.loads(l) for l in open(f) if l.strip()]
    c=collections.Counter()
    st=collections.Counter((r['status']) for r in rows)
    solvers=collections.Counter(r['solver'] for r in rows)
    envs=collections.Counter()
    keys=set()
    for r in rows:
        keys|=set(r.keys())
        e=r.get('env',{})
        envs[(e.get('cpu_model_id'),e.get('commit'),e.get('dirty'),e.get('rustflags'),e.get('cpu'))]+=1
    print(f,len(rows),dict(st))
    print('  solvers',dict(solvers))
    for k,v in envs.items(): print('  env',k,v)
    ns=collections.Counter((r['dataset'],r.get('n'),r.get('n_total'),r.get('sample'),r.get('permute')) for r in rows)
    for k,v in sorted(ns.items()): print('  n',k,v)
    lim=collections.Counter((r['limit'],r.get('mode')) for r in rows); print('  lim',dict(lim))
    rs=collections.Counter((r['solver'],r['limit'],r.get('returns_solution'),r['status']) for r in rows)
    for k,v in sorted(rs.items(),key=str): print('  rs',k,v)
print(sorted(keys))
r=rows[0]; print(json.dumps(r['env'],indent=1))
