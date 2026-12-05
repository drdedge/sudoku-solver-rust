//! "Naked singles first" in the round front end's own representation (variant `ns`, round 2
//! task A). Same state and kernels as [`Node::run`]: a round is either a cheap naked round
//! (`apply` + carry-save count, no `band_logic`) or, only when a naked round placed nothing,
//! a full logic round (`band_logic`: locked candidates, hidden singles, pointing/claiming).
//! The outcome contract is that of `Node::run`.

use super::front::{apply, band_logic, complete, xo, Node, Outcome, Reg, FINISH_EARLY, X};

/// Run to a fixpoint, naked rounds first. Returns (outcome, decided cells, rounds).
#[inline(always)]
pub unsafe fn run<R: Reg, const NR: usize>(node: &mut Node<R, NR>) -> (Outcome, X, u32) {
    let allx = super::front::allx();
    let mut real = [0u32; NR];
    for d in 0..9 {
        real[d / R::N] |= 7 << (4 * (d % R::N));
    }
    let mut m = node.m;
    let mut n = node.n;
    let mut any = node.any;
    let mut solved = node.solved;
    let mut rounds = 0u32;
    // the next round runs band_logic (set after a naked round that placed nothing)
    let mut full = xo::is_zero(any);
    let (outcome, ones) = loop {
        rounds += 1;
        let mut changed = R::zero();
        let mut zw = 0u32;
        let (mut one, mut two) = (R::zero(), R::zero());
        let mut hs = [R::zero(); NR];
        if full {
            // nothing is queued here (n = 0), so apply would be the identity
            for r in 0..NR {
                let (b, h) = band_logic(m[r]);
                changed = changed.or(m[r].xor(b));
                zw |= b.zero_words() & real[r];
                m[r] = b;
                hs[r] = h;
                two = two.or(one.and(b));
                one = one.or(b);
            }
        } else {
            let anyr = R::bcast(any);
            for r in 0..NR {
                let a = apply(m[r], n[r], anyr);
                zw |= a.zero_words() & real[r];
                m[r] = a;
                two = two.or(one.and(a));
                one = one.or(a);
            }
        }
        let (c1, c2) = R::fold_one_two(one, two);
        if zw != 0 || !xo::is_zero(xo::xor(c1, allx)) {
            break (Outcome::Contradiction, xo::zero());
        }
        let ones = xo::andn(c1, c2);
        if xo::is_zero(c2) {
            let mut badw = 0u32;
            for r in 0..NR {
                badw |= !complete(m[r]).zero_words() & real[r];
            }
            break (if badw == 0 { Outcome::Solved } else { Outcome::Contradiction }, ones);
        }
        let onesr = R::bcast(ones);
        let solvedr = R::bcast(solved);
        let mut acc = R::zero();
        let mut fin = [R::zero(); NR];
        for r in 0..NR {
            fin[r] = m[r].and(onesr).or(hs[r]);
            n[r] = fin[r].andn(solvedr);
            acc = acc.or(n[r]);
        }
        any = acc.fold_or();
        solved = xo::or(solved, any);
        if FINISH_EARLY && xo::is_zero(xo::xor(solved, allx)) {
            let (mut one, mut two) = (R::zero(), R::zero());
            let mut badw = 0u32;
            for r in 0..NR {
                two = two.or(one.and(fin[r]));
                one = one.or(fin[r]);
                badw |= !complete(fin[r]).zero_words() & real[r];
            }
            let (c1, c2) = R::fold_one_two(one, two);
            if badw == 0 && xo::is_zero(c2) && xo::is_zero(xo::xor(c1, allx)) {
                m = fin;
                break (Outcome::Solved, allx);
            }
        }
        if xo::is_zero(any) {
            if full && changed.is_zero() {
                break (Outcome::Stuck, ones);
            }
            full = true;
        } else {
            full = false;
        }
    };
    node.m = m;
    node.n = [R::zero(); NR];
    node.any = xo::zero();
    node.solved = solved;
    (outcome, ones, rounds)
}
