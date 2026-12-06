//! `apex`: our engine. Three stages, each handing over only what it could not finish:
//!
//! 1. **Front end** (`front.rs`): the whole 9x9x9 candidate cube as band bitboards in a few
//!    SIMD registers; naked/hidden singles and locked candidates for every digit and band
//!    at once, in rounds, until the grid is solved, contradicted or stuck. Most easy
//!    puzzles end here.
//! 2. **Short search on the front-end state**: a puzzle that is stuck with at most 50
//!    undecided cells gets up to 16 guesses in an incremental band-word search (`jcz.rs`,
//!    ported from hydrosudoku's subband engine): only the (digit, band) words a guess
//!    touches are re-evaluated. (Before round 2 these guesses were propagated by the front
//!    end's whole-board rounds and gated by min_new = 6; `apex_rw120_fr_m6`.)
//! 3. **Triad search** (`crate::tdoku::search`): the front end's candidates are injected into
//!    the tdoku-style box/band state (no second pass over the clues) and searched with the
//!    tdoku port's propagation and the branch-volume rule.
//!
//! Attribution: stage 3 is built on the Rust port of tdoku (BSD-2-Clause, Tom Dillon) and of
//! the branch-volume heuristic of tdoku PR #14 (BSD-2-Clause, TonyCongqianWang); see
//! `engine/LICENSE-tdoku`. Stage 2 is ported from hydrosudoku (BSD-2-Clause, Tássio
//! Virgínio, with parts credited there to fastdoku, BSD-2-Clause, rocketbombs); see
//! `engine/LICENSE-hydrosudoku`. The band-bitboard representation of stage 1 is the JCZSolve
//! family's idea; the round-based evaluation and the code are ours.

pub mod front;
pub mod jcz;
pub mod naked;
#[cfg(all(target_arch = "x86_64", target_feature = "avx2", target_feature = "bmi2"))]
pub mod cells;

use crate::tdoku::search::{Policy, Search};
use crate::{Solver, Stats};
use front::{Boards, Node, Outcome, Reg};

/// Registers of the front end: 4 x 256-bit on x86-64 (also in AVX-512 builds: a 512-bit
/// front end is 8-12% faster on puzzles it finishes alone, but the 256-bit search behind it
/// then ran 6-24% slower on this CPU; research/simd/REPORT.md section 1.8), with digit 8 in
/// the pad words (`front::Y2P`; the 5-register layout `front::Y2` is the variant `_y2`),
/// 9 x 128-bit in WebAssembly.
#[cfg(target_arch = "x86_64")]
pub type DefaultReg = front::Y2P;
#[cfg(target_arch = "x86_64")]
pub const DEFAULT_NR: usize = 4;
#[cfg(target_arch = "wasm32")]
pub type DefaultReg = front::W1;
#[cfg(target_arch = "wasm32")]
pub const DEFAULT_NR: usize = 9;

/// Tuning knobs (see DECISIONS.md for the measurements behind the defaults).
#[derive(Clone, Copy, Debug)]
pub struct Config {
    /// Stage 2: at most this many guesses on the front-end state (0 = skip stage 2) ...
    pub budget: u32,
    /// ... only if at most this many cells are undecided at the first fixpoint ...
    pub max_open: u32,
    /// ... and the front end decided at least this many cells beyond the clues.
    pub min_new: u32,
    /// Stage 3 branching rule.
    pub policy: Policy,
    /// Stage 3: assert the smaller-volume configuration first on two-configuration digits.
    pub smaller_first: bool,
    /// Stage 2 engine: the incremental band-word search (`jcz.rs`) instead of front-end rounds.
    pub jcz: bool,
    /// Puzzles outside stage 2's gate with at most this many undecided cells go to the
    /// incremental band-word search (0 = never).
    pub jcz_open: u32,
    /// Stage 3: re-run the triad rules on the injected state before searching
    /// (`crate::tdoku::repropagate`; experimental, `_rp`).
    pub reprop: bool,
    /// Stage 3: root template elimination at root weight >= this (0 = off; `Search::template_w`).
    pub template_w: u32,
    /// Stage 3: ... and root weight < this (`Search::template_hi`).
    pub template_hi: u32,
    /// Stage 3: ... and the puzzle has at least this many clues (`Search::template_clues`).
    pub template_clues: u32,
    /// Stage 3: per-digit kernel of the template step (`Search::template_kernel`).
    pub template_kernel: crate::tdoku::TemplateKernel,
    /// Stage 1: 0 = rounds (`Node::run`), 1 = naked rounds first (`naked::run`), 2 = cell-major
    /// front end (`cells`, x86-64 AVX2 + BMI2 only; elsewhere it falls back to 0), 3 = the same
    /// with the duplicate-clue test before the first sweep, 4 = the cell-major naked-single
    /// sweeps to their first stall, then the rounds of 0 on that state (same targets as 2).
    pub front: u8,
    /// With `front` 0 on x86-64 AVX2 + BMI2: puzzles with at least this many clues take the
    /// cell-major front end instead (0 = never). Many clues: naked singles do most or all of
    /// the work, which is where its sweeps are cheaper than the rounds.
    pub cm_clues: u32,
    /// Stage 3 volume chooser kernel (`Search::chooser`): 0 = round 2's (default), 1 = round
    /// 3's (`_cv1`: same choices, 11-12% fewer chooser instructions with AVX2 flags; timed as a
    /// tie, so not the default), 2 = both, panicking if they differ (`_cvk`).
    pub chooser: u8,
}

