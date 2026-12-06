from lib import *
from s02_verdicts import cellmap
import statistics, itertools
def cells(cond):
    rs=[cellmap(x) for x in rounds(cond)]
    for d in DS:
        for lim in (1,2):
            a=[m[(d,lim,'apex')] for m in rs]
            solvers=set(s for m in rs for (dd,ll,s) in m if dd==d and ll==lim and s not in OWN)
            cand={s:[m.get((d,lim,s)) for m in rs] for s in solvers}
            cand={s:v for s,v in cand.items() if all(x is not None and x['status']=='ok' for x in v)}
            yield d,lim,a,cand
def verdict(ratios,thr):
    if all(q>1+thr for q in ratios): return 'ahead'
    if all(q<1/(1+thr) for q in ratios): return 'behind'
    return 'level'
def run(variant,thr=0.04,only_solution=False):
    res={}
    for cond in ('tuned','permuted','portable','full'):
        c={'ahead':0,'level':0,'behind':0}; detail=[]
        for d,lim,a,cand in cells(cond):
            if only_solution:
                cand={s:v for s,v in cand.items() if all(x['returns_solution'] for x in v)}
            if variant=='rule':          # documented rule
                s=min(cand,key=lambda s:min(x['best_us'] for x in cand[s]))
                ratios=[x['best_us']/y['best_us'] for x,y in zip(cand[s],a)]
            elif variant=='median':      # rival chosen by lowest round-median; per-round medians
                s=min(cand,key=lambda s:min(x['median_us'] for x in cand[s]))
                ratios=[x['median_us']/y['median_us'] for x,y in zip(cand[s],a)]
            elif variant=='median_samerival':  # rival by floor (documented), per-round medians
                s=min(cand,key=lambda s:min(x['best_us'] for x in cand[s]))
                ratios=[x['median_us']/y['median_us'] for x,y in zip(cand[s],a)]
            elif variant=='pooled_floor':
                s=min(cand,key=lambda s:min(x['best_us'] for x in cand[s]))
                ratios=[min(x['best_us'] for x in cand[s])/min(y['best_us'] for y in a)]
            elif variant=='pooled_median':  # median of all passes of all rounds
                def pm(v): return statistics.median([p for x in v for p in x['pass_ns']])/v[0]['n']/1000
                s=min(cand,key=lambda s:pm(cand[s]))
                ratios=[pm(cand[s])/pm(a)]
            elif variant=='envelope':    # each round: fastest rival of that round (any solver), fastest pass
                s='(per-round min)'
                ratios=[min(cand[t][i]['best_us'] for t in cand)/a[i]['best_us'] for i in range(3)]
            elif variant=='envelope_median':
                s='(per-round min)'
                ratios=[min(cand[t][i]['median_us'] for t in cand)/a[i]['median_us'] for i in range(3)]
            elif variant=='cross':       # least favourable pairing: rival best of any round vs apex best of any round (9 pairings)
                s=min(cand,key=lambda s:min(x['best_us'] for x in cand[s]))
                ratios=[x['best_us']/y['best_us'] for x in cand[s] for y in a]
            v=verdict(ratios,thr); c[v]+=1
            detail.append((short(d),lim,s,v,min(ratios),max(ratios)))
        res[cond]=(c,detail)
    return res
base=run('rule')
def tot(res): 
    t={'ahead':0,'level':0,'behind':0}
    for cond in ('tuned','permuted','portable'):
        for k in t: t[k]+=res[cond][0][k]
    return t
for name,kw in [('documented rule 4%',dict(variant='rule')),('rule 3%',dict(variant='rule',thr=0.03)),('rule 5%',dict(variant='rule',thr=0.05)),
                ('per-round median, rival by median 4%',dict(variant='median')),('per-round median, rival by floor 4%',dict(variant='median_samerival')),
                ('pooled floor 4%',dict(variant='pooled_floor')),('pooled floor 3%',dict(variant='pooled_floor',thr=0.03)),('pooled floor 5%',dict(variant='pooled_floor',thr=0.05)),
                ('pooled median of all passes 4%',dict(variant='pooled_median')),
                ('envelope (per-round fastest rival) 4%',dict(variant='envelope')),('envelope median 4%',dict(variant='envelope_median')),
                ('cross pairing 9 ratios 4%',dict(variant='cross')),
                ('rule 4%, only rivals returning solution',dict(variant='rule',only_solution=True)),
                ('median 3%',dict(variant='median',thr=0.03)),('median 5%',dict(variant='median',thr=0.05)),]:
    r=run(**kw)
    t=tot(r)
    print('%-45s 54 cells: %d/%d/%d | tuned %s permuted %s portable %s | full %s'%(name,t['ahead'],t['level'],t['behind'],*['%d/%d/%d'%tuple(r[c][0].values()) for c in ('tuned','permuted','portable','full')]))
    for cond in ('tuned','permuted','portable','full'):
        for b,x in zip(base[cond][1],r[cond][1]):
            if b[3]!=x[3]: print('      changed %-8s %-22s L%d: %s -> %s  (%s %.3f..%.3f; rule %s %.3f..%.3f)'%(cond,x[0],x[1],b[3],x[3],x[2],x[4],x[5],b[2],b[4],b[5]))
