//! Double pendulum (spec: "First experiments / Double pendulum").
//!
//! The main run plus up to 8 "ghost" copies whose upper angle starts nudged
//! by a tiny offset, all stepped with the chosen integrator. Chaos shows as
//! the ghosts drifting away from the main run; the HUD reports energy, its
//! drift from the start and the largest angle gap. The lower bob of the main
//! run leaves a fading trail. Physics is in [`physics`]; the start depends
//! only on the parameters (the seed is not used).
//!
//! Comparison mode (`versus`) splits the screen: the same start under two
//! integrators, `method` on the left and `versus` on the right, without
//! ghosts. The HUD then shows each side's energy drift, and `gap` is the angle
//! gap between the two sides.
//!
//! Where to read what:
//! * `mod.rs` (here): the runs, the ghosts, and one step of time;
//! * `physics.rs`: the equations of motion and the integrators;
//! * `params.rs`: the sliders and choices;
//! * `draw.rs`: the picture;
//! * `checks.rs`: what must be true of it all.

pub mod checks;
mod draw;
mod params;
pub mod physics;

use ascii_contracts::{ensures, requires};
use ascii_core::math::cos;
use ascii_core::{Experiment, ExperimentMeta, Metric, ParamError, ParamValue, ParamValues};
use ascii_render::{Raster, View};
pub use draw::{BOB1, BOB2, GHOSTS, ROD, trail_color};
pub use params::{META, PARAMS};
use physics::{Integrator, State, System};
use std::collections::VecDeque;

/// Integrator choices, in the order of the `method` parameter's options.
pub const METHODS: [(&str, Integrator); 4] = [
    ("rk4", Integrator::Rk4),
    ("verlet", Integrator::Verlet),
    ("symplectic-euler", Integrator::SymplecticEuler),
    ("euler", Integrator::Euler),
];

/// HUD names of each side's energy drift in comparison mode, in the order of
/// [`METHODS`].
const LEFT_DRIFT: [&str; 4] =
    ["left (rk4) drift", "left (verlet) drift", "left (symplectic-euler) drift", "left (euler) drift"];
const RIGHT_DRIFT: [&str; 4] =
    ["right (rk4) drift", "right (verlet) drift", "right (symplectic-euler) drift", "right (euler) drift"];

/// Ghost offsets (rad) for the `nudge` parameter.
const NUDGES: [f64; 4] = [1e-12, 1e-9, 1e-6, 1e-3];

/// Most ghost copies.
pub const MAX_GHOSTS: usize = 8;

/// Trail length in steps (3 s at 240 Hz).
pub const TRAIL: usize = 720;

/// Most substeps per tick (see [`Pendulum::substeps`]).
pub const MAX_SUBSTEPS: usize = 8;

/// Reference for the stiffness proxy in [`Pendulum::substeps`]: just above
/// its value at the defaults (0.018456), so the defaults take exactly one
/// substep.
pub const PROXY_REF: f64 = 0.0185;

/// One pendulum: its state, and whether it blew up (then it stays frozen).
#[derive(Clone, Copy, Debug)]
struct Run {
    s: State,
    diverged: bool,
}

/// The experiment: constants, integrator, the main run and its ghosts.
pub struct Pendulum {
    params: ParamValues,
    sys: System,
    how: Integrator,
    /// In comparison mode, the right side's index in [`METHODS`].
    versus: Option<usize>,
    /// Main run first, then the ghosts; in comparison mode, left then right.
    runs: Vec<Run>,
    /// Main run's energy when the run (or the constants) last changed.
    e0: f64,
    /// The same for the right side in comparison mode, otherwise 0. After a
    /// live change the two sides no longer have equal energies.
    right_e0: f64,
    /// Lower bob of the main run, oldest first, in metres.
    trail: VecDeque<(f64, f64)>,
    /// The right side's trail in comparison mode, otherwise empty.
    right_trail: VecDeque<(f64, f64)>,
}

fn system_from(p: &ParamValues) -> System {
    System {
        m1: p.float("m1"),
        m2: p.float("m2"),
        l1: p.float("l1"),
        l2: p.float("l2"),
        g: p.float("g"),
        damping: p.float("d"),
    }
}

