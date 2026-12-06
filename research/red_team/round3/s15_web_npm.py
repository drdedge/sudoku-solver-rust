from weblib import *
BIGN={'puzzles0_kaggle':2000,'puzzles2_17_clue':2000,'puzzles3_magictour_top1465':1465,'puzzles5_forum_hardest_1905_11+':2000,'puzzles6_forum_hardest_1106':375}
allr={}
ej_all=[];npm_all=[];npm_lf=[]
pk=set()
for b in ('chromium','firefox'):
    res=loadweb(b)['results']; allr[b]=res
    comp=sorted(set(r['solver'] for r in res if r['group']=='competitor')); pk|=set(comp)
    print('####',b,'competitor ids:',len(comp))
    st=collections.defaultdict(collections.Counter)
    for r in res:
        if r['group']=='competitor': st[r['solver']][r['status']]+=1
    print('   wrong:',[k for k,v in st.items() if v.get('wrong')], ' never ok:',[k for k,v in st.items() if not v.get('ok')])
    for d in WDS:
        for mode in ('limit1','limit2'):
            ours=[r for r in res if r['solver']=='rust-wasm-apex-simd' and r['dataset']==d and r['mode']==mode and r['boundary']=='api' and r['n']==BIGN[d] and r.get('round') is not None]
            assert len(ours)==6
            om=[r['medianUsPerPuzzle'] for r in ours]
            ej=[r for r in res if r['solver']=='engine-js' and r['dataset']==d and r['mode']==mode and r['n']==BIGN[d] and r['status']=='ok']
            ej6=[r for r in ej if str(r['date']).startswith('2026-12-06')]; ej5=[r for r in ej if str(r['date']).startswith('2026-12-05')]
            assert len(ej6)==1
            e=ej6[0]
            rr=[e['medianUsPerPuzzle']/x for x in om]
            ej_all+= [(q,d,mode,b) for q in rr]
            comps=[r for r in res if r['group']=='competitor' and r['dataset']==d and r['mode']==mode and r['n']==BIGN[d] and r['status']=='ok']
            # fastest correct: by median, any boundary (api or native)
            cm=min(comps,key=lambda r:r['medianUsPerPuzzle']) if comps else None
            cma=min([c for c in comps if c['boundary']=='api'],key=lambda r:r['medianUsPerPuzzle'],default=None)
            line='  %-12s %s ours med %.2f..%.2f | engine.js(12-06) med %.2f best %.2f -> %.2f..%.2f ; (12-05 row: %s)'%(d.split('_',1)[1][:12],mode,min(om),max(om),e['medianUsPerPuzzle'],e['bestUsPerPuzzle'],min(rr),max(rr),['%.2f'%x['medianUsPerPuzzle'] for x in ej5])
            if cm:
                cr=[cm['medianUsPerPuzzle']/x for x in om]
                npm_all+=[(q,d,mode,b,cm['solver'],cm['boundary']) for q in cr]
                cb=min(comps,key=lambda r:r['bestUsPerPuzzle'])
                npm_lf.append((cb['bestUsPerPuzzle']/max(om),d,mode,b,cb['solver'],cb['boundary']))
                line+=' | npm fastest %s(%s,%s) med %.2f best %.2f -> %.2f..%.2f ; api-only fastest %s ; n ok comps %d; least fav %.2f (%s)'%(cm['solver'],cm['boundary'],str(cm['date'])[5:10],cm['medianUsPerPuzzle'],cm['bestUsPerPuzzle'],min(cr),max(cr),(cma['solver'],round(cma['medianUsPerPuzzle']/max(om),2)) if cma else None,len(comps),cb['bestUsPerPuzzle']/max(om),cb['solver'])
            else: line+=' | NO ok competitor at this n'
            print(line)
print('all competitor ids across browsers:',len(pk),sorted(pk))
print('engine.js overall %.2f..%.2f'%(min(ej_all)[0],max(ej_all)[0]),min(ej_all),max(ej_all))
print('npm overall %.2f..%.2f'%(min(npm_all)[0],max(npm_all)[0]),min(npm_all),max(npm_all))
print('npm least favourable',min(npm_lf))
for d in WDS:
    e=[x[0] for x in ej_all if x[1]==d]; n=[x for x in npm_all if x[1]==d]
    print('  %-26s engine.js %.1f to %.1f (%d) | npm %.1f to %.1f (%d) pkgs %s'%(d,min(e),max(e),len(e),min(x[0] for x in n),max(x[0] for x in n),len(n),sorted(set((x[4],x[5]) for x in n))))
    for mode in ('limit1','limit2'):
        e=[x[0] for x in ej_all if x[1]==d and x[2]==mode]; n=[x for x in npm_all if x[1]==d and x[2]==mode]
        print('       %s engine.js %.2f to %.2f | npm %s'%(mode,min(e),max(e),('%.2f to %.2f %s'%(min(x[0] for x in n),max(x[0] for x in n),sorted(set((x[3],x[4]) for x in n)))) if n else 'none'))