impl Config {
    pub const DEFAULT: Config = Config { budget: 16, max_open: 50, min_new: 0, policy: Policy::VolumeIfRootWeight(120), smaller_first: true, jcz: true, jcz_open: 0, reprop: false, template_w: 150, template_hi: u32::MAX, template_clues: 21, template_kernel: crate::tdoku::TemplateKernel::Auto, front: 0, cm_clues: 30, chooser: 0 };
    /// `policy_by_name` spelling of `DEFAULT.policy`.
    pub const DEFAULT_RULE: &'static str = "rw120";
}

pub struct ApexWith<R: Reg, const NR: usize> {
    back: Search,
    cfg: Config,
    name: &'static str,
    stats: Stats,
    limit: u32,
    count: u32,
    guesses: u32,
    tried: u32,
    aborted: bool,
    first: Boards,
    _r: core::marker::PhantomData<R>,
}

/// The engine with this build's widest front-end registers.
pub type Apex = ApexWith<DefaultReg, DEFAULT_NR>;

impl<R: Reg, const NR: usize> ApexWith<R, NR> {
    pub fn with_config(name: &'static str, cfg: Config) -> Self {
        let mut back = Search::new(name, cfg.policy);
        back.smaller_first = cfg.smaller_first;
        back.chooser = cfg.chooser;
        back.reprop = cfg.reprop;
        back.template_w = cfg.template_w;
        back.template_hi = cfg.template_hi;
        back.template_clues = cfg.template_clues;
        back.template_kernel = cfg.template_kernel;
        ApexWith {
            back,
            cfg,
            name,
            stats: Stats::default(),
            limit: 1,
            count: 0,
            guesses: 0,
            tried: 0,
            aborted: false,
            first: Boards([[0; 4]; 12]),
            _r: core::marker::PhantomData,
        }
    }

    pub fn new() -> Self {
        Self::with_config("apex", Config::DEFAULT)
    }

    /// `node` is at a fixpoint with undecided cells: branch on a cell with the fewest
    /// candidates (a two-candidate cell if there is one).
    unsafe fn search(&mut self, node: &mut Node<R, NR>) {
        if self.guesses >= self.cfg.budget {
            self.aborted = true;
            return;
        }
        self.guesses += 1;
        let mut b = Boards([[0; 4]; 12]);
        node.store(&mut b);
        let (mut band, mut bit, mut best) = (0usize, 0u32, 0u32);
        for bd in 0..3 {
            let (mut c1, mut c2, mut c3) = (0u32, 0u32, 0u32);
            for d in 0..9 {
                let w = b.0[d][bd];
                c3 |= c2 & w;
                c2 |= c1 & w;
                c1 |= w;
            }
            let two = c2 & !c3;
            if two != 0 {
                (band, bit, best) = (bd, two & two.wrapping_neg(), 2);
                break;
            }
            if c2 != 0 && best == 0 {
                (band, bit, best) = (bd, c2 & c2.wrapping_neg(), 3);
            }
        }
        debug_assert!(best != 0);
        let mut ds = [0usize; 9];
        let mut nd = 0;
        for d in 0..9 {
            if b.0[d][band] & bit != 0 {
                ds[nd] = d;
                nd += 1;
            }
        }
        for i in 0..nd {
            self.tried += 1;
            if i + 1 < nd {
                let mut c = *node;
                c.place(ds[i], band, bit);
                self.descend(&mut c);
                if self.count >= self.limit || self.aborted {
                    return;
                }
                node.remove(ds[i], band, bit);
            } else {
                node.place(ds[i], band, bit);
                self.descend(node);
            }
        }
    }