impl Pendulum {
    /// A pendulum at the default parameters, for the registry.
    pub fn boxed() -> Box<dyn Experiment> {
        Box::new(Pendulum::new(&ParamValues::defaults(PARAMS)))
    }

    /// A pendulum reset to `params`.
    pub fn new(params: &ParamValues) -> Pendulum {
        let mut e = Pendulum::empty();
        e.reset(params, 0);
        e
    }

    /// Points in the main run's trail (one per tick, at most [`TRAIL`]).
    pub fn trail_len(&self) -> usize {
        self.trail.len()
    }

    pub(crate) fn empty() -> Pendulum {
        let params = ParamValues::defaults(PARAMS);
        Pendulum {
            sys: system_from(&params),
            how: Integrator::Rk4,
            versus: None,
            runs: vec![Run { s: State::at_rest(0.0, 0.0), diverged: false }],
            e0: 0.0,
            right_e0: 0.0,
            trail: VecDeque::new(),
            right_trail: VecDeque::new(),
            params,
        }
    }

    /// The current physical constants.
    pub fn system(&self) -> System {
        self.sys
    }

    /// The main run's state.
    pub fn main(&self) -> State {
        self.runs[0].s
    }

    /// Every run's state, main first.
    pub fn runs(&self) -> impl Iterator<Item = State> + '_ {
        self.runs.iter().map(|r| r.s)
    }

    /// How many ghost runs there are (0 to [`MAX_GHOSTS`]; none in comparison
    /// mode).
    pub fn ghost_count(&self) -> usize {
        if self.versus.is_some() { 0 } else { self.runs.len() - 1 }
    }

    /// How many runs blew up and froze.
    pub fn diverged(&self) -> usize {
        self.runs.iter().filter(|r| r.diverged).count()
    }

    /// The main run's energy (J).
    pub fn energy(&self) -> f64 {
        self.sys.energy(&self.main())
    }

    /// Energy now against the start, as a percentage of the start energy (or
    /// of a millionth of the system's energy scale, near zero energy).
    pub fn drift_percent(&self) -> f64 {
        self.drift_of(&self.main(), self.e0)
    }

    /// The right side's energy drift in comparison mode, as in
    /// [`Pendulum::drift_percent`] but against its own start.
    pub fn right_drift_percent(&self) -> Option<f64> {
        self.versus.map(|_| self.drift_of(&self.runs[1].s, self.right_e0))
    }

    /// Measure energy drift from the current states on.
    fn rebase(&mut self) {
        self.e0 = self.energy();
        self.right_e0 = if self.versus.is_some() { self.sys.energy(&self.runs[1].s) } else { 0.0 };
    }

    fn drift_of(&self, s: &State, e0: f64) -> f64 {
        (self.sys.energy(s) - e0) / e0.abs().max(1e-6 * self.energy_scale()) * 100.0
    }

    /// Largest angle difference (rad, wrapped to [0, π]) between the main run
    /// and any ghost (or between the two sides in comparison mode), over both
    /// angles; 0 without ghosts.
    #[ensures(|g: &f64| (0.0..=std::f64::consts::PI + 1e-12).contains(g))]
    pub fn gap(&self) -> f64 {
        let m = self.main();
        let wrap = |a: f64, b: f64| {
            let d = (a - b).rem_euclid(std::f64::consts::TAU);
            d.min(std::f64::consts::TAU - d)
        };
        self.runs[1..].iter().map(|r| wrap(r.s.theta1, m.theta1).max(wrap(r.s.theta2, m.theta2))).fold(0.0, f64::max)
    }

    /// Integration substeps per 1/240 s tick: 1 at the default constants (so
    /// the spec's acceptance numbers are measured at exactly dt = 1/240 s),
    /// more where the system is stiffer. The stiffness proxy is
    /// dt·√(g / min(l1, l2))·√((m1 + m2) / m1), divided by [`PROXY_REF`] and
    /// raised to the power 1.5 (as r·√r: only correctly rounded operations,
    /// so the CLI and the browser agree). Over the slider corners this keeps
    /// RK4's 60 s energy drift under 0.011% with at most [`MAX_SUBSTEPS`].
    /// Small moves off the defaults (g ≥ 9.86, or m1 = 0.9) already take 2.
    #[ensures(|n: &usize| (1..=MAX_SUBSTEPS).contains(n))]
    pub fn substeps(&self) -> usize {
        let s = &self.sys;
        let proxy = META.dt * (s.g / s.l1.min(s.l2)).sqrt() * ((s.m1 + s.m2) / s.m1).sqrt();
        let r = proxy / PROXY_REF;
        ((r * r.sqrt()).ceil() as usize).clamp(1, MAX_SUBSTEPS)
    }

    /// 2·g·((m1+m2)·l1 + m2·l2): the energy of both rods pointing straight up.
    fn energy_scale(&self) -> f64 {
        (2.0 * self.sys.g * ((self.sys.m1 + self.sys.m2) * self.sys.l1 + self.sys.m2 * self.sys.l2)).max(1e-9)
    }

    /// Momenta that give angular velocities `w` at these angles.
    #[requires(sys.is_valid() && w.iter().all(|v| v.is_finite()))]
    #[ensures(|p: &[f64; 2]| {
        let back = sys.dh_dp(&State { theta1, theta2, p1: p[0], p2: p[1] });
        (0..2).all(|i| (back[i] - w[i]).abs() <= 1e-9 * (1.0 + w[i].abs()))
    })]
    fn momenta(sys: &System, theta1: f64, theta2: f64, w: [f64; 2]) -> [f64; 2] {
        let a = (sys.m1 + sys.m2) * sys.l1 * sys.l1;
        let b = sys.m2 * sys.l2 * sys.l2;
        let c = sys.m2 * sys.l1 * sys.l2 * cos(theta1 - theta2);
        [a * w[0] + c * w[1], c * w[0] + b * w[1]]
    }
}

