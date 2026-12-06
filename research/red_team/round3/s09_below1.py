from lib import *
from s02_verdicts import cellmap
for cond in ('tuned','permuted','portable','full'):
    rs=[cellmap(x) for x in rounds(cond)]
    for i,m in enumerate(rs):
        for (d,lim,s),r in m.items():
            if s=='apex' or r['status']!='ok': continue
            a=m[(d,lim,'apex')]
            q=r['best_us']/a['best_us']; qm=r['median_us']/a['median_us']
            if q<1.0 or qm<1.0:
                print('%-8s r%d %-20s L%d %-14s best ratio %.4f median ratio %.4f %s'%(cond,i+1,short(d),lim,s,q,qm,'(own)' if s in OWN else ('*' if not r['returns_solution'] else '')))
# apex non-ok anywhere
import glob,os,json
bad=0;tot=0
for f in glob.glob(R+'/*.jsonl')+glob.glob(R+'/round*/*.jsonl'):
    for l in open(f):
        if not l.strip(): continue
        r=json.loads(l)
        if str(r.get('solver','')).startswith('apex'):
            tot+=1
            if r.get('status')!='ok': bad+=1; print('APEX NONOK',f,r.get('dataset'),r.get('limit'),r.get('status'))
print('apex rows in all jsonl under bench/results (incl. round1/round2):',tot,'non-ok:',bad)
