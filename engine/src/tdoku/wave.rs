//! "Wave" engine: tdoku's box/band triad state with worklist propagation.
//!
//! The state, the tables and the per-box and per-band update rules are tdoku's (BSD-2,
//! see the parent module). What changes is the control flow. tdoku passes messages by
//! mutual recursion: a box update immediately calls its two bands, each of which
//! immediately calls its three boxes, so a box or band is often revisited several times
//! with small increments. Here pending work is a pair of bitmasks (dirty bands, dirty
//! boxes) and propagation alternates two phases until both are empty:
//!   band phase: every dirty band applies all eliminations accumulated since its last visit;
//!   box phase:  every dirty box is restricted by BOTH its bands' current triads at once.
//! No recursion, no per-message early-outs, and each unit sees merged input.

use super::*;

/// Boxes touched by band b (0..3 horizontal, 3..6 vertical), as a 9-bit mask.
const BAND_BOXES: [u32; 6] = [0o007, 0o070, 0o700, 0o111, 0o222, 0o444];

const ROW_NEED: A16 = A16([K, K, K, K, K, K, K, K, K, K, K, K, 0, 0, 0, 0]);
const COL_NEED: A16 = A16([K, K, K, 0, K, K, K, 0, K, K, K, 0, K, K, K, 0]);
const TRIAD_CONFLICT: bool = true;

/// As tdoku's `gather_triad_clause_assertions`, also returning the OR of each clause's lanes.
#[inline(always)]
fn gather(cells: V16, rotate: impl Fn(V16) -> V16, assertions: &mut V16) -> V16 {
    let mut one_or_more = cells;
    let mut rotated = rotate(cells);
    let mut two_or_more = one_or_more.and(rotated);
    one_or_more = one_or_more.or(rotated);
    rotated = rotate(rotated);
    two_or_more = V16::and_or(one_or_more, rotated, two_or_more);
    one_or_more = one_or_more.or(rotated);
    rotated = rotate(rotated);
    two_or_more = V16::and_or(one_or_more, rotated, two_or_more);
    one_or_more = one_or_more.or(rotated);
    *assertions = V16::andnot_or(cells, two_or_more, *assertions);
    one_or_more
}

/// Run propagation to quiescence. `dirty_bands`: bands with new eliminations (bits 0..2
/// horizontal, 3..5 vertical). `dirty_boxes`: boxes to process unconditionally (only the
/// root needs this, after clue eliminations were written into boxes directly).
#[inline(always)]
fn propagate(state: &mut State, mut dirty_bands: u32, mut dirty_boxes: u32) -> bool {
    // candidates each box is restricted to by band messages not yet applied
    let mut pend = [V16::splat(0xffff); 9];
    let box_minimums = V16::load(&BOX_MINIMUMS);
    cnt!(6);
    loop {
        cnt!(7);
        // ---- band phase
        while dirty_bands != 0 {
            let b = dirty_bands.trailing_zeros() as usize;
            dirty_bands &= dirty_bands - 1;
            let (o, i) = (b / 3, b % 3);
            cnt!(0);
            cnt!(1);
            let band = &mut state.bands[o][i];
            let mut configurations = band.configurations.and_not(band.eliminations);
            // unlike tdoku's single pass, repeat the triad-assertion step until it adds
            // nothing: bands are visited less often here, so each visit must finish the job
            let triads = loop {
                cnt!(5);
                let triads = configurations_to_positive_triads(configurations);
                let counts = triads.popcounts9();
                // a mini-row/col with exactly 3 positive triad candidates has them asserted
                let asserting = triads.and(counts.cmpeq(V16::splat(3)));
                let (lo, hi) = (asserting.lo(), asserting.hi());
                let (lo_r, hi_r) = (lo.rotate_cols(), hi.rotate_cols());
                let elims = V8::or3(lo_r.shuffle(V8::load(&SHIFT1[0])), lo_r.shuffle(V8::load(&SHIFT2[0])), lo.shuffle(V8::load(&SHIFT1[1])))
                    .or(V8::or3(lo.shuffle(V8::load(&SHIFT2[1])), hi_r.shuffle(V8::load(&SHIFT1[2])), hi_r.shuffle(V8::load(&SHIFT2[2]))));
                if !configurations.intersects(elims) {
                    break triads;
                }
                configurations = configurations.and_not(elims);
            };
            band.configurations = configurations;
            // restriction messages to the three boxes: merged into `pend`, and a box
            // becomes dirty only if the message removes something
            let peers = &BOX_PEERS[o][i];
            let msgs = [triads.lo(), triads.lo().rotate_cols(), triads.hi()];
            for p in 0..3 {
                let x = peers[p];
                let candidates = positive_triads_to_box_candidates(msgs[p], o);
                cnt!(2);
                pend[x] = pend[x].and(candidates);
                dirty_boxes |= (!state.boxen[x].subset_of(candidates) as u32) << x;
            }
        }
        if dirty_boxes == 0 {
            return true;
        }
        // ---- box phase
        cnt!(8 + (dirty_boxes.count_ones() as usize).min(3));
        while dirty_boxes != 0 {
            let x = dirty_boxes.trailing_zeros() as usize;
            dirty_boxes &= dirty_boxes - 1;
            let (box_i, box_j) = (DIV3[x], MOD3[x]);
            cnt!(3);
            let mut cells = state.boxen[x];
            let mut eliminating = cells.and_not(pend[x]);
            let mut h_elims = state.bands[0][box_i].eliminations;
            let mut v_elims = state.bands[1][box_j].eliminations;
            loop {
                cnt!(4);
                cells = cells.and_not(eliminating);
                let counts = cells.popcounts9();
                if counts.any_lt(box_minimums) {
                    return false;
                }
                let triggered = counts.cmpeq(box_minimums);
                let mut all_assertions = cells.and(triggered);
                let in_rows = gather(cells, V16::rotate_rows, &mut all_assertions);
                let in_cols = gather(cells, V16::rotate_cols, &mut all_assertions);
                // a digit missing from all four lanes of a triad clause (three cells and
                // the negative triad) is a contradiction. tdoku does not test this; with
                // merged updates a digit can go from two occurrences to none in one step.
                if TRIAD_CONFLICT && !(V16::load(&ROW_NEED).subset_of(in_rows) & V16::load(&COL_NEED).subset_of(in_cols)) {
                    return false;
                }
                assertions_to_eliminations(all_assertions, box_i, box_j, &mut eliminating, &mut h_elims, &mut v_elims);
                if !eliminating.intersects(cells) {
                    break;
                }
            }
            state.boxen[x] = cells;
            state.bands[0][box_i].eliminations = h_elims;
            state.bands[1][box_j].eliminations = v_elims;
            dirty_bands |= (state.bands[0][box_i].configurations.intersects(h_elims) as u32) << box_i;
            dirty_bands |= (state.bands[1][box_j].configurations.intersects(v_elims) as u32) << (3 + box_j);
        }
        if dirty_bands == 0 {
            return true;
        }
    }
}

