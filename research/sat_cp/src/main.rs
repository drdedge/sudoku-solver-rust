//! SAT/CP prototypes on top of tdoku's propagation (`LabState`, the Rust port of tdoku's
//! DPLL-triad solver; tdoku is (c) 2019 Tom Dillon, BSD-2-Clause).
//!
//! Everything here is a measuring instrument, not a contestant:
//!   * `search_p`  chronological DFS with optional failed-literal probing / dilemma rule /
//!                 extra propagation (Hall sets = all-different GAC) / wdeg-style weights;
//!   * `search_cd` DFS with conflict sets: conflict-directed backjumping and nogood
//!                 learning. Conflict analysis is done by an ORACLE (replay from the root
//!                 with greedy deletion), so its node counts are an upper bound on what an
//!                 implication-graph CDCL over the same decision literals could achieve,
//!                 and its cost is not counted.
//! Stats: `branch_nodes` = real binary branches; `candidates_tried` = band-decision
//! propagations performed by the search itself (probe arms + branch arms; oracle replays
//! and extra cell restrictions are excluded and reported separately with SC_STATS=1).
use std::sync::OnceLock;
use sudoku_engine::tdoku::lab::LabState;
use sudoku_engine::{Solver, Stats};

// ---------------------------------------------------------------------------------------
// Raw access to a band's pending eliminations. LabState has no public "eliminate this
// configuration" call, and research crates may not edit the engine, so the two 16-byte
// vectors of each band are located by a start-up self-test and written directly; the
// public `decide_band(band, 0, true)` then runs tdoku's band propagation on them.
// ---------------------------------------------------------------------------------------
const SZ: usize = std::mem::size_of::<LabState>();
struct Layout {
    elim_off: [usize; 6],
    cell_off: [u16; 81], // byte offset of each cell's candidate lane
}
static LAYOUT: OnceLock<Layout> = OnceLock::new();

fn bytes(s: &LabState) -> &[u8; SZ] {
    unsafe { &*(s as *const LabState as *const [u8; SZ]) }
}
fn bytes_mut(s: &mut LabState) -> &mut [u8; SZ] {
    unsafe { &mut *(s as *mut LabState as *mut [u8; SZ]) }
}

fn layout() -> &'static Layout {
    LAYOUT.get_or_init(|| {
        let p: &[u8; 81] = b"8..........36......7..9.2...5...7.......457.....1...3...1....68..85...1..9....4..";
        let s = LabState::from_puzzle(p).expect("self-test puzzle");
        let raw = bytes(&s);
        let mut elim_off = [0usize; 6];
        for band in 0..6 {
            let c = s.band_configurations(band);
            let mut pat = [0u8; 12];
            for i in 0..6 {
                pat[2 * i..2 * i + 2].copy_from_slice(&c[i].to_le_bytes());
            }
            let hits: Vec<usize> = (0..SZ / 16).map(|k| k * 16).filter(|&o| raw[o..o + 12] == pat).collect();
            assert!(hits.len() == 1, "layout probe: band {band} matched {} offsets", hits.len());
            elim_off[band] = hits[0] ^ 16;
        }
        // the nine 32-byte box vectors occupy the other 288 bytes
        let band_lo = elim_off.iter().map(|o| o & !31).min().unwrap();
        let box_base = if band_lo == 0 { 192 } else { 0 };
        let mut cell_off = [0u16; 81];
        let cells = s.cells();
        for c in 0..81 {
            let (bx, elem) = ((c / 27) * 3 + (c % 9) / 3, ((c / 9) % 3) * 4 + c % 3);
            let o = box_base + bx * 32 + elem * 2;
            assert!(u16::from_le_bytes([raw[o], raw[o + 1]]) == cells[c], "layout probe: cell {c}");
            cell_off[c] = o as u16;
        }
        let lay = Layout { elim_off, cell_off };
        // functional check: poking the first configuration of the default choice must
        // reproduce decide_band(.., false) exactly.
        let (band, bit) = s.default_choice().unwrap();
        let mut want = s;
        assert!(want.decide_band(band, bit, false));
        let mut got = s;
        let c = s.band_configurations(band);
        let lane = (0..6).find(|&i| c[i] & bit != 0).unwrap();
        let off = lay.elim_off[band] + lane * 2;
        let b = bytes_mut(&mut got);
        let v = u16::from_le_bytes([b[off], b[off + 1]]) | bit;
        b[off..off + 2].copy_from_slice(&v.to_le_bytes());
        assert!(got.decide_band(band, 0, true));
        assert!(got.cells() == want.cells() && got.cells() != s.cells(), "layout probe: functional check failed");
        for bd in 0..6 {
            assert!(got.band_configurations(bd) == want.band_configurations(bd));
        }
        lay
    })
}

#[inline(always)]
fn raw_cells(s: &LabState) -> [u16; 81] {
    let lay = layout();
    let b = bytes(s);
    let mut out = [0u16; 81];
    for c in 0..81 {
        let o = lay.cell_off[c] as usize;
        out[c] = u16::from_le_bytes([b[o], b[o + 1]]);
    }
    out
}

fn poke_elim(s: &mut LabState, band: usize, lane: usize, bits: u16) {
    let off = layout().elim_off[band] + lane * 2;
    let b = bytes_mut(s);
    let v = u16::from_le_bytes([b[off], b[off + 1]]) | bits;
    b[off..off + 2].copy_from_slice(&v.to_le_bytes());
}

/// A decision literal: "configuration `cfg` of (band, digit) holds" (pos) or "is eliminated".
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Lit {
    band: u8,
    digit: u8,
    cfg: u8,
    pos: bool,
}

impl Lit {
    fn negated(self) -> Lit {
        Lit { pos: !self.pos, ..self }
    }
    /// 1 = entailed by the state, 0 = refuted by the state, 2 = open.
    fn value(self, s: &LabState) -> u8 {
        let c = s.band_configurations(self.band as usize);
        let bit = 1u16 << self.digit;
        let present = c[self.cfg as usize] & bit != 0;
        if !present {
            return !self.pos as u8;
        }
        if c.iter().filter(|&&x| x & bit != 0).count() == 1 {
            return self.pos as u8;
        }
        2
    }
    /// Assert the literal and propagate. false = contradiction.
    fn assert(self, s: &mut LabState) -> bool {
        let band = self.band as usize;
        let c = s.band_configurations(band);
        let bit = 1u16 << self.digit;
        let present = c[self.cfg as usize] & bit != 0;
        let n = c.iter().filter(|&&x| x & bit != 0).count();
        if self.pos {
            if !present {
                return false;
            }
            if n == 1 {
                return true;
            }
            for j in 0..6 {
                if j != self.cfg as usize && c[j] & bit != 0 {
                    poke_elim(s, band, j, bit);
                }
            }
        } else {
            if !present {
                return true;
            }
            if n == 1 {
                return false;
            }
            poke_elim(s, band, self.cfg as usize, bit);
        }
        s.decide_band(band, 0, true)
    }
}

