//! Raw WebAssembly exports (no wasm-bindgen: the JS glue in engine/npm is ~60 lines and
//! the module stays small). Two boundaries:
//!
//! * single puzzle: write 81 bytes at `in_ptr()`, call `solve(engine, limit)`, read 81
//!   bytes at `out_ptr()` plus `last_nodes()` / `last_candidates()`;
//! * batch: `batch_reserve(n)` returns a buffer for n*81 puzzle bytes, then
//!   `solve_batch(engine, n, limit)` solves them all in one call and writes the n*81
//!   solution bytes at `batch_out_ptr()`. Returns the sum of solution counts.
//!
//! `engine`: index into `sudoku_engine::ENGINES`.

use sudoku_engine::{by_name, Solver, ENGINES};

struct Ctx {
    engines: Vec<Box<dyn Solver>>,
    input: [u8; 81],
    output: [u8; 81],
    nodes: u32,
    candidates: u32,
    batch_in: Vec<u8>,
    batch_out: Vec<u8>,
}

static mut CTX: Option<Ctx> = None;

#[allow(static_mut_refs)]
fn ctx() -> &'static mut Ctx {
    // wasm32-unknown-unknown is single-threaded; the module has no other entry points.
    unsafe {
        CTX.get_or_insert_with(|| Ctx {
            engines: ENGINES.iter().map(|n| by_name(n).unwrap()).collect(),
            input: [b'.'; 81],
            output: [b'0'; 81],
            nodes: 0,
            candidates: 0,
            batch_in: Vec::new(),
            batch_out: Vec::new(),
        })
    }
}

#[no_mangle]
pub extern "C" fn engine_count() -> u32 {
    ENGINES.len() as u32
}
/// Pointer to the NUL-free ASCII name of engine `i`; length via `engine_name_len`.
#[no_mangle]
pub extern "C" fn engine_name_ptr(i: u32) -> *const u8 {
    ENGINES[i as usize].as_ptr()
}
#[no_mangle]
pub extern "C" fn engine_name_len(i: u32) -> u32 {
    ENGINES[i as usize].len() as u32
}
#[no_mangle]
pub extern "C" fn in_ptr() -> *mut u8 {
    ctx().input.as_mut_ptr()
}
#[no_mangle]
pub extern "C" fn out_ptr() -> *const u8 {
    ctx().output.as_ptr()
}
#[no_mangle]
pub extern "C" fn solve(engine: u32, limit: u32) -> u32 {
    let c = ctx();
    let e = &mut c.engines[engine as usize];
    let before = e.stats();
    let n = e.solve(&c.input, limit.max(1), &mut c.output);
    let after = e.stats();
    c.nodes = (after.branch_nodes - before.branch_nodes) as u32;
    c.candidates = (after.candidates_tried - before.candidates_tried) as u32;
    n
}
#[no_mangle]
pub extern "C" fn last_nodes() -> u32 {
    ctx().nodes
}
#[no_mangle]
pub extern "C" fn last_candidates() -> u32 {
    ctx().candidates
}
#[no_mangle]
pub extern "C" fn batch_reserve(n: u32) -> *mut u8 {
    let c = ctx();
    c.batch_in.resize(n as usize * 81, b'.');
    c.batch_out.resize(n as usize * 81, b'0');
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

/// Experiments only (feature `lab`): add the engine whose name (ASCII, `len` bytes) was
/// written at `in_ptr()`; returns its index for `solve` / `solve_batch`, or `u32::MAX` if
/// `by_name` does not know it. Never in the shipped module.
#[cfg(feature = "lab")]
#[no_mangle]
pub extern "C" fn make_engine(len: u32) -> u32 {
    let c = ctx();
    let name = match core::str::from_utf8(&c.input[..(len as usize).min(81)]) {
        Ok(n) => n,
        Err(_) => return u32::MAX,
    };
    match by_name(name) {
        Some(e) => {
            c.engines.push(e);
            c.engines.len() as u32 - 1
        }
        None => u32::MAX,
    }
}
/// Experiments only: cumulative branch nodes of engine `engine` since it was made.
#[cfg(feature = "lab")]
#[no_mangle]
pub extern "C" fn engine_nodes(engine: u32) -> f64 {
    ctx().engines[engine as usize].stats().branch_nodes as f64
}
