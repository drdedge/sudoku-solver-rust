//! Same exports as engine/wasm/src/lib.rs. Engine 0 = hydrosudoku, 1 = fastdoku.
const NAMES: [&str; 2] = ["hydrosudoku", "fastdoku"];

struct Ctx {
    input: [u8; 81],
    output: [u8; 81],
    batch_in: Vec<u8>,
    batch_out: Vec<u8>,
}
static mut CTX: Option<Ctx> = None;
#[allow(static_mut_refs)]
fn ctx() -> &'static mut Ctx {
    unsafe { CTX.get_or_insert_with(|| Ctx { input: [b'.'; 81], output: [b'0'; 81], batch_in: Vec::new(), batch_out: Vec::new() }) }
}

#[inline(always)]
fn run(engine: u32, puzzle: &[u8; 81], limit: u32, out: &mut [u8; 81]) -> u32 {
    let mut clues = [0u8; 81];
    for i in 0..81 {
        let d = puzzle[i].wrapping_sub(b'0');
        clues[i] = if d <= 9 { d } else { 0 };
    }
    let n = if engine == 0 {
        match hydrosudoku::subband::run_into(&clues, limit as u64, u32::MAX, u32::MAX, Some(out)) {
            hydrosudoku::subband::Outcome::Done(n) => n as u32,
            _ => unreachable!(),
        }
    } else {
        match fastdoku::jcz::run(&clues, limit as u64, u32::MAX, u32::MAX) {
            fastdoku::jcz::Outcome::Done(n, sol) => {
                if let Some(s) = sol {
                    *out = s;
                }
                n as u32
            }
            fastdoku::jcz::Outcome::Deferred => unreachable!(),
        }
    };
    if n > 0 {
        for b in out.iter_mut() {
            *b = b.wrapping_add(b'0');
        }
    }
    n
}

#[no_mangle]
pub extern "C" fn engine_count() -> u32 {
    NAMES.len() as u32
}
#[no_mangle]
pub extern "C" fn engine_name_ptr(i: u32) -> *const u8 {
    NAMES[i as usize].as_ptr()
}
#[no_mangle]
pub extern "C" fn engine_name_len(i: u32) -> u32 {
    NAMES[i as usize].len() as u32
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
    run(engine, &c.input, limit.max(1), &mut c.output)
}
#[no_mangle]
pub extern "C" fn last_nodes() -> u32 {
    0
}
#[no_mangle]
pub extern "C" fn last_candidates() -> u32 {
    0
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
    let mut sum = 0;
    for i in 0..n as usize {
        let p: &[u8; 81] = c.batch_in[i * 81..i * 81 + 81].try_into().unwrap();
        let o: &mut [u8; 81] = (&mut c.batch_out[i * 81..i * 81 + 81]).try_into().unwrap();
        sum += run(engine, p, limit.max(1), o);
    }
    sum
}