#[derive(Clone, Copy)]
struct Cfg {
    // ---- search_p ----
    scope: u8,      // 0 none, 1 chosen band's 2-config digits, 2 every 2-config (band,digit), 3 every option
    mode: u8,       // 0 restart after each failed literal (fixpoint), 1 single pass, 2 stop at first failed literal
    pick: bool,     // branch on the best-scoring probe (true) or keep tdoku's rule (false)
    dilemma: bool,  // intersect the consequences of the two arms (cell level)
    min_depth: u32, // probe only at depth >= min_depth
    max_depth: u32, // ... and depth < max_depth
    extra: u8,      // 0 none, 1 Hall sets of size 2/7 (naked+hidden pairs), 2 sizes 2,3,6,7, 3 all sizes (GAC), 4 GF(2) parity
    // ---- search_cd ----
    cd: bool,
    cbj: bool,
    learn: bool,
    // ---- both ----
    // 0 none; 1 bump the variable whose arm failed at once, 2 bump the minimised conflict set
    // (cd only), both scored n/(1+w); 3 and 4: same bumps, used only as a tie-break among equal n
    wmode: u8,
    // ---- randomised restarts (limit 1 only) ----
    restart: u32, // 0 = off, else first cutoff in branch nodes (x1.5 per restart)
    random: bool,
    xunits: u8, // extra propagation on: 0 all 27 units, 1 boxes only, 2 rows and columns only
    xsizes: u16, // if non-zero, overrides the Hall-set sizes (bit k = size k)
    xdepth: u32, // extra propagation only at depth < xdepth
    max_ng: u32, // learning: store only nogoods of at most this many literals (0 = no bound)
    // lazy global units (REAL, no oracle): when a decision literal fails for the lu-th time in
    // a puzzle (below the root), test it against the root (1 propagation); if it fails there
    // too it is false everywhere and is applied to every state the search resumes. 0 = off.
    lu: u32,
    lu_min_depth: u32,
    lu_gate: u64, // test only once this puzzle has used at least lu_gate branch nodes
    lu_pos_only: bool, // test only failed positive literals ("this configuration holds")
    // scoped lazy units (REAL, no oracle): when a decision literal fails again, test it on the
    // state of the deepest common ancestor of the two failure sites (1 propagation); if it
    // fails there it is false in that whole subtree and is applied to every state resumed
    // inside it. ls = 0 off; 1 on. ls_root: also test the first failure against the root.
    // ls_up: after a hit below the root, also try the root.
    ls: u8,
    ls_maxa: usize, // if < usize::MAX: only test (at the root) when the common ancestor is at level <= ls_maxa
    ls_pos_only: bool,
    ls_root: bool,
    ls_up: bool,
}

const BASE: Cfg = Cfg { scope: 0, mode: 0, pick: false, dilemma: false, min_depth: 0, max_depth: u32::MAX, extra: 0, cd: false, cbj: false, learn: false, wmode: 0, restart: 0, random: false, xunits: 0, xsizes: 0, xdepth: u32::MAX, max_ng: 0, lu: 0, lu_min_depth: 1, lu_pos_only: false, lu_gate: 0, ls: 0, ls_maxa: usize::MAX, ls_pos_only: false, ls_root: false, ls_up: false };

#[derive(Default)]
struct Extra {
    puzzles: u64,
    conflicts: u64,     // leaf conflicts analysed (cd)
    cs_size: u64,       // sum of minimised conflict-set sizes
    cs_depth: u64,      // sum of trail lengths at those conflicts
    backjumps: u64,     // right arms skipped by CBJ
    jump_levels: u64,   // levels skipped in total
    nogoods: u64,       // nogoods stored
    db_conflicts: u64,  // nodes refuted by a stored nogood (propagation alone saw no conflict)
    db_units: u64,      // literals forced by a stored nogood
    puzzles_with_hit: u64,
    failed_lits: u64,   // probing: failed literals found
    dilemma_hits: u64,  // probing: dilemma merges that removed something
    extra_restricts: u64, // cell restrictions made by the extra propagator / dilemma
    extra_fail: u64,    // nodes refuted by the extra propagator
    replays: u64,       // oracle replays
    restarts: u64,
    cs_hist: [u64; 6], // minimised conflict sets of size 1, 2, 3, 4, 5, 6+
    jump_hist: [u64; 4], // CBJ: backjumps over 1, 2, 3, 4+ levels
}

struct Sc {
    name: &'static str,
    cfg: Cfg,
    stats: Stats,
    limit: u32,
    count: u32,
    first: Option<LabState>,
    root: Option<LabState>,
    trail: Vec<Lit>,
    db: Vec<Vec<Lit>>,
    w: [[f32; 9]; 6],
    x: Extra,
    opts: Vec<(usize, u16, u32)>,
    replaying: bool,
    hit_this_puzzle: bool,
    globals: Vec<Lit>,
    facts: Vec<Vec<Lit>>,
    saved: Vec<LabState>,
    stamp: Vec<u32>,
    last_fail: Vec<(u32, Vec<u32>)>,
    puzzle_gen: u32,
    node_id: u32,
    kill: usize,
    nfacts: usize,
    fail_count: [u8; 648],
    dead: bool,
    lu_hist: [[u64; 2]; 24], // [depth bucket*2 + polarity][tests, hits]
    nodes0: u64,
    lu_tests: u64,
    lu_hits: u64,
    lu_applied: u64,
    rng: u64,
    budget: u64,
    aborted: bool,
}

const UNITS: [[usize; 9]; 27] = units();
const fn units() -> [[usize; 9]; 27] {
    let mut u = [[0usize; 9]; 27];
    let mut i = 0;
    while i < 9 {
        let mut j = 0;
        while j < 9 {
            u[i][j] = i * 9 + j;
            u[9 + i][j] = j * 9 + i;
            u[18 + i][j] = (i / 3) * 27 + (i % 3) * 3 + (j / 3) * 9 + j % 3;
            j += 1;
        }
        i += 1;
    }
    u
}

impl Sc {
    fn new(name: &'static str, cfg: Cfg) -> Self {
        layout();
        Sc { name, cfg, stats: Stats::default(), limit: 1, count: 0, first: None, root: None, trail: Vec::new(), db: Vec::new(), w: [[0.0; 9]; 6], x: Extra::default(), opts: Vec::with_capacity(64), replaying: false, hit_this_puzzle: false, globals: Vec::new(), facts: Vec::new(), saved: Vec::new(), stamp: Vec::new(), last_fail: vec![(0, Vec::new()); 648], puzzle_gen: 0, node_id: 0, kill: usize::MAX, nfacts: 0, fail_count: [0; 648], dead: false, nodes0: 0, lu_hist: [[0; 2]; 24], lu_tests: 0, lu_hits: 0, lu_applied: 0, rng: 0x9e3779b97f4a7c15, budget: u64::MAX, aborted: false }
    }

    fn rand(&mut self) -> u64 {
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 7;
        self.rng ^= self.rng << 17;
        self.rng
    }

    fn found(&mut self, s: &LabState) {
        self.count += 1;
        if self.first.is_none() {
            self.first = Some(*s);
        }
    }

