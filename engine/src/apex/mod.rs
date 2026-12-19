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
//!    AVX2-only x86-64 builds (D53): the cell-major front end for every puzzle, up to 32
//!    guesses, and a gate of 55 open cells at limit 1 (`Config::DEFAULT`).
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
/// 8 x 128-bit in WebAssembly (`front::W1P`, digit 8 in the pad words of registers 0, 1, 2;
/// the 9-register layout `front::W1` measured 6-13% slower in Node on the easy sets).
#[cfg(target_arch = "x86_64")]
pub type DefaultReg = front::Y2P;
#[cfg(target_arch = "x86_64")]
pub const DEFAULT_NR: usize = 4;
#[cfg(target_arch = "wasm32")]
pub type DefaultReg = front::W1P;
#[cfg(target_arch = "wasm32")]
pub const DEFAULT_NR: usize = 8;

/// Tuning knobs (see DECISIONS.md for the measurements behind the defaults).
#[derive(Clone, Copy, Debug)]
pub struct Config {
    /// Stage 2: at most this many guesses on the front-end state (0 = skip stage 2) ...
    pub budget: u32,
    /// ... only if at most this many cells are undecided at the first fixpoint ...
    pub max_open: u32,
    /// ... with this in place of `max_open` at limit 1 (first solution), if not 0 (variant
    /// `_l<n>`; off by default). A wider gate helps limit 1 and costs limit 2 on Zen 5 with
    /// AVX2 flags (`bench/results/sudoku-zen5-sweep2/`).
    pub max_open_l1: u32,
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
    /// Round-2 cell-major parse, output and hand-over (cells -> `Boards` -> band-word state),
    /// kept as the variant `_oh` for same-run comparisons.
    pub old_hand: bool,
    /// Cell-major parse, output and hand-over with AVX-512 BW/VL/VBMI kernels where the build
    /// has them (variant `_c5`; same results). Off: on this CPU the AVX2 kernels were 8.5%
    /// faster on kaggle with AVX-512 flags (`DECISIONS.md` R3-hand-2).
    pub wide_cells: bool,
    /// Stage 3 volume chooser kernel (`Search::chooser`): 0 = round 2's (default), 1 = round
    /// 3's (`_cv1`: same choices, 11-12% fewer chooser instructions with AVX2 flags; timed as a
    /// tie, so not the default), 2 = both, panicking if they differ (`_cvk`).
    pub chooser: u8,
}

impl Config {
    /// Stage 2's open-cell gate for a call with this `limit` (`max_open`, or `max_open_l1` at
    /// limit 1 when set).
    #[inline(always)]
    pub fn max_open_for(&self, limit: u32) -> u32 {
        if limit == 1 && self.max_open_l1 > 0 { self.max_open_l1 } else { self.max_open }
    }

    /// Stage 3 branching rule of `DEFAULT`. Everywhere but WebAssembly: the volume rule gated
    /// by root weight (D15).
    #[cfg(not(target_arch = "wasm32"))]
    const DEFAULT_POLICY: Policy = Policy::VolumeIfRootWeight(120);
    /// WebAssembly: tdoku's rule at every node. One call of the volume chooser costs more than
    /// half a search node there (0.49 to 0.56 µs against 0.82 to 0.98 µs per node, Node 22),
    /// more than the nodes it saves are worth on every dataset measured; natively the same
    /// switch costs 7% to 30% on the hard sets (`research/round4/WASM_MAGICTOUR.md`). So the
    /// wasm tree is `apex_cheap`'s native tree, and `apex_rw120` is the native tree in wasm.
    #[cfg(target_arch = "wasm32")]
    const DEFAULT_POLICY: Policy = Policy::Cheap;

