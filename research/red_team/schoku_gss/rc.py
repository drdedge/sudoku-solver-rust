import json,re,collections
R='bench/results/'
CONDS=[('A','tuned'),('T','tuned_permuted'),('2','portable')]
SUF=['','_r2','_r3']
def load(f):
    d={}
    for l in open(f):
        if not l.strip(): continue
        r=json.loads(l)
        k=(r['solver'],r['dataset'],r['limit'])
        assert k not in d,(f,k)
        d[k]=r
    return d
S={c:[load(R+f'native_quick_{n}_schoku{s}.jsonl') for s in SUF] for c,n in CONDS}
E={c:[load(R+f'native_quick_{n}{s}.jsonl') for s in SUF] for c,n in CONDS}
G=load(R+'native_quick_tuned_gss.jsonl')
DS=['puzzles0_kaggle','puzzles1_unbiased','puzzles2_17_clue','puzzles3_magictour_top1465','puzzles4_forum_hardest_1905','puzzles5_forum_hardest_1905_11+','puzzles6_forum_hardest_1106','puzzles7_serg_benchmark','puzzles8_gen_puzzles']
short=lambda d:d.split('_',1)[1]
def t(row):
    # independent of best_us: recompute from pass_ns / n
    if row['status']!='ok': return None
    v=min(row['pass_ns'])/row['n']/1000.0
    # check agreement with best_us
    assert abs(v-row['best_us'])<=0.00006+1e-9*v or abs(v/row['best_us']-1)<1e-3,(v,row['best_us'])
    return v
def f2(x): return f'{x:.2f}'
def us(x):
    if x is None: return 'no time'
    if x>=100: return f'{x:.0f}'
    if x>=10: return f'{x:.2f}'
    return f'{x:.3f}'
out={}
# --- section 1
honour=['schoku','schoku_md','schoku_lib']
sec1={}
allr=[]; verd=collections.Counter()
allbuild=[]  # every build every round
minper=[]    # per round the best of three builds
for d in DS:
  for lim in (1,2):
    cells=[];names=[];vs=[]
    for c,_ in CONDS:
        fl={s:min(t(S[c][r][(s,d,lim)]) for r in range(3)) for s in honour}
        best=min(honour,key=lambda s:fl[s])
        rat=[t(S[c][r][(best,d,lim)])/t(S[c][r][('apex',d,lim)]) for r in range(3)]
        allr+=rat
        v='ahead' if min(rat)>1.04 else 'behind' if max(rat)<1/1.04 else 'level'
        verd[v]+=1
        cells.append(f'{f2(min(rat))} to {f2(max(rat))}');names.append(best);vs.append(v)
        for s in honour:
            rr=[t(S[c][r][(s,d,lim)])/t(S[c][r][('apex',d,lim)]) for r in range(3)]
            allbuild.append((min(rr),max(rr),s,d,lim,c))
        for r in range(3):
            m=min(t(S[c][r][(s,d,lim)]) for s in honour)/t(S[c][r][('apex',d,lim)])
            minper.append((m,d,lim,c,r))
        # pessimal pairing: schoku floor over rounds / apex slowest round
        fb=min(fl.values()); aw=max(t(S[c][r][('apex',d,lim)]) for r in range(3))
        sec1.setdefault('pess',[]).append((fb/aw,d,lim,c))
    sec1[(short(d),lim)]=(cells,names,vs)
print('SEC1 verdicts',dict(verd),'min',min(allr),'max',max(allr),'n',len(allr))
print('all builds (162 build-comparisons): min of mins',min(allbuild),'max',max(allbuild,key=lambda x:x[1]))
print(' builds not ahead:',[x for x in allbuild if x[0]<=1.04])
print('per-round best-of-three min',min(minper),' max',max(minper))
print('pessimal pairing min',sorted(sec1['pess'])[:4])
# --- section 2
sec2={}
reg=[]
for d in DS:
  for lim in (1,2):
    row=[]
    for s in ['apex','tdoku' if lim==1 else 'tdoku_cc_fs','schoku','schoku_md','schoku_lib','schoku_regular']:
        ts=[t(S['A'][r][(s,d,lim)]) for r in range(3)]
        row.append(None if any(x is None for x in ts) else min(ts))
    rr=[]
    for c,_ in CONDS:
        for r in range(3):
            a=t(S[c][r][('schoku_regular',d,lim)])
            if a is not None: rr.append((a/t(S[c][r][('apex',d,lim)]),c))
    reg+= [x[0] for x in rr]
    ra=[x[0] for x in rr if x[1]=='A']
    sec2[(short(d),lim)]=([us(x) for x in row], f'{f2(min(ra))} to {f2(max(ra))}' if ra else '')
print('schoku_regular range',min(reg),max(reg),len(reg))
nt=collections.Counter()
for c,_ in CONDS:
    for r in range(3):
        for k,row in S[c][r].items():
            if row['status']!='ok': nt[(k[0],short(k[1]),k[2],row['status'])]+=1
