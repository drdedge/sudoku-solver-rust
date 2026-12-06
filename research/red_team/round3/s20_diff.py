import json,collections
import os
R=os.path.join(os.path.dirname(os.path.abspath(__file__)),'..','..','..','bench','results','')
for f in ('differential.jsonl','differential_apex.jsonl','differential_wasm.jsonl','differential_apex_5a4cb00.jsonl'):
    rows=[json.loads(l) for l in open(R+f) if l.strip()]
    print('==',f,len(rows))
    keys=collections.Counter()
    for r in rows: keys.update(r.keys())
    print('  keys',dict(keys))
    r0=dict(rows[0])
    for k in list(r0):
        if isinstance(r0[k],(dict,list)) and len(json.dumps(r0[k]))>300: r0[k]=json.dumps(r0[k])[:300]
    print('  ex',json.dumps(r0)[:1200])