pub struct Wave {
    solution: State,
    limit: u32,
    num_solutions: u32,
    stats: Stats,
}

impl Default for Wave {
    fn default() -> Self {
        Self::new()
    }
}

impl Wave {
    pub fn new() -> Self {
        Wave { solution: State::new(), limit: 1, num_solutions: 0, stats: Stats::default() }
    }

    fn branch(&mut self, band: usize, value_mask: V8, state: &mut State) {
        let (o, i) = (band / 3, band % 3);
        let value_configurations = state.bands[o][i].configurations.and(value_mask);
        self.stats.branch_nodes += 1;
        self.stats.candidates_tried += 1;
        let mut state_copy = *state;
        let assignment_elims = clear_low_bit(value_configurations);
        let b = &mut state_copy.bands[o][i];
        b.eliminations = b.eliminations.or(assignment_elims);
        if propagate(&mut state_copy, 1 << band, 0) {
            self.count_solutions(&mut state_copy);
            if self.num_solutions == self.limit {
                return;
            }
        }
        self.stats.candidates_tried += 1;
        let negation_elims = value_configurations.xor(assignment_elims);
        let b = &mut state.bands[o][i];
        b.eliminations = b.eliminations.or(negation_elims);
        if propagate(state, 1 << band, 0) {
            self.count_solutions(state);
        }
    }

    fn count_solutions(&mut self, state: &mut State) {
        let (band, value_mask) = choose_band_and_value_to_branch(state);
        if band == NONE {
            self.num_solutions += 1;
            if self.num_solutions == 1 {
                self.solution = *state;
            }
        } else {
            self.branch(band as usize, value_mask, state);
        }
    }
}

