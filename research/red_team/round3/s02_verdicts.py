import sys,json,statistics
from lib import *
def cellmap(rows):
    m={}
    for r in rows:
        k=(r['dataset'],r['limit'],r['solver'])
        assert k not in m,k
        m[k]=r
    return m
def analyse(cond,stat='best_us',thr=0.04,rule='perround',verbose=True):
    rs=[cellmap(x) for x in rounds(cond)]
    out={}
    for d in DS:
        for lim in (1,2):
            a=[m.get((d,lim,'apex')) for m in rs]
            assert all(x and x['status']=='ok' for x in a)
            solvers=set(s for m in rs for (dd,ll,s) in m if dd==d and ll==lim and s not in OWN)
            cand={}
            for s in solvers:
                rr=[m.get((d,lim,s)) for m in rs]
                if all(x is not None and x['status']=='ok' for x in rr):
                    cand[s]=rr
            # closest rival: lowest fastest pass over three rounds
            if stat=='pooled_floor':
                key=lambda s:min(x['best_us'] for x in cand[s])
            else:
                key=lambda s:min(x[stat] for x in cand[s])
            best=min(cand,key=key)
            rr=cand[best]
            if stat=='pooled_floor':
                ratio=min(x['best_us'] for x in rr)/min(x['best_us'] for x in a)
                ratios=[ratio]
            else:
                ratios=[x[stat]/y[stat] for x,y in zip(rr,a)]
            if all(q>1+thr for q in ratios): v='ahead'
            elif all(q<1-thr for q in ratios): v='behind'
            else: v='level'
            # also: worst-case rival per round (min over rivals each round)
            out[(d,lim)]=dict(rival=best,ratios=ratios,verdict=v,apex=[x[stat] if stat!='pooled_floor' else x['best_us'] for x in a],riv=[x[stat] if stat!='pooled_floor' else x['best_us'] for x in rr],rs=rr[0]['returns_solution'],
                 apex_min=min(x['best_us'] for x in a),riv_min=min(x['best_us'] for x in rr))
    return out
if __name__=='__main__':
    tot={'ahead':0,'level':0,'behind':0}
    for cond in ('tuned','permuted','portable','full'):
        o=analyse(cond)
        c={'ahead':0,'level':0,'behind':0}
        print('==',cond)
        for (d,lim),x in o.items():
            c[x['verdict']]+=1
            print('%-24s L%d %-14s%s apexmin %.4f rivmin %.4f  ratios %s  -> %.2f to %.2f  %s'%(short(d),lim,x['rival'],' ' if x['rs'] else '*',x['apex_min'],x['riv_min'],' '.join('%.4f'%q for q in x['ratios']),min(x['ratios']),max(x['ratios']),x['verdict']))
        print(cond,c)
        if cond!='full':
            for k in c: tot[k]+=c[k]
    print('TOTAL 3 conditions',tot)
