from weblib import *
import sys
BIGN={'puzzles0_kaggle':2000,'puzzles2_17_clue':2000,'puzzles3_magictour_top1465':1465,'puzzles5_forum_hardest_1905_11+':2000,'puzzles6_forum_hardest_1106':375}
COLS=[('tdoku count-only',['tdoku-sse41','tdoku-ssse3']),('tdoku firstsol',['tdoku-sse41-firstsol']),('hydro+fastdoku',['rival-hydrosudoku-wasm','rival-fastdoku-wasm']),('own port simd',['rust-wasm-tdoku-port-simd'])]
def ratios(boundary='api',stat='medianUsPerPuzzle'):
    out={}  # (dataset,mode,solver) -> list of (browser,round,ratio,run)
    info={}
    for b in ('chromium','firefox'):
        res=loadweb(b)['results']
        ours={}
        for r in res:
            if r['solver']=='rust-wasm-apex-simd' and r['boundary']==boundary and r['n']==BIGN[r['dataset']] and r['status']=='ok' and r.get('round') is not None:
                assert sha(r).startswith('aebc3d62')
                k=(r['dataset'],r['mode'],r['run'])
                assert k not in ours
                ours[k]=r
        for r in res:
            if r['boundary']==boundary and r['n']==BIGN[r['dataset']] and r['status']=='ok' and r['solver']!='rust-wasm-apex-simd':
                k=(r['dataset'],r['mode'],r['run'])
                if k in ours:
                    o=ours[k]
                    out.setdefault((r['dataset'],r['mode'],r['solver']),[]).append((b,o['round'],r[stat]/o[stat],r['run'],r.get('solutionReturned'),r['group']))
        info[b]=ours
    return out,info
def fmt(v): return '%.2f to %.2f (%d)'%(min(v),max(v),len(v)) if v else ''
if __name__=='__main__':
    for boundary in ('api','batch'):
        out,info=ratios(boundary)
        print('=====',boundary,' apex rounds per browser:',{b:collections.Counter((k[0].split('_',1)[1][:10],k[1]) for k in info[b]) .most_common(2) for b in info})
        solvers=sorted(set(k[2] for k in out)); print(' solvers paired in same run:',solvers)
        cnt={'ahead':0,'level':0,'behind':0}; cnt_rival={'ahead':0,'level':0,'behind':0}
        for d in WDS:
            for mode in ('limit1','limit2'):
                cells=[]
                for name,ss in COLS:
                    v=[x[2] for s in ss for x in out.get((d,mode,s),[])]
                    sr=set(x[4] for s in ss for x in out.get((d,mode,s),[]))
                    if name=='tdoku firstsol' and mode=='limit1': 
                        cells.append('[L1 firstsol: %s]'%fmt(v)); continue
                    verdict=''
                    if v:
                        verdict='ahead' if all(q>1.04 for q in v) else 'behind' if all(q<1/1.04 for q in v) else 'level'
                        if name!='own port simd': cnt[verdict]+=1
                    cells.append('%s %s %s retsol=%s'%(name,fmt(v),verdict,sorted(sr)))
                nr={b:len(set(x[1] for x in out.get((d,mode,'tdoku-sse41'),[]) if x[0]==b)) for b in ('chromium','firefox')}
                print('%-24s %s | %s | rounds %s'%(d.split('_',1)[1],mode,' | '.join(cells),nr))
        print(' counts over rival comparisons (excl. own port):',cnt)
        # per individual rival solver verdict
        c2={'ahead':0,'level':0,'behind':0}
        for (d,mode,s),v in sorted(out.items()):
            if s.startswith('tdoku') or s.startswith('rival'):
                if s=='tdoku-sse41-firstsol' and mode=='limit1': continue
                q=[x[2] for x in v]
                verdict='ahead' if all(z>1.04 for z in q) else 'behind' if all(z<1/1.04 for z in q) else 'level'
                c2[verdict]+=1
                if verdict!='ahead': print('    not ahead:',d,mode,s,fmt(q))
        print(' per-solver counts:',c2)
