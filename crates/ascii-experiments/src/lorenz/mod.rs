//! Lorenz attractor (spec: "First experiments / Lorenz attractor").
//!
//! dx/dt = σ(y − x), dy/dt = x(ρ − z) − y, dz/dt = xy − βz, integrated with
//! RK4. The main run plus up to 8 ghosts nudged along x show the butterfly
//! effect: the HUD's `sep` is log10 of the distance to the nearest ghost. The
//! curve turns slowly about the vertical (z) axis and leaves a fading trail
//! coloured by height or by speed. The start depends only on the parameters
//! (the seed is not used).
//!
//! Where to read what:
//! * `mod.rs` (here): the equations, the runs, one step of time, and where a
//!   point lands on the screen;
//! * `params.rs`: the sliders and choices;
//! * `draw.rs`: the picture;
//! * `checks.rs`: what must be true of it all.

pub mod checks;
mod draw;
mod params;

use ascii_contracts::ensures;
use ascii_core::integrate::rk4;
use ascii_core::math::{cos, log10, sin};
use ascii_core::{Experiment, ExperimentMeta, Metric, ParamError, ParamValue, ParamValues};
use ascii_render::{Raster, View};
pub(crate) use draw::GHOSTS;
pub use draw::HEAD;
pub use params::{META, PARAMS};
use std::collections::VecDeque;

/// Most ghost copies.
pub const MAX_GHOSTS: usize = 8;

/// Most trail points kept (one per tick); at slow time scales this, not the
/// `trail` parameter, bounds the trail.
pub const MAX_TRAIL: usize = 6000;

/// Where every run starts. From here the default system stays inside the
/// spec's box with margin (measured: |x| ≤ 19.4, |y| ≤ 26.8, 1.6 ≤ z ≤ 47.4
/// over 10,000 time units); (1, 1, 1) dips to z = 0.96.
pub const START: [f64; 3] = [1.0, 1.0, 20.0];

/// Height drawn at the middle of the screen (before scaling with ρ).
const Z_MID: f64 = 25.0;

/// ρ at which the default view was sized; above it the view zooms out.
const RHO_VIEW: f64 = 28.0;

/// Lorenz's equations.
fn lorenz_f(sigma: f64, rho: f64, beta: f64, p: &[f64; 3]) -> [f64; 3] {
    [sigma * (p[1] - p[0]), p[0] * (rho - p[2]) - p[1], p[0] * p[1] - beta * p[2]]
}

/// Camera distance for the perspective projection (world units).
const CAMERA: f64 = 100.0;

/// Ghost offsets (along x) for the `nudge` parameter.
const NUDGES: [f64; 5] = [1e-12, 1e-10, 1e-8, 1e-6, 1e-4];

#[derive(Clone, Copy, Debug)]
struct Run {
    p: [f64; 3],
    diverged: bool,
}

/// One trail point: simulated time, position and speed.
#[derive(Clone, Copy, Debug)]
struct Point {
    t: f64,
    p: [f64; 3],
    speed: f64,
}

/// The experiment: σ, ρ, β, the display settings, the runs and the trail.
pub struct Lorenz {
    params: ParamValues,
    sigma: f64,
    rho: f64,
    beta: f64,
    /// Simulated time.
    t: f64,
    /// Rotation about the vertical axis (rad), advanced in real time.
    angle: f64,
    /// Main run first, then the ghosts.
    runs: Vec<Run>,
    /// Main run's recent points, oldest first.
    trail: VecDeque<Point>,
}

impl Lorenz {
    /// A Lorenz system at the default parameters, for the registry.
    pub fn boxed() -> Box<dyn Experiment> {
        Box::new(Lorenz::new(&ParamValues::defaults(PARAMS)))
    }

    /// A Lorenz system with the given parameters, at the start.
    pub fn new(params: &ParamValues) -> Lorenz {
        let mut e = Lorenz::empty();
        e.reset(params, 0);
        e
    }

    pub(crate) fn empty() -> Lorenz {
        Lorenz {
            params: ParamValues::defaults(PARAMS),
            sigma: 10.0,
            rho: 28.0,
            beta: 8.0 / 3.0,
            t: 0.0,
            angle: 0.0,
            runs: vec![Run { p: START, diverged: false }],
            trail: VecDeque::new(),
        }
    }

    pub fn sigma(&self) -> f64 {
        self.sigma
    }

    pub fn rho(&self) -> f64 {
        self.rho
    }

    pub fn beta(&self) -> f64 {
        self.beta
    }

    /// Simulated time since the start.
    pub fn time(&self) -> f64 {
        self.t
    }

    /// The main run's position.
    pub fn main(&self) -> [f64; 3] {
        self.runs[0].p
    }

