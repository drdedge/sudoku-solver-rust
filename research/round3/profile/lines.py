# lines.py pkl div file:line ... -> executions per puzzle (min cost over addresses whose innermost engine frame is that line)
import sys,pickle,collections
cost,chains,o=pickle.load(open(sys.argv[1],'rb')); div=float(sys.argv[2])
want=sys.argv[3:]; m=collections.defaultdict(list)
for a,c in cost.items():
    for f,l in chains.get(a,[]):
        if 'engine/src' in l:
            key='/'.join(l.split('/')[-2:]).rsplit(':',1)[0] if l.count(':')>1 else '/'.join(l.split('/')[-2:])
            m[key].append(c); break
for w in want:
    v=m.get(w,[])
    print(f'{w:28s} execs/puzzle min {min(v)/div if v else 0:.4f} max {max(v)/div if v else 0:.4f} n_addr {len(v)}')
