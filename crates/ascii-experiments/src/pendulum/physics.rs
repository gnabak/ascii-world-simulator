//! Double pendulum with point masses on massless rods, in canonical
//! coordinates: angles θ from straight down (counter-clockwise positive) and
//! their conjugate momenta p.
//!
//! The kinetic energy couples the angles (the mass matrix depends on θ1 − θ2),
//! so the Hamiltonian is not separable. Symplectic Euler and Störmer–Verlet
//! are therefore implicit here; they are solved with Newton's method from an
//! explicit predictor, and a step whose solve fails is halved (see
//! [`implicit_split`]). That is what keeps
//! their energy error bounded, as the spec requires.

use ascii_contracts::requires;

/// Physical constants of one pendulum. Damping is a torque −damping·ω on
/// each joint (N·m·s).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct System {
    pub m1: f64,
    pub m2: f64,
    pub l1: f64,
    pub l2: f64,
    pub g: f64,
    pub damping: f64,
}

/// Angles (rad) and conjugate momenta (kg·m²/s).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct State {
    pub theta1: f64,
    pub theta2: f64,
    pub p1: f64,
    pub p2: f64,
}

impl State {
    /// At rest at the given angles.
    pub fn at_rest(theta1: f64, theta2: f64) -> State {
        State { theta1, theta2, p1: 0.0, p2: 0.0 }
    }

    pub fn is_finite(&self) -> bool {
        [self.theta1, self.theta2, self.p1, self.p2].iter().all(|v| v.is_finite())
    }
}

/// Integration scheme, as offered to the user.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Integrator {
    /// Explicit Euler: first order, gains energy on oscillators.
    Euler,
    /// Symplectic Euler (implicit in p): first order, bounded energy error.
    SymplecticEuler,
    /// Störmer–Verlet / generalized leapfrog: second order, bounded energy error.
    Verlet,
    /// Classic fourth-order Runge–Kutta: very small, slowly drifting error.
    Rk4,
}

impl Integrator {
    pub const ALL: [Integrator; 4] =
        [Integrator::Euler, Integrator::SymplecticEuler, Integrator::Verlet, Integrator::Rk4];

    /// One step of `dt` seconds. With damping, the symplectic schemes apply
    /// the damping torque as a separate explicit kick after the step.
    #[requires(dt.is_finite() && dt > 0.0 && sys.is_valid() && s.is_finite())]
    pub fn step(self, sys: &System, s: &State, dt: f64) -> State {
        match self {
            Integrator::Euler => {
                let d = sys.derivative(s);
                State {
                    theta1: s.theta1 + dt * d[0],
                    theta2: s.theta2 + dt * d[1],
                    p1: s.p1 + dt * d[2],
                    p2: s.p2 + dt * d[3],
                }
            }
            Integrator::Rk4 => {
                let y = ascii_core::integrate::rk4(&[s.theta1, s.theta2, s.p1, s.p2], dt, |y| {
                    sys.derivative(&State { theta1: y[0], theta2: y[1], p1: y[2], p2: y[3] })
                });
                State { theta1: y[0], theta2: y[1], p1: y[2], p2: y[3] }
            }
            Integrator::SymplecticEuler | Integrator::Verlet => implicit_split(self, sys, s, dt, 0),
        }
    }

