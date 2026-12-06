"""Assemble WASM_MAGICTOUR.md from report.tmpl.md: lines `@@piv <args>` become the table printed by
piv.py (run in the results directory), `@@run <command>` the output of that command.
usage: mkreport.py <template> <results dir> <out.md>"""
import sys, subprocess, shlex, os
tmpl, res, out = sys.argv[1:4]
here = os.path.dirname(os.path.abspath(__file__))
o = []
for line in open(tmpl):
    if line.startswith('@@piv '):
        r = subprocess.run([sys.executable, os.path.join(here, 'piv.py')] + shlex.split(line[6:]), cwd=res, capture_output=True, text=True)
        if r.returncode:
            sys.exit(f"{line}\n{r.stderr}")
        t = r.stdout.rstrip('\n').split('\n')
        o.append('\n'.join(t[:-2]) + '\n')
    elif line.startswith('@@run '):
        r = subprocess.run(line[6:], cwd=res, shell=True, capture_output=True, text=True)
        if r.returncode:
            sys.exit(f"{line}\n{r.stderr}")
        o.append(r.stdout)
    else:
        o.append(line)
open(out, 'w').write(''.join(o))
