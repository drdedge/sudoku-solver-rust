import collections,glob,os,json
from lib import *
for f in sorted(glob.glob(R+'/native_*.jsonl')):
    rows=load(os.path.basename(f))
    print(os.path.basename(f),len(rows))
    by=collections.defaultdict(collections.Counter)
    for r in rows:
        e=r['env']
        by[r['solver']][(r['status'],e['commit'][:7],e.get('rustflags'),e.get('ffi_flavour'),e.get('ffi_build'),e.get('dirty'),r['cpu'],r['permute'])]+=1
    for s,c in by.items():
        print('   %-28s'%s,' | '.join('%s x%d'%(k,v) for k,v in c.items()))
    for r in rows:
        if r['status']!='ok': print('   NONOK',r['solver'],r['dataset'],r['limit'],r['status'],(r.get('detail') or '')[:90])
