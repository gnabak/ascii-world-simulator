//! Fixed-step ODE integrators over `[f64; N]` state.
//!
//! * [`euler`] — explicit Euler, first order. Gains energy on oscillators.
//! * [`rk4`] — classic Runge-Kutta, fourth order.
//! * [`semi_implicit_euler`] and [`velocity_verlet`] — symplectic: energy
//!   error stays bounded instead of drifting.

use ascii_contracts::requires;

// Only used by contracts, which release builds leave out.
#[cfg_attr(not(debug_assertions), allow(dead_code))]
fn finite<const N: usize>(v: &[f64; N]) -> bool {
    v.iter().all(|x| x.is_finite())
}

/// One explicit Euler step of dy/dt = f(y).
#[requires(dt.is_finite() && dt > 0.0 && finite(y))]
pub fn euler<const N: usize>(y: &[f64; N], dt: f64, f: impl Fn(&[f64; N]) -> [f64; N]) -> [f64; N] {
    let k = f(y);
    std::array::from_fn(|i| y[i] + dt * k[i])
}

/// One classic fourth-order Runge-Kutta step of dy/dt = f(y).
#[requires(dt.is_finite() && dt > 0.0 && finite(y))]
pub fn rk4<const N: usize>(y: &[f64; N], dt: f64, f: impl Fn(&[f64; N]) -> [f64; N]) -> [f64; N] {
    let add = |a: &[f64; N], b: &[f64; N], s: f64| -> [f64; N] { std::array::from_fn(|i| a[i] + s * b[i]) };
    let k1 = f(y);
    let k2 = f(&add(y, &k1, dt / 2.0));
    let k3 = f(&add(y, &k2, dt / 2.0));
    let k4 = f(&add(y, &k3, dt));
    std::array::from_fn(|i| y[i] + dt / 6.0 * (k1[i] + 2.0 * k2[i] + 2.0 * k3[i] + k4[i]))
}

/// Semi-implicit (symplectic) Euler for q'' = a(q): update velocity first,
/// then position with the new velocity. Returns (q, v).
#[requires(dt.is_finite() && dt > 0.0 && finite(q) && finite(v))]
pub fn semi_implicit_euler<const N: usize>(
    q: &[f64; N],
    v: &[f64; N],
    dt: f64,
    accel: impl Fn(&[f64; N]) -> [f64; N],
) -> ([f64; N], [f64; N]) {
    let a = accel(q);
    let v1: [f64; N] = std::array::from_fn(|i| v[i] + dt * a[i]);
    let q1: [f64; N] = std::array::from_fn(|i| q[i] + dt * v1[i]);
    (q1, v1)
}

/// Velocity Verlet for q'' = a(q). Returns (q, v).
#[requires(dt.is_finite() && dt > 0.0 && finite(q) && finite(v))]
pub fn velocity_verlet<const N: usize>(
    q: &[f64; N],
    v: &[f64; N],
    dt: f64,
    accel: impl Fn(&[f64; N]) -> [f64; N],
) -> ([f64; N], [f64; N]) {
    let a0 = accel(q);
    let q1: [f64; N] = std::array::from_fn(|i| q[i] + dt * v[i] + 0.5 * dt * dt * a0[i]);
    let a1 = accel(&q1);
    let v1: [f64; N] = std::array::from_fn(|i| v[i] + 0.5 * dt * (a0[i] + a1[i]));
    (q1, v1)
}