    // ------------------------------------------------------------------ branching choice
    fn choose(&mut self, s: &LabState) -> Option<(usize, u16)> {
        let (dband, dbit) = s.default_choice()?;
        if self.cfg.random {
            // random 2-configuration digit of tdoku's band (or tdoku's own choice)
            self.opts.clear();
            s.band_options(dband, &mut self.opts);
            self.opts.retain(|o| o.2 == 2);
            if self.opts.is_empty() {
                return Some((dband, dbit));
            }
            let k = (self.rand() % self.opts.len() as u64) as usize;
            return Some((self.opts[k].0, self.opts[k].1));
        }
        if self.cfg.wmode == 0 {
            return Some((dband, dbit));
        }
        self.opts.clear();
        for b in 0..6 {
            s.band_options(b, &mut self.opts);
        }
        let tie = self.cfg.wmode >= 3;
        let score = move |w: &[[f32; 9]; 6], b: usize, bit: u16, n: u32| {
            let x = w[b][bit.trailing_zeros() as usize];
            if tie {
                n as f32 - 0.9 * (x / (1.0 + x))
            } else {
                n as f32 / (1.0 + x)
            }
        };
        let nd = self.opts.iter().find(|o| o.0 == dband && o.1 == dbit).map_or(2, |o| o.2);
        let mut best = (score(&self.w, dband, dbit, nd), dband, dbit);
        for &(b, bit, n) in &self.opts {
            let sc = score(&self.w, b, bit, n);
            if sc < best.0 {
                best = (sc, b, bit);
            }
        }
        Some((best.1, best.2))
    }

    // ------------------------------------------------------------------ extra propagation
    /// Gauss-Jordan elimination over GF(2) on the 324 exactly-one constraints read as
    /// parity equations (sum of the live candidates = 1), with solved cells substituted.
    /// Any variable the linear system determines is applied; 0 = 1 is a conflict.
    fn gf2_prop(&mut self, s: &mut LabState) -> bool {
        loop {
            let c = s.cells();
            let mut rows: Vec<[u64; 12]> = Vec::with_capacity(324);
            const RHS: u64 = 1 << 63; // in word 11 (variables use bits 0..729)
            let solved = |cell: usize| c[cell].count_ones() == 1;
            for cell in 0..81 {
                if solved(cell) {
                    continue;
                }
                let mut r = [0u64; 12];
                for d in 0..9 {
                    if c[cell] >> d & 1 == 1 {
                        let v = cell * 9 + d;
                        r[v / 64] |= 1 << (v % 64);
                    }
                }
                r[11] |= RHS;
                rows.push(r);
            }
            for unit in UNITS.iter() {
                for d in 0..9 {
                    let mut r = [0u64; 12];
                    let mut rhs = true;
                    for &cell in unit {
                        if c[cell] >> d & 1 == 1 {
                            if solved(cell) {
                                rhs = !rhs;
                            } else {
                                let v = cell * 9 + d;
                                r[v / 64] |= 1 << (v % 64);
                            }
                        }
                    }
                    if rhs {
                        r[11] |= RHS;
                    }
                    rows.push(r);
                }
            }
            let n = rows.len();
            let mut rank = 0;
            for cell in 0..81 {
                if solved(cell) {
                    continue;
                }
                for d in 0..9 {
                    if c[cell] >> d & 1 == 0 {
                        continue;
                    }
                    let v = cell * 9 + d;
                    let (wd, bt) = (v / 64, 1u64 << (v % 64));
                    let Some(p) = (rank..n).find(|&i| rows[i][wd] & bt != 0) else { continue };
                    rows.swap(rank, p);
                    let pr = rows[rank];
                    for i in 0..n {
                        if i != rank && rows[i][wd] & bt != 0 {
                            for k in 0..12 {
                                rows[i][k] ^= pr[k];
                            }
                        }
                    }
                    rank += 1;
                }
            }
            let mut nm = c;
            for r in rows.iter() {
                let rhs = r[11] & RHS != 0;
                let mut vars = 0;
                let mut var = 0;
                for k in 0..12 {
                    let w = if k == 11 { r[k] & !RHS } else { r[k] };
                    if w != 0 {
                        vars += w.count_ones();
                        var = k * 64 + w.trailing_zeros() as usize;
                    }
                }
                if vars == 0 && rhs {
                    return false;
                }
                if vars == 1 {
                    let (cell, d) = (var / 9, var % 9);
                    if rhs {
                        nm[cell] &= 1 << d;
                    } else {
                        nm[cell] &= !(1 << d);
                    }
                }
            }
            if nm == c {
                return true;
            }
            for i in 0..81 {
                if nm[i] != c[i] {
                    self.x.extra_restricts += 1;
                    if nm[i] == 0 || !s.restrict_cell(i, nm[i]) {
                        return false;
                    }
                }
            }
        }
    }

    /// Scalar naked + hidden pairs on the 27 units, written for speed (the Hall-set code
    /// above is written for generality). extra = 5: to a fixpoint; 6: one pass.
    fn fast_pairs(&mut self, s: &mut LabState) -> bool {
        loop {
            let c = s.cells();
            let mut n = c;
            let mut any = false;
            for unit in UNITS.iter() {
                let mut pos = [0u16; 9];
                let mut m = [0u16; 9];
                let mut biv = 0u32;
                for j in 0..9 {
                    let x = n[unit[j]];
                    m[j] = x;
                    if x.count_ones() == 2 {
                        biv |= 1 << j;
                    }
                    let mut t = x;
                    while t != 0 {
                        pos[t.trailing_zeros() as usize] |= 1 << j;
                        t &= t - 1;
                    }
                }
                // naked pairs
                let mut b = biv;
                while b != 0 {
                    let j = b.trailing_zeros() as usize;
                    b &= b - 1;
                    let mut b2 = b;
                    while b2 != 0 {
                        let k = b2.trailing_zeros() as usize;
                        b2 &= b2 - 1;
                        if m[k] == m[j] {
                            for o in 0..9 {
                                if o != j && o != k && n[unit[o]] & m[j] != 0 {
                                    n[unit[o]] &= !m[j];
                                    any = true;
                                }
                            }
                        }
                    }
                }
                // hidden pairs
                for d1 in 0..8 {
                    if pos[d1].count_ones() != 2 {
                        continue;
                    }
                    for d2 in d1 + 1..9 {
                        if pos[d2] == pos[d1] {
                            let keep = 1u16 << d1 | 1 << d2;
                            let mut t = pos[d1];
                            while t != 0 {
                                let j = t.trailing_zeros() as usize;
                                t &= t - 1;
                                if n[unit[j]] & !keep != 0 {
                                    n[unit[j]] &= keep;
                                    any = true;
                                }
                            }
                        }
                    }
                }
            }
            if !any {
                return true;
            }
            for i in 0..81 {
                if n[i] != c[i] {
                    self.x.extra_restricts += 1;
                    if n[i] == 0 || !s.restrict_cell(i, n[i]) {
                        return false;
                    }
                }
            }
            if self.cfg.extra == 6 {
                return true;
            }
        }
    }

