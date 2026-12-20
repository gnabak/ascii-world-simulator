//! Fixed-step ODE integrators over `[f64; N]` state.
//!
//! * [`euler`] — explicit Euler, first order. Gains energy on oscillators.
//! * [`rk4`] — classic Runge-Kutta, fourth order.
//! * [`semi_implicit_euler`] and [`velocity_verlet`] — symplectic: energy
//!   error stays bounded instead of drifting.

use ascii_contracts::{ensures, requires};

fn finite<const N: usize>(v: &[f64; N]) -> bool {
    v.iter().all(|x| x.is_finite())
}

/// One explicit Euler step of dy/dt = f(y).
#[requires(dt.is_finite() && dt > 0.0 && finite(y))]
pub fn euler<const N: usize>(y: &[f64; N], dt: f64, f: impl Fn(&[f64; N]) -> [f64; N]) -> [f64; N] {
    todo!()
}

/// One classic fourth-order Runge-Kutta step of dy/dt = f(y).
#[requires(dt.is_finite() && dt > 0.0 && finite(y))]
pub fn rk4<const N: usize>(y: &[f64; N], dt: f64, f: impl Fn(&[f64; N]) -> [f64; N]) -> [f64; N] {
    todo!()
}

/// Semi-implicit (symplectic) Euler for q'' = a(q): update velocity first,
/// then position with the new velocity. Returns (q, v).
#[requires(dt.is_finite() && dt > 0.0 && finite(q) && finite(v))]
#[ensures(|r: &([f64; N], [f64; N])| r.0.len() == N && r.1.len() == N)]
pub fn semi_implicit_euler<const N: usize>(
    q: &[f64; N],
    v: &[f64; N],
    dt: f64,
    accel: impl Fn(&[f64; N]) -> [f64; N],
) -> ([f64; N], [f64; N]) {
    todo!()
}

/// Velocity Verlet for q'' = a(q). Returns (q, v).
#[requires(dt.is_finite() && dt > 0.0 && finite(q) && finite(v))]
pub fn velocity_verlet<const N: usize>(
    q: &[f64; N],
    v: &[f64; N],
    dt: f64,
    accel: impl Fn(&[f64; N]) -> [f64; N],
) -> ([f64; N], [f64; N]) {
    todo!()
}