impl Experiment for Pendulum {
    fn meta(&self) -> &'static ExperimentMeta {
        &META
    }

    fn reset(&mut self, params: &ParamValues, _seed: u64) {
        self.params = params.clone();
        self.sys = system_from(params);
        self.how = METHODS[params.choice("method").min(METHODS.len() - 1)].1;
        let (a1, a2) = (params.float("a1").to_radians(), params.float("a2").to_radians());
        let nudge = NUDGES[params.choice("nudge").min(NUDGES.len() - 1)];
        let ghosts = (params.int("ghosts").clamp(0, MAX_GHOSTS as i64)) as usize;
        self.versus = params.choice("versus").checked_sub(1).map(|i| i.min(METHODS.len() - 1));
        // Comparison mode: the same start twice, no ghosts.
        let (ghosts, nudge) = if self.versus.is_some() { (1, 0.0) } else { (ghosts, nudge) };
        self.runs =
            (0..=ghosts).map(|k| Run { s: State::at_rest(a1 + k as f64 * nudge, a2), diverged: false }).collect();
        self.rebase();
        self.trail.clear();
        self.right_trail.clear();
    }

    fn set_param(&mut self, key: &str, value: ParamValue) -> Result<(), ParamError> {
        let mut next = self.params.clone();
        next.set(PARAMS, key, value)?;
        match key {
            // A comparison is of the same start, so changing either
            // integrator begins it again.
            "method" if self.versus.is_some() => self.reset(&next, 0),
            // No ghosts to change while comparing: kept for afterwards.
            "ghosts" | "nudge" if self.versus.is_some() => self.params = next,
            // Constants and the integrator change live: angles and angular
            // velocities carry over, energy drift restarts from here.
            "m1" | "m2" | "l1" | "l2" | "g" | "d" | "method" => {
                let new_sys = system_from(&next);
                // Only masses and lengths enter the mass matrix; for g, damping
                // and the integrator the momenta carry over exactly.
                let (o, n) = (self.sys, new_sys);
                if (o.m1, o.m2, o.l1, o.l2) != (n.m1, n.m2, n.l1, n.l2) {
                    for r in &mut self.runs {
                        let w = self.sys.dh_dp(&r.s);
                        let p = Pendulum::momenta(&new_sys, r.s.theta1, r.s.theta2, w);
                        r.s = State { p1: p[0], p2: p[1], ..r.s };
                    }
                }
                if new_sys.l1 != self.sys.l1 || new_sys.l2 != self.sys.l2 {
                    self.trail.clear();
                    self.right_trail.clear();
                }
                self.params = next;
                self.sys = new_sys;
                self.how = METHODS[self.params.choice("method").min(METHODS.len() - 1)].1;
                self.rebase();
            }
            // Start angles, ghosts and the comparison define a new start.
            _ => self.reset(&next, 0),
        }
        Ok(())
    }

    /// Advances every run by `dt` in [`Pendulum::substeps`] equal substeps.
    /// A run whose next state is not finite, or whose energy leaves 1000× the
    /// system's energy scale (explicit Euler can do this), freezes instead;
    /// it stays frozen through live changes until the run restarts.
    fn step(&mut self, dt: f64) {
        let limit = |e0: f64| 1e3 * self.energy_scale().max(e0.abs());
        let (main_limit, right_limit) = (limit(self.e0), limit(self.right_e0));
        let n = self.substeps();
        let h = dt / n as f64;
        let left = (self.how, main_limit);
        let right = self.versus.map_or(left, |i| (METHODS[i].1, right_limit));
        for (i, r) in self.runs.iter_mut().enumerate().filter(|(_, r)| !r.diverged) {
            let (how, limit) = if i == 1 { right } else { left };
            for _ in 0..n {
                let next = how.step(&self.sys, &r.s, h);
                if next.is_finite() && self.sys.energy(&next).abs() <= limit {
                    r.s = next;
                } else {
                    r.diverged = true;
                    break;
                }
            }
        }
        let follow = |trail: &mut VecDeque<(f64, f64)>, r: &Run| {
            trail.push_back(self.sys.positions(&r.s).1);
            while trail.len() > TRAIL {
                trail.pop_front();
            }
        };
        follow(&mut self.trail, &self.runs[0]);
        if self.versus.is_some() {
            follow(&mut self.right_trail, &self.runs[1]);
        }
    }

    fn draw(&self, raster: &mut Raster, view: &View) {
        draw::draw(self, raster, view);
    }

    fn metrics(&self) -> Vec<Metric> {
        let mut m = match (self.versus, self.right_drift_percent()) {
            (Some(right), Some(drift)) => {
                let left = self.params.choice("method").min(METHODS.len() - 1);
                vec![
                    Metric { name: LEFT_DRIFT[left], value: self.drift_percent(), unit: "%" },
                    Metric { name: RIGHT_DRIFT[right], value: drift, unit: "%" },
                ]
            }
            _ => vec![
                Metric { name: "energy", value: self.energy(), unit: "J" },
                Metric { name: "drift", value: self.drift_percent(), unit: "%" },
            ],
        };
        m.push(Metric { name: "gap", value: self.gap(), unit: "rad" });
        if self.substeps() > 1 {
            m.push(Metric { name: "substeps", value: self.substeps() as f64, unit: "" });
        }
        if self.diverged() > 0 {
            m.push(Metric { name: "diverged", value: self.diverged() as f64, unit: "" });
        }
        m
    }

    fn state(&self) -> Vec<f64> {
        let s = self.sys;
        let mut v = vec![s.m1, s.m2, s.l1, s.l2, s.g, s.damping, self.e0, self.trail.len() as f64];
        for r in &self.runs {
            v.extend([r.s.theta1, r.s.theta2, r.s.p1, r.s.p2, if r.diverged { 1.0 } else { 0.0 }]);
        }
        if self.versus.is_some() {
            v.push(self.right_e0);
        }
        v
    }

    fn invariant(&self) -> bool {
        self.sys.is_valid()
            && (1..=MAX_GHOSTS + 1).contains(&self.runs.len())
            && self.runs.iter().all(|r| r.s.is_finite())
            && self.e0.is_finite()
            && self.right_e0.is_finite()
            && self.trail.len() <= TRAIL
            && self.right_trail.len() == if self.versus.is_some() { self.trail.len() } else { 0 }
            && self.trail.iter().chain(&self.right_trail).all(|(x, y)| x.is_finite() && y.is_finite())
    }
}
