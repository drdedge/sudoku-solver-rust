"""Compares numbers typed in CLAIM.md / STATUS.md / SUMMARY.md / CODEGOLF.md with values recomputed from raw files.
Prints every mismatch and the number of values compared."""
import re,json,statistics
from lib import *
from s02_verdicts import cellmap, analyse
from s13_web_table import ratios as wratios, COLS, BIGN
from weblib import *
REPO=os.path.join(os.path.dirname(os.path.abspath(__file__)),'..','..','..','')
N=0; BAD=[]
def chk(label,claimed,actual,nd=None):
    """claimed: string as typed; actual: float or string. nd decimals inferred from claimed."""
    global N; N+=1
    if isinstance(actual,str) or isinstance(actual,int) and not isinstance(claimed,str):
        ok=(str(claimed)==str(actual))
        shown=str(actual)
    else:
        c=str(claimed).replace(',','')
        if nd is None: nd=len(c.split('.')[1]) if '.' in c else 0
        shown=('%.*f'%(nd,actual))
        ok=(shown==('%.*f'%(nd,float(c))))
        if not ok and abs(round(actual,nd+2)-float(c))<=0.5*10**-nd+1e-9: ok=True; print("   HALF-WAY ROUNDING accepted:",label,claimed,actual)
    if not ok: BAD.append((label,claimed,shown))
A={c:analyse(c) for c in ('tuned','permuted','portable','full')}
NAME={'kaggle':'puzzles0_kaggle','unbiased':'puzzles1_unbiased','17_clue':'puzzles2_17_clue','magictour_top1465':'puzzles3_magictour_top1465','magictour':'puzzles3_magictour_top1465','forum_hardest_1905':'puzzles4_forum_hardest_1905','forum_hardest_1905_11+':'puzzles5_forum_hardest_1905_11+','forum_hardest_1106':'puzzles6_forum_hardest_1106','serg_benchmark':'puzzles7_serg_benchmark','serg':'puzzles7_serg_benchmark','gen_puzzles':'puzzles8_gen_puzzles'}
RIV={'sudoku_race':'Sudoku Race','tdoku_pr14':'tdoku + PR #14','tdoku_pr14_fs':'tdoku + PR #14','fastdoku':'fastdoku','hydrosudoku':'hydrosudoku'}
# The audit read CLAIM.md as committed at 3da7057; later commits change it in response to the findings.
import subprocess
claim=subprocess.run(['git','-C',REPO,'show','3da7057:CLAIM.md'],capture_output=True,text=True,check=True).stdout.split('\n')
# --- A. CLAIM section 3 table
rows=[l for l in claim if re.match(r'\| (kaggle|unbiased|17_clue|magictour_top1465|forum_hardest\S*|serg_benchmark|gen_puzzles) \| [12] \|',l)]
assert len(rows)==18
star_issues=[]
for l in rows:
    c=[x.strip() for x in l.strip('|').split('|')]
    d=NAME[c[0]]; lim=int(c[1])
    verd={}
    for col,cond in zip(c[2:6],('tuned','permuted','portable','full')):
        lo,hi=col.split(' to ')
        x=A[cond][(d,lim)]
        chk('CLAIM s3 %s L%d %s lo'%(c[0],lim,cond),lo,min(x['ratios'])); chk('CLAIM s3 %s L%d %s hi'%(c[0],lim,cond),hi,max(x['ratios']))
        verd[cond]=x['verdict']
    # verdict text
    lab={'tuned':'AVX-512 flags','permuted':'transformed','portable':'AVX2 flags','full':'full-size'}
    if len(set(verd.values()))==1: exp='%s in all four'%list(verd.values())[0]
    else: exp='; '.join('%s: %s'%(v,', '.join(lab[k] for k in ('tuned','permuted','portable','full') if verd[k]==v)) for v in ('ahead','level','behind') if v in verd.values())
    chk('CLAIM s3 %s L%d verdict text'%(c[0],lim),c[7],exp)
    # rivals named
    named=set(x.strip().rstrip('*') for x in c[6].split(','))
    actual=set(RIV[A[cond][(d,lim)]['rival']] for cond in A)
    chk('CLAIM s3 %s L%d rival set'%(c[0],lim),'|'.join(sorted(named)),'|'.join(sorted(actual)))
    if lim==2:
        co=[(cond,A[cond][(d,lim)]['rival'],A[cond][(d,lim)]['rs']) for cond in A]
        starred={x.strip().rstrip('*'):x.strip().endswith('*') for x in c[6].split(',')}
        for cond,r,rs in co:
            if starred[RIV[r]]==rs: star_issues.append((c[0],cond,r,'returns solution' if rs else 'count only','typed with *' if starred[RIV[r]] else 'typed without *'))
