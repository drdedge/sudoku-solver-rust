from lib import *
from s02_verdicts import cellmap
def rng(solvers,lim,conds,mode='perround'):
    out=[]
    for cond in conds:
        rs=[cellmap(x) for x in rounds(cond)]
        for d in DS:
            a=[m[(d,lim,'apex')] for m in rs]
            for s in solvers:
                v=[m[(d,lim,s)] for m in rs]
                if mode=='perround': ratios=[x['best_us']/y['best_us'] for x,y in zip(v,a)]
                else: ratios=[min(x['best_us'] for x in v)/min(y['best_us'] for y in a)]
                out.append((min(ratios),max(ratios),cond,short(d),s,all(q>1.04 for q in ratios),v[0]['returns_solution']))
    return out
Q=('tuned','permuted','portable'); A=Q+('full',)
for label,solvers in (('tdoku',['tdoku']),('tdoku_cc_fs',['tdoku_cc_fs']),('both tdoku builds',['tdoku','tdoku_cc_fs']),('pr14 builds',['tdoku_pr14','tdoku_pr14_fs'])):
    for lim in (1,2):
        for conds,cn in ((Q,'54-cell conds'),(A,'incl full'),(('tuned',),'tuned only')):
            for mode in ('perround','floor'):
                o=rng(solvers,lim,conds,mode)
                lo=min(o); hi=max(o,key=lambda x:x[1])
                print('%-18s L%d %-13s %-8s min %.4f (%s %s %s) max %.4f (%s %s %s) all ahead: %s retsol:%s'%(label,lim,cn,mode,lo[0],lo[2],lo[3],lo[4],hi[1],hi[2],hi[3],hi[4],all(x[5] for x in o),set(x[6] for x in o)))
# caveat 6: limit 2, against rivals that return the solution
print()
for conds,cn in ((Q,'54-cell conds'),(A,'incl full'),(('tuned',),'tuned only')):
    allr=[]
    for cond in conds:
        rs=[cellmap(x) for x in rounds(cond)]
        for d in DS:
            a=[m[(d,2,'apex')] for m in rs]
            cand={}
            for (dd,ll,s) in rs[0]:
                if dd==d and ll==2 and s not in OWN:
                    v=[m.get((d,2,s)) for m in rs]
                    if all(x and x['status']=='ok' and x['returns_solution'] for x in v): cand[s]=v
            s=min(cand,key=lambda s:min(x['best_us'] for x in cand[s]))
            ratios=[x['best_us']/y['best_us'] for x,y in zip(cand[s],a)]
            verdict='ahead' if all(q>1.04 for q in ratios) else 'behind' if all(q<0.96 for q in ratios) else 'level'
            allr.append((cond,short(d),s,min(ratios),max(ratios),verdict))
            print('  %-9s %-22s %-14s %.4f..%.4f %s   (solution-returning candidates: %s)'%(cond,short(d),s,min(ratios),max(ratios),verdict,sorted(cand)))
    non=[x for x in allr if x[1]!='magictour_top1465']; mg=[x for x in allr if x[1]=='magictour_top1465']
    print(cn,'non-magictour: %.4f..%.4f all ahead %s ; magictour %.4f..%.4f verdicts %s'%(min(x[3] for x in non),max(x[4] for x in non),all(x[5]=='ahead' for x in non),min(x[3] for x in mg),max(x[4] for x in mg),[x[5] for x in mg]))
