import json,collections,glob
R='bench/results/'
CONDS=[('A','tuned'),('T','tuned_permuted'),('2','portable')]
SUF=['','_r2','_r3']
def load(f): return {(r['solver'],r['dataset'],r['limit']):r for r in map(json.loads,open(f))}
S={c:[load(R+f'native_quick_{n}_schoku{s}.jsonl') for s in SUF] for c,n in CONDS}
DS=sorted(set(k[1] for k in S['A'][0]))
H=['schoku','schoku_md','schoku_lib']
n=0;tot=0
for c,_ in CONDS:
  for d in DS:
      l=1
      if S[c][0][('schoku_regular',d,l)]['status']!='ok': continue
      tot+=1
      fr=min(S[c][r][('schoku_regular',d,l)]['best_us'] for r in range(3))
      fh=min(S[c][r][(h,d,l)]['best_us'] for r in range(3) for h in H)
      rr=[S[c][r][('schoku_regular',d,l)]['best_us']/S[c][r][('apex',d,l)]['best_us'] for r in range(3)]
      if fr<fh: n+=1; print('regular is fastest Schoku row:',c,d[9:],f'{fr:.3f} vs {fh:.3f}',[round(x,2) for x in rr])
print(n,'of',tot)
# per-round ratios below 1.144 among selected & all builds
low=[]
for c,_ in CONDS:
  for d in DS:
    for l in (1,2):
      for h in H+['schoku_regular']:
        for r in range(3):
          row=S[c][r][(h,d,l)]
          if row['status']!='ok': continue
          q=row['best_us']/S[c][r][('apex',d,l)]['best_us']
          if q<1.20: low.append((round(q,3),h,c,d[9:],l,r+1))
print(sorted(low))
for f in glob.glob(R+'cpu207/*.jsonl'):
    rows=[json.loads(x) for x in open(f) if x.strip().endswith('}')]
    print(f,len(rows),collections.Counter(r['solver'] for r in rows),collections.Counter(r['env']['cpu_model_id'] for r in rows))