print('CLAIM s3 star marking inconsistencies (column rival vs * in the row):')
for s in star_issues: print('   ',s)
cnt={c:{v:sum(1 for x in A[c].values() if x['verdict']==v) for v in ('ahead','level','behind')} for c in A}
for cond,(a,l) in {'tuned':(14,4),'permuted':(15,3),'portable':(13,5),'full':(15,3)}.items():
    chk('CLAIM counts %s ahead'%cond,a,cnt[cond]['ahead']); chk('CLAIM counts %s level'%cond,l,cnt[cond]['level']); chk('CLAIM counts %s behind'%cond,0,cnt[cond]['behind'])
chk('54 cells ahead',42,sum(cnt[c]['ahead'] for c in ('tuned','permuted','portable'))); chk('54 cells level',12,sum(cnt[c]['level'] for c in ('tuned','permuted','portable')))
# caveat 10 list
lv={c:sorted((short(d),l) for (d,l),x in A[c].items() if x['verdict']=='level') for c in A}
chk('caveat10 tuned',str([('17_clue',1),('kaggle',2),('magictour_top1465',1),('magictour_top1465',2)]),str(lv['tuned']))
chk('caveat10 permuted',str([('17_clue',1),('kaggle',2),('magictour_top1465',2)]),str(lv['permuted']))
chk('caveat10 portable',str([('17_clue',1),('gen_puzzles',2),('kaggle',2),('magictour_top1465',2),('serg_benchmark',1)]),str(lv['portable']))
chk('caveat10 0.95 permuted','0.95',min(A['permuted'][(NAME['magictour'],2)]['ratios'])); chk('caveat10 0.95 full','0.95',min(A['full'][(NAME['magictour'],2)]['ratios']))
# --- B. Technical README block (typed here from CLAIM.md lines 99-117)
T1=[('kaggle','0.114','0.130','1.14','1.17'),('unbiased','0.889','0.963','1.08','1.10'),('forum_hardest_1905','8.619','11.33','1.27','1.35'),('forum_hardest_1905_11+','11.18','14.35','1.27','1.28'),('forum_hardest_1106','14.37','20.62','1.43','1.51'),('serg','0.987','1.073','1.05','1.12'),('gen_puzzles','0.104','0.118','1.13','1.16'),('17_clue','0.886','0.911','1.01','1.03'),('magictour','3.506','3.788','1.03','1.08')]
T2=[('unbiased','1.121','1.622','1.41','1.45'),('17_clue','0.971','1.112','1.13','1.19'),('forum_hardest_1905','14.59','19.89','1.35','1.37'),('forum_hardest_1905_11+','19.73','25.71','1.30','1.36'),('forum_hardest_1106','28.44','38.64','1.33','1.38'),('serg','1.169','1.462','1.21','1.29'),('gen_puzzles','0.106','0.122','1.12','1.19'),('kaggle','0.114','0.119','1.04','1.05'),('magictour','5.095','5.103','1.00','1.01')]
for lim,T in ((1,T1),(2,T2)):
    for d,a,r,lo,hi in T:
        x=A['tuned'][(NAME[d],lim)]
        chk('README L%d %s apex'%(lim,d),a,x['apex_min']); chk('README L%d %s rival'%(lim,d),r,x['riv_min']); chk('README L%d %s lo'%(lim,d),lo,min(x['ratios'])); chk('README L%d %s hi'%(lim,d),hi,max(x['ratios']))
for d,lim,lo,hi in (('kaggle',2,'1.01','1.04'),('17_clue',1,'1.03','1.13'),('magictour',2,'0.98','1.01'),('serg',1,'1.03','1.08'),('gen_puzzles',2,'1.02','1.05')):
    x=A['portable'][(NAME[d],lim)]; chk('README AVX2 %s lo'%d,lo,min(x['ratios'])); chk('README AVX2 %s hi'%d,hi,max(x['ratios'])); chk('README AVX2 %s level'%d,'level',x['verdict'])
