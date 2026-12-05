//! Idea 4: does knowing the first solution S make the uniqueness proof cheaper?
//!
//! Phase 1: tdoku's search with limit 1 gives S. Phase 2 restarts from the root and walks
//! straight to S: at each step it picks a decision, refutes the arm that disagrees with S
//! (any solution found there is the second solution) and applies the arm that agrees.
//! The modes differ in how the decision is picked:
//!   a  cell with the fewest candidates ("cell = S" versus "cell != S")
//!   b  first probe "cell != S" by propagation for every unsolved cell (failed probes are
//!      applied for free, repeated to a fixpoint); then branch on the cell whose off arm
//!      leaves the smallest state
//!   c  tdoku's own band/digit choice
//!   d  probe the off arm of every band/digit option first (as b), then tdoku's choice
//! Stats: branch_nodes = phase-1 nodes + path decisions that needed a real branch + nodes
//! inside the refutations; candidates_tried = every propagation (branch arms and probes).
use crate::{arg, arg_num, stride, Search};
use sudoku_engine::tdoku::lab::LabState;
use sudoku_engine::{Solver, Stats};

pub struct Guided {
    name: &'static str,
    mode: u8,
    stats: Stats,
    /// nodes / propagations spent in phase 2 only
    pub phase2: Stats,
}

impl Guided {
    pub fn new(name: &'static str, mode: u8) -> Self {
        Guided { name, mode, stats: Stats::default(), phase2: Stats::default() }
    }

    /// Refute `off` with tdoku's search. True if it holds a solution (the second one).
    fn refute(&mut self, off: &mut LabState, st: &mut Stats) -> bool {
        let mut se = Search::new(1);
        se.run(off);
        st.branch_nodes += se.stats.branch_nodes;
        st.candidates_tried += se.stats.candidates_tried;
        se.count > 0
    }

    /// Phase 2. Returns true if a second solution exists.
    fn phase2(&mut self, root: &LabState, sol_state: &LabState, st: &mut Stats) -> bool {
        let sol = sol_state.solution();
        let sbit = |cell: usize| 1u16 << (sol[cell] - b'1');
        let mut s = *root;
        let mut opts = Vec::with_capacity(64);
        loop {
            if s.is_solved() {
                return false;
            }
            match self.mode {
                b'a' | b'b' => {
                    let mut cells = s.cells();
                    let mut best: Option<(u32, usize, LabState)> = None;
                    if self.mode == b'b' {
                        // failed-literal probing of the off arms, to a fixpoint
                        let mut again = true;
                        while again {
                            again = false;
                            best = None;
                            for cell in 0..81 {
                                if cells[cell].count_ones() < 2 {
                                    continue;
                                }
                                let mut off = s;
                                st.candidates_tried += 1;
                                if off.restrict_cell(cell, !sbit(cell)) {
                                    let w = off.weight();
                                    if best.as_ref().map_or(true, |b| w < b.0) {
                                        best = Some((w, cell, off));
                                    }
                                } else {
                                    st.candidates_tried += 1;
                                    assert!(s.restrict_cell(cell, sbit(cell)));
                                    cells = s.cells();
                                    again = true;
                                }
                            }
                        }
                        if s.is_solved() {
                            return false;
                        }
                    } else {
                        let mut bc: Option<(u32, usize)> = None;
                        for cell in 0..81 {
                            let n = cells[cell].count_ones();
                            if n >= 2 && bc.map_or(true, |b| n < b.0) {
                                bc = Some((n, cell));
                            }
                        }
                        let (_, cell) = bc.unwrap();
                        let mut off = s;
                        st.candidates_tried += 1;
                        if off.restrict_cell(cell, !sbit(cell)) {
                            best = Some((0, cell, off));
                        } else {
                            // off arm dead by propagation: still a branch node in DPLL terms
                            st.branch_nodes += 1;
                            st.candidates_tried += 1;
                            assert!(s.restrict_cell(cell, sbit(cell)));
                            continue;
                        }
                    }
                    let (_, cell, mut off) = best.unwrap();
                    st.branch_nodes += 1;
                    if self.refute(&mut off, st) {
                        return true;
                    }
                    st.candidates_tried += 1;
                    assert!(s.restrict_cell(cell, sbit(cell)));
                }
                _ => {
                    // which arm of (band, digit) holds S: "first remaining configuration" or "the rest"
                    let first_is_s = |s: &LabState, band: usize, bit: u16| {
                        let cur = s.band_configurations(band);
                        let want = sol_state.band_configurations(band);
                        let first = (0..6).find(|&i| cur[i] & bit != 0).unwrap();
                        want[first] & bit != 0
                    };
                    if self.mode == b'd' {
                        let mut again = true;
                        while again {
                            again = false;
                            opts.clear();
                            for b in 0..6 {
                                s.band_options(b, &mut opts);
                            }
                            for &(band, bit, _) in opts.iter() {
                                let cur = s.band_configurations(band);
                                if (0..6).filter(|&i| cur[i] & bit != 0).count() < 2 {
                                    continue; // fixed by an earlier probe in this sweep
                                }
                                let on_first = first_is_s(&s, band, bit);
                                let mut off = s;
                                st.candidates_tried += 1;
                                if !off.decide_band(band, bit, !on_first) {
                                    st.candidates_tried += 1;
                                    assert!(s.decide_band(band, bit, on_first));
                                    again = true;
                                }
                            }
                        }
                    }
                    let Some((band, bit)) = s.default_choice() else { return false };
                    let on_first = first_is_s(&s, band, bit);
                    let mut off = s;
                    st.branch_nodes += 1;
                    st.candidates_tried += 1;
                    if off.decide_band(band, bit, !on_first) && self.refute(&mut off, st) {
                        return true;
                    }
                    st.candidates_tried += 1;
                    assert!(s.decide_band(band, bit, on_first));
                }
            }
        }
    }
}