    /// The configuration every variant name (`apex_<rule>_...`) is parsed on, in every build,
    /// so that a name means the same engine in every build. It is `DEFAULT` except in
    /// AVX2-only x86-64 builds.
    pub const BASE: Config = Config { budget: 16, max_open: 50, max_open_l1: 0, min_new: 0, policy: Self::DEFAULT_POLICY, smaller_first: true, jcz: true, jcz_open: 0, reprop: false, template_w: 150, template_hi: u32::MAX, template_clues: 21, template_kernel: crate::tdoku::TemplateKernel::Auto, front: 0, cm_clues: 30, old_hand: false, wide_cells: false, chooser: 0 };
    /// `apex` itself. In x86-64 builds with AVX2 and BMI2 but without AVX-512 (the portable
    /// build, `-C target-cpu=x86-64-v3`) it is `apex_cm_cv1_b32_l55` (D53): the cell-major
    /// front end for every puzzle, the round-3 volume chooser kernel, a stage-2 budget of 32 and
    /// a stage-2 gate of 55 open cells at limit 1 (50 at limit 2). Elsewhere it is `BASE`.
    #[cfg(all(target_arch = "x86_64", target_feature = "avx2", target_feature = "bmi2", not(target_feature = "avx512f")))]
    pub const DEFAULT: Config = Config { front: 2, chooser: 1, budget: 32, max_open_l1: 55, ..Self::BASE };
    #[cfg(not(all(target_arch = "x86_64", target_feature = "avx2", target_feature = "bmi2", not(target_feature = "avx512f"))))]
    pub const DEFAULT: Config = Self::BASE;
    /// `policy_by_name` spelling of `DEFAULT.policy` (the same in `BASE`).
    #[cfg(not(target_arch = "wasm32"))]
    pub const DEFAULT_RULE: &'static str = "rw120";
    #[cfg(target_arch = "wasm32")]
    pub const DEFAULT_RULE: &'static str = "cheap";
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
        self.run_jcz_state(jcz::State::from_boards(&state.0), limit, solution)
    }

    /// [`Self::run_jcz`] from a prepared state.
    #[inline(always)]
    unsafe fn run_jcz_state(&mut self, mut st: jcz::State, limit: u32, solution: &mut [u8; 81]) -> Option<u32> {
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

    /// [`Self::run_jcz`] from band words (`poss[9 * band + digit]`, undecided cells per band),
    /// written by the cell-major front end without `Boards`.
    #[cfg(all(target_arch = "x86_64", target_feature = "avx2", target_feature = "bmi2"))]
    #[inline(always)]
    unsafe fn run_jcz_words(&mut self, poss: &[u32; 27], unsolved: [u32; 3], limit: u32, solution: &mut [u8; 81]) -> Option<u32> {
        let mut st = jcz::State::from_words(*poss, unsolved);
        let mut j = jcz::Jcz { limit, count: 0, first: [0; 27], guesses: 0, tried: 0, budget: self.cfg.budget, aborted: false };
        j.run(&mut st);
        if j.aborted {
            return None;
        }
        self.stats.branch_nodes += j.guesses as u64;
        self.stats.candidates_tried += j.tried as u64;
        if j.count > 0 {
            front::format_band_words(&j.first, solution);
        }
        Some(j.count)
    }
}