    /// One step without splitting. The explicit schemes always succeed; the
    /// implicit ones return `None` when a solve fails (see [`solve`]), and
    /// [`Integrator::step`] then halves the step.
    #[requires(dt.is_finite() && dt > 0.0 && sys.is_valid() && s.is_finite())]
    pub fn try_step(self, sys: &System, s: &State, dt: f64) -> Option<State> {
        match self {
            Integrator::Euler | Integrator::Rk4 => Some(self.step(sys, s, dt)),
            Integrator::SymplecticEuler => {
                // p' = p − dt·∂H/∂θ(θ, p'),  θ' = θ + dt·∂H/∂p(θ, p').
                let g0 = sys.dh_dtheta(s);
                let p = solve([s.p1, s.p2], [s.p1 - dt * g0[0], s.p2 - dt * g0[1]], |p| {
                    let g = sys.dh_dtheta(&State { p1: p[0], p2: p[1], ..*s });
                    [s.p1 - dt * g[0], s.p2 - dt * g[1]]
                })?;
                let w = sys.dh_dp(&State { p1: p[0], p2: p[1], ..*s });
                Some(
                    sys.damp(
                        State { theta1: s.theta1 + dt * w[0], theta2: s.theta2 + dt * w[1], p1: p[0], p2: p[1] },
                        dt,
                    ),
                )
            }
            Integrator::Verlet => {
                // Störmer–Verlet (generalized leapfrog), h = dt/2.
                let h = dt / 2.0;
                // p½ = p − h·∂H/∂θ(θ, p½)
                let g0 = sys.dh_dtheta(s);
                let ph = solve([s.p1, s.p2], [s.p1 - h * g0[0], s.p2 - h * g0[1]], |p| {
                    let g = sys.dh_dtheta(&State { p1: p[0], p2: p[1], ..*s });
                    [s.p1 - h * g[0], s.p2 - h * g[1]]
                })?;
                let half = State { p1: ph[0], p2: ph[1], ..*s };
                let w0 = sys.dh_dp(&half);
                // θ' = θ + h·(∂H/∂p(θ, p½) + ∂H/∂p(θ', p½))
                let th = solve([s.theta1, s.theta2], [s.theta1 + dt * w0[0], s.theta2 + dt * w0[1]], |t| {
                    let w1 = sys.dh_dp(&State { theta1: t[0], theta2: t[1], ..half });
                    [s.theta1 + h * (w0[0] + w1[0]), s.theta2 + h * (w0[1] + w1[1])]
                })?;
                // p' = p½ − h·∂H/∂θ(θ', p½)
                let g = sys.dh_dtheta(&State { theta1: th[0], theta2: th[1], ..half });
                let next = State { theta1: th[0], theta2: th[1], p1: ph[0] - h * g[0], p2: ph[1] - h * g[1] };
                next.is_finite().then(|| sys.damp(next, dt))
            }
        }
    }
}

/// Deepest halving before falling back to one RK4 step (2¹⁰ substeps).
const MAX_SPLIT: u32 = 10;

/// An implicit step, halved (recursively) wherever a solve fails. Two half
/// steps of a symplectic scheme are still symplectic, so the energy stays
/// bounded; only past [`MAX_SPLIT`] halvings does it fall back to RK4.
fn implicit_split(how: Integrator, sys: &System, s: &State, dt: f64, depth: u32) -> State {
    if let Some(next) = how.try_step(sys, s, dt) {
        return next;
    }
    if depth >= MAX_SPLIT {
        return Integrator::Rk4.step(sys, s, dt);
    }
    let mid = implicit_split(how, sys, s, dt / 2.0, depth + 1);
    implicit_split(how, sys, &mid, dt / 2.0, depth + 1)
}

/// Solves x = f(x) by Newton's method from `guess` (an explicit predictor),
/// with a central-difference Jacobian of f. The implicit equations here can
/// have more than one root when the mass matrix is nearly singular (a light
/// upper bob); the physical one stays close to the predictor, so a result
/// that does not converge, is not finite, or lands farther from the predictor
/// than the predictor is from `x0` is refused (`None`) and the caller splits
/// the step. Deterministic: at most 50 iterations.
fn solve(x0: [f64; 2], guess: [f64; 2], f: impl Fn(&[f64; 2]) -> [f64; 2]) -> Option<[f64; 2]> {
    let mut x = guess;
    for _ in 0..50 {
        let fx = f(&x);
        let r = [x[0] - fx[0], x[1] - fx[1]];
        // J = I − ∂f/∂x
        let mut j = [[1.0, 0.0], [0.0, 1.0]];
        for k in 0..2 {
            let h = 1e-7 * (1.0 + x[k].abs());
            let (mut up, mut down) = (x, x);
            up[k] += h;
            down[k] -= h;
            let (fu, fd) = (f(&up), f(&down));
            for i in 0..2 {
                j[i][k] -= (fu[i] - fd[i]) / (2.0 * h);
            }
        }
        let det = j[0][0] * j[1][1] - j[0][1] * j[1][0];
        let step = [(j[1][1] * r[0] - j[0][1] * r[1]) / det, (j[0][0] * r[1] - j[1][0] * r[0]) / det];
        x = [x[0] - step[0], x[1] - step[1]];
        if !(x[0].is_finite() && x[1].is_finite()) {
            return None;
        }
        if step[0].abs().max(step[1].abs()) <= 1e-13 * (1.0 + x[0].abs().max(x[1].abs())) {
            let dist = |a: [f64; 2], b: [f64; 2]| (a[0] - b[0]).abs().max((a[1] - b[1]).abs());
            let near = dist(x, guess) <= dist(guess, x0) + 1e-9 * (1.0 + x0[0].abs().max(x0[1].abs()));
            return near.then_some(x);
        }
    }
    None
}