impl Solver for Guided {
    fn name(&self) -> &'static str {
        self.name
    }
    fn solve(&mut self, puzzle: &[u8; 81], limit: u32, solution: &mut [u8; 81]) -> u32 {
        let Some(root) = LabState::from_puzzle(puzzle) else { return 0 };
        let mut se = Search::new(if limit == 2 { 1 } else { limit });
        let mut s = root;
        se.run(&mut s);
        self.stats.branch_nodes += se.stats.branch_nodes;
        self.stats.candidates_tried += se.stats.candidates_tried;
        let Some(first) = se.first else { return 0 };
        *solution = first.solution();
        if limit != 2 {
            return se.count;
        }
        let mut st = Stats::default();
        let second = self.phase2(&root, &first, &mut st);
        self.stats.branch_nodes += st.branch_nodes;
        self.stats.candidates_tried += st.candidates_tried;
        self.phase2.branch_nodes += st.branch_nodes;
        self.phase2.candidates_tried += st.candidates_tried;
        1 + second as u32
    }
    fn stats(&self) -> Stats {
        self.stats
    }
    fn reset_stats(&mut self) {
        self.stats = Stats::default();
    }
}

/// `after1 --dataset D [--n N]`: how much of tdoku's limit-2 search happens after the first
/// solution, and what each guided phase 2 costs instead (nodes, propagations).
pub fn after1_main(args: &[String]) {
    let puzzles = sbench::load_puzzles(&arg(args, "dataset").expect("--dataset"));
    let idx = stride(puzzles.len(), arg_num(args, "n", 0usize));
    let (mut n1, mut n2, mut p1, mut p2, mut same, mut zero2) = (0u64, 0u64, 0u64, 0u64, 0u64, 0u64);
    let mut out = [0u8; 81];
    for &i in &idx {
        let p: &[u8; 81] = puzzles[i][..81].try_into().unwrap();
        let mut a = Stats::default();
        let mut b = Stats::default();
        for (limit, st) in [(1, &mut a), (2, &mut b)] {
            let mut se = Search::new(limit);
            if let Some(mut s) = LabState::from_puzzle(p) {
                se.run(&mut s);
            }
            *st = se.stats;
        }
        n1 += a.branch_nodes;
        n2 += b.branch_nodes;
        p1 += a.candidates_tried;
        p2 += b.candidates_tried;
        same += (a.branch_nodes == b.branch_nodes) as u64;
        zero2 += (b.branch_nodes == 0) as u64;
    }
    let n = idx.len() as f64;
    println!(
        "tdoku rule: puzzles {} | limit1 nodes/puzzle {:.3} props {:.3} | limit2 nodes/puzzle {:.3} props {:.3} | after first solution: nodes {:.3} ({:.1}%) props {:.3} ({:.1}%) | puzzles with no work after first solution {} (of which no branch at all {})",
        idx.len(),
        n1 as f64 / n,
        p1 as f64 / n,
        n2 as f64 / n,
        p2 as f64 / n,
        (n2 - n1) as f64 / n,
        100.0 * (n2 - n1) as f64 / n2.max(1) as f64,
        (p2 - p1) as f64 / n,
        100.0 * (p2 - p1) as f64 / p2.max(1) as f64,
        same,
        zero2
    );
    for mode in [b'a', b'b', b'c', b'd'] {
        let mut g = Guided::new("guided", mode);
        for &i in &idx {
            let p: &[u8; 81] = puzzles[i][..81].try_into().unwrap();
            g.solve(p, 2, &mut out);
        }
        println!(
            "guided_{}: phase-2 nodes/puzzle {:.3} props/puzzle {:.3}  (tdoku continuing: nodes {:.3} props {:.3}) -> node ratio {:.2} prop ratio {:.2}",
            mode as char,
            g.phase2.branch_nodes as f64 / n,
            g.phase2.candidates_tried as f64 / n,
            (n2 - n1) as f64 / n,
            (p2 - p1) as f64 / n,
            g.phase2.branch_nodes as f64 / (n2 - n1).max(1) as f64,
            g.phase2.candidates_tried as f64 / (p2 - p1).max(1) as f64
        );
    }
}