print('no-time cells',sorted(nt.items()))
# --- section 3
SEVEN=['tdoku','tdoku_cc_fs','tdoku_pr14','tdoku_pr14_fs','hydrosudoku','fastdoku','sudoku_race']
sec3={}
for c,_ in CONDS:
    lows=[];highs=[];below=0;margins=[]
    for d in DS:
      for lim in (1,2):
        fl={s:min(t(S[c][r][(s,d,lim)]) for r in range(3)) for s in honour}
        best=min(honour,key=lambda s:fl[s])
        lo=min(t(S[c][r][(best,d,lim)])/t(S[c][r][('apex',d,lim)]) for r in range(3))
        fe={s:min(t(E[c][r][(s,d,lim)]) for r in range(3)) for s in SEVEN}
        cb=min(SEVEN,key=lambda s:fe[s])
        hi=max(t(E[c][r][(cb,d,lim)])/t(E[c][r][('apex',d,lim)]) for r in range(3))
        lows.append(lo);highs.append(hi);below+= lo<hi
        margins.append((lo/hi,short(d),lim,cb,lo,hi))
    sec3[c]=(f'{f2(min(lows))} to {f2(max(lows))}',f'{f2(min(highs))} to {f2(max(highs))}',below)
    print('SEC3',c,sec3[c],'tightest',min(margins))
# --- section 4
sec4={}
for c,_ in CONDS:
    o=[]
    for s in ['apex','tdoku','tdoku_cc_fs']:
        q=[min(t(S[c][r][(s,d,lim)]) for r in range(3))/min(t(E[c][r][(s,d,lim)]) for r in range(3)) for d in DS for lim in (1,2)]
        o.append(f'{f2(min(q))} to {f2(max(q))}')
    for X in (S,E):
        q=[min(t(X[c][r][('tdoku',d,lim)]) for r in range(3))/min(t(X[c][r][('apex',d,lim)]) for r in range(3)) for d in DS for lim in (1,2)]
        o.append(f'{f2(min(q))} to {f2(max(q))}')
    sec4[c]=o; print('SEC4',c,o)
tv={}
allt=[]; notahead=[]
for s in ['tdoku','tdoku_cc_fs']:
    cnt=collections.Counter()
    for c,_ in CONDS:
      for d in DS:
        for lim in (1,2):
            rat=[t(S[c][r][(s,d,lim)])/t(S[c][r][('apex',d,lim)]) for r in range(3)]
            allt+=rat
            v='ahead' if min(rat)>1.04 else 'behind' if max(rat)<1/1.04 else 'level'
            cnt[v]+=1
            if v!='ahead': notahead.append((short(d),lim,c,s,f2(min(rat)),f2(max(rat)),v,min(rat)))
    tv[s]=cnt; print('tdoku verdicts',s,dict(cnt))
print('tdoku per-round',min(allt),max(allt)); 
for x in notahead: print('  ',x)
# --- section 5
gs=['gss']+[f'gss{i}' for i in range(1,9)]
sec5={}; gr=[]
ok=sum(1 for k,r in G.items() if k[0] in gs and r['status']=='ok'); tot=sum(1 for k in G if k[0] in gs)
for d in DS:
  for lim in (1,2):
    a=t(G[('apex',d,lim)]); td=t(G[('tdoku',d,lim)])
    gt={s:t(G[(s,d,lim)]) for s in gs}
    fa=min(gs,key=lambda s:gt[s]); sl=max(gs,key=lambda s:gt[s])
    gr.append((gt[fa]/a,fa,short(d),lim))
    sec5[(short(d),lim)]=[us(a),us(td),fa,us(gt[fa]),f'{gt[fa]/a:.1f}',sl,us(gt[sl])]
    if td<a*1.04: print('  gss file: tdoku not >4% slower than apex',short(d),lim,a,td,td/a)
print('gss range',min(gr),max(gr),'rows',ok,tot)
print('gss guesses nonzero:',sum(1 for k,r in G.items() if k[0] in gs and (r.get('guesses_per_puzzle') or 0)!=0))
# --- compare with facts file
txt=open(R+'gss_schoku_facts.md').read()
secs=re.split(r'\n## ',txt)
def table(sec):
    rows=[]
    for l in sec.splitlines():
        if l.startswith('|') and not l.startswith('|---') and not l.startswith('| dataset') and not l.startswith('| condition'):
            rows.append([x.strip() for x in l.strip().strip('|').split('|')])
    return rows
n=0;mm=[]
def chk(what,mine,theirs):
    global n
    n+=1
    if str(mine)!=str(theirs): mm.append((what,mine,theirs))
for row in table(secs[1]):
    cells,names,vs=sec1[(row[0],int(row[1]))]
    for i in range(3): chk(('s1',row[0],row[1],'ratio',i),cells[i],row[2+i])
    for i,x in enumerate(row[5].split(', ')): chk(('s1',row[0],row[1],'name',i),names[i],x)
    for i,x in enumerate(row[6].split(', ')): chk(('s1',row[0],row[1],'verdict',i),vs[i],x)
for row in table(secs[2]):
    vals,rg=sec2[(row[0],int(row[1]))]
    for i in range(6): chk(('s2',row[0],row[1],i),vals[i],row[2+i])
    chk(('s2',row[0],row[1],'regratio'),rg,row[8] if len(row)>8 else '')
cn={'AVX-512 flags':'A','AVX-512 flags, transformed puzzles':'T','AVX2 flags':'2'}
for row in table(secs[3]):
    c=cn[row[0]]; chk(('s3',c,'n'),18,row[1]); chk(('s3',c,'lo'),sec3[c][0],row[2]); chk(('s3',c,'hi'),sec3[c][1],row[3]); chk(('s3',c,'below'),sec3[c][2],row[4])
for row in table(secs[4]):
    c=cn[row[0]]
    for i in range(5): chk(('s4',c,i),sec4[c][i],row[1+i])
for row in table(secs[5]):
    v=sec5[(row[0],int(row[1]))]
    for i in range(7): chk(('s5',row[0],row[1],i),v[i],row[2+i])
print('table values checked',n,'mismatches',len(mm))
for m in mm: print('  MISMATCH',m)
