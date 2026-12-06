from weblib import *
for b in ('chromium','firefox'):
    j=loadweb(b); res=j['results']
    print('####',b)
    # rows with a round
    c=collections.Counter()
    for r in res:
        if r.get('round') is not None:
            c[(r['solver'],r['boundary'],r['status'])]+=1
    for k,v in sorted(c.items()): print('  round-rows',k,v)
    # same round => same run?
    m=collections.defaultdict(set)
    for r in res:
        if r.get('round') is not None and r['boundary']=='api':
            m[(r['dataset'],r['mode'],r['n'],r['round'])].add((r['run'],str(r['date'])[:16]))
    multi={k:v for k,v in m.items() if len(v)>1}
    print('  (dataset,mode,n,round) groups:',len(m),'groups spanning >1 run:',len(multi))
    for k,v in list(multi.items())[:8]: print('     ',k,sorted(v))
    ns=collections.defaultdict(set)
    for r in res:
        if r.get('round') is not None: ns[r['dataset']].add(r['n'])
    print('  n per dataset in rounds',dict(ns))
    # apex rows without round
    for r in res:
        if r['solver']=='rust-wasm-apex-simd' and r.get('round') is None:
            print('  apex no-round row',r['dataset'],r['mode'],r['boundary'],r['n'],r['status'],r['run'],r['date'],sha(r)[:8])
    # non-ok among round rows / apex rows
    for r in res:
        if (r['solver'].startswith('rust-wasm') or r['group'] in('rival','tdoku')) and r['status']!='ok':
            print('  NONOK',r['solver'],r['dataset'],r['mode'],r['boundary'],r['n'],r.get('round'),r['status'],str(r.get('failure'))[:100])
    # example
    ex=[r for r in res if r.get('round')==0 and r['dataset']=='puzzles0_kaggle' and r['mode']=='limit1' and r['boundary']=='api' and r['n']==2000]
    for r in ex: print('   ex',r['solver'],r['group'],r['run'],r['date'],r['round'],r['medianUsPerPuzzle'],r['bestUsPerPuzzle'],sha(r)[:8],r.get('solutionReturned'))
