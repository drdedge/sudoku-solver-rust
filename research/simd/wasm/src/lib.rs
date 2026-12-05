//! Raw wasm exports for timing in Node: `batch_reserve(n)` returns a buffer for n*81 puzzle
//! bytes; `solve_batch(engine, n, limit)` solves them all and returns the sum of solution
//! counts (solutions go to `batch_out_ptr()`).
//! engine: 0 tdoku_port, 1 fe_w1 (front end + tdoku_port), 2 fes_w1 (front end with bounded
//! search + tdoku_port), 3 hydrosudoku scalar band engine (count only at limit >= 2).
#![allow(static_mut_refs)]
use sudoku_engine::tdoku::Tdoku;
use sudoku_engine::Solver;

#[path = "../../src/fe.rs"]
#[allow(dead_code, unused_imports)]
mod fe;
#[path = "../../src/solver.rs"]
#[allow(dead_code)]
mod solver;

struct Hydro;
impl Solver for Hydro {
    fn name(&self) -> &'static str {
        "hydrosudoku_subband"
    }
    fn solve(&mut self, puzzle: &[u8; 81], limit: u32, solution: &mut [u8; 81]) -> u32 {
        let mut c = [0u8; 81];
        for i in 0..81 {
            let d = puzzle[i].wrapping_sub(b'0');
            c[i] = if d <= 9 { d } else { 0 };
        }
        if limit == 1 {
            match hydrosudoku::subband_solve_grid(&c) {
                Some(s) => {
                    for i in 0..81 {
                        solution[i] = s[i] + b'0';
                    }
                    1
                }
                None => 0,
            }
        } else {
            hydrosudoku::subband_count_solutions(&c, limit as u64) as u32
        }
    }
    fn stats(&self) -> sudoku_engine::Stats {
        Default::default()
    }
    fn reset_stats(&mut self) {}
}

struct Ctx {
    engines: Vec<Box<dyn Solver>>,
    batch_in: Vec<u8>,
    batch_out: Vec<u8>,
}
static mut CTX: Option<Ctx> = None;
fn ctx() -> &'static mut Ctx {
    unsafe {
        CTX.get_or_insert_with(|| Ctx {
            engines: vec![
                Box::new(Tdoku::new()),
                Box::new(solver::Fe::<fe::W1, 9, solver::ClueBack>::new("fe_w1", 0, 0)),
                Box::new(solver::Fe::<fe::W1, 9, solver::ClueBack>::new("fes_w1", 16, 50)),
                Box::new(Hydro),
            ],
            batch_in: Vec::new(),
            batch_out: Vec::new(),
        })
    }
}
#[no_mangle]
pub extern "C" fn batch_reserve(n: u32) -> *mut u8 {
    let c = ctx();
    c.batch_in.resize(n as usize * 81 + 16, b'.');
    c.batch_out.resize(n as usize * 81 + 16, b'0');
    c.batch_in.as_mut_ptr()
}
#[no_mangle]
pub extern "C" fn batch_out_ptr() -> *const u8 {
    ctx().batch_out.as_ptr()
}
#[no_mangle]
pub extern "C" fn solve_batch(engine: u32, n: u32, limit: u32) -> u32 {
    let c = ctx();
    let e = &mut c.engines[engine as usize];
    let mut sum = 0;
    for i in 0..n as usize {
        let p: &[u8; 81] = c.batch_in[i * 81..i * 81 + 81].try_into().unwrap();
        let o: &mut [u8; 81] = (&mut c.batch_out[i * 81..i * 81 + 81]).try_into().unwrap();
        sum += e.solve(p, limit.max(1), o);
    }
    sum
}
