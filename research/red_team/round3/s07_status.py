from lib import *
from s02_verdicts import cellmap
rs=[cellmap(x) for x in rounds('tuned')]
def fl(d,lim,s):
    v=[m[(d,lim,s)]['best_us'] for m in rs if (d,lim,s) in m and m[(d,lim,s)]['status']=='ok']
    return min(v),len(v)
def sig4(x):
    return ('%.3f'%x) if x<10 else ('%.2f'%x) if x<100 else ('%.1f'%x)
print('STATUS s2: limit 1 floors (tuned), n rounds')
for lim in (1,2):
  print('limit',lim)
  for d in DS:
    row=[fl(d,lim,s) for s in ('faithful','tdoku_port','tdoku','tdoku_cc_fs','apex')]
    print('  %-24s faithful %s(%d) tdoku_port %s(%d) tdoku %s(%d) tdoku_cc_fs %s(%d) apex %s(%d)  faithful/apex %.2f  port/tdoku %.3f port/cc_fs %.3f'%(short(d),*[z for x in row for z in (sig4(x[0]),x[1])],row[0][0]/row[4][0],row[1][0]/row[2][0],row[1][0]/row[3][0]))
# guesses
print('guesses per puzzle, limit 2 (tuned r1) and limit 1')
for d in ('puzzles6_forum_hardest_1106','puzzles4_forum_hardest_1905','puzzles3_magictour_top1465','puzzles0_kaggle'):
    for lim in (1,2):
        print('  ',short(d),lim,{s:[round(m[(d,lim,s)]['guesses_per_puzzle'],3) for m in rs if (d,lim,s) in m and m[(d,lim,s)]['status']=='ok'][:3] for s in ('faithful','tdoku_port','tdoku','tdoku_cc_fs','tdoku_pr14','tdoku_pr14_fs','apex')}, rs[0][(d,lim,'apex')]['guess_def'])
# tdoku_port vs tdoku ratio range over nine datasets and both modes
for conds in (('tuned',),('tuned','permuted','portable'),('tuned','permuted','portable','full')):
  for ref in ('tdoku','tdoku_cc_fs'):
    out=[];outp=[]
    for cond in conds:
        rr=[cellmap(x) for x in rounds(cond)]
        for d in DS:
            for lim in (1,2):
                p=[m[(d,lim,'tdoku_port')]['best_us'] for m in rr]; t=[m[(d,lim,ref)]['best_us'] for m in rr]
                out.append((min(p)/min(t),cond,short(d),lim))
                outp+= [(a/b,cond,short(d),lim) for a,b in zip(p,t)]
    print(conds,ref,'port/ref floor: %.3f (%s) .. %.3f (%s) ; per-round %.3f .. %.3f'%(min(out)[0],min(out)[1:],max(out)[0],max(out)[1:],min(outp)[0],max(outp)[0]))
