//! Idea 1, cheap version: the same single-digit template closure as `tmpl1`, computed
//! through the product structure instead of enumerating templates.
//!
//! A template is (p0,p1,p2,q0,q1,q2): one row permutation per horizontal band and one
//! column permutation per stack. Given the three row permutations, the three stacks are
//! independent: stack j admits the column permutations compatible with all three of its
//! boxes. So at most 6^3 = 216 row triples are visited, each with one AND of three packed
//! 6-bit sets, instead of up to 46,656 templates. Digits whose candidate cells did not
//! change since the parent node's fixpoint are skipped.
//!
//! The fixpoint is identical to `tmpl1`'s, so node counts must match it exactly.
use crate::tmpl::Work;
use sudoku_engine::tdoku::lab::LabState;
use sudoku_engine::{Solver, Stats};

const PERM: [[usize; 3]; 6] = [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]];

struct Tables {
    /// rc[i][row bits of a box] = column permutations q (6 bits) with bit q(i) in the row bits
    rc: [[u8; 8]; 3],
    /// sc[i][set of q] = { q(i) } as 3 bits
    sc: [[u8; 64]; 3],
    /// (box, position) of every cell
    cell_box: [(u8, u8); 81],
}

fn tables() -> Tables {
    let mut t = Tables { rc: [[0; 8]; 3], sc: [[0; 64]; 3], cell_box: [(0, 0); 81] };
    for i in 0..3 {
        for bits in 0..8usize {
            for q in 0..6 {
                if bits >> PERM[q][i] & 1 != 0 {
                    t.rc[i][bits] |= 1 << q;
                }
            }
        }
        for set in 0..64usize {
            for q in 0..6 {
                if set >> q & 1 != 0 {
                    t.sc[i][set] |= 1 << PERM[q][i];
                }
            }
        }
    }
    for r in 0..9 {
        for c in 0..9 {
            t.cell_box[r * 9 + c] = ((r / 3 * 3 + c / 3) as u8, (r % 3 * 3 + c % 3) as u8);
        }
    }
    t
}

#[inline(always)]
fn has_zero_byte(w: u32) -> bool {
    w.wrapping_sub(0x0001_0101) & !w & 0x0080_8080 != 0
}

/// `m[box]` = 9-bit set of positions (minirow*3 + minicol) where the digit is a candidate.
/// Writes the positions that lie on some template. False if there is no template.
#[inline]
fn digit_closure(t: &Tables, m: &[u16; 9], cover: &mut [u16; 9], w: &mut Work) -> bool {
    let mut c = [[0u32; 6]; 3];
    for i in 0..3 {
        for p in 0..6 {
            let mut x = 0u32;
            for j in 0..3 {
                let rowbits = (m[i * 3 + j] >> (3 * PERM[p][j])) & 7;
                x |= (t.rc[i][rowbits as usize] as u32) << (8 * j);
            }
            c[i][p] = x;
        }
    }
    let mut acc = [[0u32; 6]; 3];
    let mut any = false;
    for p0 in 0..6 {
        let w0 = c[0][p0];
        if has_zero_byte(w0) {
            continue;
        }
        for p1 in 0..6 {
            let w1 = w0 & c[1][p1];
            if has_zero_byte(w1) {
                continue;
            }
            for p2 in 0..6 {
                let w2 = w1 & c[2][p2];
                if has_zero_byte(w2) {
                    continue;
                }
                w.templates_seen += 1; // live row triples, not templates
                acc[0][p0] |= w2;
                acc[1][p1] |= w2;
                acc[2][p2] |= w2;
                any = true;
            }
        }
    }
    if !any {
        return false;
    }
    for i in 0..3 {
        for p in 0..6 {
            let a = acc[i][p];
            if a == 0 {
                continue;
            }
            for j in 0..3 {
                cover[i * 3 + j] |= (t.sc[i][(a >> (8 * j) & 63) as usize] as u16) << (3 * PERM[p][j]);
            }
        }
    }
    true
}

type Masks = [[u16; 9]; 9];

