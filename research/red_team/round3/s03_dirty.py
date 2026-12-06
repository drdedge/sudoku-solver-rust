from lib import *
import glob,os,collections
for f in sorted(glob.glob(R+'/native_*.jsonl')):
    rows=load(os.path.basename(f))
    d=[r for r in rows if r['env'].get('dirty')]
    if d:
        print(os.path.basename(f),len(d),'dirty rows')
        for r in d: print('   ',r['solver'],r['dataset'],r['limit'],r['env']['commit'][:7])
    # env variety
    keys=['cpu','cpu_model_id','kernel','rustc','rustflags','profile','build_tag','ffi_flavour','ffi_build','target_features']
    for k in keys:
        vals=collections.Counter(str(r['env'].get(k)) for r in rows)
        if len(vals)>1: print('  VARIES',os.path.basename(f),k,dict(vals))
    # per dataset commit for tuned r1 & full r1
    if os.path.basename(f) in('native_quick_tuned.jsonl','native_full_tuned.jsonl'):
        c=collections.defaultdict(collections.Counter)
        for r in rows: c[r['dataset']][r['env']['commit'][:7]]+=1
        for k,v in c.items(): print('   ',k,dict(v))
    n=collections.defaultdict(set)
    for r in rows: n[r['dataset']].add((r['n'],r['n_total'],r['sample']))
    print('  n:',{short(k):sorted(v) for k,v in n.items()})
