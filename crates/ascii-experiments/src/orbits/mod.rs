//! Planets: bodies pulling on each other by Newtonian gravity, in a plane.
//!
//! Units are astronomical units, years and solar masses, so G = 4π². Every
//! body is pulled by every body that has mass (the belt's asteroids have
//! none), stepped with the leapfrog scheme, which keeps orbits from slowly
//! winding in or out. Bodies that touch merge.
//!
//! Where to read what:
//! * `mod.rs` (here): the bodies, gravity, mergers, and one step of time;
//! * `scenes.rs`: the bodies each scene starts with;
//! * `params.rs`: the sliders and choices;
//! * `draw.rs`: the picture;
//! * `checks.rs`: what must be true of it all.

pub mod checks;
mod draw;
mod params;
mod scenes;

use ascii_contracts::{ensures, requires};
use ascii_core::math::{cos, sin, sqrt};
use ascii_core::{Experiment, ExperimentMeta, Metric, ParamError, ParamValue, ParamValues};
use ascii_render::{Raster, Rgb, View};
pub use draw::{ASTEROID, COLOURS, STAR};
pub use params::{META, PARAMS};
pub use scenes::{ASTEROIDS, BELT, BINARY, FIGURE_EIGHT, ORBITS, PLANETS};
use std::collections::VecDeque;
use std::f64::consts::TAU;

/// Gravity in AU³ / (solar mass · year²).
pub const G: f64 = TAU * TAU;

/// Longest leapfrog step (years): 1/1920, over 1000 steps in the shortest
/// starting orbit.
const MAX_H: f64 = 1.0 / 1920.0;

/// Most points kept in one body's trail.
const TRAIL: usize = 500;

/// What a body is, which sets its size and colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Star,
    Planet,
    Asteroid,
}

#[derive(Clone, Debug)]
pub struct Body {
    pub kind: Kind,
    /// Mass at planet mass × 1 (suns).
    base: f64,
    /// Mass now (suns).
    pub m: f64,
    /// Position (AU) and velocity (AU/year).
    pub p: [f64; 2],
    pub v: [f64; 2],
    pub color: Rgb,
    /// Recent times and positions as seen from the suns, oldest first.
    trail: VecDeque<(f64, [f64; 2])>,
}

impl Body {
    fn new(kind: Kind, m: f64, p: [f64; 2], v: [f64; 2], color: Rgb) -> Body {
        Body { kind, base: m, m, p, v, color, trail: VecDeque::new() }
    }

    /// A body at the closest point of its orbit around mass `around` at the
    /// origin.
    fn orbiting(kind: Kind, m: f64, around: f64, (a, e, dir): (f64, f64, f64), color: Rgb) -> Body {
        let (s, c) = (sin(dir), cos(dir));
        let r = a * (1.0 - e);
        let v = sqrt(G * around * (1.0 + e) / r);
        Body::new(kind, m, [r * c, r * s], [-v * s, v * c], color)
    }

    /// Radius within which another body counts as touching (AU).
    fn radius(&self) -> f64 {
        match self.kind {
            Kind::Star => 0.08,
            Kind::Planet => 0.02,
            Kind::Asteroid => 0.0,
        }
    }
}

/// The experiment: the bodies, heaviest kinds first, and the clock.
pub struct Orbits {
    params: ParamValues,
    bodies: Vec<Body>,
    /// Years since the start.
    t: f64,
    /// Energy the drift is measured from.
    e0: f64,
    merged: usize,
    seed: u64,
}

impl Orbits {
    /// The planets at the default parameters, for the registry.
    pub fn boxed() -> Box<dyn Experiment> {
        Box::new(Orbits::new(&ParamValues::defaults(PARAMS), 0))
    }

    pub fn new(params: &ParamValues, seed: u64) -> Orbits {
        let mut e = Orbits { params: params.clone(), bodies: Vec::new(), t: 0.0, e0: 0.0, merged: 0, seed };
        e.reset(params, seed);
        e
    }

    pub fn bodies(&self) -> &[Body] {
        &self.bodies
    }

    /// Years since the start.
    pub fn time(&self) -> f64 {
        self.t
    }

    /// How many bodies have merged into another.
    pub fn merged(&self) -> usize {
        self.merged
    }

