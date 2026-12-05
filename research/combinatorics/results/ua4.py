import sys
pz=[l.strip() for l in open(sys.argv[1]) if len(l)>=81 and l[0]!='#']
gl=[l.split() for l in open(sys.argv[2]) if len(l)>=83]
n=hit=multi=0
for p,(s,c) in zip(pz,gl):
    if c=='0': continue
    n+=1; multi+= c=='2'
    found=False
    # 4-cell unavoidable rectangles: two rows of one band x two columns in different stacks (or transposed)
    for t in (0,1):
        g=(lambda r,c: s[r*9+c]) if t==0 else (lambda r,c: s[c*9+r])
        e=(lambda r,c: p[r*9+c] in '.0') if t==0 else (lambda r,c: p[c*9+r] in '.0')
        for b in range(3):
            for r1 in range(b*3,b*3+3):
                for r2 in range(r1+1,b*3+3):
                    for c1 in range(9):
                        if not (e(r1,c1) and e(r2,c1)): continue
                        for c2 in range(c1+1,9):
                            if c1//3==c2//3: continue
                            if g(r1,c1)==g(r2,c2) and g(r1,c2)==g(r2,c1) and e(r1,c2) and e(r2,c2):
                                found=True
    hit+=found
print(f"{sys.argv[1].split('/')[-1]}: solvable {n}, multi-solution {multi}, first solution has a clue-free 4-cell unavoidable rectangle: {hit} ({100*hit/max(n,1):.1f}%)")
