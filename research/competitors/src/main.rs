//! Rival solvers registered with the shared harness. See ../../bench/scripts/fetch_competitors.sh.
//!
//! Conventions (the same for every foreign solver here):
//! - The harness hands over an ASCII puzzle and wants an ASCII solution. hydrosudoku and
//!   fastdoku take and return digit values 0..=9, so the adapter converts both ways inside
//!   the timed region (two 81-byte loops). Our own engines parse ASCII inside the timed
//!   region too.
//! - Each solver is driven the way its own benchmark binary drives it: `auto` dispatch
//!   written in the binary crate, first-solution entry point at limit 1, counting entry
//!   point at limit >= 2. At limit >= 2 neither returns a solution for a unique puzzle
//!   (their triad engines keep a solution only when the count reaches the limit), so the
//!   harness validates the count only: `returns_solution(2) == false`.
//! - Guess counts need their `stats` feature (an atomic in the hot path), which is off.
use sbench::{BenchSolver, Out, Puz};

#[inline(always)]
fn to_values(p: &Puz) -> [u8; 81] {
    let mut c = [0u8; 81];
    for i in 0..81 {
        let d = p[i].wrapping_sub(b'0');
        c[i] = if d <= 9 { d } else { 0 };
    }
    c
}
#[inline(always)]
fn to_ascii(out: &mut Out) {
    for b in out[..81].iter_mut() {
        *b = b.wrapping_add(b'0');
    }
}
fn out81(out: &mut Out) -> &mut [u8; 81] {
    (&mut out[..81]).try_into().unwrap()
}

// ---------------------------------------------------------------- hydrosudoku (BSD-2)
struct Hydro(u8);
impl BenchSolver for Hydro {
    #[inline]
    fn solve(&mut self, puzzle: &Puz, limit: u32, out: &mut Out) -> u32 {
        use hydrosudoku::subband::{run_into, Outcome};
        use hydrosudoku::triad::run_into_with_masks;
        use hydrosudoku::{HYBRID_GUESS_BUDGET as B, HYBRID_MAX_UNSOLVED as U};
        let clues = to_values(puzzle);
        if self.0 == 1 {
            // triad engine only
            return if limit == 1 {
                let ok = hydrosudoku::triad::solve_into(&clues, out81(out));
                to_ascii(out);
                ok as u32
            } else {
                hydrosudoku::triad_count_solutions(&clues, limit as u64) as u32
            };
        }
        if limit == 1 {
            // as hydrosudoku's main.rs: auto_solve_into
            let o = out81(out);
            let ok = match run_into(&clues, 1, U, B, Some(o)) {
                Outcome::Done(n) => n > 0,
                Outcome::Deferred(lo, hi) => run_into_with_masks(&clues, lo, hi, 1, Some(o)) > 0,
                Outcome::DeferredInOut(lo, hi) => {
                    let aug = *o;
                    run_into_with_masks(&aug, lo, hi, 1, Some(o)) > 0
                }
            };
            to_ascii(out);
            ok as u32
        } else {
            // as hydrosudoku's main.rs: auto_count_solutions
            let l = limit as u64;
            (match run_into(&clues, l, U, B, None) {
                Outcome::Done(n) => n,
                Outcome::Deferred(lo, hi) => run_into_with_masks(&clues, lo, hi, l, None),
                Outcome::DeferredInOut(lo, hi) => run_into_with_masks(&clues, lo, hi, l, None),
            }) as u32
        }
    }
    fn guesses(&self) -> (u64, u64) {
        (0, 0)
    }
    fn returns_solution(&self, limit: u32) -> bool {
        limit == 1
    }
    fn guess_def(&self) -> &'static str {
        "not counted (stats feature off)"
    }
    fn licence(&self) -> &'static str {
        "BSD-2-Clause"
    }
}

// ---------------------------------------------------------------- fastdoku (BSD-2)
struct Fastdoku(u8);
impl BenchSolver for Fastdoku {
    #[inline]
    fn solve(&mut self, puzzle: &Puz, limit: u32, out: &mut Out) -> u32 {
        use fastdoku::jcz::{run, Outcome};
        use fastdoku::{HYBRID_GUESS_BUDGET as B, HYBRID_MAX_UNSOLVED as U};
        let clues = to_values(puzzle);
        if limit == 1 {
            let sol = if self.0 == 1 {
                fastdoku::triad_solve_grid(&clues)
            } else {
                // as fastdoku's main.rs: auto_solve_grid
                match run(&clues, 1, U, B) {
                    Outcome::Done(n, sol) => {
                        if n > 0 {
                            sol
                        } else {
                            None
                        }
                    }
                    Outcome::Deferred => fastdoku::triad_solve_grid(&clues),
                }
            };
            match sol {
                Some(s) => {
                    out[..81].copy_from_slice(&s);
                    to_ascii(out);
                    1
                }
                None => 0,
            }
        } else if self.0 == 1 {
            fastdoku::triad_count_solutions(&clues, limit as u64) as u32
        } else {
            // as fastdoku's main.rs: auto_count_solutions
            (match run(&clues, limit as u64, U, B) {
                Outcome::Done(n, _) => n,
                Outcome::Deferred => fastdoku::triad_count_solutions(&clues, limit as u64),
            }) as u32
        }
    }
    fn guesses(&self) -> (u64, u64) {
        (0, 0)
    }
    fn returns_solution(&self, limit: u32) -> bool {
        limit == 1
    }
    fn guess_def(&self) -> &'static str {
        "not counted (stats feature off)"
    }
    fn licence(&self) -> &'static str {
        "BSD-2-Clause"
    }
}

