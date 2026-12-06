"""Counting build (experiment only, never committed): make `nodes` count something else in stage 3.
usage: patch_cnt.py <worktree root> ent|vc
  ent: entries of the search function (= calls the chooser would get if it ran at every entry)
  vc:  calls of the volume chooser under the engine's rule
Revert with `git checkout engine/src/tdoku/search.rs`."""
import sys
root, mode = sys.argv[1], sys.argv[2]
p = root + '/engine/src/tdoku/search.rs'
s = open(p).read()
def rep(s, a, b):
    assert s.count(a) == 1, a[:60]
    return s.replace(a, b, 1)
s = rep(s, '''        self.nodes += 1;
        self.stats.branch_nodes += 1;''', '''        self.nodes += 1;''')
if mode == 'ent':
    s = rep(s, '''    fn count_solutions(&mut self, state: &mut State) {
''', '''    fn count_solutions(&mut self, state: &mut State) {
        self.stats.branch_nodes += 1;
''')
else:
    s = rep(s, '''        if self.use_volume(state) {
''', '''        if self.use_volume(state) {
            self.stats.branch_nodes += 1;
''')
open(p, 'w').write(s)
