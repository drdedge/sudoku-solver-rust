import subprocess,glob,re,sys
P='/tmp/claude-0/s/643369357025/scratchpad/round3/profile'
cols=[('parse',['1 parse']),('clue#',['2 clue count']),('S1',['3 ']),('gates',['4 dispatch']),
('hand',['5 ']),('inject',['5 handover: inject']),('S2prop',['6 S2 jcz propagation']),('S2rest',['6 S2 jcz guess','6 S2 jcz other','6 S2 jcz glue']),
('S3prop',['7 S3 box_restrict','7 S3 band_eliminate']),('chooser',['7 S3 chooser']),('templ',['7 S3 template']),('S3other',['7 S3 branch','7 S3 count','7 S3 solve_boards','7 S3 root','7 S3 found']),
('memcpy*',['~lib (not in total):__memcpy']),('out',['8 output']),('adapt',['9 harness adapter']),('other',['4 engine other','9 other'])]
print('| dataset L | '+' | '.join(c for c,_ in cols)+' | total | stuck | S3 | templ calls |')
print('|'+'---|'*(len(cols)+5))
for f in sorted(glob.glob(P+'/cg/dbg_apex_puzzles*.cg.pkl')):
    if f.endswith(('kaggle_L1_n2000.cg.pkl','serg_benchmark_L2_n1000.cg.pkl')): continue
    n=int(re.search(r'_n(\d+)\.cg',f).group(1)); div=2*n
    out=subprocess.run(['python3',P+'/phase2.py',f,str(div)],capture_output=True,text=True).stdout.splitlines()
    vals={}
    tot=0
    for l in out[1:]:
        m=re.match(r'\s*(\d+)\s+(.*)',l)
        if m: vals[m.group(2).strip()]=int(m.group(1))
    row=[]
    for c,keys in cols:
        v=sum(x for k,x in vals.items() if any(k.startswith(p) for p in keys) and not (c=='hand' and 'inject' in k))
        if c=='memcpy*': v=max(0,v-49)
        row.append(v)
    total=int(out[0].split()[-1])+row[cols.index(('memcpy*',['~lib (not in total):__memcpy']))]
    ln=subprocess.run(['python3',P+'/lines.py',f,str(div),'apex/mod.rs:302','apex/cells.rs:437','tdoku/search.rs:199'],capture_output=True,text=True).stdout.split('\n')
    g=lambda i: float(ln[i].split()[3])
    cl=subprocess.run(['python3',P+'/calls.py',f[:-4],str(div)],capture_output=True,text=True).stdout
    t=re.search(r'([\d.]+)\s+sudoku_engine::tdoku::template::eliminate',cl)
    name=re.search(r'puzzles\d_(.*)_L(\d)',f); 
    print(f'| {name.group(1)} L{name.group(2)} | '+' | '.join(str(x) for x in row)+f' | {total} | {100*(g(0)+g(1)):.1f}% | {100*g(2):.1f}% | {100*float(t.group(1)) if t else 0:.1f}% |')
