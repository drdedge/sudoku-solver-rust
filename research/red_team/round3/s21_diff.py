import json,collections
import os
R=os.path.join(os.path.dirname(os.path.abspath(__file__)),'..','..','..','bench','results','')
def env(r):
    e=r['env']; return json.loads(e) if isinstance(e,str) else e
for f in ('differential.jsonl','differential_apex.jsonl'):
    rows=[json.loads(l) for l in open(R+f) if l.strip()]
    print('==',f,len(rows),'status',dict(collections.Counter(r['status'] for r in rows)))
    g=collections.defaultdict(lambda:[0,0,set(),set(),set()])
    for r in rows:
        e=env(r)
        k=(r['solver'],r.get('flavour') or e.get('build_tag'),e.get('rustflags'))
        g[k][0]+=1; g[k][1]+=r['n']*(r['passes']+0); g[k][2].add((e['commit'][:7],e.get('dirty'))); g[k][3].add(r['permute']); g[k][4].add(r['dataset'])
    for k,v in sorted(g.items(),key=str): print('  ',k,'runs',v[0],'solves(n*passes)',v[1],'commits',v[2],'permute',v[3],'datasets',len(v[4]))
    # by (solver, flavour, permute)
    g2=collections.defaultdict(lambda:[0,0])
    for r in rows:
        e=env(r); k=(r['solver'],r.get('flavour') or e.get('build_tag'),r['permute']!=0)
        g2[k][0]+=1; g2[k][1]+=r['n']
    for k,v in sorted(g2.items(),key=str): print('     ',k,'runs',v[0],'sum n',v[1])
    ds=collections.Counter((r['dataset'],r['n'],r['limit']) for r in rows if r['solver']=='apex' and (r.get('flavour') or env(r).get('build_tag'))=='tuned' and r['permute']==0)
    print('   apex tuned unpermuted cells:',len(ds), 'sum n',sum(k[1]*v for k,v in ds.items()))
    for k,v in sorted(ds.items()): print('        ',k,v)
rows=[json.loads(l) for l in open(R+'differential_wasm.jsonl') if l.strip()]
print('== wasm',len(rows),dict(collections.Counter(r['status'] for r in rows)))
g=collections.defaultdict(lambda:[0,0,set()])
for r in rows:
    k=(r['solver'],r['build'],r['wasm_sha256'][:8]); g[k][0]+=1; g[k][1]+=r['n']; g[k][2].add(r['dataset'])
for k,v in g.items(): print('  ',k,'runs',v[0],'sum n',v[1],'datasets',sorted(v[2]))