chk('README AVX2 ahead of 18',13,cnt['portable']['ahead'])
# released tdoku
def trange(s,lim,conds):
    o=[]
    for cond in conds:
        rs=[cellmap(x) for x in rounds(cond)]
        for d in DS: o+=[m[(d,lim,s)]['best_us']/m[(d,lim,'apex')]['best_us'] for m in rs]
    return min(o),max(o)
ALLC=('tuned','permuted','portable','full')
lo,hi=trange('tdoku',1,ALLC); chk('tdoku L1 lo','1.16',lo); chk('tdoku L1 hi','7.10',hi)
lo,hi=trange('tdoku_cc_fs',2,ALLC); chk('tdoku_cc_fs L2 lo (72 cells)','1.18',lo); chk('tdoku_cc_fs L2 hi','6.92',hi)
# caveat 3
x=[q for c in ALLC for q in A[c][(NAME['serg'],2)]['ratios']]; chk('caveat3 serg lo','1.17',min(x)); chk('caveat3 serg hi','1.29',max(x))
x=A['portable'][(NAME['unbiased'],2)]['ratios']; chk('caveat3 unbiased lo','1.34',min(x)); chk('caveat3 unbiased hi','1.39',max(x))
# --- C. STATUS tables
rs=[cellmap(x) for x in rounds('tuned')]
def fl(d,lim,s): return min(m[(d,lim,s)]['best_us'] for m in rs if (d,lim,s) in m)
S2=[('kaggle','5.384','0.734','0.777','0.114','47'),('unbiased','7.627','1.967','2.019','0.889','8.6'),('17_clue','6.777','2.178','2.212','0.886','7.7'),('magictour','22.51','4.370','4.241','3.506','6.4'),('forum_hardest_1905','93.64','16.21','16.05','8.619','10.9'),('forum_hardest_1905_11+','110.8','19.20','18.92','11.18','9.9'),('forum_hardest_1106','185.4','30.93','30.34','14.37','12.9'),('serg','6.730','1.355','1.333','0.987','6.8'),('gen_puzzles','1.857','0.219','0.223','0.104','17.9')]
for d,f,p,t,a,x in S2:
    D=NAME[d]
    chk('STATUS s2 %s faithful'%d,f,fl(D,1,'faithful')); chk('STATUS s2 %s port'%d,p,fl(D,1,'tdoku_port')); chk('STATUS s2 %s tdoku'%d,t,fl(D,1,'tdoku')); chk('STATUS s2 %s apex'%d,a,fl(D,1,'apex')); chk('STATUS s2 %s x'%d,x,fl(D,1,'faithful')/fl(D,1,'apex'))
for d,f,a in (('kaggle','5.376','0.114'),('forum_hardest_1106','417.9','28.44'),('serg','7.780','1.169')):
    chk('STATUS L2 %s faithful'%d,f,fl(NAME[d],2,'faithful')); chk('STATUS L2 %s apex'%d,a,fl(NAME[d],2,'apex'))
r2=[fl(d,2,'faithful')/fl(d,2,'apex') for d in DS]; chk('STATUS L2 lo','6.7',min(r2)); chk('STATUS L2 hi','47',max(r2))
g=lambda d,s: rs[0][(NAME[d],2,s)]['guesses_per_puzzle']
for d,vals in (('forum_hardest_1106',('347','110','55','39')),('forum_hardest_1905',('142','53','26','17'))):
    for s,v in zip(('faithful','tdoku_port','tdoku_pr14','apex'),vals): chk('STATUS guesses %s %s'%(d,s),v,g(d,s))
