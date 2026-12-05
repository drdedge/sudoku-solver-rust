#!/usr/bin/env python3
"""Dynamic instruction mix of the solver: run callgrind --dump-instr=yes, join per-address
self cost with objdump, classify each executed instruction.
usage: instr_classes.py <binary> <solver> <dataset> <limit> <n> <symbol-regex>
Classes: simd (v* / k* ops incl. loads/stores of vectors), call/ret, push/pop,
branch (jcc/jmp), bounds-check compare feeding a panic branch is counted under 'cmp/test',
scalar mov/lea/arith = index and table address arithmetic."""
import subprocess, sys, re, collections, os, tempfile
binary, solver, ds, limit, n, symre = sys.argv[1:7]
out = tempfile.mktemp(prefix="cg_", dir=os.environ.get("TMPDIR", "/tmp/claude-0/s/643369357025/scratchpad"))
subprocess.run(["taskset", "-c", "0-2", "valgrind", "--tool=callgrind", "--dump-instr=yes", "--compress-pos=no", "--compress-strings=no",
                f"--callgrind-out-file={out}", binary, "solve", "--solver", solver, "--dataset", ds, "--limit", limit, "--quiet", "--n", n],
               stderr=subprocess.DEVNULL, check=True)
cost = collections.Counter(); fn = None; skip = False; obj = None
for line in open(out):
    if line.startswith("fn="): fn = line[3:].strip(); continue
    if line.startswith("ob="): obj = line[3:].strip(); continue
    if line.startswith("calls="): skip = True; continue
    m = re.match(r"(0x[0-9a-f]+) \S+ (\d+)", line) or re.match(r"(0x[0-9a-f]+) (\d+)", line)
    if not m: continue
    if skip: skip = False; continue          # inclusive cost line of a call
    if fn and re.search(symre, fn) and obj and obj.endswith(os.path.basename(binary)):
        cost[int(m.group(1), 16)] += int(m.group(2))
os.unlink(out)
dis = subprocess.run(["objdump", "-d", "--no-show-raw-insn", binary], capture_output=True, text=True).stdout
ops = {}
for line in dis.splitlines():
    m = re.match(r"\s+([0-9a-f]+):\s+(\S+)\s*(.*)", line)
    if m: ops[int(m.group(1), 16)] = (m.group(2), m.group(3))
# valgrind loads PIE at 0x108000 + file offset?  find the load bias by matching the most common offset
bias = 0
if not any(a in ops for a in list(cost)[:50]):
    for b in (0x108000, 0x109000, 0x400000, 0x4000000):
        if sum(1 for a in cost if a - b in ops) > len(cost) * 0.9: bias = b; break
cls = collections.Counter(); total = 0
def classify(op, rest):
    if op.startswith("v") or op.startswith("k") and op != "kmov": 
        if op.startswith("vmov") and "(%rsp" in rest: return "simd stack spill/reload"
        if op == "vzeroupper": return "vzeroupper"
        return "simd"
    if op in ("call", "ret") or op.startswith("call") or op.startswith("ret"): return "call/ret"
    if op in ("push", "pop"): return "push/pop"
    if op.startswith("j"): return "branch"
    if op in ("cmp", "test"): return "cmp/test"
    if op.startswith("nop") or op in ("data16", "cs", "xchg"): return "nop"
    return "scalar (mov/lea/shift/arith/tzcnt)"
for a, c in cost.items():
    op, rest = ops.get(a - bias, ("?", ""))
    cls[classify(op, rest)] += c; total += c
print(f"{solver} {os.path.basename(ds)} limit{limit} n={n}: {total} instructions in functions matching /{symre}/ ({total/int(n):.0f}/puzzle), load bias {bias:#x}")
for k, v in cls.most_common(): print(f"  {k:36s} {v:12d} {100*v/total:5.1f}%")
