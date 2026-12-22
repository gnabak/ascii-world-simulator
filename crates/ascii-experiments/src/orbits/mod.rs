//! Planets: bodies pulling on each other by Newtonian gravity, in a plane.
//!
//! Units are astronomical units, years and solar masses, so G = 4π². Every
//! body is pulled by every body that has mass (the belt's asteroids have
//! none), stepped with the leapfrog scheme, which keeps orbits from slowly
//! winding in or out. Bodies that touch merge.

pub mod checks;

use ascii_contracts::{ensures, requires};
use ascii_core::math::{cos, sin, sqrt};
use ascii_core::{
    Experiment, ExperimentMeta, Metric, ParamError, ParamKind, ParamSpec, ParamValue, ParamValues, Pcg32, WorldRect,
};
use ascii_render::{Raster, Rgb, View};
use std::collections::VecDeque;
use std::f64::consts::TAU;

/// Gravity in AU³ / (solar mass · year²).
pub const G: f64 = TAU * TAU;

/// Longest leapfrog step (years): 1/1920, over 1000 steps in the shortest
/// starting orbit.
const MAX_H: f64 = 1.0 / 1920.0;

/// Most points kept in one body's trail.
const TRAIL: usize = 500;

/// Asteroids in the belt.
pub const ASTEROIDS: usize = 300;

/// Scenes, by the `scene` parameter.
pub const PLANETS: usize = 0;
pub const FIGURE_EIGHT: usize = 1;
pub const BINARY: usize = 2;
pub const BELT: usize = 3;

pub static PARAMS: &[ParamSpec] = &[
    ParamSpec {
        key: "scene",
        label: "Scene",
        unit: "",
        kind: ParamKind::Choice { options: &["planets", "figure-eight", "two-suns", "belt"], default: PLANETS },
    },
    ParamSpec {
        key: "timescale",
        label: "Time scale",
        unit: "years/s",
        kind: ParamKind::Float { min: 0.05, max: 2.0, step: 0.05, default: 0.5 },
    },
    ParamSpec {
        key: "mass",
        label: "Planet mass",
        unit: "x",
        kind: ParamKind::Float { min: 0.0, max: 100.0, step: 1.0, default: 1.0 },
    },
    ParamSpec {
        key: "trail",
        label: "Trail",
        unit: "years",
        kind: ParamKind::Float { min: 0.0, max: 12.0, step: 0.5, default: 4.0 },
    },
];

/// Half the height of the view is 1; each scene is scaled to fit it.
pub static META: ExperimentMeta = ExperimentMeta {
    id: "orbits",
    title: "Planets",
    blurb: "Gravity and nothing else: calm orbits, until you make the planets heavy.",
    params: PARAMS,
    dt: 1.0 / 240.0,
    world: WorldRect { x_min: -1.6, x_max: 1.6, y_min: -1.0, y_max: 1.0 },
};

pub const STAR: Rgb = Rgb::new(255, 225, 120);
pub const COLOURS: [Rgb; 5] = [
    Rgb::new(200, 170, 150),
    Rgb::new(110, 190, 255),
    Rgb::new(240, 120, 90),
    Rgb::new(230, 180, 120),
    Rgb::new(130, 220, 200),
];
pub const ASTEROID: Rgb = Rgb::new(150, 150, 160);