    unsafe fn descend(&mut self, node: &mut Node<R, NR>) {
        match node.run().0 {
            Outcome::Solved => {
                self.count += 1;
                if self.count == 1 {
                    node.store(&mut self.first);
                }
            }
            Outcome::Contradiction => {}
            Outcome::Stuck => self.search(node),
        }
    }
}

impl<R: Reg, const NR: usize> ApexWith<R, NR> {
    /// Incremental band-word search from the front end's fixpoint; `None` if it ran out of
    /// budget (the caller hands the same state to stage 3).
    #[inline(always)]
    unsafe fn run_jcz(&mut self, state: &Boards, limit: u32, solution: &mut [u8; 81]) -> Option<u32> {
        let mut st = jcz::State::from_boards(&state.0);
        let mut j = jcz::Jcz { limit, count: 0, first: [0; 27], guesses: 0, tried: 0, budget: self.cfg.budget, aborted: false };
        j.run(&mut st);
        if j.aborted {
            return None;
        }
        self.stats.branch_nodes += j.guesses as u64;
        self.stats.candidates_tried += j.tried as u64;
        if j.count > 0 {
            let mut b = Boards([[0; 4]; 12]);
            for band in 0..3 {
                for d in 0..9 {
                    b.0[d][band] = j.first[9 * band + d];
                }
            }
            front::format(&b, front::allx(), b'0', solution);
        }
        Some(j.count)
    }
}

impl<R: Reg, const NR: usize> Default for ApexWith<R, NR> {
    fn default() -> Self {
        Self::new()
    }
}

