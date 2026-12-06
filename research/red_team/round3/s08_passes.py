from lib import *
from s02_verdicts import cellmap, analyse
import collections
for cond in ('tuned','permuted','portable','full'):
    files=rounds(cond)
    o=analyse(cond)
    print('==',cond,'row order of solvers per round:',[list(dict.fromkeys(r['solver'] for r in f))[:10] for f in files][0])
    same=all(list(dict.fromkeys(r['solver'] for r in f if r['solver'] in ('apex','sudoku_race','tdoku_pr14','tdoku_pr14_fs','tdoku','hydrosudoku','fastdoku','tdoku_cc_fs','tdoku_port')))==list(dict.fromkeys(r['solver'] for r in files[1])) for f in files)
    print('   same solver order in all three rounds:',same,' dataset order r2:',list(dict.fromkeys(short(r['dataset'])[:6] for r in files[1])))
    rs=[cellmap(x) for x in files]
    tot=[];
    for (d,lim),x in o.items():
        ap=[m[(d,lim,'apex')]['passes'] for m in rs]; rp=[m[(d,lim,x['rival'])]['passes'] for m in rs]
        aw=[sum(m[(d,lim,'apex')]['pass_ns'])/1e9 for m in rs]; rw=[sum(m[(d,lim,x['rival'])]['pass_ns'])/1e9 for m in rs]
        tot.append((short(d),lim,ap,rp,['%.1f'%z for z in aw],['%.1f'%z for z in rw]))
    for t in tot[:6]+tot[6:8]: print('   ',t)
    # thin margins
    thin=[(short(d),lim,x['rival'],['%.3f'%q for q in x['ratios']]) for (d,lim),x in o.items() if x['verdict']=='ahead' and min(x['ratios'])<1.06]
    print('   ahead cells with a round below 1.06:',len(thin),thin)
    lv=[(short(d),lim,x['rival'],'apex floor %.4f rival floor %.4f floor ratio %.4f'%(x['apex_min'],x['riv_min'],x['riv_min']/x['apex_min'])) for (d,lim),x in o.items() if x['riv_min']<x['apex_min']]
    print('   cells where the rival has the lower pooled floor:',lv)