chk('magictour nodes apex','5.72',g('magictour','apex')); chk('magictour nodes pr14','5.05',g('magictour','tdoku_pr14')); chk('magictour +13%','13',100*(g('magictour','apex')/g('magictour','tdoku_pr14')-1))
chk('template -29%','29',100*(1-g('forum_hardest_1106','apex')/g('forum_hardest_1106','tdoku_pr14'))); chk('template -35%','35',100*(1-g('forum_hardest_1905','apex')/g('forum_hardest_1905','tdoku_pr14')))
pr=[fl(d,l,'tdoku_port')/fl(d,l,'tdoku') for d in DS for l in (1,2)]; chk('port/tdoku lo','0.944',min(pr)); chk('port/tdoku hi','1.049',max(pr))
S5=[('forum_hardest_1106','1.43','1.51','1.33','1.38'),('forum_hardest_1905','1.27','1.35','1.35','1.37'),('forum_hardest_1905_11+','1.27','1.28','1.30','1.36'),('unbiased','1.08','1.10','1.41','1.45'),('gen_puzzles','1.13','1.16','1.12','1.19'),('serg','1.05','1.12','1.21','1.29'),('kaggle','1.14','1.17','1.04','1.05'),('17_clue','1.01','1.03','1.13','1.19'),('magictour','1.03','1.08','1.00','1.01')]
for d,a,b,c,e in S5:
    x1=A['tuned'][(NAME[d],1)]['ratios']; x2=A['tuned'][(NAME[d],2)]['ratios']
    chk('STATUS s5 %s'%d,a,min(x1)); chk('STATUS s5 %s'%d,b,max(x1)); chk('STATUS s5 %s'%d,c,min(x2)); chk('STATUS s5 %s'%d,e,max(x2))
# SUMMARY typed numbers
for d,lim,a,s,r in (('kaggle',1,'0.114','tdoku','0.777'),('17_clue',1,'0.886','tdoku','2.212'),('forum_hardest_1106',1,'14.37','tdoku','30.34'),('kaggle',1,'0.114','sudoku_race','0.130'),('17_clue',1,'0.886','sudoku_race','0.911'),('forum_hardest_1905',1,'8.619','tdoku_pr14_fs','11.33'),('magictour',2,'5.095','tdoku_pr14_fs','5.103')):
    chk('SUMMARY %s L%d apex'%(d,lim),a,fl(NAME[d],lim,'apex')); chk('SUMMARY %s L%d %s'%(d,lim,s),r,fl(NAME[d],lim,s))
# CODEGOLF.md Sudoku Race AVX2
chk('CODEGOLF SR v3','1.091',A['portable'][(NAME['17_clue'],1)]['riv_min']); chk('CODEGOLF apex v3','1.026',A['portable'][(NAME['17_clue'],1)]['apex_min'])
# --- D. browser table
out,_=wratios('api')
brow=[l for l in claim if re.match(r'\| (kaggle|17_clue|magictour_top1465|forum_hardest\S*) \| limit[12] \|',l)]
assert len(brow)==10
WN={'kaggle':'puzzles0_kaggle','17_clue':'puzzles2_17_clue','magictour_top1465':'puzzles3_magictour_top1465','forum_hardest_1905_11+':'puzzles5_forum_hardest_1905_11+','forum_hardest_1106':'puzzles6_forum_hardest_1106'}
for l in brow:
    c=[x.strip() for x in l.strip('|').split('|')]
    for col,(name,ss) in zip(c[2:6],COLS):
        v=[x[2] for s in ss for x in out.get((WN[c[0]],c[1],s),[])]
        if name=='tdoku firstsol' and c[1]=='limit1': v=[]
        if not col:
            chk('browser %s %s %s empty'%(c[0],c[1],name),0,len(v)); continue
        m=re.match(r'([\d.]+) to ([\d.]+) \((\d+)\)',col)
        chk('browser %s %s %s lo'%(c[0],c[1],name),m.group(1),min(v)); chk('browser %s %s %s hi'%(c[0],c[1],name),m.group(2),max(v)); chk('browser %s %s %s n'%(c[0],c[1],name),int(m.group(3)),len(v))
    chk('browser rounds','6 / 6',c[6])
