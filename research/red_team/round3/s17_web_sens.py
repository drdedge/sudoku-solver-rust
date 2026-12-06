from weblib import *
from s13_web_table import ratios, COLS, BIGN
def count(out,thr,per_solver=False):
    c={'ahead':0,'level':0,'behind':0}; notahead=[]
    for d in WDS:
        for mode in ('limit1','limit2'):
            groups=[(n,ss) for n,ss in COLS if n!='own port simd']
            if per_solver: groups=[(s,[s]) for n,ss in groups for s in ss]
            for name,ss in groups:
                if 'firstsol' in name and mode=='limit1': continue
                v=[x[2] for s in ss for x in out.get((d,mode,s),[])]
                if not v: continue
                verdict='ahead' if all(q>1+thr for q in v) else 'behind' if all(q<1/(1+thr) for q in v) else 'level'
                c[verdict]+=1
                if verdict!='ahead': notahead.append((d.split('_',1)[1][:10],mode,name,'%.2f..%.2f'%(min(v),max(v)),verdict))
    return c,notahead
for boundary in ('api','batch'):
    for stat in ('medianUsPerPuzzle','bestUsPerPuzzle'):
        out,_=ratios(boundary,stat)
        for thr in (0.03,0.04,0.05):
            c,na=count(out,thr)
            print(boundary,stat[:6],'thr %.0f%%'%(thr*100),'25 comparisons:',c, [x for x in na])
        c,na=count(out,0.04,True); print(boundary,stat[:6],'per solver build (45):',c)
# browser separately
for b in ('chromium','firefox'):
    out,_=ratios('api'); out={k:[x for x in v if x[0]==b] for k,v in out.items()}
    print(b,'api median 4%:',count(out,0.04)[0])
# engine.js least favourable
ej=[]
for b in ('chromium','firefox'):
    res=loadweb(b)['results']
    for d in WDS:
        for mode in ('limit1','limit2'):
            om=[r['medianUsPerPuzzle'] for r in res if r['solver']=='rust-wasm-apex-simd' and r['dataset']==d and r['mode']==mode and r['boundary']=='api' and r['n']==BIGN[d] and r.get('round') is not None]
            ob=[r['bestUsPerPuzzle'] for r in res if r['solver']=='rust-wasm-apex-simd' and r['dataset']==d and r['mode']==mode and r['boundary']=='api' and r['n']==BIGN[d] and r.get('round') is not None]
            e=[r for r in res if r['solver']=='engine-js' and r['dataset']==d and r['mode']==mode and r['n']==BIGN[d] and r['status']=='ok'][0]
            ej.append((e['bestUsPerPuzzle']/max(om),e['medianUsPerPuzzle']/min(om),e['bestUsPerPuzzle']/min(ob),b,d,mode))
print('engine.js least favourable (their best / our slowest round median): %.2f'%min(ej)[0],min(ej)[3:], ' | their median / our lowest round median max: %.2f'%max(x[1] for x in ej),' | best/best range %.2f..%.2f'%(min(x[2] for x in ej),max(x[2] for x in ej)))
