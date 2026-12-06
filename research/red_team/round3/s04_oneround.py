from lib import *
from s02_verdicts import cellmap
import collections
for cond,extra in (('tuned',['native_quick_tuned_rest.jsonl']),('portable',[])):
    rs=[cellmap(x) for x in rounds(cond)]
    three=set(s for (d,l,s) in rs[1])
    one=[r for r in rounds(cond)[0] if r['solver'] not in three and r['solver'] not in OWN]
    for e in extra: one+=load(e)
    print('==',cond,'one-round solvers:',sorted(set(r['solver'] for r in one)))
    worst=[]
    for r in one:
        if r['status']!='ok': continue
        a=[m[(r['dataset'],r['limit'],'apex')] for m in rs]
        amax=max(x['best_us'] for x in a); amin=min(x['best_us'] for x in a); amed=max(x['median_us'] for x in a)
        ratio_min=r['best_us']/amax   # least favourable to apex by fastest pass
        ratio_med=r['best_us']/amed   # rival fastest pass vs apex slowest round median
        worst.append((ratio_med,ratio_min,r['best_us']/amin,r['solver'],short(r['dataset']),r['limit'],r['best_us'],r['median_us'],amin,amax,r['n'],a[0]['n'],r['returns_solution']))
    worst.sort()
    print(' closest 12 (rival best / apex slowest-round median; rival best / apex slowest-round best; rival best / apex floor):')
    for w in worst[:12]: print('   %.3f %.3f %.3f %-14s %-22s L%d rival best %.4f med %.4f apex %.4f..%.4f  n rival %d apex %d retsol %s'%w)
    # per cell fastest one-round solver
    best={}
    for w in worst:
        k=(w[4],w[5])
        if k not in best or w[1]<best[k][1]: best[k]=w
    print(' per cell, fastest one-round rival vs apex (rival best / apex slowest best):')
    for k,w in sorted(best.items()): print('   %-22s L%d %-14s %.3f'%(k[0],k[1],w[3],w[1]))
    print(' any <1.04 on least favourable best-vs-best:',[w[3:6] for w in worst if w[1]<1.04])
