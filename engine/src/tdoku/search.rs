//! Triad search with a selectable branching rule, startable from clues or from an injected
//! state (`inject.rs`). The propagation is the tdoku port's (`band_eliminate` /
//! `box_restrict`); the two rules are tdoku's own (fewest configurations: cheap, more
//! nodes) and the branch-volume rule of tdoku PR #14 (`volume.rs`: about half the nodes on
//! hard puzzles, but one decision costs about half a node's propagation).

use super::inject::{inject, inject_ref, Boards};
use super::{band_eliminate, choose_band_and_value_to_branch, clear_low_bit, extract_solution, init_vanilla_by_band, repropagate, State, MOD3, NONE, V8};
use crate::{Solver, Stats};

/// When to use the volume rule instead of tdoku's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Policy {
    /// tdoku's rule at every node.
    Cheap,
    /// The volume rule at every node (where the build has it).
    Volume,
    /// tdoku's rule until this many branches of the current puzzle have failed.
    VolumeAfterFails(u32),
    /// tdoku's rule for the first nodes of a puzzle, the volume rule after that.
    VolumeAfterNodes(u32),
    /// The volume rule if the root position has at least this many band configurations left
    /// (54 = solved, 324 = empty grid), or once a branch of the current puzzle has failed.
    VolumeIfRootWeight(u32),
    /// The volume rule at nodes with at least this many band configurations left.
    VolumeIfWeight(u32),
    /// The volume rule at nodes with at least `min_weight` band configurations left, as
    /// long as the puzzle behaves like one that needs refutations: a branch has already
    /// failed, or the search is within its first `free_nodes` nodes.
    Adaptive { min_weight: u32, free_nodes: u32 },
    /// The volume rule if the root position has between `lo` (inclusive) and `hi`
    /// (exclusive) band configurations left, or once a branch of the puzzle has failed.
    RootBand { lo: u32, hi: u32 },
}

/// Band configurations still possible, summed over the 6 bands and 9 digits.
#[inline(always)]
fn weight_of(state: &State) -> u32 {
    let mut w = 0;
    for v in 0..2 {
        for b in 0..3 {
            w += state.bands[v][b].configurations.popcount();
        }
    }
    w
}

/// Not inlined: the chooser's stack frame must not sit in every level of the recursion.
/// The default kernel (`Config::BASE.chooser` 0; AVX2-only builds default to kernel 1, D53): round 2's `volume::choose_v0`.
#[cfg(wide_simd)]
#[inline(never)]
fn choose_volume(state: &State) -> Option<(usize, usize, usize)> {
    super::volume::choose_v0::<true>(state)
}

/// The round-3 kernel (`volume::choose`, same choices, fewer instructions; `_cv1`) as its
/// own function, for A/B timing against `choose_volume`.
#[cfg(wide_simd)]
#[inline(never)]
fn choose_volume_r3(state: &State) -> Option<(usize, usize, usize)> {
    super::volume::choose::<true>(state)
}

/// The other choosers: `chooser` 1 = the round-3 kernel, 2 = both kernels, panicking if they
/// differ (`_cvk`); `sf` false = PR #14's own configuration order on two-configuration digits.
#[cfg(wide_simd)]
#[inline(never)]
fn choose_volume_other(chooser: u8, sf: bool, state: &State) -> Option<(usize, usize, usize)> {
    use super::volume::{choose, choose_v0};
    let new = || if sf { choose::<true>(state) } else { choose::<false>(state) };
    let old = || if sf { choose_v0::<true>(state) } else { choose_v0::<false>(state) };
    match chooser {
        1 if sf => choose_volume_r3(state),
        1 => new(),
        2 => {
            let (a, b) = (new(), old());
            assert_eq!(a, b, "volume chooser kernels disagree");
            a
        }
        _ => old(),
    }
}

