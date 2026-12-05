//! Adapter for hydrosudoku (BSD-2-Clause), copied from research/competitors/src/main.rs so
//! that the rival runs in the same process and the same timing run as the prototypes.
use super::{BenchSolver, Out, Puz};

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

pub struct Hydro;
impl BenchSolver for Hydro {
    #[inline]
    fn solve(&mut self, puzzle: &Puz, limit: u32, out: &mut Out) -> u32 {
        use hydrosudoku::subband::{run_into, Outcome};
        use hydrosudoku::triad::run_into_with_masks;
        use hydrosudoku::{HYBRID_GUESS_BUDGET as B, HYBRID_MAX_UNSOLVED as U};
        let clues = to_values(puzzle);
        if limit == 1 {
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
