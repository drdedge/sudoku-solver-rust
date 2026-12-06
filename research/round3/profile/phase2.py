# phase2.py file.cg.pkl div [-v]
import sys,pickle,re,collections
cost,chains,other=pickle.load(open(sys.argv[1],'rb')); div=float(sys.argv[2]); verbose='-v' in sys.argv
def clean(f):
    for _ in range(6): f=re.sub(r'<[^<>]*>','',f)
    f=re.sub(r'\{closure#\d+\}','closure',f)
    return f
R=[ # (file, short-name regex, phase)
 ('apex/cells.rs',r'^load$','1 parse'), ('apex/front.rs',r'^(slices|bands_x)$','1 parse'),
 ('apex/cells.rs',r'^save$','8 output'), ('apex/front.rs',r'^(format|slice_words)$','8 output'),
 ('tdoku/mod.rs',r'^extract_solution','8 output'),
 ('apex/cells.rs',r'^clue_count','2 clue count'),
 ('apex/cells.rs',r'^(to_boards|decided_words|row_bits|pack2|pair_bits)$','5 handover: cells->Boards'),
 ('apex/cells.rs',r'^(logic|transversal|left|right)$','3 S1 cm logic'),
 ('apex/cells.rs',r'^fixed_consistent','3 S1 cm consistency'),
 ('apex/cells.rs',r'^(front|front_with)$','3 S1 cm sweeps'),
 ('apex/front.rs',r'^root$','3 S1 rounds: root'),
 ('apex/front.rs',r'^store$','5 handover: Node::store'),
 ('apex/front.rs',r'apply','3 S1 rounds: apply'),('apex/front.rs',r'^band_(logic|a|b)$','3 S1 rounds: band_logic'),
 ('apex/front.rs',r'complete','3 S1 rounds: complete'),
 ('apex/front.rs',r'^(run|run_root|rounds|counts)$','3 S1 rounds: bookkeeping'),
 ('apex/jcz.rs',r'^from_boards$','5 handover: jcz from_boards'),
 ('apex/jcz.rs',r'^(guess_pair|guess_cell)$','6 S2 jcz guess'),
 ('apex/jcz.rs',r'^(full_update|update_all|update_subband|sweep_band|naked_singles|shrink_band|expand|is_solved)$','6 S2 jcz propagation'),
 ('apex/jcz.rs',r'','6 S2 jcz other'),
 ('apex/mod.rs',r'^run_jcz','6 S2 jcz glue/output'),
 ('tdoku/inject.rs',r'','5 handover: inject'),
 ('tdoku/mod.rs',r'^new$','5 handover: State::new'),
 ('tdoku/search.rs',r'^weight_of','7 S3 root weight'),
 ('tdoku/template.rs',r'','7 S3 template'),
 ('tdoku/volume.rs',r'','7 S3 chooser volume'),('tdoku/search.rs',r'^choose_volume','7 S3 chooser volume'),
 ('tdoku/mod.rs',r'^choose_band_and_value_to_branch','7 S3 chooser cheap'),
 ('tdoku/mod.rs',r'^box_restrict','7 S3 box_restrict'),('tdoku/mod.rs',r'^band_eliminate','7 S3 band_eliminate'),
 ('tdoku/search.rs',r'^branch','7 S3 branch (state copy etc)'),
 ('tdoku/search.rs',r'^found','7 S3 found (solution copy)'),
 ('tdoku/search.rs',r'^(count_solutions|use_volume)','7 S3 count_solutions glue'),
 ('tdoku/search.rs',r'','7 S3 solve_boards glue'),
 ('apex/cells.rs',r'^solve$','4 dispatch/gates (cells::solve)'),('apex/mod.rs',r'','4 dispatch/gates (mod.rs)'),
 ('engine/src',r'','4 engine other'),
 ('bench/src/lib.rs',r'^solve$','9 harness adapter'),
]
RC=[(f,re.compile(a),b) for f,a,b in R]
by=collections.Counter(); detail=collections.defaultdict(collections.Counter)
for a,c in cost.items():
    ch=chains.get(a,[]); pick=None
    if not any(('engine/src' in l) or ('bench/src/lib.rs:5' in l) for _,l in ch): 
        by['~harness (excluded)']+=c; continue
    for func,loc in ch:
        sn=clean(func).rstrip(':').split('::')[-1].strip()
        for fl,rx,ph in RC:
            if rx.pattern=='' and fl in ('engine/src',): continue
            if fl in loc and rx.search(sn): pick=ph; break
        if pick: break
    if pick is None:
        for func,loc in ch:
            for fl,rx,ph in RC:
                if rx.pattern=='' and fl in loc: pick=ph; break
            if pick: break
    if pick is None: pick='9 other:'+clean(ch[-1][0])[-40:]
    by[pick]+=c
    if verbose: detail[pick][(ch[0][0][:20]+'@'+ch[0][1].split('/')[-1] if ch else '?')]+=c
for k,v in other.items():
    if 'mem' in k: by['~lib (not in total):'+k[:30]]+=v
tot=sum(v for k,v in by.items() if not k.startswith('~'))
print(f'total attributed {tot/div:.0f}')
for k in sorted(by):
    if by[k]/div>=3:
        print(f'{by[k]/div:9.0f}  {k}', ('   '+', '.join(f'{l}:{x/div:.0f}' for l,x in detail[k].most_common(4))) if verbose else '')