pub struct Search {
    solution: State,
    limit: u32,
    num_solutions: u32,
    /// branch nodes and failed branches of the current puzzle
    nodes: u32,
    fails: u32,
    root_weight: u32,
    policy: Policy,
    /// assert the smaller-volume configuration first on two-configuration digits
    pub smaller_first: bool,
    /// re-run the triad rules on the injected state before searching (`solve_boards`)
    pub reprop: bool,
    /// volume chooser kernel: 0 = round 2's (default), 1 = round 3's, 2 = both, compared
    pub chooser: u8,
    /// band-level template elimination at the root (`template.rs`) when the injected
    /// position has at least this many band configurations left (0 = never)
    pub template_w: u32,
    /// ... and fewer than this many (`u32::MAX` = no upper bound)
    pub template_hi: u32,
    /// ... and the puzzle has at least this many clues (`clues`, set by the caller)
    pub template_clues: u32,
    /// per-digit kernel of the template step (`_ts`: scalar, `_tk`: both, compared)
    pub template_kernel: super::TemplateKernel,
    /// number of clues of the current puzzle (set by `apex` before `solve_boards`)
    pub clues: u32,
    /// inject with the portable code (`inject_ref`) instead of the build's (name token `_ir`)
    inject_ref: bool,
    /// copy states with `*state` (a libc memcpy call) instead of `State::dup` (token `_lc`)
    lcopy: bool,
    name: &'static str,
    stats: Stats,
}

impl Search {
    pub fn new(name: &'static str, policy: Policy) -> Self {
        Search { solution: State::new(), limit: 1, num_solutions: 0, nodes: 0, fails: 0, root_weight: 0, policy, smaller_first: true, reprop: false, chooser: 0, template_w: 0, template_hi: u32::MAX, template_clues: 0, template_kernel: super::TemplateKernel::Auto, clues: 0, inject_ref: name.split('_').any(|t| t == "ir"), lcopy: name.split('_').any(|t| t == "lc"), name, stats: Stats::default() }
    }

    #[inline(always)]
    fn branch<const VERTICAL: usize>(&mut self, band_idx: usize, assignment_elims: V8, negation_elims: V8, state: &mut State) {
        self.nodes += 1;
        self.stats.branch_nodes += 1;
        self.stats.candidates_tried += 1;
        let mut state_copy = if self.lcopy { *state } else { state.dup() };
        let b = &mut state_copy.bands[VERTICAL][band_idx];
        b.eliminations = b.eliminations.or(assignment_elims);
        if band_eliminate::<VERTICAL>(&mut state_copy, band_idx, 0) {
            self.count_solutions(&mut state_copy);
            if self.num_solutions == self.limit {
                return;
            }
        } else {
            self.fails += 1;
        }
        self.stats.candidates_tried += 1;
        let b = &mut state.bands[VERTICAL][band_idx];
        b.eliminations = b.eliminations.or(negation_elims);
        if band_eliminate::<VERTICAL>(state, band_idx, 0) {
            self.count_solutions(state);
        } else {
            self.fails += 1;
        }
    }

    #[cfg(wide_simd)]
    #[inline(always)]
    fn use_volume(&self, state: &State) -> bool {
        match self.policy {
            Policy::VolumeIfRootWeight(k) => self.fails >= 1 || self.root_weight >= k,
            Policy::VolumeIfWeight(k) => weight_of(state) >= k,
            Policy::Adaptive { min_weight, free_nodes } => (self.fails >= 1 || self.nodes < free_nodes) && weight_of(state) >= min_weight,
            Policy::RootBand { lo, hi } => self.fails >= 1 || (self.root_weight >= lo && self.root_weight < hi),
            Policy::Cheap => false,
            Policy::Volume => true,
            Policy::VolumeAfterFails(k) => self.fails >= k,
            Policy::VolumeAfterNodes(k) => self.nodes >= k,
        }
    }

    fn found(&mut self, state: &State) {
        self.num_solutions += 1;
        if self.num_solutions == 1 {
            self.solution = if self.lcopy { *state } else { state.dup() };
        }
    }

    fn count_solutions(&mut self, state: &mut State) {
        #[cfg(wide_simd)]
        if self.use_volume(state) {
            let choice = if self.smaller_first && self.chooser == 0 { choose_volume(state) } else { choose_volume_other(self.chooser, self.smaller_first, state) };
            match choice {
                None => self.found(state),
                Some((band, digit, config)) => {
                    // the volume choosers return a band of 0..6, a digit of 0..9 and one
                    // of the 6 configurations (`volume::choose_v0`, `volume::choose`)
                    index_hint!(band < 6 && digit < 9 && config < 6);
                    let (vertical, band_idx) = (band / 3, band % 3);
                    let lane = V8::load(&super::volume::CONFIG_LANE[config]);
                    let vc = state.bands[vertical][band_idx].configurations.and(V8::splat(1 << digit));
                    if vertical == 0 {
                        self.branch::<0>(band_idx, vc.and_not(lane), vc.and(lane), state)
                    } else {
                        self.branch::<1>(band_idx, vc.and_not(lane), vc.and(lane), state)
                    }
                }
            }
            return;
        }
        let (band, value_mask) = choose_band_and_value_to_branch(state);
        if band == NONE {
            self.found(state);
            return;
        }
        // tdoku's rule returns a band of 0..6 (or NONE, handled above)
        index_hint!(band < 6);
        let (vertical, band_idx) = ((band / 3) as usize, MOD3[band as usize]);
        index_hint!(band_idx < 3);
        let vc = state.bands[vertical][band_idx].configurations.and(value_mask);
        let assignment_elims = clear_low_bit(vc);
        if vertical == 0 {
            self.branch::<0>(band_idx, assignment_elims, vc.xor(assignment_elims), state)
        } else {
            self.branch::<1>(band_idx, assignment_elims, vc.xor(assignment_elims), state)
        }
    }