    /// Second, leaner scalar naked + hidden pairs pass: unsolved cells only, digit-position
    /// masks built in one sweep, naked pairs from the list of bivalue cells.
    /// extra = 7: to a fixpoint; 8: one pass.
    fn fast_pairs2(&mut self, s: &mut LabState) -> bool {
        loop {
            let c = raw_cells(s);
            let mut pos = [[0u16; 9]; 27];
            let mut biv = [0u8; 81];
            let mut nb = 0;
            for cell in 0..81 {
                let x = c[cell];
                if x & x.wrapping_sub(1) == 0 {
                    continue;
                }
                let (r, cl) = (cell / 9, cell % 9);
                let (b, pb) = (18 + (r / 3) * 3 + cl / 3, (r % 3) * 3 + cl % 3);
                let mut t = x;
                while t != 0 {
                    let d = t.trailing_zeros() as usize;
                    t &= t - 1;
                    pos[r][d] |= 1 << cl;
                    pos[9 + cl][d] |= 1 << r;
                    pos[b][d] |= 1 << pb;
                }
                if x.count_ones() == 2 {
                    biv[nb] = cell as u8;
                    nb += 1;
                }
            }
            let mut n = c;
            let mut any = false;
            for i in 0..nb {
                let a = biv[i] as usize;
                for j in i + 1..nb {
                    let b = biv[j] as usize;
                    if c[a] != c[b] {
                        continue;
                    }
                    let m = c[a];
                    let (ra, ca, rb, cb) = (a / 9, a % 9, b / 9, b % 9);
                    let mut clear = |unit: &[usize; 9], n: &mut [u16; 81]| {
                        for &o in unit {
                            if o != a && o != b && n[o] & m != 0 {
                                n[o] &= !m;
                                any = true;
                            }
                        }
                    };
                    if ra == rb {
                        clear(&UNITS[ra], &mut n);
                    }
                    if ca == cb {
                        clear(&UNITS[9 + ca], &mut n);
                    }
                    if ra / 3 == rb / 3 && ca / 3 == cb / 3 {
                        clear(&UNITS[18 + (ra / 3) * 3 + ca / 3], &mut n);
                    }
                }
            }
            for u in 0..27 {
                let p = &pos[u];
                for d1 in 0..8 {
                    if p[d1].count_ones() != 2 {
                        continue;
                    }
                    for d2 in d1 + 1..9 {
                        if p[d2] == p[d1] {
                            let keep = 1u16 << d1 | 1 << d2;
                            let mut t = p[d1];
                            while t != 0 {
                                let j = t.trailing_zeros() as usize;
                                t &= t - 1;
                                let cell = UNITS[u][j];
                                if n[cell] & !keep != 0 {
                                    n[cell] &= keep;
                                    any = true;
                                }
                            }
                        }
                    }
                }
            }
            if !any {
                return true;
            }
            for i in 0..81 {
                if n[i] != c[i] {
                    self.x.extra_restricts += 1;
                    if n[i] == 0 || !s.restrict_cell(i, n[i]) {
                        return false;
                    }
                }
            }
            if self.cfg.extra == 8 {
                return true;
            }
        }
    }

    fn extra_prop(&mut self, s: &mut LabState) -> bool {
        if self.cfg.extra == 4 {
            return self.gf2_prop(s);
        }
        if self.cfg.extra >= 7 {
            return self.fast_pairs2(s);
        }
        if self.cfg.extra >= 5 {
            return self.fast_pairs(s);
        }
        let allowed: u16 = match self.cfg.extra {
            1 => 1 << 2 | 1 << 7,
            2 => 1 << 2 | 1 << 3 | 1 << 6 | 1 << 7,
            _ => 0x1fe,
        };
        let allowed = if self.cfg.xsizes != 0 { self.cfg.xsizes } else { allowed };
        let units: &[[usize; 9]] = match self.cfg.xunits {
            1 => &UNITS[18..27],
            2 => &UNITS[0..18],
            _ => &UNITS[..],
        };
        loop {
            let c = s.cells();
            let mut n = c;
            for unit in units.iter() {
                let mut un = [0u16; 512];
                for m in 1..512usize {
                    un[m] = un[m & (m - 1)] | n[unit[m.trailing_zeros() as usize]];
                }
                for m in 1..511usize {
                    let k = m.count_ones();
                    if allowed >> k & 1 == 0 {
                        continue;
                    }
                    let u = un[m];
                    let pc = u.count_ones();
                    if pc < k {
                        return false;
                    }
                    if pc == k {
                        for j in 0..9 {
                            if m >> j & 1 == 0 {
                                n[unit[j]] &= !u;
                            }
                        }
                    }
                }
            }
            if n == c {
                return true;
            }
            for i in 0..81 {
                if n[i] != c[i] {
                    self.x.extra_restricts += 1;
                    if n[i] == 0 || !s.restrict_cell(i, n[i]) {
                        return false;
                    }
                }
            }
        }
    }