impl<R: Reg, const NR: usize> Solver for ApexWith<R, NR> {
    fn name(&self) -> &'static str {
        self.name
    }

    #[inline]
    fn solve(&mut self, puzzle: &[u8; 81], limit: u32, solution: &mut [u8; 81]) -> u32 {
        unsafe {
            #[cfg(all(target_arch = "x86_64", target_feature = "avx2", target_feature = "bmi2"))]
            if self.cfg.front == 2 || self.cfg.front == 3 || (self.cfg.cm_clues > 0 && self.cfg.front == 0 && cells::clue_count(puzzle) >= self.cfg.cm_clues) {
                return cells::solve(self, puzzle, limit, solution);
            }
            #[cfg(all(target_arch = "x86_64", target_feature = "avx2", target_feature = "bmi2"))]
            let hybrid = self.cfg.front == 4;
            #[cfg(not(all(target_arch = "x86_64", target_feature = "avx2", target_feature = "bmi2")))]
            let hybrid = false;
            // clues as cells (round front end) or counted from the bytes (hybrid)
            let s0;
            let mut node;
            let (outcome, ones);
            if hybrid {
                // naked-single sweeps of the cell-major front end to their first stall, then
                // the round front end on that state (its decided cells are already applied)
                #[cfg(all(target_arch = "x86_64", target_feature = "avx2", target_feature = "bmi2"))]
                match cells::front_with::<false, false>(puzzle, solution).0 {
                    cells::Front::Solved => return 1,
                    cells::Front::Contradiction => return 0,
                    cells::Front::Stuck(state, words, _) => {
                        node = Node::<R, NR> { m: [R::zero(); NR], n: [R::zero(); NR], any: front::xo::zero(), solved: front::x_from_words(words) };
                        node.load(&state);
                        (outcome, ones, _) = node.run();
                        s0 = None;
                    }
                }
                #[cfg(not(all(target_arch = "x86_64", target_feature = "avx2", target_feature = "bmi2")))]
                unreachable!();
            } else {
                let s = front::slices(puzzle);
                node = Node::<R, NR>::root(&s);
                (outcome, ones, _) = if self.cfg.front == 1 { naked::run(&mut node) } else { node.run_root() };
                s0 = Some(s[0]);
            }
            let pop = |x: front::X| {
                let w = front::x_to_words(x);
                w[0].count_ones() + w[1].count_ones() + w[2].count_ones()
            };
            let clue_count = || match s0 {
                Some(x) => pop(x),
                #[cfg(all(target_arch = "x86_64", target_feature = "avx2", target_feature = "bmi2"))]
                None => cells::clue_count(puzzle),
                #[cfg(not(all(target_arch = "x86_64", target_feature = "avx2", target_feature = "bmi2")))]
                None => unreachable!(),
            };
            match outcome {
                Outcome::Solved => {
                    let mut state = Boards([[0; 4]; 12]);
                    node.store(&mut state);
                    front::format(&state, ones, b'0', solution);
                    1
                }
                Outcome::Contradiction => 0,
                Outcome::Stuck => {
                    if self.cfg.template_clues > 0 {
                        // read by stage 3's template gate, whichever path reaches it
                        self.back.clues = clue_count();
                    }
                    if self.cfg.budget > 0 {
                        let (decided, clues) = (pop(ones), if self.cfg.min_new > 0 { clue_count() } else { 0 });
                        let open = 81 - decided;
                        let gate2 = open <= self.cfg.max_open && decided - clues >= self.cfg.min_new;
                        if (gate2 && self.cfg.jcz) || (!gate2 && open <= self.cfg.jcz_open) {
                            let mut state = Boards([[0; 4]; 12]);
                            node.store(&mut state);
                            if let Some(c) = self.run_jcz(&state, limit, solution) {
                                return c;
                            }
                            return self.back.solve_boards(&state.0, limit, solution);
                        }
                        if gate2 {
                            (self.limit, self.count, self.guesses, self.tried, self.aborted) = (limit, 0, 0, 0, false);
                            let mut root = node;
                            self.search(&mut root);
                            if !self.aborted {
                                // counted only when stage 2 finishes the puzzle: an aborted
                                // attempt is redone by stage 3, whose nodes are counted there
                                self.stats.branch_nodes += self.guesses as u64;
                                self.stats.candidates_tried += self.tried as u64;
                                if self.count > 0 {
                                    front::format(&self.first, front::allx(), b'0', solution);
                                }
                                return self.count;
                            }
                        }
                    }
                    let mut state = Boards([[0; 4]; 12]);
                    node.store(&mut state);
                    self.back.solve_boards(&state.0, limit, solution)
                }
            }
        }
    }

    fn stats(&self) -> Stats {
        let b = self.back.stats();
        Stats { branch_nodes: b.branch_nodes + self.stats.branch_nodes, candidates_tried: b.candidates_tried + self.stats.candidates_tried }
    }
    fn reset_stats(&mut self) {
        self.back.reset_stats();
        self.stats = Stats::default();
    }
}