// ---------------------------------------------------------------- C++ tdoku variants (BSD-2)
type TdokuFn = unsafe extern "C" fn(*const u8, usize, u32, *mut u8, *mut usize) -> usize;
extern "C" {
    fn TdokuSolverDpllTriadSimdUp(p: *const u8, limit: usize, cfg: u32, sol: *mut u8, g: *mut usize) -> usize;
    fn TdokuSolverDpllTriadSimdPr14(p: *const u8, limit: usize, cfg: u32, sol: *mut u8, g: *mut usize) -> usize;
}
struct TdokuCc {
    f: TdokuFn,
    cfg: u32,
    guesses: u64,
}
impl BenchSolver for TdokuCc {
    #[inline]
    fn solve(&mut self, puzzle: &Puz, limit: u32, out: &mut Out) -> u32 {
        let mut g = 0usize;
        let c = unsafe { (self.f)(puzzle.as_ptr(), limit as usize, self.cfg, out.as_mut_ptr(), &mut g) };
        self.guesses += g as u64;
        c as u32
    }
    fn guesses(&self) -> (u64, u64) {
        (self.guesses, 0)
    }
    fn returns_solution(&self, limit: u32) -> bool {
        limit == 1 || self.cfg & 0xff != 0
    }
    fn guess_def(&self) -> &'static str {
        "binary branch nodes"
    }
    fn licence(&self) -> &'static str {
        "BSD-2-Clause"
    }
}

// ---------------------------------------------------------------- Sudoku Race (BSD-2 + MIT)
// Its single-threaded "solo Challenger" kernel, called as `sudoku --mode challenger` (solve)
// and `sudoku --check` (count) call it; built by build.rs. The default `sudoku` command races
// this kernel against a second one on two cores: not built, not measured here.
// `count_challenger` returns 0, 1 or 2 (= two or more) and no grid: count-only at limit 2,
// like hydrosudoku and fastdoku. A negative return means "cancelled", which the poll-free
// kernel cannot produce; it becomes a crash row rather than a silent wrong count.
extern "C" {
    fn sudoku_race_solve(input: *const u8, output: *mut u8) -> i32;
    fn sudoku_race_count(input: *const u8) -> i32;
}
struct SudokuRace;
impl BenchSolver for SudokuRace {
    #[inline]
    fn solve(&mut self, puzzle: &Puz, limit: u32, out: &mut Out) -> u32 {
        let clues = to_values(puzzle);
        if limit == 1 {
            let r = unsafe { sudoku_race_solve(clues.as_ptr(), out.as_mut_ptr()) };
            match r {
                1 => {
                    to_ascii(out);
                    1
                }
                0 => 0,
                _ => panic!("sudoku_race_solve returned {r}"),
            }
        } else {
            let r = unsafe { sudoku_race_count(clues.as_ptr()) };
            assert!((0..=2).contains(&r), "sudoku_race_count returned {r}");
            r as u32
        }
    }
    fn guesses(&self) -> (u64, u64) {
        (0, 0)
    }
    fn returns_solution(&self, limit: u32) -> bool {
        limit == 1
    }
    fn supports_limit(&self, limit: u32) -> bool {
        // the count entry stops at two
        limit <= 2
    }
    fn guess_def(&self) -> &'static str {
        "not counted (no counter covers all of its search kernels)"
    }
    fn licence(&self) -> &'static str {
        "BSD-2-Clause (fastdoku/tdoku parts) + MIT (own parts)"
    }
}

fn main() {
    sbench::cli_main_with(
        &[],
        &[
            ("hydrosudoku", || Box::new(Hydro(0))),
            ("hydrosudoku_triad", || Box::new(Hydro(1))),
            ("fastdoku", || Box::new(Fastdoku(0))),
            ("fastdoku_triad", || Box::new(Fastdoku(1))),
            // upstream tdoku, C++ (clang), stock behaviour: no solution at limit 2
            ("tdoku_cc", || Box::new(TdokuCc { f: TdokuSolverDpllTriadSimdUp, cfg: 0, guesses: 0 })),
            // same, patched to keep the first solution at any limit
            ("tdoku_cc_fs", || Box::new(TdokuCc { f: TdokuSolverDpllTriadSimdUp, cfg: 1, guesses: 0 })),
            ("tdoku_pr14", || Box::new(TdokuCc { f: TdokuSolverDpllTriadSimdPr14, cfg: 0, guesses: 0 })),
            ("tdoku_pr14_fs", || Box::new(TdokuCc { f: TdokuSolverDpllTriadSimdPr14, cfg: 1, guesses: 0 })),
            // Sudoku Race aeb16ba, its released single-threaded kernel (solo Challenger)
            ("sudoku_race", || Box::new(SudokuRace)),
        ],
    );
}
