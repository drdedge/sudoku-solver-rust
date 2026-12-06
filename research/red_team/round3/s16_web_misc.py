from weblib import *
import json
for b in ('chromium','firefox'):
    res=loadweb(b)['results']
    print('####',b)
    for r in res:
        if r['solver']=='engine-js' and str(r['date']).startswith('2026-12-05'):
            print('  ej 12-05',r['dataset'],r['mode'],r['n'],r['boundary'],r['status'],r.get('medianUsPerPuzzle'),r.get('round'),r['run'])
    # every ok competitor row vs apex at same n, same mode (api)
    ours=collections.defaultdict(list)
    for r in res:
        if r['solver']=='rust-wasm-apex-simd' and r['boundary']=='api' and r['status']=='ok':
            ours[(r['dataset'],r['mode'],r['n'])].append(r['medianUsPerPuzzle'])
    worst=[]
    for r in res:
        if r['group']=='competitor' and r['status']=='ok':
            k=(r['dataset'],r['mode'],r['n'])
            if k in ours:
                worst.append((r['bestUsPerPuzzle']/max(ours[k]),r['medianUsPerPuzzle']/max(ours[k]),r['solver'],r['boundary'])+k)
            else: print('   no apex at',k,r['solver'])
    worst.sort()
    for w in worst[:6]: print('   closest npm rows (best/our slowest median, median/our slowest median):',w)
    # statuses of competitors at largest n
    st=collections.Counter((r['solver'],r['status']) for r in res if r['group']=='competitor')
    names=sorted(set(k[0] for k in st))
    print('  ',len(names),'competitor ids;',[ (n,{s:c for (nn,s),c in st.items() if nn==n}) for n in names if any(s!='ok' for (nn,s) in st if nn==n)])
# before_h2h engine-js
for b in ('chromium','firefox'):
    j=json.load(open(RAW+'web_%s.before_h2h.json'%b))
    rows=[r for r in j['results'] if r['solver']=='engine-js' and r['status']=='ok']
    print(b,'before_h2h engine-js rows',[(r['dataset'].split('_',1)[1][:8],r['mode'],r['n'],round(r['medianUsPerPuzzle'],2),str(r['date'])[5:16]) for r in rows])