/// Orbits of the `planets` scene: semi-major axis (AU), eccentricity,
/// direction of the closest point (rad), mass (suns).
pub const ORBITS: [(f64, f64, f64, f64); 5] = [
    (0.8, 0.10, 0.5, 2e-6),
    (1.4, 0.05, 2.5, 3e-6),
    (2.0, 0.12, 4.4, 1e-6),
    (3.4, 0.05, 1.2, 1e-3),
    (5.0, 0.08, 3.6, 3e-4),
];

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

    /// Half the height of the view (AU).
    pub fn view_radius(&self) -> f64 {
        match self.params.choice("scene") {
            FIGURE_EIGHT => 0.75,
            BINARY => 4.6,
            BELT => 4.0,
            _ => 6.0,
        }
    }

    /// The view follows the suns' centre of mass, not that of all bodies: that
    /// one moves off with any planet thrown out for good.
    #[ensures(|c: &[f64; 2]| c.iter().all(|v| v.is_finite()))]
    fn camera(&self) -> [f64; 2] {
        let suns = || self.bodies.iter().filter(|b| b.kind == Kind::Star);
        let m: f64 = suns().map(|b| b.m).sum();
        [0, 1].map(|k| suns().map(|b| b.m * b.p[k]).sum::<f64>() / m)
    }

    /// Where a body is drawn: x and y from the middle of the view, whose
    /// height is 2.
    pub fn on_screen(&self, b: &Body) -> [f64; 2] {
        self.seen_from(self.camera(), b)
    }

    fn seen_from(&self, camera: [f64; 2], b: &Body) -> [f64; 2] {
        [0, 1].map(|k| (b.p[k] - camera[k]) / self.view_radius())
    }

    fn scene(params: &ParamValues, seed: u64) -> Vec<Body> {
        let planet = |i: usize, m: f64, around: f64, orbit: (f64, f64, f64)| {
            Body::orbiting(Kind::Planet, m, around, orbit, COLOURS[i])
        };
        let sun = |m: f64, p: [f64; 2], v: [f64; 2]| Body::new(Kind::Star, m, p, v, STAR);
        match params.choice("scene") {
            // Three equal stars chase each other along one figure eight (found
            // by Moore in 1993; start values computed by Simó, from Chenciner
            // and Montgomery, 2000, in units where G = 1, hence the 2π).
            FIGURE_EIGHT => {
                let (p, v) = ([-0.97000436, 0.24308753], [TAU * 0.4662036850, TAU * 0.4323657300]);
                let mut b =
                    vec![sun(1.0, p, v), sun(1.0, [-p[0], -p[1]], v), sun(1.0, [0.0, 0.0], [-2.0 * v[0], -2.0 * v[1]])];
                for (b, c) in b.iter_mut().zip([STAR, COLOURS[1], COLOURS[2]]) {
                    b.color = c;
                }
                b
            }
            // Suns of 1 and 0.6 a unit apart, and planets round both.
            BINARY => {
                let (m1, m2) = (1.0, 0.6);
                let (m, w) = (m1 + m2, TAU * sqrt(m1 + m2));
                let (r1, r2) = (m2 / m, m1 / m);
                let mut b = vec![
                    sun(m1, [-r1, 0.0], [0.0, -r1 * w]),
                    sun(m2, [r2, 0.0], [0.0, r2 * w]),
                    planet(1, 3e-6, m, (2.8, 0.0, 1.0)),
                    planet(4, 3e-4, m, (4.1, 0.0, 4.0)),
                ];
                b[1].color = COLOURS[2];
                b
            }
            // Asteroids between the sun and a giant planet.
            BELT => {
                let mut rng = Pcg32::new(seed);
                let mut b = vec![sun(1.0, [0.0; 2], [0.0; 2]), planet(3, 1e-3, 1.0, (3.6, 0.0, 0.0))];
                b.extend((0..ASTEROIDS).map(|_| {
                    let orbit = (rng.range(1.2, 2.9), rng.range(0.0, 0.08), rng.range(0.0, TAU));
                    Body::orbiting(Kind::Asteroid, 0.0, 1.0, orbit, ASTEROID)
                }));
                b
            }
            _ => {
                let mut b = vec![sun(1.0, [0.0; 2], [0.0; 2])];
                b.extend(ORBITS.iter().enumerate().map(|(i, o)| planet(i, o.3, 1.0, (o.0, o.1, o.2))));
                b
            }
        }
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
        self.bodies = Orbits::scene(params, seed);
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
        let (size, camera) = (1.0 / self.view_radius(), self.camera());
        let at = |b: &Body| self.seen_from(camera, b);
        let px = |p: [f64; 2]| view.to_px(p[0], p[1]);
        // Bodies thrown out can be anywhere: skip what is far outside.
        let near = |p: [f64; 2]| p.iter().all(|c| c.abs() < 4.0);
        for b in self.bodies.iter().filter(|b| b.kind == Kind::Asteroid && near(at(b))) {
            let (x, y) = px(at(b));
            raster.plot(x, y, 0.6, Some(b.color));
        }
        for b in &self.bodies {
            let points = b.trail.iter().map(|q| q.1.map(|c| c * size)).chain([at(b)]);
            let n = b.trail.len().max(1) as f64;
            for (i, (p, q)) in points.clone().zip(points.skip(1)).enumerate() {
                if near(p) && near(q) {
                    let age = (i + 1) as f64 / n;
                    let (p, q) = (px(p), px(q));
                    raster.stroke(p.0, p.1, q.0, q.1, (0.55 + 0.2 * age) as f32, Some(fade(b.color, 0.25 + 0.5 * age)));
                }
            }
        }
        for b in self.bodies.iter().filter(|b| b.kind != Kind::Asteroid && near(at(b))) {
            let r = match b.kind {
                Kind::Star => 0.045,
                _ if b.base > 1e-4 => 0.028,
                _ => 0.018,
            };
            let (x, y) = px(at(b));
            raster.ellipse(
                x,
                y,
                (r * view.scale_x()).max(0.75),
                (r * view.scale_y()).max(0.75),
                1.0,
                0.8,
                Some(b.color),
            );
        }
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

fn fade(c: Rgb, k: f64) -> Rgb {
    Rgb::new((c.r as f64 * k) as u8, (c.g as f64 * k) as u8, (c.b as f64 * k) as u8)
}
