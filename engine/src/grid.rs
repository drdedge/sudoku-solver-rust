//! Engine-independent grid utilities: validation and validity-preserving transforms.
//! Deliberately naive: this is the referee, not a contestant.

/// True if `sol` is a complete valid grid (every row, column and box holds 1..9 once).
pub fn is_valid_solution(sol: &[u8; 81]) -> bool {
    let (mut rows, mut cols, mut boxes) = ([0u16; 9], [0u16; 9], [0u16; 9]);
    for i in 0..81 {
        let d = sol[i].wrapping_sub(b'1');
        if d > 8 {
            return false;
        }
        let bit = 1u16 << d;
        let (r, c) = (i / 9, i % 9);
        let b = r / 3 * 3 + c / 3;
        if (rows[r] | cols[c] | boxes[b]) & bit != 0 {
            return false;
        }
        rows[r] |= bit;
        cols[c] |= bit;
        boxes[b] |= bit;
    }
    true
}

/// True if `sol` is a valid grid that agrees with every clue of `puzzle`.
pub fn solves(puzzle: &[u8; 81], sol: &[u8; 81]) -> bool {
    is_valid_solution(sol)
        && (0..81).all(|i| !(b'1'..=b'9').contains(&puzzle[i]) || puzzle[i] == sol[i])
}

/// Number of clues.
pub fn clue_count(puzzle: &[u8; 81]) -> u32 {
    puzzle.iter().filter(|c| (b'1'..=b'9').contains(c)).count() as u32
}

/// Small deterministic PRNG (xorshift64*), so corpora and property tests are reproducible
/// without external crates.
#[derive(Clone)]
pub struct Rng(pub u64);
impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1)
    }
    pub fn next_u64(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    pub fn below(&mut self, n: usize) -> usize {
        ((self.next_u64() >> 11) as u128 * n as u128 >> 53) as usize
    }
    pub fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            v.swap(i, self.below(i + 1));
        }
    }
}

/// A validity-preserving transformation: digit relabelling, band/stack permutation,
/// row/column permutation within bands/stacks, optional transpose. Applying the same
/// transform to a puzzle and to its solution yields a puzzle and its solution.
#[derive(Clone, Debug)]
pub struct Transform {
    /// `map[i]` = source cell whose content lands in destination cell `i`.
    pub map: [u8; 81],
    /// `digits[d]` = replacement for digit `d` (0-based).
    pub digits: [u8; 9],
}
impl Transform {
    pub fn random(rng: &mut Rng) -> Self {
        let mut digits = [0u8, 1, 2, 3, 4, 5, 6, 7, 8];
        rng.shuffle(&mut digits);
        let line_perm = |rng: &mut Rng| {
            let mut bands = [0usize, 1, 2];
            rng.shuffle(&mut bands);
            let mut out = [0usize; 9];
            for (bi, &b) in bands.iter().enumerate() {
                let mut inner = [0usize, 1, 2];
                rng.shuffle(&mut inner);
                for k in 0..3 {
                    out[bi * 3 + k] = b * 3 + inner[k];
                }
            }
            out
        };
        let (rp, cp) = (line_perm(rng), line_perm(rng));
        let transpose = rng.below(2) == 1;
        let mut map = [0u8; 81];
        for r in 0..9 {
            for c in 0..9 {
                let (sr, sc) = if transpose { (cp[c], rp[r]) } else { (rp[r], cp[c]) };
                map[r * 9 + c] = (sr * 9 + sc) as u8;
            }
        }
        Transform { map, digits }
    }
    pub fn apply(&self, src: &[u8; 81]) -> [u8; 81] {
        let mut out = [b'.'; 81];
        for i in 0..81 {
            let ch = src[self.map[i] as usize];
            out[i] = if (b'1'..=b'9').contains(&ch) { b'1' + self.digits[(ch - b'1') as usize] } else { b'.' };
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const SOL: &[u8; 81] = b"123456789456789123789123456214365897365897214897214365531642978642978531978531642";
    #[test]
    fn validity() {
        assert!(is_valid_solution(SOL));
        let mut bad = *SOL;
        bad.swap(0, 1);
        assert!(!is_valid_solution(&bad));
    }
    #[test]
    fn transforms_preserve_validity() {
        let mut rng = Rng::new(7);
        for _ in 0..500 {
            let t = Transform::random(&mut rng);
            assert!(is_valid_solution(&t.apply(SOL)));
        }
    }
}