    // ------------------------------------------------------------------ probing
    /// Err = node refuted. Ok(Some((band, bit, left, right))) = branch on this, arms ready.
    /// Ok(None) = no arms cached (state may have been tightened or solved).
    #[allow(clippy::type_complexity)]
    fn probe(&mut self, s: &mut LabState) -> Result<Option<(LabState, LabState)>, ()> {
        let mut opts: Vec<(usize, u16, u32)> = Vec::with_capacity(64);
        'restart: loop {
            let Some((dband, dbit)) = s.default_choice() else { return Ok(None) };
            opts.clear();
            match self.cfg.scope {
                1 => {
                    s.band_options(dband, &mut opts);
                    opts.retain(|o| o.2 == 2);
                    if opts.is_empty() {
                        opts.push((dband, dbit, 3));
                    }
                }
                _ => {
                    for b in 0..6 {
                        s.band_options(b, &mut opts);
                    }
                    if self.cfg.scope == 2 && opts.iter().any(|o| o.2 == 2) {
                        opts.retain(|o| o.2 == 2);
                    }
                }
            }
            let w0 = s.weight();
            let mut best: Option<(u64, LabState, LabState)> = None;
            let mut changed = false;
            for &(b, bit, _) in opts.iter() {
                if changed {
                    let c = s.band_configurations(b);
                    if c.iter().filter(|&&x| x & bit != 0).count() < 2 {
                        continue;
                    }
                }
                let mut l = *s;
                self.stats.candidates_tried += 1;
                let mut tightened = false;
                if !l.decide_band(b, bit, true) {
                    self.x.failed_lits += 1;
                    self.stats.candidates_tried += 1;
                    if !s.decide_band(b, bit, false) {
                        return Err(());
                    }
                    tightened = true;
                } else {
                    let mut r = *s;
                    self.stats.candidates_tried += 1;
                    if !r.decide_band(b, bit, false) {
                        self.x.failed_lits += 1;
                        *s = l;
                        tightened = true;
                    } else {
                        if self.cfg.dilemma {
                            let (cl, cr, cs) = (l.cells(), r.cells(), s.cells());
                            for i in 0..81 {
                                let u = cl[i] | cr[i];
                                if u & cs[i] != cs[i] {
                                    self.x.extra_restricts += 1;
                                    if !s.restrict_cell(i, u) {
                                        return Err(());
                                    }
                                    tightened = true;
                                }
                            }
                            if tightened {
                                self.x.dilemma_hits += 1;
                            }
                        }
                        if !tightened {
                            let (dl, dr) = ((w0 - l.weight()) as u64, (w0 - r.weight()) as u64);
                            let sc = if self.cfg.pick {
                                (dl + 1) * (dr + 1)
                            } else if (b, bit) == (dband, dbit) {
                                1
                            } else {
                                0
                            };
                            if sc > 0 && best.as_ref().map_or(true, |x| sc > x.0) {
                                best = Some((sc, l, r));
                            }
                        }
                    }
                }
                if tightened {
                    match self.cfg.mode {
                        0 => continue 'restart,
                        2 => return Ok(None),
                        _ => {
                            changed = true;
                            best = None;
                        }
                    }
                }
            }
            return Ok(best.map(|x| (x.1, x.2)));
        }
    }

    // ------------------------------------------------------------------ chronological DFS
    fn search_p(&mut self, s: &mut LabState, depth: u32) {
        // (never on a state that propagation alone has already solved)
        if self.cfg.extra != 0 && depth < self.cfg.xdepth && !s.is_solved() && !self.extra_prop(s) {
            self.x.extra_fail += 1;
            return;
        }
        if self.cfg.scope != 0 && depth >= self.cfg.min_depth && depth < self.cfg.max_depth {
            match self.probe(s) {
                Err(()) => return,
                Ok(Some((mut l, mut r))) => {
                    self.stats.branch_nodes += 1;
                    self.search_p(&mut l, depth + 1);
                    if self.count == self.limit || self.aborted {
                        return;
                    }
                    self.search_p(&mut r, depth + 1);
                    return;
                }
                Ok(None) => {}
            }
        }
        let Some((band, bit)) = self.choose(s) else {
            self.found(s);
            return;
        };
        if self.stats.branch_nodes >= self.budget {
            self.aborted = true;
            return;
        }
        self.stats.branch_nodes += 1;
        let first_arm = !(self.cfg.random && self.rand() & 1 == 1);
        let mut l = *s;
        self.stats.candidates_tried += 1;
        if l.decide_band(band, bit, first_arm) {
            self.search_p(&mut l, depth + 1);
            if self.count == self.limit || self.aborted {
                return;
            }
        } else if self.cfg.wmode == 1 || self.cfg.wmode == 3 {
            self.w[band][bit.trailing_zeros() as usize] += 1.0;
        }
        self.stats.candidates_tried += 1;
        if s.decide_band(band, bit, !first_arm) {
            self.search_p(s, depth + 1);
        } else if self.cfg.wmode == 1 || self.cfg.wmode == 3 {
            self.w[band][bit.trailing_zeros() as usize] += 1.0;
        }
    }

    // ------------------------------------------------------------------ lazy global units
    fn lu_fail(&mut self, lit: Lit, depth: u32) {
        if depth < self.cfg.lu_min_depth || self.dead || (self.cfg.lu_pos_only && !lit.pos) {
            return;
        }
        let k = ((lit.band as usize * 9 + lit.digit as usize) * 6 + lit.cfg as usize) * 2 + lit.pos as usize;
        self.fail_count[k] = self.fail_count[k].saturating_add(1);
        if (self.fail_count[k] as u32) < self.cfg.lu || self.fail_count[k] == u8::MAX {
            return;
        }
        if self.stats.branch_nodes - self.nodes0 < self.cfg.lu_gate {
            // not yet a hard puzzle: leave the literal eligible for a later failure
            self.fail_count[k] -= 1;
            return;
        }
        self.fail_count[k] = u8::MAX; // tested once

        self.lu_tests += 1;
        self.stats.candidates_tried += 1;
        let mut r = self.root.unwrap();
        let hb = (depth.min(11) as usize) * 2 + lit.pos as usize;
        self.lu_hist[hb][0] += 1;
        if !lit.assert(&mut r) {
            self.lu_hits += 1;
            self.lu_hist[hb][1] += 1;
            let g = lit.negated();
            self.globals.push(g);
            let mut root = self.root.unwrap();
            self.stats.candidates_tried += 1;
            if !g.assert(&mut root) {
                self.dead = true;
            }
            self.root = Some(root);
        }
    }

    fn search_lu(&mut self, s: &mut LabState, depth: u32, mut applied: usize) {
        if self.dead {
            return;
        }
        while applied < self.globals.len() {
            let g = self.globals[applied];
            applied += 1;
            if g.value(s) == 2 {
                self.lu_applied += 1;
                self.stats.candidates_tried += 1;
            }
            if !g.assert(s) {
                return;
            }
        }
        let Some((band, bit)) = s.default_choice() else {
            self.found(s);
            return;
        };
        self.stats.branch_nodes += 1;
        let cfgs = s.band_configurations(band);
        let cfg = (0..6).find(|&i| cfgs[i] & bit != 0).unwrap() as u8;
        let lit = Lit { band: band as u8, digit: bit.trailing_zeros() as u8, cfg, pos: true };
        let mut l = *s;
        self.stats.candidates_tried += 1;
        if l.decide_band(band, bit, true) {
            self.search_lu(&mut l, depth + 1, applied);
            if self.count == self.limit {
                return;
            }
        } else {
            self.lu_fail(lit, depth);
        }
        self.stats.candidates_tried += 1;
        if s.decide_band(band, bit, false) {
            self.search_lu(s, depth + 1, applied);
        } else {
            self.lu_fail(lit.negated(), depth);
        }
    }

    // ------------------------------------------------------------------ scoped lazy units
    /// Test `lit` on the saved state of level `a`; on failure record the scoped fact.
    fn ls_test(&mut self, lit: Lit, a: usize) -> bool {
        self.lu_tests += 1;
        self.stats.candidates_tried += 1;
        let mut t = self.saved[a];
        if lit.assert(&mut t) {
            return false;
        }
        self.lu_hits += 1;
        let g = lit.negated();
        self.facts[a].push(g);
        self.nfacts += 1;
        self.stats.candidates_tried += 1;
        let mut sv = self.saved[a];
        if g.assert(&mut sv) {
            self.saved[a] = sv;
        } else {
            self.kill = self.kill.min(a); // the whole subtree of level a is refuted
        }
        true
    }

    fn ls_fail(&mut self, lit: Lit, level: usize) {
        if level == 0 || (self.cfg.ls_pos_only && !lit.pos) {
            return;
        }
        let k = ((lit.band as usize * 9 + lit.digit as usize) * 6 + lit.cfg as usize) * 2 + lit.pos as usize;
        let seen = self.last_fail[k].0 == self.puzzle_gen;
        let mut hit_level = usize::MAX;
        if seen {
            let prev = &self.last_fail[k].1;
            let mut c = 0;
            while c < prev.len() && c <= level && prev[c] == self.stamp[c] {
                c += 1;
            }
            // deepest common ancestor is level c-1 (the root node is always shared)
            let a = c - 1;
            if self.cfg.ls_maxa != usize::MAX {
                if a <= self.cfg.ls_maxa && self.ls_test(lit, 0) {
                    hit_level = 0;
                }
            } else if a < level && self.ls_test(lit, a) {
                hit_level = a;
            }
        } else if self.cfg.ls_root && self.ls_test(lit, 0) {
            hit_level = 0;
        }
        if hit_level != usize::MAX && hit_level > 0 && self.cfg.ls_up {
            self.ls_test(lit, 0);
        }
        let e = &mut self.last_fail[k];
        e.0 = self.puzzle_gen;
        e.1.clear();
        e.1.extend_from_slice(&self.stamp[..=level]);
    }

    /// Apply the facts of scopes 0..=upto to a state. false = contradiction.
    fn ls_apply(&mut self, s: &mut LabState, upto: usize) -> bool {
        if self.nfacts == 0 {
            return true;
        }
        for j in 0..=upto.min(self.facts.len() - 1) {
            for i in 0..self.facts[j].len() {
                let g = self.facts[j][i];
                match g.value(s) {
                    1 => {}
                    0 => return false,
                    _ => {
                        self.lu_applied += 1;
                        self.stats.candidates_tried += 1;
                        if !g.assert(s) {
                            return false;
                        }
                    }
                }
            }
        }
        true
    }

    fn search_ls(&mut self, s: &mut LabState, level: usize) {
        if level > 0 && !self.ls_apply(s, level - 1) {
            return;
        }
        let Some((band, bit)) = s.default_choice() else {
            self.found(s);
            return;
        };
        self.stats.branch_nodes += 1;
        if self.facts.len() <= level {
            self.facts.push(Vec::new());
            self.saved.push(*s);
            self.stamp.push(0);
        }
        self.nfacts -= self.facts[level].len();
        self.facts[level].clear();
        self.saved[level] = *s;
        self.node_id += 1;
        self.stamp[level] = self.node_id;
        let cfgs = s.band_configurations(band);
        let cfg = (0..6).find(|&i| cfgs[i] & bit != 0).unwrap() as u8;
        let lit = Lit { band: band as u8, digit: bit.trailing_zeros() as u8, cfg, pos: true };
        let mut l = *s;
        self.stats.candidates_tried += 1;
        if l.decide_band(band, bit, true) {
            self.search_ls(&mut l, level + 1);
            if self.count == self.limit {
                return;
            }
        } else {
            self.ls_fail(lit, level);
        }
        if self.kill <= level {
            if self.kill == level {
                self.kill = usize::MAX;
            }
            return;
        }
        // the right arm resumes this node's state: bring it up to date first
        if !self.ls_apply(s, level) {
            return;
        }
        // a fact may have fixed this very decision
        if lit.value(s) != 2 {
            // lit true: the left arm was the whole node (already explored); lit false: s is the right arm
            if lit.value(s) == 0 {
                self.search_ls_resume(s, level);
            }
            return;
        }
        self.stats.candidates_tried += 1;
        if s.decide_band(band, bit, false) {
            self.search_ls(s, level + 1);
        } else {
            self.ls_fail(lit.negated(), level);
        }
        if self.kill <= level && self.kill == level {
            self.kill = usize::MAX;
        }
    }

    /// The right arm's literal already holds in `s`: continue as the child without a decision.
    fn search_ls_resume(&mut self, s: &mut LabState, level: usize) {
        self.search_ls(s, level + 1);
        if self.kill <= level && self.kill == level {
            self.kill = usize::MAX;
        }
    }

    // ------------------------------------------------------------------ conflict-driven DFS
    /// Unit propagation over the stored nogoods, to a fixpoint. false = conflict.
    fn db_prop(&mut self, s: &mut LabState) -> bool {
        if self.db.is_empty() {
            return true;
        }
        loop {
            let mut changed = false;
            for k in 0..self.db.len() {
                let (mut open, mut n_open, mut dead) = (None, 0, false);
                for &l in &self.db[k] {
                    match l.value(s) {
                        1 => {}
                        0 => {
                            dead = true;
                            break;
                        }
                        _ => {
                            n_open += 1;
                            open = Some(l);
                            if n_open > 1 {
                                break;
                            }
                        }
                    }
                }
                if dead || n_open > 1 {
                    continue;
                }
                if n_open == 0 {
                    if !self.replaying {
                        self.x.db_conflicts += 1;
                        self.hit_this_puzzle = true;
                    }
                    return false;
                }
                if !self.replaying {
                    self.x.db_units += 1;
                    self.hit_this_puzzle = true;
                }
                if !open.unwrap().negated().assert(s) {
                    return false;
                }
                changed = true;
            }
            if !changed {
                return true;
            }
        }
    }

    /// Oracle: do the trail literals at the levels in `mask`, with propagation (and the
    /// nogood store when learning), contradict the root?
    fn conflicts(&mut self, mask: u128) -> bool {
        self.x.replays += 1;
        let mut s = self.root.unwrap();
        let mut m = mask;
        while m != 0 {
            let i = m.trailing_zeros() as usize;
            m &= m - 1;
            if !self.trail[i].assert(&mut s) {
                return true;
            }
        }
        if self.cfg.learn {
            self.replaying = true;
            let ok = self.db_prop(&mut s);
            self.replaying = false;
            return !ok;
        }
        false
    }

    /// Greedy deletion, most recent decision first: an irreducible conflict set.
    fn minimise(&mut self, mask: u128) -> u128 {
        let mut keep = mask;
        let mut m = mask;
        while m != 0 {
            let i = 127 - m.leading_zeros() as usize;
            m &= !(1u128 << i);
            let trial = keep & !(1u128 << i);
            if self.conflicts(trial) {
                keep = trial;
            }
        }
        keep
    }

    fn record(&mut self, m: u128) {
        if self.cfg.learn && m != 0 && (self.cfg.max_ng == 0 || m.count_ones() <= self.cfg.max_ng) {
            let mut v = Vec::with_capacity(m.count_ones() as usize);
            let mut mm = m;
            while mm != 0 {
                let i = mm.trailing_zeros() as usize;
                mm &= mm - 1;
                v.push(self.trail[i]);
            }
            self.db.push(v);
            self.x.nogoods += 1;
        }
    }

    /// The trail (levels 0..=level) has just been refuted by propagation.
    fn leaf_conflict(&mut self, level: usize) -> u128 {
        let all = if level >= 127 { u128::MAX } else { (1u128 << (level + 1)) - 1 };
        let m = self.minimise(all);
        self.x.conflicts += 1;
        self.x.cs_size += m.count_ones() as u64;
        self.x.cs_depth += level as u64 + 1;
        self.x.cs_hist[(m.count_ones() as usize).clamp(1, 6) - 1] += 1;
        if self.cfg.wmode == 2 || self.cfg.wmode == 4 {
            let mut mm = m;
            while mm != 0 {
                let i = mm.trailing_zeros() as usize;
                mm &= mm - 1;
                let l = self.trail[i];
                self.w[l.band as usize][l.digit as usize] += 1.0;
            }
        } else if self.cfg.wmode == 1 || self.cfg.wmode == 3 {
            let l = self.trail[level];
            self.w[l.band as usize][l.digit as usize] += 1.0;
        }
        self.record(m);
        m
    }

    /// Returns the conflict set (bitmask of decision levels) that refutes this subtree, or
    /// None if the subtree holds a solution (or the limit was reached).
    fn search_cd(&mut self, s: &mut LabState, level: usize) -> Option<u128> {
        let Some((band, bit)) = self.choose(s) else {
            self.found(s);
            return None;
        };
        assert!(level < 127);
        self.stats.branch_nodes += 1;
        let cfgs = s.band_configurations(band);
        let cfg = (0..6).find(|&i| cfgs[i] & bit != 0).unwrap() as u8;
        let lit = Lit { band: band as u8, digit: bit.trailing_zeros() as u8, cfg, pos: true };
        let me = 1u128 << level;

        let mut l = *s;
        self.trail.push(lit);
        self.stats.candidates_tried += 1;
        let cs_l = if l.decide_band(band, bit, true) && self.db_prop(&mut l) { self.search_cd(&mut l, level + 1) } else { Some(self.leaf_conflict(level)) };
        self.trail.pop();
        if self.count == self.limit {
            return None;
        }
        if let Some(m) = cs_l {
            if self.cfg.cbj && m & me == 0 {
                self.x.backjumps += 1;
                return Some(m);
            }
        }
        self.trail.push(lit.negated());
        self.stats.candidates_tried += 1;
        let cs_r = if s.decide_band(band, bit, false) && self.db_prop(s) { self.search_cd(s, level + 1) } else { Some(self.leaf_conflict(level)) };
        self.trail.pop();
        if self.count == self.limit {
            return None;
        }
        match (cs_l, cs_r) {
            (_, Some(b)) if b & me == 0 => Some(b),
            (Some(a), Some(b)) => {
                let mut m = (a | b) & !me;
                if self.cfg.learn {
                    m = self.minimise(m);
                }
                self.record(m);
                Some(m)
            }
            _ => None,
        }
    }
}

