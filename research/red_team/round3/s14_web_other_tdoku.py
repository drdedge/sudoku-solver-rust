from weblib import *
BIGN={'puzzles0_kaggle':2000,'puzzles2_17_clue':2000,'puzzles3_magictour_top1465':1465,'puzzles5_forum_hardest_1905_11+':2000,'puzzles6_forum_hardest_1106':375}
for b in ('chromium','firefox'):
    res=loadweb(b)['results']
    print('####',b)
    for boundary in ('api',):
      for d in WDS:
        for mode in ('limit1','limit2'):
            rows=[r for r in res if r['dataset']==d and r['mode']==mode and r['boundary']==boundary and r['n']==BIGN[d] and r['status']=='ok' and (r['group'] in ('tdoku','rival') or r['solver'].startswith('rust-wasm'))]
            agg=collections.defaultdict(list)
            for r in rows: agg[r['solver']].append(r)
            s=[]
            for k,v in sorted(agg.items()):
                s.append('%s n=%d minmed %.2f best %.2f [%s]'%(k.replace('rust-wasm-','').replace('rival-',''),len(v),min(x['medianUsPerPuzzle'] for x in v),min(x['bestUsPerPuzzle'] for x in v),','.join(sorted(set(str(x['date'])[5:10] for x in v)))))
            print(' ',d.split('_',1)[1][:12],mode,'|',' | '.join(s))
