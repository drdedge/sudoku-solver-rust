//! research/math: prototypes and measurements for the "modern mathematics" survey.
//!
//! Engines (registered with the shared harness; `solve`, `worker`, `run` all work):
//!   m_base   tdoku propagation + tdoku's branching rule through LabState (sanity reference;
//!            must reproduce tdoku_port's node counts)
//!   m_ur     m_base + lex-leader symmetry breaking on 4-cell unavoidable rectangles
//!            (a rigorous form of the "unique rectangle" rule that stays correct on
//!            multi-solution puzzles), applied to a fixpoint after every propagation
//!   m_ur1    the same, three-solved-corners rule only (the cheapest form)
//!   vu_td / vu_td_ur1 / vu_td_ur     the same three on a vendored copy of the engine
//!            (src/tdoku, see src/tdoku/ur.rs): off / fast three-corner rule / reference closure
//!   vu_vol / vu_vol_ur1 / vu_vol_ur  the same under PR #14's volume rule
//! Extra subcommands (deterministic measurements, no timing):
//!   comp     how often the residual problem at a search node splits into independent
//!            components (#SAT-style component decomposition / caching)
//!   bands    number of completions and of interface states per band at the root
//!            (transfer-matrix / dynamic programming over bands)
use std::collections::HashSet;
use sudoku_engine::tdoku::lab::LabState;
pub use sudoku_engine::{Solver, Stats};
#[allow(dead_code, unused_imports, unexpected_cfgs, clippy::all)]
mod tdoku;
use tdoku::ur::VolUr;

// ---------------------------------------------------------------------------------------
// m_base / m_ur
// ---------------------------------------------------------------------------------------

/// All 486 four-cell rectangles that lie in exactly two boxes, as [A, B, C, D] with
/// A, B in one line, C, D in a parallel line of the same band (or stack), A above/left of C,
/// and A the first of the four in row-major order.
fn rectangles() -> Vec<[u8; 4]> {
    let mut v = Vec::new();
    for t in 0..2 {
        let g = |r: usize, c: usize| (if t == 0 { r * 9 + c } else { c * 9 + r }) as u8;
        for b in 0..3 {
            for r1 in b * 3..b * 3 + 3 {
                for r2 in r1 + 1..b * 3 + 3 {
                    for c1 in 0..9 {
                        for c2 in c1 + 1..9 {
                            if c1 / 3 != c2 / 3 {
                                v.push([g(r1, c1), g(r1, c2), g(r2, c1), g(r2, c2)]);
                            }
                        }
                    }
                }
            }
        }
    }
    v
}

struct Ur {
    name: &'static str,
    mode: u8, // 0 = off, 1 = three solved corners only, 2 = small-domain enumeration
    rects: Vec<[u8; 4]>,
    live: Vec<[u8; 4]>, // rectangles with four clue-free cells in the current puzzle
    stats: Stats,
    limit: u32,
    count: u32,
    first: Option<LabState>,
    pub closures: u64,
    pub elims: u64,
    pub ur_fails: u64,
}

impl Ur {
    fn new(name: &'static str, mode: u8) -> Self {
        Ur { name, mode, rects: rectangles(), live: Vec::new(), stats: Stats::default(), limit: 1, count: 0, first: None, closures: 0, elims: 0, ur_fails: 0 }
    }

