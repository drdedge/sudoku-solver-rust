import sys,re,collections
f,div=sys.argv[1],float(sys.argv[2]); names={}; calls=collections.Counter(); cfn=None
def nm(s):
    m=re.match(r'\((\d+)\)(?: (.*))?',s)
    if m:
        if m.group(2): names[m.group(1)]=m.group(2)
        return names.get(m.group(1),'?')
    return s
for line in open(f):
    if line.startswith('fn='): nm(line[3:].strip())
    elif line.startswith('cfn='): cfn=nm(line[4:].strip())
    elif line.startswith('calls='): calls[cfn]+=int(line[6:].split()[0])
for k,v in sorted(calls.items(),key=lambda x:-x[1]):
    if ('sudoku_engine' in k and 'stats' not in k and 'grid::' not in k) or 'memcpy' in k or 'memset' in k:
        s=re.sub(r'<sudoku_engine::apex::ApexWith<sudoku_engine::apex::front::Y2P, 4> as sudoku_engine::Solver>','Apex',k)
        print(f'{v/div:8.4f}  {s[:110]}')
