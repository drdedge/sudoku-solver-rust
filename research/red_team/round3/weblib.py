import json,collections
import os
RAW=os.path.join(os.path.dirname(os.path.abspath(__file__)),'..','..','..','bench','results','raw','')
WDS=['puzzles0_kaggle','puzzles2_17_clue','puzzles3_magictour_top1465','puzzles5_forum_hardest_1905_11+','puzzles6_forum_hardest_1106']
def loadweb(b):
    return json.load(open(RAW+'web_%s.json'%b))
def sha(r): return ((r.get('adapterNotes') or {}).get('wasmSha256') or '')