    /// Lex-leader closure: forbid (A,B,C,D) = (a,b,b,a) with a > b on every clue-free
    /// rectangle. Sound for "is there a solution" (the lexicographically smallest solution
    /// survives); the count is repaired in `solve`.
    fn closure(&mut self, s: &mut LabState) -> bool {
        if self.mode == 0 {
            return true;
        }
        self.closures += 1;
        loop {
            let cells = s.cells();
            let mut change: Option<(usize, u16)> = None;
            'scan: for r in &self.live {
                let m = [cells[r[0] as usize], cells[r[1] as usize], cells[r[2] as usize], cells[r[3] as usize]];
                let ad = m[0] & m[3];
                let bc = m[1] & m[2];
                if ad == 0 || bc == 0 {
                    continue;
                }
                // need a in A∩D, b in B∩C with a > b
                if (15 - ad.leading_zeros()) <= bc.trailing_zeros() {
                    continue;
                }
                let sz: u32 = m.iter().map(|x| x.count_ones()).product();
                if self.mode == 1 {
                    let solved = m.iter().filter(|x| x.count_ones() == 1).count();
                    if solved < 3 {
                        continue;
                    }
                } else if sz > 256 {
                    continue;
                }
                // supported values by enumeration over the four domains
                let mut sup = [0u16; 4];
                let mut a = m[0];
                while a != 0 {
                    let va = a & a.wrapping_neg();
                    a ^= va;
                    let mut b = m[1] & !va;
                    while b != 0 {
                        let vb = b & b.wrapping_neg();
                        b ^= vb;
                        let mut c = m[2] & !va;
                        while c != 0 {
                            let vc = c & c.wrapping_neg();
                            c ^= vc;
                            let mut d = m[3] & !vb & !vc;
                            while d != 0 {
                                let vd = d & d.wrapping_neg();
                                d ^= vd;
                                if va == vd && vb == vc && va > vb {
                                    continue;
                                }
                                sup[0] |= va;
                                sup[1] |= vb;
                                sup[2] |= vc;
                                sup[3] |= vd;
                            }
                        }
                    }
                }
                for k in 0..4 {
                    if sup[k] != m[k] {
                        change = Some((r[k] as usize, sup[k]));
                        break 'scan;
                    }
                }
            }
            match change {
                None => return true,
                Some((cell, mask)) => {
                    self.elims += 1;
                    if mask == 0 || !s.restrict_cell(cell, mask) {
                        self.ur_fails += 1;
                        return false;
                    }
                }
            }
        }
    }

    fn search(&mut self, s: &mut LabState) {
        let Some((band, bit)) = s.default_choice() else {
            self.count += 1;
            if self.first.is_none() {
                self.first = Some(*s);
            }
            return;
        };
        self.stats.branch_nodes += 1;
        let mut left = *s;
        self.stats.candidates_tried += 1;
        if left.decide_band(band, bit, true) && self.closure(&mut left) {
            self.search(&mut left);
            if self.count == self.limit {
                return;
            }
        }
        self.stats.candidates_tried += 1;
        if s.decide_band(band, bit, false) && self.closure(s) {
            self.search(s);
        }
    }
}