/// Template closure to a fixpoint. `prev` = masks at the parent's fixpoint; `out` = masks at
/// this fixpoint. Returns (consistent, changed anything).
fn closure(t: &Tables, s: &mut LabState, prev: &Masks, out: &mut Masks, w: &mut Work) -> (bool, bool) {
    w.closures += 1;
    let mut known = *prev;
    let mut any_change = false;
    loop {
        let cells = s.cells();
        let mut m = [[0u16; 9]; 9];
        for cell in 0..81 {
            let (bx, pos) = t.cell_box[cell];
            let mut x = cells[cell];
            while x != 0 {
                let d = x.trailing_zeros() as usize;
                x &= x - 1;
                m[d][bx as usize] |= 1 << pos;
            }
        }
        let mut changed = false;
        for d in 0..9 {
            if m[d] == known[d] {
                continue;
            }
            w.digit_enums += 1;
            let mut cover = [0u16; 9];
            if !digit_closure(t, &m[d], &mut cover, w) {
                return (false, true);
            }
            for b in 0..9 {
                let mut dead = m[d][b] & !cover[b];
                while dead != 0 {
                    let pos = dead.trailing_zeros() as usize;
                    dead &= dead - 1;
                    let cell = (b / 3 * 3 + pos / 3) * 9 + b % 3 * 3 + pos % 3;
                    w.elims += 1;
                    if !s.restrict_cell(cell, !(1u16 << d)) {
                        return (false, true);
                    }
                    changed = true;
                }
            }
            if changed {
                break; // the other digits' masks are stale
            }
            known[d] = m[d];
        }
        if !changed {
            *out = known;
            return (true, any_change);
        }
        any_change = true;
    }
}

pub struct TmplP {
    t: Tables,
    stats: Stats,
    limit: u32,
    count: u32,
    first: Option<LabState>,
    work: Work,
}

impl TmplP {
    pub fn new() -> Self {
        TmplP { t: tables(), stats: Stats::default(), limit: 1, count: 0, first: None, work: Work::default() }
    }
    fn search(&mut self, s: &mut LabState, prev: &Masks) {
        let mut choice = s.default_choice();
        let mut cur = [[0u16; 9]; 9];
        if choice.is_some() {
            let (ok, changed) = closure(&self.t, s, prev, &mut cur, &mut self.work);
            if !ok {
                return;
            }
            if changed {
                choice = s.default_choice();
            }
        }
        let Some((band, bit)) = choice else {
            self.count += 1;
            if self.first.is_none() {
                self.first = Some(*s);
            }
            return;
        };
        self.stats.branch_nodes += 1;
        let mut left = *s;
        self.stats.candidates_tried += 1;
        if left.decide_band(band, bit, true) {
            self.search(&mut left, &cur);
            if self.count == self.limit {
                return;
            }
        }
        self.stats.candidates_tried += 1;
        if s.decide_band(band, bit, false) {
            self.search(s, &cur);
        }
    }
}

impl Solver for TmplP {
    fn name(&self) -> &'static str {
        "tmplp"
    }
    fn solve(&mut self, puzzle: &[u8; 81], limit: u32, solution: &mut [u8; 81]) -> u32 {
        (self.limit, self.count, self.first) = (limit, 0, None);
        if let Some(mut s) = LabState::from_puzzle(puzzle) {
            self.search(&mut s, &[[0u16; 9]; 9]);
        }
        if let Some(f) = &self.first {
            *solution = f.solution();
        }
        self.count
    }
    fn stats(&self) -> Stats {
        self.stats
    }
    fn reset_stats(&mut self) {
        self.stats = Stats::default();
    }
}

impl Drop for TmplP {
    fn drop(&mut self) {
        if std::env::var("TMPL_WORK").is_ok() {
            let w = &self.work;
            eprintln!("tmplp: closures {} digit_closures {} live_row_triples {} eliminations {}", w.closures, w.digit_enums, w.templates_seen, w.elims);
        }
    }
}

