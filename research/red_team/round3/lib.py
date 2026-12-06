import json, os, collections
R=os.path.join(os.path.dirname(os.path.abspath(__file__)),'..','..','..','bench','results')
OWN={'apex','tdoku_port','tdoku_volume','faithful'}
def load(name):
    p=os.path.join(R,name)
    return [json.loads(l) for l in open(p) if l.strip()]
CONDS={'tuned':'native_quick_tuned','permuted':'native_quick_tuned_permuted','portable':'native_quick_portable','full':'native_full_tuned'}
def rounds(cond):
    b=CONDS[cond]
    return [load(b+s+'.jsonl') for s in ('','_r2','_r3')]
DS=['puzzles0_kaggle','puzzles1_unbiased','puzzles2_17_clue','puzzles3_magictour_top1465','puzzles4_forum_hardest_1905','puzzles5_forum_hardest_1905_11+','puzzles6_forum_hardest_1106','puzzles7_serg_benchmark','puzzles8_gen_puzzles']
def short(d): return d.split('_',1)[1]