impl Solver for Ur {
    fn name(&self) -> &'static str {
        self.name
    }
    fn solve(&mut self, puzzle: &[u8; 81], limit: u32, solution: &mut [u8; 81]) -> u32 {
        (self.limit, self.count, self.first) = (limit, 0, None);
        if self.mode != 0 {
            let free = |c: u8| !(b'1'..=b'9').contains(&puzzle[c as usize]);
            self.live.clear();
            for r in &self.rects {
                if r.iter().all(|&c| free(c)) {
                    self.live.push(*r);
                }
            }
        }
        if let Some(mut s) = LabState::from_puzzle(puzzle) {
            if self.closure(&mut s) {
                self.search(&mut s);
            }
        }
        if let Some(f) = &self.first {
            *solution = f.solution();
            // Repair the count: with exactly one solution S of the symmetry-broken problem,
            // the puzzle has a second solution iff S contains a clue-free rectangle (swap it).
            if self.mode != 0 && limit >= 2 && self.count == 1 {
                let s = *solution;
                if self.live.iter().any(|r| s[r[0] as usize] == s[r[3] as usize] && s[r[1] as usize] == s[r[2] as usize]) {
                    self.count = 2;
                }
            }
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

impl Drop for Ur {
    fn drop(&mut self) {
        if std::env::var("MATH_STATS").is_ok() && self.mode != 0 {
            eprintln!("{}: closures {} eliminations {} failures_by_rule {}", self.name, self.closures, self.elims, self.ur_fails);
        }
    }
}

// ---------------------------------------------------------------------------------------
// shared helpers for the measurement subcommands
// ---------------------------------------------------------------------------------------

fn arg(args: &[String], key: &str) -> Option<String> {
    let k = format!("--{key}");
    args.iter().position(|a| *a == k).and_then(|i| args.get(i + 1).cloned())
}
fn arg_num<T: std::str::FromStr>(args: &[String], key: &str, d: T) -> T {
    arg(args, key).and_then(|s| s.parse().ok()).unwrap_or(d)
}
/// Same deterministic stride sample as the harness.
fn stride(total: usize, n: usize) -> Vec<usize> {
    if n == 0 || n >= total {
        return (0..total).collect();
    }
    (0..n).map(|i| (i as u128 * total as u128 / n as u128) as usize).collect()
}
fn load(args: &[String]) -> (String, Vec<[u8; 81]>) {
    let path = arg(args, "dataset").expect("--dataset <path>");
    let n = arg_num(args, "n", 0usize);
    let all = sbench::load_puzzles(&path);
    let v = stride(all.len(), n).into_iter().map(|i| all[i][..81].try_into().unwrap()).collect();
    (path.rsplit('/').next().unwrap().to_string(), v)
}

// ---------------------------------------------------------------------------------------
// comp: component structure of the residual problem at search nodes
// ---------------------------------------------------------------------------------------

/// Sizes of the connected components of the residual list-colouring problem: vertices are the
/// unsolved cells, two are joined when they share a unit and a candidate. Sorted descending.
fn components(cells: &[u16; 81]) -> Vec<u32> {
    let mut parent: [u8; 81] = std::array::from_fn(|i| i as u8);
    fn find(p: &mut [u8; 81], mut x: usize) -> usize {
        while p[x] as usize != x {
            p[x] = p[p[x] as usize];
            x = p[x] as usize;
        }
        x
    }
    let unsolved = |c: usize| cells[c].count_ones() > 1;
    for u in 0..27 {
        let unit: [usize; 9] = std::array::from_fn(|k| match u / 9 {
            0 => (u % 9) * 9 + k,
            1 => k * 9 + (u % 9),
            _ => ((u % 9) / 3 * 3 + k / 3) * 9 + (u % 9) % 3 * 3 + k % 3,
        });
        for i in 0..9 {
            if !unsolved(unit[i]) {
                continue;
            }
            for j in i + 1..9 {
                if unsolved(unit[j]) && cells[unit[i]] & cells[unit[j]] != 0 {
                    let (a, b) = (find(&mut parent, unit[i]), find(&mut parent, unit[j]));
                    if a != b {
                        parent[a] = b as u8;
                    }
                }
            }
        }
    }
    let mut size = [0u32; 81];
    for c in 0..81 {
        if unsolved(c) {
            size[find(&mut parent, c)] += 1;
        }
    }
    let mut v: Vec<u32> = size.iter().copied().filter(|&x| x > 0).collect();
    v.sort_unstable_by(|a, b| b.cmp(a));
    v
}

#[derive(Default)]
struct CompStats {
    nodes: u64,
    split_nodes: u64,       // nodes whose residual has >= 2 components
    under_split: u64,       // nodes at or below a topmost split node (the most that component handling can touch)
    under_split_unsat: u64, // of those, nodes in subtrees (rooted at a topmost split node) with no solution
    second_size_sum: u64,
    second_hist: [u64; 6], // second-largest component size: 2,3,4,5-8,9-16,17+
    unsolved_sum: u64,
}

struct CompSearch {
    limit: u32,
    count: u32,
    st: CompStats,
}

impl CompSearch {
    /// Returns the number of branch nodes in this subtree.
    fn run(&mut self, s: &mut LabState, under: bool) -> u64 {
        let Some((band, bit)) = s.default_choice() else {
            self.count += 1;
            return 0;
        };
        let comps = components(&s.cells());
        let split = comps.len() >= 2;
        self.st.nodes += 1;
        self.st.unsolved_sum += comps.iter().map(|&x| x as u64).sum::<u64>();
        if split {
            self.st.split_nodes += 1;
            let s2 = comps[1];
            self.st.second_size_sum += s2 as u64;
            let k = match s2 {
                0..=2 => 0,
                3 => 1,
                4 => 2,
                5..=8 => 3,
                9..=16 => 4,
                _ => 5,
            };
            self.st.second_hist[k] += 1;
        }
        let top = split && !under;
        let before = self.count;
        let mut n = 1u64;
        let mut left = *s;
        let mut done = false;
        if left.decide_band(band, bit, true) {
            n += self.run(&mut left, under || split);
            done = self.count == self.limit;
        }
        if !done && s.decide_band(band, bit, false) {
            n += self.run(s, under || split);
        }
        if top {
            self.st.under_split += n;
            if self.count == before {
                self.st.under_split_unsat += n;
            }
        }
        n
    }
}

fn comp_main(args: &[String]) {
    let (name, puzzles) = load(args);
    let limit = arg_num(args, "limit", 2u32);
    let mut tot = CompStats::default();
    let mut root_split = 0u64;
    for p in &puzzles {
        let Some(mut s) = LabState::from_puzzle(p) else { continue };
        if components(&s.cells()).len() >= 2 {
            root_split += 1;
        }
        let mut cs = CompSearch { limit, count: 0, st: CompStats::default() };
        cs.run(&mut s, false);
        tot.nodes += cs.st.nodes;
        tot.split_nodes += cs.st.split_nodes;
        tot.under_split += cs.st.under_split;
        tot.under_split_unsat += cs.st.under_split_unsat;
        tot.second_size_sum += cs.st.second_size_sum;
        tot.unsolved_sum += cs.st.unsolved_sum;
        for k in 0..6 {
            tot.second_hist[k] += cs.st.second_hist[k];
        }
    }
    let pct = |a: u64, b: u64| 100.0 * a as f64 / b.max(1) as f64;
    println!(
        "{name} limit {limit}: puzzles {} (root already split: {root_split}) | branch nodes {} ({:.3}/puzzle), mean unsolved cells/node {:.1} | nodes with >=2 components {} ({:.2}%) | nodes at or below a topmost split node {} ({:.2}%), of which in solution-free subtrees {} ({:.2}% of all nodes) | second-largest component: mean {:.2} cells; histogram [2,3,4,5-8,9-16,17+] = {:?}",
        puzzles.len(),
        tot.nodes,
        tot.nodes as f64 / puzzles.len() as f64,
        tot.unsolved_sum as f64 / tot.nodes.max(1) as f64,
        tot.split_nodes,
        pct(tot.split_nodes, tot.nodes),
        tot.under_split,
        pct(tot.under_split, tot.nodes),
        tot.under_split_unsat,
        pct(tot.under_split_unsat, tot.nodes),
        tot.second_size_sum as f64 / tot.split_nodes.max(1) as f64,
        tot.second_hist
    );
}

// ---------------------------------------------------------------------------------------
// bands: completions and interface states of each band at the root
// ---------------------------------------------------------------------------------------

struct BandEnum<'a> {
    m: &'a [u16; 27], // candidate masks, 3 lines x 9 positions
    line: [u16; 3],
    boxm: [u16; 3],
    col: [u16; 9],
    count: u64,
    cap: u64,
    steps: u64, // search steps (calls of `go`): a floor for the work of any enumeration in this cell order
    sigs: HashSet<u128>,
}
impl BandEnum<'_> {
    fn go(&mut self, i: usize) {
        self.steps += 1;
        if self.count >= self.cap {
            return;
        }
        if i == 27 {
            self.count += 1;
            // interface state seen by the other two bands: the set of 3 digits in each column
            let mut k = 0u128;
            for c in 0..9 {
                k |= (self.col[c] as u128) << (9 * c);
            }
            self.sigs.insert(k);
            return;
        }
        let (r, c) = (i / 9, i % 9);
        let mut cand = self.m[i] & !self.line[r] & !self.boxm[c / 3] & !self.col[c];
        while cand != 0 {
            let v = cand & cand.wrapping_neg();
            cand ^= v;
            self.line[r] |= v;
            self.boxm[c / 3] |= v;
            self.col[c] |= v;
            self.go(i + 1);
            self.line[r] ^= v;
            self.boxm[c / 3] ^= v;
            self.col[c] ^= v;
        }
    }
}