    /// The view follows the suns' centre of mass, not that of all bodies: that
    /// one moves off with any planet thrown out for good.
    #[ensures(|c: &[f64; 2]| c.iter().all(|v| v.is_finite()))]
    fn camera(&self) -> [f64; 2] {
        let suns = || self.bodies.iter().filter(|b| b.kind == Kind::Star);
        let m: f64 = suns().map(|b| b.m).sum();
        [0, 1].map(|k| suns().map(|b| b.m * b.p[k]).sum::<f64>() / m)
    }

    /// Kinetic and potential energy of the bodies that have mass.
    #[ensures(|e: &f64| e.is_finite())]
    pub fn energy(&self) -> f64 {
        let mut e = 0.0;
        for (i, a) in self.bodies.iter().enumerate().filter(|(_, b)| b.m > 0.0) {
            e += 0.5 * a.m * (a.v[0] * a.v[0] + a.v[1] * a.v[1]);
            for b in self.bodies[i + 1..].iter().filter(|b| b.m > 0.0) {
                e -= G * a.m * b.m / distance(a, b).max(1e-9);
            }
        }
        e
    }

    /// Energy now against the start (or the last merger or change of mass),
    /// as a percentage.
    pub fn drift_percent(&self) -> f64 {
        (self.energy() - self.e0) / self.e0.abs().max(1e-12) * 100.0
    }

    /// Total mass, and momentum along x and y.
    pub fn momentum(&self) -> (f64, [f64; 2]) {
        self.bodies.iter().fold((0.0, [0.0; 2]), |(m, p), b| (m + b.m, [p[0] + b.m * b.v[0], p[1] + b.m * b.v[1]]))
    }

    /// Applies the planet mass (the figure eight has no planets), and moves the
    /// frame so that the centre of mass is at rest at the origin.
    fn set_masses(&mut self) {
        let k = self.params.float("mass");
        for b in &mut self.bodies {
            b.m = if b.kind == Kind::Planet { b.base * k } else { b.base };
        }
        let (m, p) = self.momentum();
        let mut centre = [0.0; 2];
        for b in &self.bodies {
            centre = [centre[0] + b.m * b.p[0] / m, centre[1] + b.m * b.p[1] / m];
        }
        for b in &mut self.bodies {
            b.p = [b.p[0] - centre[0], b.p[1] - centre[1]];
            b.v = [b.v[0] - p[0] / m, b.v[1] - p[1] / m];
        }
        self.e0 = self.energy();
    }

    /// One leapfrog step: half a drift, the pull there, half a drift.
    #[requires(h > 0.0 && h <= MAX_H * 1.000001)]
    fn advance(&mut self, h: f64) {
        for b in &mut self.bodies {
            b.p = [b.p[0] + 0.5 * h * b.v[0], b.p[1] + 0.5 * h * b.v[1]];
        }
        let heavy: Vec<(usize, f64, [f64; 2])> =
            self.bodies.iter().enumerate().filter(|(_, b)| b.m > 0.0).map(|(i, b)| (i, b.m, b.p)).collect();
        for (i, b) in self.bodies.iter_mut().enumerate() {
            for (_, m, q) in heavy.iter().filter(|(j, ..)| *j != i) {
                let d = [q[0] - b.p[0], q[1] - b.p[1]];
                let r2 = (d[0] * d[0] + d[1] * d[1]).max(1e-12);
                let k = h * G * m / (r2 * sqrt(r2));
                b.v = [b.v[0] + k * d[0], b.v[1] + k * d[1]];
            }
        }
        for b in &mut self.bodies {
            b.p = [b.p[0] + 0.5 * h * b.v[0], b.p[1] + 0.5 * h * b.v[1]];
        }
    }

    /// Drops trail points older than the trail setting.
    fn trim_trails(&mut self) {
        let oldest = self.t - self.params.float("trail");
        for b in &mut self.bodies {
            while b.trail.len() > TRAIL || b.trail.front().is_some_and(|q| q.0 < oldest) {
                b.trail.pop_front();
            }
        }
    }