/// Experimental variants by name, for the harness: `apex_<rule>[_nob][_y2|_x1]` with
/// `<rule>` as in [`crate::tdoku::search::policy_by_name`] (`cheap`, `vol`, `vf<k>`, `vn<k>`);
/// `_nob` skips stage 2; `_b<n>` / `_o<n>` / `_m<n>` set stage 2's budget / max_open / min_new; `_nosf` keeps PR #14's value order; `_cv1` uses the round-3 volume chooser kernel (same choices, fewer instructions), `_cvk` runs both kernels and panics if they differ; `_j` / `_fr` run stage 2 with the incremental band-word search (`jcz.rs`, the default) / with front-end rounds (the engine before round 2 is `apex_rw120_fr_m6`); `_q<n>` sends stuck puzzles outside stage 2's gate with at most n undecided cells to that search; `_rp` re-propagates the injected state; `_ns` runs naked rounds first, `_cm` the cell-major front end, `_cmu` the same with the duplicate-clue test up front, `_cmh` the cell-major naked-single sweeps to their first stall and then the round front end (`apex_ns`, `apex_cm`, `apex_cmu`, `apex_cmh`: default rule); `_cc<n>` sends puzzles with at least n clues to the cell-major front end and the rest to the rounds; `_te<w>` eliminates template-free band configurations at the root of stage 3 if its weight is >= w (and < u with `_tu<u>`, and only for puzzles with at least c clues with `_tc<c>`; `_ts` forces its scalar kernel, `_tk` runs the scalar and the AVX2 kernel and panics if they differ); `_z4` / `_y2` / `_x1` force 512 / 256 / 128-bit front-end registers; `_p4`: 256-bit with digit 8 packed into the pad words (4 registers, the x86-64 default).
pub fn variant(name: &str) -> Option<Box<dyn Solver>> {
    let rest = name.strip_prefix("apex_")?;
    // `apex_ns...` / `apex_cm...`: the default rule with another front end
    let rest = if rest.starts_with("ns") || rest.starts_with("cm") { [Config::DEFAULT_RULE, rest].join("_") } else { rest.to_string() };
    let mut parts = rest.split('_');
    let policy = crate::tdoku::search::policy_by_name(parts.next()?)?;
    let mut cfg = Config { policy, ..Config::DEFAULT };
    let mut reg = "";
    for p in parts {
        match p {
            "ns" => cfg.front = 1,
            "cm" => cfg.front = 2,
            "cmu" => cfg.front = 3,
            "cmh" => cfg.front = 4,
            "nob" => cfg.budget = 0,
            "nosf" => cfg.smaller_first = false,
            "cv1" => cfg.chooser = 1,
            "cvk" => cfg.chooser = 2,
            "j" => cfg.jcz = true,
            "fr" => cfg.jcz = false,
            "rp" => cfg.reprop = true,
            "ts" => cfg.template_kernel = crate::tdoku::TemplateKernel::Scalar,
            "tk" => cfg.template_kernel = crate::tdoku::TemplateKernel::Check,
            _ if p.len() > 2 && p.starts_with("cc") && p[2..].bytes().all(|c| c.is_ascii_digit()) => cfg.cm_clues = p[2..].parse().ok()?,
            _ if p.len() > 2 && p.starts_with("tc") && p[2..].bytes().all(|c| c.is_ascii_digit()) => cfg.template_clues = p[2..].parse().ok()?,
            _ if p.len() > 2 && p.starts_with("tu") && p[2..].bytes().all(|c| c.is_ascii_digit()) => cfg.template_hi = p[2..].parse().ok()?,
            _ if p.len() > 2 && p.starts_with("te") && p[2..].bytes().all(|c| c.is_ascii_digit()) => cfg.template_w = p[2..].parse().ok()?,
            _ if p.len() > 1 && p[1..].bytes().all(|c| c.is_ascii_digit()) && matches!(p.as_bytes()[0], b'b' | b'o' | b'm' | b'q') => {
                let v: u32 = p[1..].parse().ok()?;
                match p.as_bytes()[0] {
                    b'b' => cfg.budget = v,
                    b'o' => cfg.max_open = v,
                    b'q' => cfg.jcz_open = v,
                    _ => cfg.min_new = v,
                }
            }
            "y2" | "x1" | "z4" | "p4" => reg = p,
            _ => return None,
        }
    }
    // the naked-rounds front end (`naked.rs`) is written for the unpacked layouts
    if cfg.front == 1 && reg == "p4" {
        return None;
    }
    #[cfg(target_arch = "x86_64")]
    let reg = if cfg.front == 1 && reg.is_empty() { "y2" } else { reg };
    let name: &'static str = Box::leak(name.to_string().into_boxed_str());
    Some(match reg {
        #[cfg(target_arch = "x86_64")]
        "y2" => Box::new(ApexWith::<front::Y2, 5>::with_config(name, cfg)),
        #[cfg(all(target_arch = "x86_64", target_feature = "avx512f", target_feature = "avx512bw", target_feature = "avx512vl"))]
        "z4" => Box::new(ApexWith::<front::Z4, 3>::with_config(name, cfg)),
        #[cfg(target_arch = "x86_64")]
        "p4" => Box::new(ApexWith::<front::Y2P, 4>::with_config(name, cfg)),
        #[cfg(target_arch = "x86_64")]
        "x1" => Box::new(ApexWith::<front::X1, 9>::with_config(name, cfg)),
        "" => Box::new(Apex::with_config(name, cfg)),
        _ => return None,
    })
}
