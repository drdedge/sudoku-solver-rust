//! Idea 3 prototype: bit-slicing ACROSS puzzles. The round is the one of `fe.rs`, but a
//! register holds one digit of `R::N` different puzzles (9 registers per batch), so `R::N`
//! puzzles advance per round and every lane keeps running until the slowest one is done.
//! A different claim category from the per-puzzle engines: throughput of a batch, no
//! per-puzzle latency, and it cannot be expressed through `Solver::solve`.
use crate::fe::{self, apply, band_logic, complete, Boards, Outcome, Reg, ALL};

#[repr(C, align(64))]
#[derive(Clone, Copy)]
struct Lanes([[u32; 4]; 4]);

static ALL_LANES: Lanes = Lanes([[ALL, ALL, ALL, 0]; 4]);

/// LANE_MASK[set]: all-ones in the lanes of `set` (bit p = puzzle lane p).
static LANE_MASK: [Lanes; 16] = {
    let mut t = [Lanes([[0; 4]; 4]); 16];
    let mut s = 0;
    while s < 16 {
        let mut p = 0;
        while p < 4 {
            if s >> p & 1 == 1 {
                t[s].0[p] = [!0; 4];
            }
            p += 1;
        }
        s += 1;
    }
    t
};

// Lane sets are kept as bit 4p of a 16-bit word (the layout of `zero_words`).
#[inline(always)]
fn all4(zw: u32) -> u32 {
    zw & (zw >> 1) & (zw >> 2) & (zw >> 3) & 0x1111
}
#[inline(always)]
fn any3(zw: u32) -> u32 {
    (zw | (zw >> 1) | (zw >> 2)) & 0x1111
}
#[inline(always)]
unsafe fn lane_mask<R: Reg>(set: u32) -> R {
    let idx = (set | (set >> 3) | (set >> 6) | (set >> 9)) & 0xf;
    R::load(LANE_MASK[idx as usize].0.as_ptr() as *const u32)
}

