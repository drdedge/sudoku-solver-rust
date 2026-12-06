import sys
root = sys.argv[1]
p = root + '/engine/src/tdoku/volume.rs'; s = open(p).read()
a = s.index("/// The same with `choose_v0`'s transposes (simd128 has no cheap 8x8 bit transpose).")
b = s.index("/// `half` with the sums over the three peers accumulated peer by peer")
new = r'''/// WebAssembly: the same sets without index vectors and without the COMPAT lookups. Per box
/// and cell one byte mask "digit d is a candidate of the cell" (broadcast, bit test); a row's
/// (column's) set for peer x is then the OR over its three cells of mask & USING[x][position],
/// which is what COMPAT[x] maps the position set to. The shuffle controls and the USING bytes
/// are read from memory on purpose: with constant operands the engine's compiler builds every
/// control from two 64-bit immediates at each use, and a zero-initialised array of vectors
/// becomes a `memory.fill` call, so this function builds its arrays from values only.
#[cfg(not(target_arch = "x86_64"))]
#[inline(always)]
fn crossing_sets(state: &State, cfg: &[W; 3]) -> ([[W; 3]; 3], [[W; 3]; 3]) {
    use core::arch::wasm32::*;
    /// element t (0..3) of a row vector: low byte to bytes 0..8, high byte to bytes 8..16
    #[repr(C, align(16))]
    struct T([[u8; 16]; 4], [[[u8; 16]; 3]; 3]);
    static TAB: T = {
        let mut c = [[0u8; 16]; 4];
        let mut t = 0;
        while t < 3 {
            let mut i = 0;
            while i < 16 {
                c[t][i] = (2 * t + (i >= 8) as usize) as u8;
                i += 1;
            }
            t += 1;
        }
        c[3] = [1, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128];
        let mut u = [[[0u8; 16]; 3]; 3];
        let mut x = 0;
        while x < 3 {
            let mut k = 0;
            while k < 3 {
                u[x][k] = [USING[x][k]; 16];
                k += 1;
            }
            x += 1;
        }
        T(c, u)
    };
    unsafe {
        let ld = |a: &[u8; 16]| core::ptr::read_volatile(a.as_ptr() as *const v128);
        let ctrl = [ld(&TAB.0[0]), ld(&TAB.0[1]), ld(&TAB.0[2])];
        let bitsel = ld(&TAB.0[3]);
        let us = [
            [ld(&TAB.1[0][0]), ld(&TAB.1[0][1]), ld(&TAB.1[0][2])],
            [ld(&TAB.1[1][0]), ld(&TAB.1[1][1]), ld(&TAB.1[1][2])],
            [ld(&TAB.1[2][0]), ld(&TAB.1[2][1]), ld(&TAB.1[2][2])],
        ];
        // one box: ([row 0, 1, 2 sets for peer b / 3], [column 0, 1, 2 sets for peer b % 3])
        let bx = |b: usize| -> ([v128; 3], [v128; 3]) {
            let cells = W::from_v16(state.boxen[b]);
            let rows = [cells.0, i64x2_shuffle::<1, 1>(cells.0, cells.0), cells.1];
            let m = |i: usize, j: usize| i8x16_eq(v128_and(i8x16_swizzle(rows[i], ctrl[j]), bitsel), bitsel);
            let mm = [[m(0, 0), m(0, 1), m(0, 2)], [m(1, 0), m(1, 1), m(1, 2)], [m(2, 0), m(2, 1), m(2, 2)]];
            let (ur, uc) = (&us[b / 3], &us[b % 3]);
            let row = |i: usize| v128_or(v128_or(v128_and(mm[i][0], ur[0]), v128_and(mm[i][1], ur[1])), v128_and(mm[i][2], ur[2]));
            let col = |j: usize| v128_or(v128_or(v128_and(mm[0][j], uc[0]), v128_and(mm[1][j], uc[1])), v128_and(mm[2][j], uc[2]));
            ([row(0), row(1), row(2)], [col(0), col(1), col(2)])
        };
        let bs = [bx(0), bx(1), bx(2), bx(3), bx(4), bx(5), bx(6), bx(7), bx(8)];
        let pe = |p: usize, el: usize| -> (W, W) {
            // [v_p | h_p] masks: rows of box (x, p) against v_p, columns of box (p, x) against h_p
            let e = |x: usize| W(v128_and(cfg[p].1, bs[3 * x + p].0[el]), v128_and(cfg[p].0, bs[3 * p + x].1[el]));
            pack(e(0), e(1), e(2))
        };
        let (p00, p01, p02) = (pe(0, 0), pe(0, 1), pe(0, 2));
        let (p10, p11, p12) = (pe(1, 0), pe(1, 1), pe(1, 2));
        let (p20, p21, p22) = (pe(2, 0), pe(2, 1), pe(2, 2));
        ([[p00.0, p01.0, p02.0], [p10.0, p11.0, p12.0], [p20.0, p21.0, p22.0]], [[p00.1, p01.1, p02.1], [p10.1, p11.1, p12.1], [p20.1, p21.1, p22.1]])
    }
}

'''
s = s[:a] + new + s[b:]
open(p, 'w').write(s)