    /// Merges bodies that touch into one with the mass and momentum of both,
    /// at their centre of mass. It looks like the sun, or the heavier planet.
    fn merge(&mut self) {
        let before = self.bodies.len();
        let mut i = 0;
        // Only stars and planets have a size, and they come first.
        while i < self.bodies.len() && self.bodies[i].kind != Kind::Asteroid {
            let mut j = i + 1;
            while j < self.bodies.len() {
                if distance(&self.bodies[i], &self.bodies[j]) >= self.bodies[i].radius() + self.bodies[j].radius() {
                    j += 1;
                    continue;
                }
                let mut b = self.bodies.remove(j);
                let a = &mut self.bodies[i];
                if a.kind == b.kind && b.base > a.base {
                    std::mem::swap(&mut a.color, &mut b.color);
                    std::mem::swap(&mut a.trail, &mut b.trail);
                }
                let m = a.m + b.m;
                // At planet mass 0 the masses they would have decide.
                let (ka, kb) = if m > 0.0 { (a.m, b.m) } else { (a.base, b.base) };
                let mix = |x: [f64; 2], y: [f64; 2]| [0, 1].map(|k| (ka * x[k] + kb * y[k]) / (ka + kb));
                (a.p, a.v) = (mix(a.p, b.p), mix(a.v, b.v));
                // A star does not follow the planet mass setting.
                a.base = if a.kind == Kind::Star { m } else { a.base + b.base };
                a.m = m;
            }
            i += 1;
        }
        if self.bodies.len() < before {
            self.merged += before - self.bodies.len();
            self.e0 = self.energy();
        }
    }
}

fn distance(a: &Body, b: &Body) -> f64 {
    let d = [a.p[0] - b.p[0], a.p[1] - b.p[1]];
    sqrt(d[0] * d[0] + d[1] * d[1])
}

impl Experiment for Orbits {
    fn meta(&self) -> &'static ExperimentMeta {
        &META
    }

    fn reset(&mut self, params: &ParamValues, seed: u64) {
        self.params = params.clone();
        self.bodies = scenes::bodies(params, seed);
        self.seed = seed;
        self.t = 0.0;
        self.merged = 0;
        self.set_masses();
    }

    /// A new scene starts over; everything else applies to the moving bodies.
    fn set_param(&mut self, key: &str, value: ParamValue) -> Result<(), ParamError> {
        self.params.set(PARAMS, key, value)?;
        match key {
            "scene" => {
                let (params, seed) = (self.params.clone(), self.seed);
                self.reset(&params, seed);
            }
            "mass" => self.set_masses(),
            "trail" => self.trim_trails(),
            _ => {}
        }
        Ok(())
    }

    fn step(&mut self, dt: f64) {
        let years = dt * self.params.float("timescale");
        let n = (years / MAX_H).ceil().max(1.0);
        for _ in 0..n as usize {
            self.advance(years / n);
            self.merge();
        }
        self.t += years;
        let (t, gap, c) = (self.t, self.params.float("trail") / TRAIL as f64, self.camera());
        for b in self.bodies.iter_mut().filter(|b| b.kind != Kind::Asteroid) {
            if b.trail.back().is_none_or(|q| t - q.0 >= gap) {
                b.trail.push_back((t, [b.p[0] - c[0], b.p[1] - c[1]]));
            }
        }
        self.trim_trails();
    }

    fn draw(&self, raster: &mut Raster, view: &View) {
        draw::draw(self, raster, view);
    }

    fn metrics(&self) -> Vec<Metric> {
        let mut m = vec![
            Metric { name: "t", value: self.t, unit: "years" },
            Metric { name: "drift", value: self.drift_percent(), unit: "%" },
        ];
        if self.merged > 0 {
            m.push(Metric { name: "merged", value: self.merged as f64, unit: "" });
        }
        m
    }

    fn state(&self) -> Vec<f64> {
        let mut v = vec![self.t, self.e0, self.merged as f64];
        v.extend(self.bodies.iter().flat_map(|b| [b.m, b.p[0], b.p[1], b.v[0], b.v[1], b.trail.len() as f64]));
        v
    }

    fn invariant(&self) -> bool {
        !self.bodies.is_empty()
            && self.bodies.iter().all(|b| {
                b.m >= 0.0
                    && [b.m, b.p[0], b.p[1], b.v[0], b.v[1]].iter().all(|v| v.is_finite())
                    && b.trail.len() <= TRAIL
            })
    }
}
