//! Deterministic maths. Platform `libm`s differ in the last bit; the `libm`
//! crate gives the same results on every target, so simulations call these
//! instead of `f64::sin` and friends.

pub fn sin(x: f64) -> f64 {
    libm::sin(x)
}

pub fn cos(x: f64) -> f64 {
    libm::cos(x)
}

pub fn exp(x: f64) -> f64 {
    libm::exp(x)
}

pub fn sqrt(x: f64) -> f64 {
    // IEEE 754 requires sqrt to be correctly rounded, so it is deterministic.
    x.sqrt()
}

pub fn atan2(y: f64, x: f64) -> f64 {
    libm::atan2(y, x)
}

pub fn log10(x: f64) -> f64 {
    libm::log10(x)
}