impl<R: Reg, const NR: usize> ApexWith<R, NR> {
    /// Stages 2 and 3 after the round front end (`outcome`, decided cells `ones`).
    #[inline(always)]
    unsafe fn rounds_tail(&mut self, node: &mut Node<R, NR>, outcome: Outcome, ones: front::X, clues: u32, limit: u32, solution: &mut [u8; 81]) -> u32 {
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
                    self.back.clues = clues;
                }
                if self.cfg.budget > 0 {
                    let w = front::x_to_words(ones);
                    let decided = w[0].count_ones() + w[1].count_ones() + w[2].count_ones();
                    let open = 81 - decided;
                    let gate2 = open <= self.cfg.max_open_for(limit) && (self.cfg.min_new == 0 || decided - clues >= self.cfg.min_new);
                    if (gate2 && self.cfg.jcz) || (!gate2 && open <= self.cfg.jcz_open) {
                        let mut state = Boards([[0; 4]; 12]);
                        node.store(&mut state);
                        // at a stuck fixpoint `ones` is exactly the cells with one candidate
                        let st = jcz::State::from_boards_open(&state.0, [front::ALL & !w[0], front::ALL & !w[1], front::ALL & !w[2]]);
                        if let Some(c) = self.run_jcz_state(st, limit, solution) {
                            return c;
                        }
                        return self.back.solve_boards(&state.0, limit, solution);
                    }
                    if gate2 {
                        if let Some(c) = self.stage2_rounds(node, limit, solution) {
                            return c;
                        }
                    }
                }
                let mut state = Boards([[0; 4]; 12]);
                node.store(&mut state);
                self.back.solve_boards(&state.0, limit, solution)
            }
        }
    }

    /// The round-based stage 2 of round 1 (variants `_fr`); `None` if it ran out of budget.
    #[cold]
    #[inline(never)]
    unsafe fn stage2_rounds(&mut self, node: &Node<R, NR>, limit: u32, solution: &mut [u8; 81]) -> Option<u32> {
        (self.limit, self.count, self.guesses, self.tried, self.aborted) = (limit, 0, 0, 0, false);
        let mut root = *node;
        self.search(&mut root);
        if self.aborted {
            return None;
        }
        // counted only when stage 2 finishes the puzzle: an aborted attempt is redone by
        // stage 3, whose nodes are counted there
        self.stats.branch_nodes += self.guesses as u64;
        self.stats.candidates_tried += self.tried as u64;
        if self.count > 0 {
            front::format(&self.first, front::allx(), b'0', solution);
        }
        Some(self.count)
    }

    /// Front ends other than the default ones: naked rounds first (`_ns`) and the hybrid
    /// (`_cmh`). Out of line so that the default `solve` does not carry them.
    #[cold]
    #[inline(never)]
    unsafe fn solve_rounds_rare(&mut self, puzzle: &[u8; 81], limit: u32, solution: &mut [u8; 81]) -> u32 {
        #[cfg(all(target_arch = "x86_64", target_feature = "avx2", target_feature = "bmi2"))]
        if self.cfg.front == 4 {
            // naked-single sweeps of the cell-major front end to their first stall, then
            // the round front end on that state (its decided cells are already applied)
            return match cells::front_with::<false, false>(puzzle, solution).0 {
                cells::Front::Solved => 1,
                cells::Front::Contradiction => 0,
                cells::Front::Stuck(state, words, _) => {
                    let mut node = Node::<R, NR> { m: [R::zero(); NR], n: [R::zero(); NR], any: front::xo::zero(), solved: front::x_from_words(words) };
                    node.load(&state);
                    let (outcome, ones, _) = node.run();
                    self.rounds_tail(&mut node, outcome, ones, cells::clue_count(puzzle), limit, solution)
                }
            };
        }
        // `_ns`; elsewhere (no cell-major front end) every other front end falls back to the rounds
        let s = front::slices(puzzle);
        let mut node = Node::<R, NR>::root(&s);
        let (outcome, ones, _) = if self.cfg.front == 1 { naked::run(&mut node) } else { node.run_root() };
        let w = front::x_to_words(s[0]);
        let clues = w[0].count_ones() + w[1].count_ones() + w[2].count_ones();
        self.rounds_tail(&mut node, outcome, ones, clues, limit, solution)
    }

    /// The cell-major front end with the duplicate-clue test up front (`_cmu`) or with the
    /// round-2 parse, output and hand-over (`_oh`). Out of line, as above.
    #[cfg(all(target_arch = "x86_64", target_feature = "avx2", target_feature = "bmi2"))]
    #[cold]
    #[inline(never)]
    unsafe fn solve_cells_rare(&mut self, puzzle: &[u8; 81], clues: u32, limit: u32, solution: &mut [u8; 81]) -> u32 {
        match (self.cfg.front == 3, self.cfg.old_hand) {
            (false, false) => cells::solve::<R, NR, false, false, false>(self, puzzle, clues, limit, solution),
            (true, false) => cells::solve::<R, NR, true, false, false>(self, puzzle, clues, limit, solution),
            (false, true) => cells::solve::<R, NR, false, true, false>(self, puzzle, clues, limit, solution),
            (true, true) => cells::solve::<R, NR, true, true, false>(self, puzzle, clues, limit, solution),
        }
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
            // clue count from the front-end switch, reused by stage 3's template gate
            // (u32::MAX: not counted yet)
            #[allow(unused_mut)]
            let mut clues = u32::MAX;
            #[cfg(all(target_arch = "x86_64", target_feature = "avx2", target_feature = "bmi2"))]
            {
                let forced = self.cfg.front == 2 || self.cfg.front == 3;
                if forced || (self.cfg.cm_clues > 0 && self.cfg.front == 0) {
                    clues = cells::clue_count(puzzle);
                    if forced || clues >= self.cfg.cm_clues {
                        if self.cfg.front == 3 || self.cfg.old_hand {
                            return self.solve_cells_rare(puzzle, clues, limit, solution);
                        }
                        if cells::HAS_WIDE && self.cfg.wide_cells {
                            return cells::solve::<R, NR, false, false, true>(self, puzzle, clues, limit, solution);
                        }
                        return cells::solve::<R, NR, false, false, false>(self, puzzle, clues, limit, solution);
                    }
                }
            }
            if self.cfg.front != 0 {
                return self.solve_rounds_rare(puzzle, limit, solution);
            }
            let s = front::slices(puzzle);
            let mut node = Node::<R, NR>::root(&s);
            let (outcome, ones, _) = node.run_root();
            if clues == u32::MAX {
                let w = front::x_to_words(s[0]);
                clues = w[0].count_ones() + w[1].count_ones() + w[2].count_ones();
            }
            self.rounds_tail(&mut node, outcome, ones, clues, limit, solution)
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
/// `_nob` skips stage 2; `_b<n>` / `_o<n>` / `_m<n>` set stage 2's budget / max_open / min_new; `_l<n>` sets max_open for limit 1 only; `_nosf` keeps PR #14's value order; `_cv1` uses the round-3 volume chooser kernel (same choices, fewer instructions), `_cvk` runs both kernels and panics if they differ; `_j` / `_fr` run stage 2 with the incremental band-word search (`jcz.rs`, the default) / with front-end rounds (the engine before round 2 is `apex_rw120_fr_m6`); `_q<n>` sends stuck puzzles outside stage 2's gate with at most n undecided cells to that search; `_rp` re-propagates the injected state; `_oh`: the round-2 cell-major parse, output and hand-over (cells -> `Boards` -> band-word state); `_c5`: the cell-major parse, output and hand-over with AVX-512 BW/VL/VBMI kernels (rejected as default); `_ns` runs naked rounds first, `_cm` the cell-major front end, `_cmu` the same with the duplicate-clue test up front, `_cmh` the cell-major naked-single sweeps to their first stall and then the round front end (`apex_ns`, `apex_cm`, `apex_cmu`, `apex_cmh`: default rule); `_cc<n>` sends puzzles with at least n clues to the cell-major front end and the rest to the rounds; `_te<w>` eliminates template-free band configurations at the root of stage 3 if its weight is >= w (and < u with `_tu<u>`, and only for puzzles with at least c clues with `_tc<c>`; `_ts` forces its scalar kernel, `_tk` runs the scalar and the AVX2 kernel and panics if they differ); `_z4` / `_y2` / `_x1` force 512 / 256 / 128-bit front-end registers; `_p4`: 256-bit with digit 8 packed into the pad words (4 registers, the x86-64 default).
pub fn variant(name: &str) -> Option<Box<dyn Solver>> {
    let rest = name.strip_prefix("apex_")?;
    // `apex_ns...` / `apex_cm...`: the default rule with another front end
    let rest = if rest.starts_with("ns") || rest.starts_with("cm") { [Config::DEFAULT_RULE, rest].join("_") } else { rest.to_string() };
    let mut parts = rest.split('_');
    let policy = crate::tdoku::search::policy_by_name(parts.next()?)?;
    let mut cfg = Config { policy, ..Config::BASE };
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
            "oh" => cfg.old_hand = true,
            "c5" => cfg.wide_cells = true,
            "ir" | "lc" => {} // read by `tdoku::search::Search::new` (portable stage-3 injection, memcpy state copies)
            "ts" => cfg.template_kernel = crate::tdoku::TemplateKernel::Scalar,
            "tk" => cfg.template_kernel = crate::tdoku::TemplateKernel::Check,
            "t5" => cfg.template_kernel = crate::tdoku::TemplateKernel::Avx512,
            _ if p.len() > 2 && p.starts_with("cc") && p[2..].bytes().all(|c| c.is_ascii_digit()) => cfg.cm_clues = p[2..].parse().ok()?,
            _ if p.len() > 2 && p.starts_with("tc") && p[2..].bytes().all(|c| c.is_ascii_digit()) => cfg.template_clues = p[2..].parse().ok()?,
            _ if p.len() > 2 && p.starts_with("tu") && p[2..].bytes().all(|c| c.is_ascii_digit()) => cfg.template_hi = p[2..].parse().ok()?,
            _ if p.len() > 2 && p.starts_with("te") && p[2..].bytes().all(|c| c.is_ascii_digit()) => cfg.template_w = p[2..].parse().ok()?,
            _ if p.len() > 1 && p[1..].bytes().all(|c| c.is_ascii_digit()) && matches!(p.as_bytes()[0], b'b' | b'o' | b'l' | b'm' | b'q') => {
                let v: u32 = p[1..].parse().ok()?;
                match p.as_bytes()[0] {
                    b'b' => cfg.budget = v,
                    b'o' => cfg.max_open = v,
                    b'l' => cfg.max_open_l1 = v,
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