    /// Every run's position, main first.
    pub fn runs(&self) -> impl Iterator<Item = [f64; 3]> + '_ {
        self.runs.iter().map(|r| r.p)
    }

    /// log10 of the distance from the main run to the nearest ghost (−300 if
    /// they coincide); NaN without ghosts.
    pub fn separation_log10(&self) -> f64 {
        let m = self.main();
        let d = self.runs[1..]
            .iter()
            .map(|r| {
                let d = [r.p[0] - m[0], r.p[1] - m[1], r.p[2] - m[2]];
                (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
            })
            .fold(f64::INFINITY, f64::min);
        if d.is_infinite() { f64::NAN } else { log10(d.max(1e-300)) }
    }

    fn derivative(&self, p: &[f64; 3]) -> [f64; 3] {
        lorenz_f(self.sigma, self.rho, self.beta, p)
    }

    /// Points kept in the trail (one per tick, at most `trail` time units
    /// and [`MAX_TRAIL`]).
    pub fn trail_len(&self) -> usize {
        self.trail.len()
    }

    fn speed(&self, p: &[f64; 3]) -> f64 {
        let d = self.derivative(p);
        (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt()
    }

    /// Screen-plane world coordinates of a point. The attractor grows with ρ,
    /// so the point is first scaled by 1 / max(1, (ρ − 1) / 27): the view is
    /// the one sized for ρ = 28 and zooms out above it (the HUD keeps the
    /// true x, y, z). Then it is rotated about the vertical axis by the
    /// current angle, z is centred, and the perspective projection scales by
    /// depth. Turning about z means the two wings line up edge-on twice per
    /// turn, as on any turntable.
    #[ensures(|r: &(f64, f64)| r.0.is_finite() && r.1.is_finite())]
    pub fn project(&self, p: [f64; 3]) -> (f64, f64) {
        let k = 1.0 / ((self.rho - 1.0) / (RHO_VIEW - 1.0)).max(1.0);
        let p = [p[0] * k, p[1] * k, p[2] * k];
        let (s, c) = (sin(self.angle), cos(self.angle));
        let u = p[0] * c - p[1] * s;
        let depth = p[0] * s + p[1] * c;
        let v = p[2] - Z_MID;
        if self.params.choice("proj") == 1 {
            let k = CAMERA / (CAMERA - depth).max(10.0);
            (u * k, v * k)
        } else {
            (u, v)
        }
    }

    fn read(&mut self, params: &ParamValues) {
        self.params = params.clone();
        self.sigma = params.float("sigma");
        self.rho = params.float("rho");
        self.beta = params.float("beta");
    }
}

impl Experiment for Lorenz {
    fn meta(&self) -> &'static ExperimentMeta {
        &META
    }

    fn reset(&mut self, params: &ParamValues, _seed: u64) {
        self.read(params);
        let ghosts = params.int("ghosts").clamp(0, MAX_GHOSTS as i64) as usize;
        let nudge = NUDGES[params.choice("nudge").min(NUDGES.len() - 1)];
        self.runs = (0..=ghosts)
            .map(|k| Run { p: [START[0] + k as f64 * nudge, START[1], START[2]], diverged: false })
            .collect();
        self.t = 0.0;
        self.angle = 0.0;
        self.trail.clear();
    }

    fn set_param(&mut self, key: &str, value: ParamValue) -> Result<(), ParamError> {
        let mut next = self.params.clone();
        next.set(PARAMS, key, value)?;
        match key {
            // A new ghost count or offset is a new start.
            "ghosts" | "nudge" => self.reset(&next, 0),
            // Everything else applies from the current point.
            _ => self.read(&next),
        }
        Ok(())
    }

    /// Advances every run by `dt` × time scale of simulated time with RK4. A
    /// run that leaves |coordinate| ≤ 10⁶ or goes non-finite freezes. This is
    /// a safety net only: within the parameter ranges no run gets there, so no
    /// check exercises it.
    fn step(&mut self, dt: f64) {
        let h = dt * self.params.float("timescale");
        let (sigma, rho, beta) = (self.sigma, self.rho, self.beta);
        let f = |p: &[f64; 3]| lorenz_f(sigma, rho, beta, p);
        for r in self.runs.iter_mut().filter(|r| !r.diverged) {
            let next = rk4(&r.p, h, f);
            if next.iter().all(|v| v.is_finite() && v.abs() <= 1e6) {
                r.p = next;
            } else {
                r.diverged = true;
            }
        }
        self.t += h;
        self.angle = (self.angle + self.params.float("rot") * dt).rem_euclid(std::f64::consts::TAU);
        let p = self.main();
        self.trail.push_back(Point { t: self.t, p, speed: self.speed(&p) });
        let keep = self.params.float("trail");
        while self.trail.len() > MAX_TRAIL || self.trail.front().is_some_and(|q| q.t < self.t - keep) {
            self.trail.pop_front();
        }
    }

    fn draw(&self, raster: &mut Raster, view: &View) {
        draw::draw(self, raster, view);
    }

    fn metrics(&self) -> Vec<Metric> {
        let [x, y, z] = self.main();
        let mut m = vec![
            Metric { name: "x", value: x, unit: "" },
            Metric { name: "y", value: y, unit: "" },
            Metric { name: "z", value: z, unit: "" },
            Metric { name: "t", value: self.t, unit: "" },
        ];
        if self.runs.len() > 1 {
            m.push(Metric { name: "sep", value: self.separation_log10(), unit: "log10" });
        }
        let diverged = self.runs.iter().filter(|r| r.diverged).count();
        if diverged > 0 {
            m.push(Metric { name: "diverged", value: diverged as f64, unit: "" });
        }
        m
    }

    fn state(&self) -> Vec<f64> {
        let mut v = vec![self.sigma, self.rho, self.beta, self.t, self.angle, self.trail.len() as f64];
        for r in &self.runs {
            v.extend([r.p[0], r.p[1], r.p[2], if r.diverged { 1.0 } else { 0.0 }]);
        }
        v
    }

    fn invariant(&self) -> bool {
        (1..=MAX_GHOSTS + 1).contains(&self.runs.len())
            && self.runs.iter().all(|r| r.p.iter().all(|v| v.is_finite()))
            && [self.sigma, self.rho, self.beta, self.t, self.angle].iter().all(|v| v.is_finite())
            && self.trail.len() <= MAX_TRAIL
    }
}