impl Solver for Sc {
    fn name(&self) -> &'static str {
        self.name
    }
    fn solve(&mut self, puzzle: &[u8; 81], limit: u32, solution: &mut [u8; 81]) -> u32 {
        (self.limit, self.count, self.first) = (limit, 0, None);
        self.x.puzzles += 1;
        if let Some(mut s) = LabState::from_puzzle(puzzle) {
            if self.cfg.ls != 0 {
                self.puzzle_gen += 1;
                self.kill = usize::MAX;
                self.nfacts = 0;
                for f in self.facts.iter_mut() {
                    f.clear();
                }
                self.search_ls(&mut s, 0);
            } else if self.cfg.lu != 0 {
                self.root = Some(s);
                self.globals.clear();
                self.fail_count = [0; 648];
                self.dead = false;
                self.nodes0 = self.stats.branch_nodes;
                self.search_lu(&mut s, 0, 0);
            } else if self.cfg.cd {
                self.root = Some(s);
                self.trail.clear();
                self.db.clear();
                self.w = [[0.0; 9]; 6];
                self.hit_this_puzzle = false;
                self.search_cd(&mut s, 0);
                self.x.puzzles_with_hit += self.hit_this_puzzle as u64;
            } else if self.cfg.restart != 0 && limit == 1 {
                // randomised restarts: geometric cutoffs, complete (the last run is unbounded
                // only in the sense that the cutoff keeps growing).
                let mut cutoff = self.cfg.restart as f64;
                loop {
                    self.aborted = false;
                    self.budget = self.stats.branch_nodes + cutoff as u64;
                    let mut t = s;
                    self.search_p(&mut t, 0);
                    if !self.aborted {
                        break;
                    }
                    self.x.restarts += 1;
                    cutoff *= 1.5;
                }
                self.budget = u64::MAX;
            } else {
                if self.cfg.wmode != 0 {
                    self.w = [[0.0; 9]; 6];
                }
                self.search_p(&mut s, 0);
            }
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

impl Drop for Sc {
    fn drop(&mut self) {
        if std::env::var_os("SC_HIST").is_some() {
            for d in 0..12 {
                eprintln!("depth {d}: neg tests/hits {:?}  pos tests/hits {:?}", self.lu_hist[d * 2], self.lu_hist[d * 2 + 1]);
            }
        }
        if std::env::var_os("SC_STATS").is_some() {
            let x = &self.x;
            eprintln!(
                "[{}] puzzles={} conflicts={} cs_size_sum={} cs_depth_sum={} backjumps={} nogoods={} db_conflicts={} db_units={} puzzles_with_hit={} failed_lits={} dilemma_hits={} extra_restricts={} extra_fail={} replays={} restarts={} jump_levels={} cs_hist={:?} lu_tests={} lu_hits={} lu_applied={}",
                self.name, x.puzzles, x.conflicts, x.cs_size, x.cs_depth, x.backjumps, x.nogoods, x.db_conflicts, x.db_units, x.puzzles_with_hit, x.failed_lits, x.dilemma_hits, x.extra_restricts, x.extra_fail, x.replays, x.restarts, x.jump_levels, x.cs_hist, self.lu_tests, self.lu_hits, self.lu_applied
            );
        }
    }
}

macro_rules! eng {
    ($name:literal, $cfg:expr) => {
        ($name, (|| Box::new(Sc::new($name, $cfg)) as Box<dyn Solver>) as fn() -> Box<dyn Solver>)
    };
}

fn main() {
    const D: u32 = u32::MAX;
    sbench::cli_main(&[
        // sanity: must reproduce tdoku_port's counts
        eng!("sc_plain", BASE),
        eng!("sc_cd0", Cfg { cd: true, ..BASE }),
        // idea 1 / 4: conflict-driven
        eng!("cbj", Cfg { cd: true, cbj: true, ..BASE }),
        eng!("learn", Cfg { cd: true, cbj: true, learn: true, ..BASE }),
        eng!("learn_vs", Cfg { cd: true, cbj: true, learn: true, wmode: 2, ..BASE }),
        eng!("cbj_vs", Cfg { cd: true, cbj: true, wmode: 2, ..BASE }),
        eng!("wdeg", Cfg { wmode: 1, ..BASE }),
        eng!("rr8", Cfg { restart: 8, random: true, ..BASE }),
        eng!("rr32", Cfg { restart: 32, random: true, ..BASE }),
        eng!("rand", Cfg { random: true, ..BASE }),
        // idea 2: probing. name: pr<scope>_<mode>[_pick][_dN = depth < N][_mN = depth >= N]
        eng!("pr1_fix", Cfg { scope: 1, ..BASE }),
        eng!("pr1_pass", Cfg { scope: 1, mode: 1, ..BASE }),
        eng!("pr1_first", Cfg { scope: 1, mode: 2, ..BASE }),
        eng!("pr1_fix_pick", Cfg { scope: 1, pick: true, ..BASE }),
        eng!("pr1_pass_pick", Cfg { scope: 1, mode: 1, pick: true, ..BASE }),
        eng!("pr2_fix", Cfg { scope: 2, ..BASE }),
        eng!("pr2_pass", Cfg { scope: 2, mode: 1, ..BASE }),
        eng!("pr2_first", Cfg { scope: 2, mode: 2, ..BASE }),
        eng!("pr2_fix_pick", Cfg { scope: 2, pick: true, ..BASE }),
        eng!("pr2_pass_pick", Cfg { scope: 2, mode: 1, pick: true, ..BASE }),
        eng!("pr3_fix_pick", Cfg { scope: 3, pick: true, ..BASE }),
        eng!("pr2_fix_d1", Cfg { scope: 2, max_depth: 1, ..BASE }),
        eng!("pr2_pass_d1", Cfg { scope: 2, mode: 1, max_depth: 1, ..BASE }),
        eng!("pr3_fix_d1", Cfg { scope: 3, max_depth: 1, ..BASE }),
        eng!("pr2_fix_pick_d1", Cfg { scope: 2, pick: true, max_depth: 1, ..BASE }),
        eng!("pr2_fix_pick_d2", Cfg { scope: 2, pick: true, max_depth: 2, ..BASE }),
        eng!("pr2_fix_pick_d3", Cfg { scope: 2, pick: true, max_depth: 3, ..BASE }),
        eng!("pr2_pass_pick_d2", Cfg { scope: 2, mode: 1, pick: true, max_depth: 2, ..BASE }),
        eng!("pr2_pass_pick_d3", Cfg { scope: 2, mode: 1, pick: true, max_depth: 3, ..BASE }),
        eng!("pr2_pass_pick_d4", Cfg { scope: 2, mode: 1, pick: true, max_depth: 4, ..BASE }),
        eng!("pr1_pass_pick_d3", Cfg { scope: 1, mode: 1, pick: true, max_depth: 3, ..BASE }),
        eng!("pr1_pass_pick_d5", Cfg { scope: 1, mode: 1, pick: true, max_depth: 5, ..BASE }),
        eng!("pr1_pass_pick_m2", Cfg { scope: 1, mode: 1, pick: true, min_depth: 2, max_depth: D, ..BASE }),
        eng!("pr1_pass_pick_m4", Cfg { scope: 1, mode: 1, pick: true, min_depth: 4, max_depth: D, ..BASE }),
        eng!("pr2_pass_pick_m3", Cfg { scope: 2, mode: 1, pick: true, min_depth: 3, max_depth: D, ..BASE }),
        // dilemma rule
        eng!("dil1_fix", Cfg { scope: 1, dilemma: true, ..BASE }),
        eng!("dil2_fix", Cfg { scope: 2, dilemma: true, ..BASE }),
        eng!("dil2_fix_pick", Cfg { scope: 2, dilemma: true, pick: true, ..BASE }),
        eng!("dil3_fix_pick", Cfg { scope: 3, dilemma: true, pick: true, ..BASE }),
        eng!("dil2_fix_d1", Cfg { scope: 2, dilemma: true, max_depth: 1, ..BASE }),
        // idea 3: stronger propagation (Hall sets on the 27 units)
        eng!("hall_pairs", Cfg { extra: 1, ..BASE }),
        eng!("hall_trip", Cfg { extra: 2, ..BASE }),
        eng!("hall_gac", Cfg { extra: 3, ..BASE }),
        eng!("naked2", Cfg { extra: 1, xsizes: 1 << 2, ..BASE }),
        eng!("hidden2", Cfg { extra: 1, xsizes: 1 << 7, ..BASE }),
        eng!("naked2_box", Cfg { extra: 1, xsizes: 1 << 2, xunits: 1, ..BASE }),
        eng!("naked2_line", Cfg { extra: 1, xsizes: 1 << 2, xunits: 2, ..BASE }),
        eng!("hidden2_box", Cfg { extra: 1, xsizes: 1 << 7, xunits: 1, ..BASE }),
        eng!("hidden2_line", Cfg { extra: 1, xsizes: 1 << 7, xunits: 2, ..BASE }),
        eng!("pairs_box", Cfg { extra: 1, xunits: 1, ..BASE }),
        eng!("pairs_line", Cfg { extra: 1, xunits: 2, ..BASE }),
        eng!("hall_gac_pr1", Cfg { extra: 3, scope: 1, mode: 1, pick: true, ..BASE }),
        eng!("lu1", Cfg { lu: 1, ..BASE }),
        eng!("lu2", Cfg { lu: 2, ..BASE }),
        eng!("lu3", Cfg { lu: 3, ..BASE }),
        eng!("lu1_d2", Cfg { lu: 1, lu_min_depth: 2, ..BASE }),
        eng!("lu2_d2", Cfg { lu: 2, lu_min_depth: 2, ..BASE }),
        eng!("lu1p", Cfg { lu: 1, lu_pos_only: true, ..BASE }),
        eng!("lu2p", Cfg { lu: 2, lu_pos_only: true, ..BASE }),
        eng!("lu3p", Cfg { lu: 3, lu_pos_only: true, ..BASE }),
        eng!("lu1p_d3", Cfg { lu: 1, lu_pos_only: true, lu_min_depth: 3, ..BASE }),
        eng!("lu2p_g16", Cfg { lu: 2, lu_pos_only: true, lu_gate: 16, ..BASE }),
        eng!("lu2p_g32", Cfg { lu: 2, lu_pos_only: true, lu_gate: 32, ..BASE }),
        eng!("lu2p_g64", Cfg { lu: 2, lu_pos_only: true, lu_gate: 64, ..BASE }),
        eng!("lu1p_g32", Cfg { lu: 1, lu_pos_only: true, lu_gate: 32, ..BASE }),
        eng!("lu1p_g64", Cfg { lu: 1, lu_pos_only: true, lu_gate: 64, ..BASE }),
        eng!("lu3p_g32", Cfg { lu: 3, lu_pos_only: true, lu_gate: 32, ..BASE }),
        eng!("lsr0p", Cfg { ls: 1, ls_maxa: 0, ls_pos_only: true, ..BASE }),
        eng!("lsr1p", Cfg { ls: 1, ls_maxa: 1, ls_pos_only: true, ..BASE }),
        eng!("lsr2p", Cfg { ls: 1, ls_maxa: 2, ls_pos_only: true, ..BASE }),
        eng!("lsr4p", Cfg { ls: 1, ls_maxa: 4, ls_pos_only: true, ..BASE }),
        eng!("ls", Cfg { ls: 1, ..BASE }),
        eng!("ls_root", Cfg { ls: 1, ls_root: true, ..BASE }),
        eng!("ls_up", Cfg { ls: 1, ls_up: true, ..BASE }),
        eng!("ls_root_up", Cfg { ls: 1, ls_root: true, ls_up: true, ..BASE }),
        eng!("learn1", Cfg { cd: true, cbj: true, learn: true, max_ng: 1, ..BASE }),
        eng!("learn2", Cfg { cd: true, cbj: true, learn: true, max_ng: 2, ..BASE }),
        eng!("learn3", Cfg { cd: true, cbj: true, learn: true, max_ng: 3, ..BASE }),
        eng!("learn1_nobj", Cfg { cd: true, learn: true, max_ng: 1, ..BASE }),
        eng!("learn2_nobj", Cfg { cd: true, learn: true, max_ng: 2, ..BASE }),
        eng!("fp", Cfg { extra: 5, ..BASE }),
        eng!("fp1", Cfg { extra: 6, ..BASE }),
        eng!("fp_d1", Cfg { extra: 5, xdepth: 1, ..BASE }),
        eng!("fp_d2", Cfg { extra: 5, xdepth: 2, ..BASE }),
        eng!("fp_d3", Cfg { extra: 5, xdepth: 3, ..BASE }),
        eng!("fp_d5", Cfg { extra: 5, xdepth: 5, ..BASE }),
        eng!("fp1_d3", Cfg { extra: 6, xdepth: 3, ..BASE }),
        eng!("fp1_d5", Cfg { extra: 6, xdepth: 5, ..BASE }),
        eng!("fq", Cfg { extra: 7, ..BASE }),
        eng!("fq_d1", Cfg { extra: 7, xdepth: 1, ..BASE }),
        eng!("fq1_d1", Cfg { extra: 8, xdepth: 1, ..BASE }),
        eng!("fq1_d2", Cfg { extra: 8, xdepth: 2, ..BASE }),
        eng!("fq1_d3", Cfg { extra: 8, xdepth: 3, ..BASE }),
        eng!("fq1", Cfg { extra: 8, ..BASE }),
        eng!("gf2", Cfg { extra: 4, ..BASE }),
        eng!("wdeg_tie", Cfg { wmode: 3, ..BASE }),
        eng!("cbj_vs_tie", Cfg { cd: true, cbj: true, wmode: 4, ..BASE }),
        eng!("learn_vs_tie", Cfg { cd: true, cbj: true, learn: true, wmode: 4, ..BASE }),
        eng!("learn_nobj", Cfg { cd: true, learn: true, ..BASE }),
        eng!("pr1_pass_pick_m6", Cfg { scope: 1, mode: 1, pick: true, min_depth: 6, max_depth: D, ..BASE }),
        eng!("pr1_pass_pick_m8", Cfg { scope: 1, mode: 1, pick: true, min_depth: 8, max_depth: D, ..BASE }),
        eng!("pr1_pass_pick_m10", Cfg { scope: 1, mode: 1, pick: true, min_depth: 10, max_depth: D, ..BASE }),
        eng!("pr1_pass_m6", Cfg { scope: 1, mode: 1, min_depth: 6, max_depth: D, ..BASE }),
        eng!("pr1_first_m6", Cfg { scope: 1, mode: 2, min_depth: 6, max_depth: D, ..BASE }),
        eng!("hall_gac_pr2", Cfg { extra: 3, scope: 2, pick: true, ..BASE }),
    ]);
}