    #[inline(always)]
    fn begin(&mut self, limit: u32) {
        self.limit = limit;
        self.num_solutions = 0;
        self.nodes = 0;
        self.fails = 0;
    }

    /// Count the solutions (up to `limit`) of the position given as candidate boards, which
    /// must be a fixpoint of singles and locked candidates (see `inject.rs`).
    pub fn solve_boards(&mut self, boards: &Boards, limit: u32, solution: &mut [u8; 81]) -> u32 {
        self.begin(limit);
        let mut state = State::new();
        if self.inject_ref {
            inject_ref(boards, &mut state);
        } else {
            inject(boards, &mut state);
        }
        if self.reprop && !repropagate(&mut state) {
            return 0;
        }
        let w = weight_of(&state);
        self.root_weight = w;
        if self.template_w > 0 && w >= self.template_w && w < self.template_hi && self.clues >= self.template_clues && !super::template::eliminate(&mut state, self.template_kernel) {
            return 0;
        }
        self.count_solutions(&mut state);
        if self.num_solutions > 0 {
            extract_solution(&self.solution, solution);
        }
        self.num_solutions
    }
}

impl Solver for Search {
    fn name(&self) -> &'static str {
        self.name
    }

    fn solve(&mut self, puzzle: &[u8; 81], limit: u32, solution: &mut [u8; 81]) -> u32 {
        self.begin(limit);
        let mut state = State::new();
        if init_vanilla_by_band(puzzle, &mut state) {
            if let Policy::VolumeIfRootWeight(_) | Policy::RootBand { .. } = self.policy {
                self.root_weight = weight_of(&state);
            }
            self.count_solutions(&mut state);
            if self.num_solutions > 0 {
                extract_solution(&self.solution, solution);
            }
        }
        self.num_solutions
    }

    fn stats(&self) -> Stats {
        self.stats
    }
    fn reset_stats(&mut self) {
        self.stats = Stats::default();
    }
}

/// `cheap`, `vol`, `vf<k>` (volume rule after k failed branches), `vn<k>` (after k nodes),
/// `rw<k>` (root weight >= k, or after the first failed branch), `w<k>` (node weight >= k).
pub fn policy_by_name(s: &str) -> Option<Policy> {
    match s {
        "cheap" => Some(Policy::Cheap),
        "vol" => Some(Policy::Volume),
        _ if s.starts_with("vf") => s[2..].parse().ok().map(Policy::VolumeAfterFails),
        _ if s.starts_with("vn") => s[2..].parse().ok().map(Policy::VolumeAfterNodes),
        _ if s.starts_with('a') && s.contains('n') => {
            let (w, n) = s[1..].split_once('n')?;
            Some(Policy::Adaptive { min_weight: w.parse().ok()?, free_nodes: n.parse().ok()? })
        }
        _ if s.starts_with("rb") => {
            let (lo, hi) = s[2..].split_once('x')?;
            Some(Policy::RootBand { lo: lo.parse().ok()?, hi: hi.parse().ok()? })
        }
        _ if s.starts_with("rw") => s[2..].parse().ok().map(Policy::VolumeIfRootWeight),
        _ if s.starts_with("w") => s[1..].parse().ok().map(Policy::VolumeIfWeight),
        _ => None,
    }
}

/// `search_<rule>`: the triad search alone, from clues (no front end), for A/B tests.
pub fn variant(name: &str) -> Option<Box<dyn Solver>> {
    let policy = policy_by_name(name.strip_prefix("search_")?)?;
    Some(Box::new(Search::new(Box::leak(name.to_string().into_boxed_str()), policy)))
}