fn bands_main(args: &[String]) {
    let (name, puzzles) = load(args);
    let cap = arg_num(args, "cap", 2_000_000u64);
    let mut per_band: Vec<u64> = Vec::new(); // completions, every band and stack
    let mut per_sig: Vec<u64> = Vec::new();
    let mut best_two: Vec<u64> = Vec::new(); // per puzzle: min over orientation of the sum of the two smallest bands (completions)
    let mut best_two_sig: Vec<u64> = Vec::new();
    let mut two_steps: Vec<u64> = Vec::new(); // search steps to enumerate those two bands (row-major cell order)
    let mut capped = 0u64;
    for p in &puzzles {
        let Some(s) = LabState::from_puzzle(p) else { continue };
        let cells = s.cells();
        let mut best = u64::MAX;
        let mut best_s = u64::MAX;
        let mut best_steps = 0u64;
        for t in 0..2 {
            let mut cnt = [0u64; 3];
            let mut sg = [0u64; 3];
            let mut stp = [(0u64, 0u64); 3];
            for b in 0..3 {
                let m: [u16; 27] = std::array::from_fn(|i| {
                    let (r, c) = (b * 3 + i / 9, i % 9);
                    cells[if t == 0 { r * 9 + c } else { c * 9 + r }]
                });
                let mut e = BandEnum { m: &m, line: [0; 3], boxm: [0; 3], col: [0; 9], count: 0, cap, steps: 0, sigs: HashSet::new() };
                e.go(0);
                if e.count >= cap {
                    capped += 1;
                }
                cnt[b] = e.count;
                sg[b] = e.sigs.len() as u64;
                stp[b] = (e.count, e.steps);
                per_band.push(e.count);
                per_sig.push(e.sigs.len() as u64);
            }
            cnt.sort_unstable();
            sg.sort_unstable();
            stp.sort_unstable();
            if cnt[0] + cnt[1] < best {
                best_steps = stp[0].1 + stp[1].1;
            }
            best = best.min(cnt[0] + cnt[1]);
            best_s = best_s.min(sg[0] + sg[1]);
        }
        best_two.push(best);
        two_steps.push(best_steps);
        best_two_sig.push(best_s);
    }
    let q = |v: &mut Vec<u64>| -> String {
        v.sort_unstable();
        let n = v.len();
        if n == 0 {
            return "-".into();
        }
        let geo = (v.iter().map(|&x| (x.max(1) as f64).ln()).sum::<f64>() / n as f64).exp();
        format!("min {} p10 {} median {} p90 {} max {} geo-mean {:.0}", v[0], v[n / 10], v[n / 2], v[n * 9 / 10], v[n - 1], geo)
    };
    println!("{name}: puzzles {} (cap {cap}, capped enumerations {capped})", puzzles.len());
    println!("  completions per band (all 6 bands/stacks): {}", q(&mut per_band));
    println!("  distinct interface states per band:        {}", q(&mut per_sig));
    println!("  per puzzle, two smallest bands of the better orientation, completions: {}", q(&mut best_two));
    println!("  per puzzle, two smallest bands of the better orientation, states:      {}", q(&mut best_two_sig));
    let mean = two_steps.iter().sum::<u64>() as f64 / two_steps.len().max(1) as f64;
    println!("  per puzzle, search steps to enumerate those two bands (row-major order): mean {:.0}; {}", mean, q(&mut two_steps));
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("comp") => comp_main(&args[2..]),
        Some("bands") => bands_main(&args[2..]),
        _ => sbench::cli_main(&[
            ("m_base", || Box::new(Ur::new("m_base", 0))),
            ("m_ur", || Box::new(Ur::new("m_ur", 2))),
            ("m_ur1", || Box::new(Ur::new("m_ur1", 1))),
            ("vu_td", || Box::new(VolUr::new("vu_td", false, 0))),
            ("vu_td_ur1", || Box::new(VolUr::new("vu_td_ur1", false, 1))),
            ("vu_td_ur", || Box::new(VolUr::new("vu_td_ur", false, 2))),
            ("vu_vol", || Box::new(VolUr::new("vu_vol", true, 0))),
            ("vu_vol_ur1", || Box::new(VolUr::new("vu_vol_ur1", true, 1))),
            ("vu_vol_ur", || Box::new(VolUr::new("vu_vol_ur", true, 2))),
        ]),
    }
}
