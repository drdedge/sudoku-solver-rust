import json
R='bench/results/'
CONDS=[('A','tuned'),('T','tuned_permuted'),('2','portable')]
SUF=['','_r2','_r3']
def load(f): return {(r['solver'],r['dataset'],r['limit']):r for r in map(json.loads,open(f))}
S={c:[load(R+f'native_quick_{n}_schoku{s}.jsonl') for s in SUF] for c,n in CONDS}
DS=sorted(set(k[1] for k in S['A'][0]))
H=['schoku','schoku_md','schoku_lib']
ff=[]
for c,_ in CONDS:
  for d in DS:
    for l in (1,2):
      a=min(S[c][r][('apex',d,l)]['best_us'] for r in range(3))
      s=min(S[c][r][(h,d,l)]['best_us'] for r in range(3) for h in H)
      ff.append((s/a,c,d[9:],l))
ff.sort(); print('floor/floor best Schoku build vs apex: min',ff[:3],'max',ff[-3:])
# what produced 6.02 and 1.12
for c,d,l,b in [('T','puzzles0_kaggle',2,'schoku_lib'),('2','puzzles3_magictour_top1465',2,'schoku'),('T','puzzles0_kaggle',1,'schoku_md')]:
    print(c,d,l,b,[ (S[c][r][(b,d,l)]['best_us'],S[c][r][('apex',d,l)]['best_us'],round(S[c][r][(b,d,l)]['best_us']/S[c][r][('apex',d,l)]['best_us'],2)) for r in range(3)])
# schoku vs tdoku same run: count cells where best schoku floor < tdoku floor
n=0
for c,_ in CONDS:
  for d in DS:
    for l in (1,2):
      s=min(S[c][r][(h,d,l)]['best_us'] for r in range(3) for h in H)
      t=min(S[c][r][(x,d,l)]['best_us'] for r in range(3) for x in ['tdoku','tdoku_cc_fs'])
      if s<t: n+=1
print('cells where Schoku floor beats both tdoku builds floor:',n,'of 54')
# guess stats schoku
for k in [('schoku','puzzles0_kaggle',1),('schoku_lib','puzzles6_forum_hardest_1106',2),('schoku_regular','puzzles0_kaggle',1)]:
    r=S['A'][0][k]; print(k,r['guesses_per_puzzle'],r['no_guess_pct'],r['returns_solution'])