# --- E. engine.js / npm
ET={'puzzles0_kaggle':('9.5','13.1','11.3','19.6'),'puzzles2_17_clue':('5.0','8.4','20.1','42.2'),'puzzles3_magictour_top1465':('6.5','10.4','18.5','28.5'),'puzzles5_forum_hardest_1905_11+':('9.8','14.4','21.1','32.5'),'puzzles6_forum_hardest_1106':('12.4','17.6','28.7','43.7')}
ej=collections.defaultdict(list); npm=collections.defaultdict(list); lf=[]
for b in ('chromium','firefox'):
    res=loadweb(b)['results']
    for d in WDS:
        for mode in ('limit1','limit2'):
            om=[r['medianUsPerPuzzle'] for r in res if r['solver']=='rust-wasm-apex-simd' and r['dataset']==d and r['mode']==mode and r['boundary']=='api' and r['n']==BIGN[d] and r.get('round') is not None]
            e=[r for r in res if r['solver']=='engine-js' and r['dataset']==d and r['mode']==mode and r['n']==BIGN[d] and r['status']=='ok']; assert len(e)==1
            ej[d]+=[e[0]['medianUsPerPuzzle']/x for x in om]
            comps=[r for r in res if r['group']=='competitor' and r['dataset']==d and r['mode']==mode and r['n']==BIGN[d] and r['status']=='ok']
            cm=min(comps,key=lambda r:r['medianUsPerPuzzle']); npm[d]+=[cm['medianUsPerPuzzle']/x for x in om]
            lf.append(min(r['bestUsPerPuzzle'] for r in comps)/max(om))
for d,(a,b,c,e) in ET.items():
    chk('engine.js %s lo'%d,a,min(ej[d])); chk('engine.js %s hi'%d,b,max(ej[d])); chk('npm %s lo'%d,c,min(npm[d])); chk('npm %s hi'%d,e,max(npm[d]))
chk('npm least favourable','11.1',min(lf))
# --- F. Code Golf
CG=REPO+'bench/results/raw/codegolf/'
def cg(f):
    o={}
    for l in open(CG+f):
        m=re.match(r'(\w+): min ([\d.]+) ms, median ([\d.]+) ms, max ([\d.]+) ms, runs (\d+)',l)
        if m: o[m.group(1)]=(float(m.group(2)),float(m.group(3)),int(m.group(5)))
    return o
t1=[cg('codegolf_t1_set1.txt'),cg('codegolf_t1_set2.txt')]; t4=[cg('codegolf_t4_set1.txt'),cg('codegolf_t4_set2.txt')]
def lowmin(sets,k): return min(s[k][0] for s in sets)
def lowmed(sets,k): return min(s[k][1] for s in sets)
for k,sets,mn,md in (('ours_tuned',t1,'54.5','56.4'),('ours_portable',t1,'61.7','63.2'),('schoku_t1',t1,'107.5','111.6'),('tdoku_native',t1,'124.7','126.0'),('tdoku_v3',t1,'136.0','140.6'),('ours_tuned_t4',t4,'20.4','20.9'),('ours_portable_t4',t4,'22.5','23.1'),('schoku_t4',t4,'30.1','30.6')):
    chk('codegolf %s min'%k,mn,lowmin(sets,k)); chk('codegolf %s median'%k,md,lowmed(sets,k)); chk('codegolf %s runs'%k,15,sets[0][k][2])
chk('codegolf 0.45','0.45',lowmin(t1,'ours_portable')/lowmin(t1,'tdoku_v3')); chk('codegolf 0.57','0.57',lowmin(t1,'ours_portable')/lowmin(t1,'schoku_t1')); chk('codegolf 0.51','0.51',lowmin(t1,'ours_tuned')/lowmin(t1,'schoku_t1')); chk('codegolf 0.75','0.75',lowmin(t4,'ours_portable_t4')/lowmin(t4,'schoku_t4')); chk('codegolf 0.09 s','0.09',0.201*lowmin(t1,'ours_portable')/lowmin(t1,'tdoku_v3'))
print('within-set ratios ours_portable/tdoku_v3:',[round(s['ours_portable'][0]/s['tdoku_v3'][0],3) for s in t1],'medians',[round(s['ours_portable'][1]/s['tdoku_v3'][1],3) for s in t1],'; ours_portable/schoku:',[round(s['ours_portable'][0]/s['schoku_t1'][0],3) for s in t1],'medians',[round(s['ours_portable'][1]/s['schoku_t1'][1],3) for s in t1],'; t4 ours_portable/schoku',[round(s['ours_portable_t4'][0]/s['schoku_t4'][0],3) for s in t4],'medians',[round(s['ours_portable_t4'][1]/s['schoku_t4'][1],3) for s in t4])
print('VALUES COMPARED:',N,' MISMATCHES:',len(BAD))
for b in BAD: print('   MISMATCH',b)
