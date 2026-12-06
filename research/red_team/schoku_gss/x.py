import json,collections,statistics
R='bench/results/'
CONDS=[('A','tuned'),('T','tuned_permuted'),('2','portable')]
SUF=['','_r2','_r3']
def load(f):
    return {(r['solver'],r['dataset'],r['limit']):r for r in map(json.loads,open(f))}
S={c:[load(R+f'native_quick_{n}_schoku{s}.jsonl') for s in SUF] for c,n in CONDS}
E={c:[load(R+f'native_quick_{n}{s}.jsonl') for s in SUF] for c,n in CONDS}
G=load(R+'native_quick_tuned_gss.jsonl')
DS=sorted(set(k[1] for k in G))
print('A vs 2 floor (schoku builds, apex) : ratio portable/native')
for d in DS:
  for lim in (1,2):
    o=[]
    for s in ['apex','schoku','schoku_md','schoku_lib','tdoku']:
        a=min(S['A'][r][(s,d,lim)]['best_us'] for r in range(3)); p=min(S['2'][r][(s,d,lim)]['best_us'] for r in range(3))
        o.append(f'{s}:{p/a:.2f}')
    print(' ',d[8:],lim,' '.join(o))
print('round spread of apex best_us (max/min over 3 rounds), here vs earlier')
sp=[];spe=[]
for c,_ in CONDS:
  for d in DS:
    for lim in (1,2):
        v=[S[c][r][('apex',d,lim)]['best_us'] for r in range(3)]; sp.append((max(v)/min(v),c,d[8:],lim))
        v=[E[c][r][('apex',d,lim)]['best_us'] for r in range(3)]; spe.append((max(v)/min(v),c,d[8:],lim))
print(' here: median',statistics.median(x[0] for x in sp),'max',max(sp),' >1.10:',sum(x[0]>1.10 for x in sp))
print(' earlier: median',statistics.median(x[0] for x in spe),'max',max(spe),' >1.10:',sum(x[0]>1.10 for x in spe))
# median vs best within row
print('median_us/best_us for apex rows here: ')
m=[(r['median_us']/r['best_us'],c,k[1][8:],k[2]) for c,_ in CONDS for i in range(3) for k,r in S[c][i].items() if k[0]=='apex']
print('  median',statistics.median(x[0] for x in m),'max',max(m))
m=[(r['median_us']/r['best_us']) for c,_ in CONDS for i in range(3) for k,r in E[c][i].items() if k[0]=='apex']
print('  earlier median',statistics.median(m),'max',max(m))
# gss file: apex vs schoku-file floor
print('gss file apex/tdoku vs schoku A floor')
for d in DS:
  for lim in (1,2):
    ga=G[('apex',d,lim)]; gt=G[('tdoku',d,lim)]
    fa=min(S['A'][r][('apex',d,lim)]['best_us'] for r in range(3)); ft=min(S['A'][r][('tdoku',d,lim)]['best_us'] for r in range(3))
    print(f"  {d[8:]:24s} {lim} apex gss-file {ga['best_us']:.3f} (n={ga['n']}, passes={ga['passes']}, med {ga['median_us']:.3f}) / A floor {fa:.3f} = {ga['best_us']/fa:.2f}; tdoku {gt['best_us']:.3f}/{ft:.3f}={gt['best_us']/ft:.2f}; tdoku/apex in gss file {gt['best_us']/ga['best_us']:.3f}")
# order of rows/commits in gss file & tuned_schoku
for f in ['native_quick_tuned_gss.jsonl','native_quick_tuned_schoku.jsonl']:
    prev=None
    for i,l in enumerate(open(R+f)):
        r=json.loads(l); k=(r['env']['commit'][:7],r['env']['dirty'])
        if k!=prev: print(f,i,r['solver'],r['dataset'],r['limit'],k); prev=k
# gss median-based ratio and using median instead of best
gs=['gss']+[f'gss{i}' for i in range(1,9)]
mn=min((G[(s,d,l)]['best_us']/G[('apex',d,l)]['median_us'],s,d,l) for s in gs for d in DS for l in (1,2))
print('gss best / apex median min',mn)
print('gss passes',collections.Counter(G[(s,d,l)]['passes'] for s in gs for d in DS for l in (1,2)))
print('gss timeout_ms',collections.Counter(r['timeout_ms'] for r in G.values()))
print('schoku passes min',min(r['passes'] for c,_ in CONDS for i in range(3) for r in S[c][i].values() if r['status']=='ok'))
# wrong rows details
for k,r in S['A'][0].items():
    if r['status']!='ok': print(k,{x:r[x] for x in r if x not in('env','pass_ns','warmup_ns')})
