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
        todo!()
    }

    pub fn next_u32(&mut self) -> u32 {
        todo!()
    }

    /// Uniform in [0, 1), with 53 bits of precision.
    #[ensures(|x: &f64| (0.0..1.0).contains(x))]
    pub fn next_f64(&mut self) -> f64 {
        todo!()
    }

    /// Uniform in [lo, hi).
    #[requires(lo.is_finite() && hi.is_finite() && lo < hi)]
    #[ensures(|x: &f64| *x >= lo && *x < hi)]
    pub fn range(&mut self, lo: f64, hi: f64) -> f64 {
        todo!()
    }
}