/// Propagate `R::N` puzzles to their fixpoints. Returns the outcome per lane and the final
/// candidate boards per lane (a full grid for `Solved`).
#[inline(always)]
pub unsafe fn run_batch<R: Reg>(puz: &[&[u8; 81]], boards: &mut [Boards; 4]) -> ([Outcome; 4], u32) {
    let nb = R::N;
    let lanes: u32 = 0x1111 & ((1u32 << (4 * nb)) - 1);
    let mut sl = [Lanes([[0; 4]; 4]); 5];
    for p in 0..nb {
        let s = fe::slices(puz[p]);
        for j in 0..5 {
            sl[j].0[p] = fe::x_to_words(s[j]);
        }
    }
    let ld = |l: &Lanes| R::load(l.0.as_ptr() as *const u32);
    let allr = ld(&ALL_LANES);
    let s = [ld(&sl[1]), ld(&sl[2]), ld(&sl[3]), ld(&sl[4])];
    let mut any = ld(&sl[0]);
    let mut solved = any;
    let mut m = [allr; 9];
    let mut n = [R::zero(); 9];
    for d in 0..9 {
        let f = |j: usize| if (d + 1) >> j & 1 == 0 { s[j].xor(allr) } else { s[j] };
        n[d] = f(0).and(f(1)).and(f(2).and(f(3)));
    }
    let mut snap = [R::zero(); 9];
    let mut hs = [R::zero(); 9];
    let mut done = 0u32;
    let mut outcome = [Outcome::Stuck; 4];
    let mut rounds = 0u32;
    macro_rules! finish {
        ($set:expr, $what:expr, $src:expr) => {
            let set: u32 = $set;
            if set != 0 {
                let lm = lane_mask::<R>(set);
                for d in 0..9 {
                    snap[d] = snap[d].or($src[d].and(lm));
                }
                for p in 0..nb {
                    if set >> (4 * p) & 1 == 1 {
                        outcome[p] = $what;
                    }
                }
                done |= set;
            }
        };
    }
    while done != lanes {
        rounds += 1;
        let mut changed = R::zero();
        let mut zw = 0u32;
        let (mut one, mut two) = (R::zero(), R::zero());
        for d in 0..9 {
            let a = apply(m[d], n[d], any);
            let (b, h) = band_logic(a);
            changed = changed.or(a.xor(b));
            zw |= b.zero_words();
            m[d] = b;
            hs[d] = h;
            two = two.or(one.and(b));
            one = one.or(b);
        }
        // a digit without a place in some band, or a cell without a candidate
        let contra = (any3(zw) | (lanes & !all4(one.xor(allr).zero_words()))) & !done;
        finish!(contra, Outcome::Contradiction, m);
        // every cell single: verify
        let single = all4(two.zero_words()) & lanes & !done;
        if single != 0 {
            let mut bad = 0u32;
            for d in 0..9 {
                bad |= !complete(m[d]).zero_words();
            }
            let bad = any3(bad);
            finish!(single & bad, Outcome::Contradiction, m);
            finish!(single & !bad, Outcome::Solved, m);
        }
        let ones = one.andn(two);
        let mut acc = R::zero();
        let mut fin = [R::zero(); 9];
        for d in 0..9 {
            fin[d] = m[d].and(ones).or(hs[d]);
            n[d] = fin[d].andn(solved);
            acc = acc.or(n[d]);
        }
        any = acc;
        solved = solved.or(any);
        // lanes whose queue completes the grid: verify the queued assignment and finish early
        let full = all4(solved.xor(allr).zero_words()) & lanes & !done;
        if full != 0 {
            let (mut one, mut two) = (R::zero(), R::zero());
            let mut bad = 0u32;
            for d in 0..9 {
                two = two.or(one.and(fin[d]));
                one = one.or(fin[d]);
                bad |= !complete(fin[d]).zero_words();
            }
            let ok = full & !any3(bad) & all4(two.zero_words()) & all4(one.xor(allr).zero_words());
            finish!(ok, Outcome::Solved, fin);
        }
        let stuck = all4(any.zero_words()) & all4(changed.zero_words()) & lanes & !done;
        finish!(stuck, Outcome::Stuck, m);
    }
    let mut w = [Lanes([[0; 4]; 4]); 9];
    for d in 0..9 {
        snap[d].store(w[d].0.as_mut_ptr() as *mut u32);
    }
    for p in 0..nb {
        for d in 0..9 {
            boards[p].0[d] = w[d].0[p];
        }
    }
    (outcome, rounds)
}

/// Solve `puz.len()` puzzles in batches of `R::N` (the last batch is padded by repeating its
/// last puzzle). Lanes that end `Stuck` are re-solved from scratch by `fallback` (a
/// per-puzzle solver): this prototype measures the all-easy case only.
pub fn solve_all<R: Reg, S: sudoku_engine::Solver>(
    puz: &[[u8; 81]],
    limit: u32,
    fallback: &mut S,
    out: &mut [[u8; 81]],
    counts: &mut [u8],
) -> (u64, u64) {
    let nb = R::N;
    let (mut rounds, mut batches) = (0u64, 0u64);
    let mut boards = [Boards([[0; 4]; 12]), Boards([[0; 4]; 12]), Boards([[0; 4]; 12]), Boards([[0; 4]; 12])];
    let mut i = 0;
    while i < puz.len() {
        let mut refs = [&puz[i]; 4];
        for p in 0..nb {
            refs[p] = &puz[(i + p).min(puz.len() - 1)];
        }
        let (oc, r) = unsafe { run_batch::<R>(&refs[..nb], &mut boards) };
        rounds += r as u64;
        batches += 1;
        for p in 0..nb {
            if i + p >= puz.len() {
                break;
            }
            counts[i + p] = match oc[p] {
                Outcome::Solved => {
                    unsafe { fe::format(&boards[p], fe::allx(), b'0', &mut out[i + p]) };
                    1
                }
                Outcome::Contradiction => 0,
                Outcome::Stuck => fallback.solve(&puz[i + p], limit, &mut out[i + p]) as u8,
            };
        }
        i += nb;
    }
    (rounds, batches)
}