impl System {
    pub fn is_valid(&self) -> bool {
        let pos = |v: f64| v.is_finite() && v > 0.0;
        let nonneg = |v: f64| v.is_finite() && v >= 0.0;
        pos(self.m1) && pos(self.m2) && pos(self.l1) && pos(self.l2) && nonneg(self.g) && nonneg(self.damping)
    }

    /// Mass-matrix terms: M = [[a, c·cosΔ], [c·cosΔ, b]], Δ = θ1 − θ2.
    fn abc(&self) -> (f64, f64, f64) {
        ((self.m1 + self.m2) * self.l1 * self.l1, self.m2 * self.l2 * self.l2, self.m2 * self.l1 * self.l2)
    }

    /// Angular velocities ω = ∂H/∂p = M(θ)⁻¹·p.
    pub fn dh_dp(&self, s: &State) -> [f64; 2] {
        let (a, b, c) = self.abc();
        let cd = (s.theta1 - s.theta2).cos();
        let det = a * b - c * c * cd * cd;
        [(b * s.p1 - c * cd * s.p2) / det, (a * s.p2 - c * cd * s.p1) / det]
    }

    /// ∂H/∂θ: the coupling term of the kinetic energy plus gravity.
    pub fn dh_dtheta(&self, s: &State) -> [f64; 2] {
        let (a, b, c) = self.abc();
        let d = s.theta1 - s.theta2;
        let (sd, cd) = d.sin_cos();
        let n = b * s.p1 * s.p1 + a * s.p2 * s.p2 - 2.0 * c * cd * s.p1 * s.p2;
        let det = a * b - c * c * cd * cd;
        // T = n / (2·det); dT/dΔ = (n'·det − n·det') / (2·det²)
        let dn = 2.0 * c * sd * s.p1 * s.p2;
        let ddet = 2.0 * c * c * cd * sd;
        let dt_dd = (dn * det - n * ddet) / (2.0 * det * det);
        [
            dt_dd + (self.m1 + self.m2) * self.g * self.l1 * s.theta1.sin(),
            -dt_dd + self.m2 * self.g * self.l2 * s.theta2.sin(),
        ]
    }

    /// d(θ1, θ2, p1, p2)/dt, including the damping torque.
    fn derivative(&self, s: &State) -> [f64; 4] {
        let w = self.dh_dp(s);
        let g = self.dh_dtheta(s);
        [w[0], w[1], -g[0] - self.damping * w[0], -g[1] - self.damping * w[1]]
    }

    /// Explicit damping kick p ← p − dt·damping·ω.
    fn damp(&self, s: State, dt: f64) -> State {
        if self.damping == 0.0 {
            return s;
        }
        let w = self.dh_dp(&s);
        State { p1: s.p1 - dt * self.damping * w[0], p2: s.p2 - dt * self.damping * w[1], ..s }
    }

    /// Total energy (J), zero when hanging straight down at rest.
    pub fn energy(&self, s: &State) -> f64 {
        let w = self.dh_dp(s);
        let kinetic = 0.5 * (s.p1 * w[0] + s.p2 * w[1]);
        let potential = (self.m1 + self.m2) * self.g * self.l1 * (1.0 - s.theta1.cos())
            + self.m2 * self.g * self.l2 * (1.0 - s.theta2.cos());
        kinetic + potential
    }

    /// The bobs' positions (m), pivot at the origin, y up.
    pub fn positions(&self, s: &State) -> ((f64, f64), (f64, f64)) {
        let (s1, c1) = s.theta1.sin_cos();
        let (s2, c2) = s.theta2.sin_cos();
        let p1 = (self.l1 * s1, -self.l1 * c1);
        (p1, (p1.0 + self.l2 * s2, p1.1 - self.l2 * c2))
    }

    /// The two small-angle normal modes as (ω in rad/s, θ2/θ1 shape), slow
    /// mode first: solutions of det(K − ω²·M(0)) = 0.
    #[requires(self.is_valid() && self.g > 0.0)]
    pub fn normal_modes(&self) -> [(f64, f64); 2] {
        let (a, b, c) = self.abc();
        let (k1, k2) = ((self.m1 + self.m2) * self.g * self.l1, self.m2 * self.g * self.l2);
        let (qa, qb, qc) = (a * b - c * c, a * k2 + b * k1, k1 * k2);
        let root = (qb * qb - 4.0 * qa * qc).sqrt();
        [(qb - root) / (2.0 * qa), (qb + root) / (2.0 * qa)].map(|l| (l.sqrt(), (k1 - l * a) / (l * c)))
    }
}
