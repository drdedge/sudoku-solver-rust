//! Sudoku engines behind one trait.
//!
//! Every engine takes an 81-byte puzzle (`b'1'..=b'9'` are clues, any other byte is a
//! blank), counts solutions up to `limit`, and writes the first solution it finds.
//! `limit = 1` is "first solution" mode; `limit = 2` is "uniqueness proof" mode. The two
//! modes are different workloads and must never be compared against each other.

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
