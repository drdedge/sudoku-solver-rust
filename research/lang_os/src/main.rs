//! lang_os research binary: the Rust port and C++ tdoku (clang++ and g++) behind one harness.
use sbench::{BenchSolver, Out, Puz};

#[allow(dead_code, unexpected_cfgs)]
mod tdoku_var;

type TdokuFn = unsafe extern "C" fn(*const u8, usize, u32, *mut u8, *mut usize) -> usize;
extern "C" {
    fn TdokuSolverDpllTriadSimdClang(p: *const u8, limit: usize, cfg: u32, sol: *mut u8, g: *mut usize) -> usize;
    fn TdokuSolverDpllTriadSimdGcc(p: *const u8, limit: usize, cfg: u32, sol: *mut u8, g: *mut usize) -> usize;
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

fn main() {
    sbench::cli_main_with(
        &[("tdoku_var", || Box::new(tdoku_var::Tdoku::new()))],
        &[
            ("tdoku_clang", || Box::new(TdokuCc { f: TdokuSolverDpllTriadSimdClang, cfg: 0, guesses: 0 })),
            ("tdoku_clang_fs", || Box::new(TdokuCc { f: TdokuSolverDpllTriadSimdClang, cfg: 1, guesses: 0 })),
            ("tdoku_gcc", || Box::new(TdokuCc { f: TdokuSolverDpllTriadSimdGcc, cfg: 0, guesses: 0 })),
            ("tdoku_gcc_fs", || Box::new(TdokuCc { f: TdokuSolverDpllTriadSimdGcc, cfg: 1, guesses: 0 })),
        ],
    );
}
