//! Triad search with a selectable branching rule, startable from clues or from an injected
//! state (`inject.rs`). The propagation is the tdoku port's (`band_eliminate` /
//! `box_restrict`); the two rules are tdoku's own (fewest configurations: cheap, more
//! nodes) and the branch-volume rule of tdoku PR #14 (`volume.rs`: about half the nodes on
//! hard puzzles, but one decision costs about half a node's propagation).

use super::inject::{inject, Boards};
use super::{band_eliminate, choose_band_and_value_to_branch, clear_low_bit, extract_solution, init_vanilla_by_band, State, MOD3, NONE, V8};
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
}

pub struct Search {
    solution: State,
    limit: u32,
    num_solutions: u32,
    /// branch nodes and failed branches of the current puzzle
    nodes: u32,
    fails: u32,
    policy: Policy,
    name: &'static str,
    stats: Stats,
}

impl Search {
    pub fn new(name: &'static str, policy: Policy) -> Self {
        Search { solution: State::new(), limit: 1, num_solutions: 0, nodes: 0, fails: 0, policy, name, stats: Stats::default() }
    }

    #[inline(always)]
    fn branch<const VERTICAL: usize>(&mut self, band_idx: usize, assignment_elims: V8, negation_elims: V8, state: &mut State) {
        self.nodes += 1;
        self.stats.branch_nodes += 1;
        self.stats.candidates_tried += 1;
        let mut state_copy = *state;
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
    fn use_volume(&self) -> bool {
        match self.policy {
            Policy::Cheap => false,
            Policy::Volume => true,
            Policy::VolumeAfterFails(k) => self.fails >= k,
            Policy::VolumeAfterNodes(k) => self.nodes >= k,
        }
    }

    fn found(&mut self, state: &State) {
        self.num_solutions += 1;
        if self.num_solutions == 1 {
            self.solution = *state;
        }
    }

    fn count_solutions(&mut self, state: &mut State) {
        #[cfg(wide_simd)]
        if self.use_volume() {
            match super::volume::choose(state) {
                None => self.found(state),
                Some((band, digit, config)) => {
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
        let (vertical, band_idx) = ((band / 3) as usize, MOD3[band as usize]);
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
        inject(boards, &mut state);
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

/// `cheap`, `vol`, `vf<k>` (volume rule after k failed branches), `vn<k>` (after k nodes).
pub fn policy_by_name(s: &str) -> Option<Policy> {
    match s {
        "cheap" => Some(Policy::Cheap),
        "vol" => Some(Policy::Volume),
        _ if s.starts_with("vf") => s[2..].parse().ok().map(Policy::VolumeAfterFails),
        _ if s.starts_with("vn") => s[2..].parse().ok().map(Policy::VolumeAfterNodes),
        _ => None,
    }
}

/// `search_<rule>`: the triad search alone, from clues (no front end), for A/B tests.
pub fn variant(name: &str) -> Option<Box<dyn Solver>> {
    let policy = policy_by_name(name.strip_prefix("search_")?)?;
    Some(Box::new(Search::new(Box::leak(name.to_string().into_boxed_str()), policy)))
}
