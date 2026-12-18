//! Sudoku engines behind one trait.
//!
//! Every engine takes an 81-byte puzzle (`b'1'..=b'9'` are clues, any other byte is a
//! blank), counts solutions up to `limit`, and writes the first solution it finds.
//! `limit = 1` is "first solution" mode; `limit = 2` is "uniqueness proof" mode. The two
//! modes are different workloads and must never be compared against each other.

/// Range fact the optimiser cannot see through the index tables: checked in debug builds
/// (the test suite runs once that way), assumed in release builds. Removes the bounds checks
/// rustc otherwise keeps (research/lang_os/REPORT.md: -3.9% to -7.3% instructions in the
/// propagation loop; clang and gcc emit none for the C++ original). Defined here, before the
/// modules, so that `tdoku` and `apex` share it.
macro_rules! index_hint {
    ($cond:expr) => {{
        debug_assert!($cond);
        // SAFETY: each call site states why its condition holds. Typical sources: indices
        // taken from DIV3 / MOD3 / BOX_PEERS / BOX_INDEXING (all entries in range by
        // construction); a branching rule that returns band < 6, digit < 9 and a
        // configuration < 6; bit positions of masks no wider than the table they index.
        unsafe { core::hint::assert_unchecked($cond) }
    }};
}

#[cfg(wide_simd)]
pub mod apex;
pub mod faithful;
pub mod grid;
pub mod tdoku;

/// Search-effort counters, cumulative since the last [`Solver::reset_stats`].
///
/// Two definitions of "guess" are in circulation and differ by roughly 2x:
/// * `branch_nodes`: number of search nodes at which the solver had to branch
///   (tdoku's `num_guesses` definition: one per binary decision).
/// * `candidates_tried`: number of branch alternatives actually explored
///   (engine.js's `guesses` definition).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Stats {
    pub branch_nodes: u64,
    pub candidates_tried: u64,
}

pub trait Solver {
    /// Stable identifier used in result tables.
    fn name(&self) -> &'static str;

    /// Count solutions of `puzzle` up to `limit` (>= 1). If the return value is >= 1,
    /// `solution` holds the first solution found as ASCII digits. If it is 0 the
    /// contents of `solution` are unspecified.
    fn solve(&mut self, puzzle: &[u8; 81], limit: u32, solution: &mut [u8; 81]) -> u32;

    fn stats(&self) -> Stats;
    fn reset_stats(&mut self);
}

/// Names accepted by [`by_name`]. `tdoku_volume` and `apex` need the SIMD tier (x86-64 AVX2
/// or wasm32 simd128); other builds have the portable engines only.
#[cfg(not(wide_simd))]
pub const ENGINES: &[&str] = &["faithful", "tdoku_port"];
#[cfg(wide_simd)]
pub const ENGINES: &[&str] = &["faithful", "tdoku_port", "tdoku_volume", "apex"];

/// The fastest engine of this build.
#[cfg(not(wide_simd))]
pub const BEST: &str = "tdoku_port";
#[cfg(wide_simd)]
pub const BEST: &str = "apex";

/// Construct an engine by name, so harnesses can swap engines without code changes.
pub fn by_name(name: &str) -> Option<Box<dyn Solver>> {
    match name {
        "faithful" => Some(Box::new(faithful::Faithful::new())),
        "tdoku_port" => Some(Box::new(tdoku::Tdoku::new())),
        #[cfg(wide_simd)]
        "tdoku_volume" => Some(Box::new(tdoku::volume::Volume::new())),
        #[cfg(wide_simd)]
        "apex" => Some(Box::new(apex::Apex::new())),
        #[cfg(wide_simd)]
        n if n.starts_with("apex_") => apex::variant(n),
        n if n.starts_with("search_") => tdoku::search::variant(n),
        #[cfg(feature = "wave")]
        "wave" => Some(Box::new(tdoku::wave::Wave::new())),
        #[cfg(feature = "lab")]
        n if n.starts_with("lab_la") => tdoku::lab::Lookahead::from_name(n).map(|s| Box::new(s) as Box<dyn Solver>),
        _ => None,
    }
}

/// Batch API: solve the `puzzles.len() / 81` puzzles stored back to back in `puzzles`.
///
/// `solutions` (same length as `puzzles`) receives the first solution of every puzzle that
/// has one (the 81 bytes of a puzzle without a solution are filled with `b'0'`), `counts`
/// (one byte per puzzle) the number of solutions found up to `limit`. Returns the sum of the
/// counts. The single-puzzle latency path is [`Solver::solve`]; this loop adds nothing but
/// the slicing, and no state is carried from one puzzle to the next.
pub fn solve_batch(solver: &mut dyn Solver, puzzles: &[u8], limit: u32, solutions: &mut [u8], counts: &mut [u8]) -> u64 {
    let n = puzzles.len() / 81;
    assert!(puzzles.len() == n * 81 && solutions.len() == n * 81 && counts.len() == n, "solve_batch: buffer sizes");
    let mut total = 0u64;
    for ((p, out), c) in puzzles.chunks_exact(81).zip(solutions.chunks_exact_mut(81)).zip(counts.iter_mut()) {
        let p: &[u8; 81] = p.try_into().unwrap();
        let out: &mut [u8; 81] = out.try_into().unwrap();
        let k = solver.solve(p, limit, out);
        if k == 0 {
            out.fill(b'0');
        }
        *c = k.min(255) as u8;
        total += k as u64;
    }
    total
}
