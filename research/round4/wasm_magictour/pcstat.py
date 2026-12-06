"""Summarise a `node --print-wasm-code` dump: per function x86 instruction count, calls, opcode mix.
usage: pcstat.py dump.txt [name substring ...]"""
import sys, re, collections
txt = open(sys.argv[1], errors='replace').read()
blocks = txt.split('--- WebAssembly code ---')
pat = re.compile(r'^0x[0-9a-f]+\s+[0-9a-f]+\s+([0-9a-f]+)\s+(REX\.W |lock )?(\S+)(.*)$')
want = sys.argv[2:]
for b in blocks[1:]:
    m = re.search(r'name: (\S+)', b)
    if not m:
        continue
    name = m.group(1)
    if want and not any(w in name for w in want):
        continue
    ops = collections.Counter()
    n = 0
    calls = 0
    stack_ld = stack_st = 0
    for l in b.split('\n'):
        mm = pat.match(l)
        if not mm:
            continue
        op = mm.group(3)
        rest = mm.group(4)
        ops[op] += 1
        n += 1
        if op == 'call':
            calls += 1
        if op.startswith('vmov') or op.startswith('mov'):
            if re.search(r',\[r[bs]p', rest):
                stack_ld += 1
            if re.search(r'^\s*\[r[bs]p', rest):
                stack_st += 1
    size = re.search(r'Body \(size = (\d+)', b)
    print(f"{name[-70:]}: {n} instr, {size.group(1) if size else '?'} bytes, calls {calls}, stack loads {stack_ld}, stack stores {stack_st}")
    if want:
        print('   ', ops.most_common(45))