impl Solver for Wave {
    fn name(&self) -> &'static str {
        "wave"
    }

    fn solve(&mut self, puzzle: &[u8; 81], limit: u32, solution: &mut [u8; 81]) -> u32 {
        self.limit = limit;
        self.num_solutions = 0;
        let mut state = State::new();
        let mut clues = vecimpl::clue_mask(puzzle);
        while clues != 0 {
            let pos = clues.trailing_zeros() as usize;
            init_clue((puzzle[pos] - b'1') as usize, &mut state, pos);
            clues &= clues - 1;
        }
        // clue eliminations were applied inside boxes without propagation: everything is dirty
        if propagate(&mut state, 0o77, 0o777) {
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

#[cfg(test)]
mod tests {
    use super::*;

    fn weight(s: &State) -> (u32, u32) {
        let mut c = 0;
        for b in &s.boxen {
            c += b.to_u64x4().iter().map(|x| x.count_ones()).sum::<u32>();
        }
        let mut g = 0;
        for o in 0..2 {
            for i in 0..3 {
                g += s.bands[o][i].configurations.popcount();
            }
        }
        (c, g)
    }

    fn lockstep(a: &State, b: &State, depth: u32, report: &mut u32) {
        let (band, value_mask) = choose_band_and_value_to_branch(a);
        let (band_b, _) = choose_band_and_value_to_branch(b);
        if band != band_b {
            if *report < 5 {
                eprintln!("depth {depth}: choice differs {band} vs {band_b}; weights {:?} {:?}", weight(a), weight(b));
            }
            *report += 1;
            return;
        }
        if band == NONE {
            return;
        }
        let (o, i) = (band as usize / 3, band as usize % 3);
        let vc = a.bands[o][i].configurations.and(value_mask);
        let first = clear_low_bit(vc);
        for elims in [first, vc.xor(first)] {
            let (mut ta, mut tb) = (*a, *b);
            ta.bands[o][i].eliminations = ta.bands[o][i].eliminations.or(elims);
            tb.bands[o][i].eliminations = tb.bands[o][i].eliminations.or(elims);
            let ra = if o == 0 { band_eliminate::<0>(&mut ta, i, 0) } else { band_eliminate::<1>(&mut ta, i, 0) };
            let rb = propagate(&mut tb, 1 << band, 0);
            if ra != rb || (ra && weight(&ta) != weight(&tb)) {
                if *report < 5 && rb {
                    let before = weight(&tb);
                    let mut tc = tb;
                    let again = propagate(&mut tc, 0o77, 0o777);
                    eprintln!("  re-propagating wave state with everything dirty: ok={again} {before:?} -> {:?}", weight(&tc));
                }
                if *report < 5 {
                    eprintln!("depth {depth}: tdoku ok={ra} {:?}  wave ok={rb} {:?}", weight(&ta), weight(&tb));
                }
                *report += 1;
                continue;
            }
            if ra {
                lockstep(&ta, &tb, depth + 1, report);
            }
        }
    }

    #[test]
    fn root_strength() {
        let txt = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../third_party/tdoku/data/puzzles6_forum_hardest_1106")).unwrap();
        let (mut same, mut stronger, mut weaker, mut n) = (0, 0, 0, 0);
        for line in txt.lines().filter(|l| l.len() >= 81 && !l.starts_with('#')) {
            let p: &[u8; 81] = line.as_bytes()[..81].try_into().unwrap();
            let mut a = State::new();
            assert!(init_vanilla_by_band(p, &mut a));
            let mut b = State::new();
            let mut clues = vecimpl::clue_mask(p);
            while clues != 0 {
                let pos = clues.trailing_zeros() as usize;
                init_clue((p[pos] - b'1') as usize, &mut b, pos);
                clues &= clues - 1;
            }
            assert!(propagate(&mut b, 0o77, 0o777));
            let (wa, wb) = (weight(&a), weight(&b));
            n += 1;
            let mut rep = 0;
            lockstep(&a, &b, 0, &mut rep);
            // one branch step from the root, both sides, with both propagators
            let (band, value_mask) = choose_band_and_value_to_branch(&a);
            if band != NONE {
                let (o, i) = (band as usize / 3, band as usize % 3);
                let vc = a.bands[o][i].configurations.and(value_mask);
                let first = clear_low_bit(vc);
                for elims in [first, vc.xor(first)] {
                    let (mut ta, mut tb) = (a, b);
                    ta.bands[o][i].eliminations = ta.bands[o][i].eliminations.or(elims);
                    tb.bands[o][i].eliminations = tb.bands[o][i].eliminations.or(elims);
                    let ra = if o == 0 { band_eliminate::<0>(&mut ta, i, 0) } else { band_eliminate::<1>(&mut ta, i, 0) };
                    let rb = propagate(&mut tb, 1 << band, 0);
                    if ra != rb {
                        eprintln!("step: tdoku ok={ra} wave ok={rb}");
                    } else if ra && weight(&ta) != weight(&tb) {
                        eprintln!("step: tdoku {:?} wave {:?}", weight(&ta), weight(&tb));
                    }
                }
            }
            if wa == wb {
                same += 1;
            } else if wb.0 <= wa.0 && wb.1 <= wa.1 {
                stronger += 1;
            } else {
                weaker += 1;
                if weaker < 4 {
                    eprintln!("{line}\n tdoku {wa:?} wave {wb:?}");
                }
            }
        }
        eprintln!("n={n} same={same} wave stronger={stronger} wave weaker={weaker}");
    }
}