/// Composition test: lookahead branching (same rule as the engine's `lab_la<scope>a`:
/// probe both arms of every 2-configuration (band, digit) option of tdoku's chosen band
/// [scope 1] or of all bands [scope 2], force failed literals, branch on the option with
/// the largest product of eliminations), with or without the template closure at every
/// node. Stats: branch_nodes = real branches; candidates_tried = propagations (probe arms).
pub struct LaT {
    name: &'static str,
    t: Tables,
    scope: u8,
    tmpl: bool,
    stats: Stats,
    limit: u32,
    count: u32,
    first: Option<LabState>,
    work: Work,
}

impl LaT {
    pub fn new(name: &'static str, scope: u8, tmpl: bool) -> Self {
        LaT { name, t: tables(), scope, tmpl, stats: Stats::default(), limit: 1, count: 0, first: None, work: Work::default() }
    }
    fn search(&mut self, s: &mut LabState, prev: &Masks) {
        let mut cur = *prev;
        let mut opts = Vec::with_capacity(64);
        'restart: loop {
            let Some((band, bit)) = s.default_choice() else {
                self.count += 1;
                if self.first.is_none() {
                    self.first = Some(*s);
                }
                return;
            };
            if self.tmpl {
                let mut out = [[0u16; 9]; 9];
                let (ok, changed) = closure(&self.t, s, &cur, &mut out, &mut self.work);
                if !ok {
                    return;
                }
                cur = out;
                if changed {
                    continue 'restart;
                }
            }
            opts.clear();
            if self.scope == 1 {
                s.band_options(band, &mut opts);
                opts.retain(|o| o.2 == 2);
                if opts.is_empty() {
                    opts.push((band, bit, 3));
                }
            } else {
                for b in 0..6 {
                    s.band_options(b, &mut opts);
                }
                if opts.iter().any(|o| o.2 == 2) {
                    opts.retain(|o| o.2 == 2);
                }
            }
            let w0 = s.weight();
            let mut best: Option<(u64, LabState, LabState)> = None;
            for &(b, bit, _) in opts.iter() {
                let (mut l, mut r) = (*s, *s);
                self.stats.candidates_tried += 2;
                let ok_l = l.decide_band(b, bit, true);
                let ok_r = r.decide_band(b, bit, false);
                match (ok_l, ok_r) {
                    (false, false) => return,
                    (true, false) => {
                        *s = l;
                        continue 'restart;
                    }
                    (false, true) => {
                        *s = r;
                        continue 'restart;
                    }
                    (true, true) => {
                        let (dl, dr) = ((w0 - l.weight()) as u64, (w0 - r.weight()) as u64);
                        let sc = (dl + 1) * (dr + 1);
                        if best.as_ref().map_or(true, |x| sc > x.0) {
                            best = Some((sc, l, r));
                        }
                    }
                }
            }
            let (_, mut l, mut r) = best.unwrap();
            self.stats.branch_nodes += 1;
            self.search(&mut l, &cur);
            if self.count == self.limit {
                return;
            }
            self.search(&mut r, &cur);
            return;
        }
    }
}

impl Solver for LaT {
    fn name(&self) -> &'static str {
        self.name
    }
    fn solve(&mut self, puzzle: &[u8; 81], limit: u32, solution: &mut [u8; 81]) -> u32 {
        (self.limit, self.count, self.first) = (limit, 0, None);
        if let Some(mut s) = LabState::from_puzzle(puzzle) {
            self.search(&mut s, &[[0u16; 9]; 9]);
        }
        if let Some(f) = &self.first {
            *solution = f.solution();
        }
        self.count
    }
    fn stats(&self) -> Stats {
        self.stats
    }
    fn reset_stats(&mut self) {
        self.stats = Stats::default();
    }
}

impl Drop for LaT {
    fn drop(&mut self) {
        if std::env::var("TMPL_WORK").is_ok() && self.tmpl {
            let w = &self.work;
            eprintln!("{}: closures {} digit_closures {} eliminations {}", self.name, w.closures, w.digit_enums, w.elims);
        }
    }
}
