# attr2.py callgrind.out binary div -> pickle (cost per addr in competitors, other-object costs by fn) + chains
import sys,re,subprocess,collections,pickle
f,binary,div=sys.argv[1],sys.argv[2],float(sys.argv[3])
names={}; cost=collections.Counter(); other=collections.Counter(); fn=''; ob=''
skipnext=False; last_addr=0
def nm(kind,s):
    m=re.match(r'\((\d+)\)(?: (.*))?',s)
    if m:
        k=(kind,m.group(1))
        if m.group(2) is not None: names[k]=m.group(2)
        return names.get(k,'?')
    return s
for line in open(f):
    line=line.rstrip('\n')
    if not line: continue
    if line.startswith('fn='): fn=nm('fn',line[3:]); continue
    if line.startswith('ob='): ob=nm('ob',line[3:]); continue
    if line.startswith(('fl=','fi=','fe=')): nm('fl',line[3:]); continue
    if line.startswith(('cfi=','cfl=')): nm('fl',line[4:]); continue
    if line.startswith('cob='): nm('ob',line[4:]); continue
    if line.startswith('cfn='): nm('fn',line[4:]); continue
    if line.startswith('calls='): skipnext=True; continue
    c=line[0]
    if c in '0123456789+-*':
        parts=line.split(); a=parts[0]
        if a.startswith('0x'): addr=int(a,16)
        elif a.startswith('+'): addr=last_addr+int(a[1:],16) if a[1:].startswith('0x') else last_addr+int(a[1:])
        elif a.startswith('-'): addr=last_addr-(int(a[1:],16) if a[1:].startswith('0x') else int(a[1:]))
        elif a=='*': addr=last_addr
        else: addr=int(a)
        last_addr=addr
        if skipnext: skipnext=False; continue
        if len(parts)<3: continue
        if 'competitors' not in ob: other[fn]+=int(parts[2]); continue
        cost[addr]+=int(parts[2])
addrs=sorted(cost)
out=subprocess.run(['addr2line','-a','-i','-f','-C','-e',binary]+[hex(a) for a in addrs],capture_output=True,text=True).stdout.splitlines()
chains={}; cur=None; i=0
while i<len(out):
    l=out[i]
    if l.startswith('0x') and len(l)>2 and all(ch in '0123456789abcdefx' for ch in l):
        cur=int(l,16); chains[cur]=[]; i+=1; continue
    chains[cur].append((l,out[i+1] if i+1<len(out) else '?')); i+=2
pickle.dump((dict(cost),chains,dict(other)),open(f+'.pkl','wb'))
