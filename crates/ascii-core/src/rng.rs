//! PCG32 (O'Neill, XSH-RR variant): small, fast, and identical on every target.

use ascii_contracts::{ensures, requires};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pcg32 {
    state: u64,
    inc: u64,
}

impl Pcg32 {
    const MULT: u64 = 6364136223846793005;

    /// Seeded generator. The same seed always gives the same sequence.
    pub fn new(seed: u64) -> Pcg32 {
        // pcg32_srandom_r(seed, 54): the reference seeding procedure.
        let mut r = Pcg32 { state: 0, inc: (54u64 << 1) | 1 };
        r.next_u32();
        r.state = r.state.wrapping_add(seed);
        r.next_u32();
        r
    }

    pub fn next_u32(&mut self) -> u32 {
        let old = self.state;
        self.state = old.wrapping_mul(Self::MULT).wrapping_add(self.inc);
        let xorshifted = (((old >> 18) ^ old) >> 27) as u32;
        let rot = (old >> 59) as u32;
        xorshifted.rotate_right(rot)
    }

    /// Uniform in [0, 1), with 53 bits of precision.
    #[ensures(|x: &f64| (0.0..1.0).contains(x))]
    pub fn next_f64(&mut self) -> f64 {
        let hi = (self.next_u32() as u64) << 21;
        let lo = (self.next_u32() >> 11) as u64;
        (hi | lo) as f64 / (1u64 << 53) as f64
    }

    /// Uniform in [lo, hi).
    #[requires(lo.is_finite() && hi.is_finite() && lo < hi && (hi - lo).is_finite())]
    #[ensures(|x: &f64| *x >= lo && *x < hi)]
    pub fn range(&mut self, lo: f64, hi: f64) -> f64 {
        let x = lo + (hi - lo) * self.next_f64();
        // Rounding can land exactly on `hi` for wide ranges; fold it back.
        if x >= hi { lo } else { x }
    }
}
