//! Bouncing balls in a box: the M0 pipeline test.
//!
//! Balls fall under gravity and bounce off the walls of a 20 m x 10 m box,
//! losing a fraction of their speed at each bounce. Balls do not collide with
//! each other. Integrated with semi-implicit Euler.

pub mod checks;

use ascii_contracts::{ensures, requires};
use ascii_core::{
    Experiment, ExperimentMeta, Metric, ParamError, ParamKind, ParamSpec, ParamValue, ParamValues, Pcg32, WorldRect,
};
use ascii_render::{Raster, Rgb, View};

pub const WIDTH: f64 = 20.0;
pub const HEIGHT: f64 = 10.0;
pub const MAX_BALLS: usize = 12;

pub static PARAMS: &[ParamSpec] = &[
    ParamSpec {
        key: "g",
        label: "Gravity",
        unit: "m/s²",
        kind: ParamKind::Float { min: 0.0, max: 30.0, step: 0.1, default: 9.81 },
    },
    ParamSpec {
        key: "e",
        label: "Restitution",
        unit: "",
        kind: ParamKind::Float { min: 0.0, max: 1.0, step: 0.01, default: 0.85 },
    },
    ParamSpec {
        key: "n",
        label: "Balls",
        unit: "",
        kind: ParamKind::Int { min: 1, max: MAX_BALLS as i64, default: 5 },
    },
    ParamSpec {
        key: "r",
        label: "Radius",
        unit: "m",
        kind: ParamKind::Float { min: 0.2, max: 2.0, step: 0.05, default: 0.6 },
    },
];

pub static META: ExperimentMeta = ExperimentMeta {
    id: "ball",
    title: "Bouncing balls",
    blurb: "Balls under gravity in a box, losing speed at every bounce.",
    params: PARAMS,
    dt: 1.0 / 240.0,
    world: WorldRect { x_min: 0.0, x_max: WIDTH, y_min: 0.0, y_max: HEIGHT },
};

const PALETTE: [Rgb; 6] = [
    Rgb::new(120, 220, 170),
    Rgb::new(110, 170, 255),
    Rgb::new(255, 170, 90),
    Rgb::new(230, 120, 200),
    Rgb::new(240, 220, 110),
    Rgb::new(150, 230, 240),
];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    pub x: f64,
    pub y: f64,
    pub vx: f64,
    pub vy: f64,
}

pub struct Ball {
    g: f64,
    e: f64,
    r: f64,
    bodies: Vec<Body>,
    params: ParamValues,
    seed: u64,
}

impl Ball {
    pub fn boxed() -> Box<dyn Experiment> {
        Box::new(Ball::new(&ParamValues::defaults(PARAMS), 0))
    }

    /// Balls with the given parameters, placed from `seed`.
    pub fn new(params: &ParamValues, seed: u64) -> Ball {
        let mut b = Ball::empty();
        b.reset(params, seed);
        b
    }

    pub(crate) fn empty() -> Ball {
        Ball { g: 0.0, e: 0.0, r: 0.6, bodies: Vec::new(), params: ParamValues::defaults(PARAMS), seed: 0 }
    }

    pub fn bodies(&self) -> &[Body] {
        &self.bodies
    }

    /// Kinetic plus potential energy of all balls, 1 kg each, measured from
    /// the resting height (centre at y = r).
    pub fn energy(&self) -> f64 {
        self.bodies.iter().map(|b| 0.5 * (b.vx * b.vx + b.vy * b.vy) + self.g * (b.y - self.r)).sum()
    }

    /// One wall collision: reflect and damp the velocity component, clamp the
    /// position inside. Returns (position, velocity).
    #[requires(lo < hi && p.is_finite() && v.is_finite() && (0.0..=1.0).contains(&e))]
    #[ensures(|r: &(f64, f64)| r.0 >= lo && r.0 <= hi)]
    #[ensures(|r: &(f64, f64)| r.1.abs() <= v.abs())]
    fn bounce(p: f64, v: f64, lo: f64, hi: f64, e: f64) -> (f64, f64) {
        if p < lo {
            (lo, if v < 0.0 { -v * e } else { v })
        } else if p > hi {
            (hi, if v > 0.0 { -v * e } else { v })
        } else {
            (p, v)
        }
    }

    fn clamp_inside(&mut self) {
        let r = self.r;
        for b in &mut self.bodies {
            b.x = b.x.clamp(r, WIDTH - r);
            b.y = b.y.clamp(r, HEIGHT - r);
        }
    }
}

impl Experiment for Ball {
    fn meta(&self) -> &'static ExperimentMeta {
        &META
    }

    fn reset(&mut self, params: &ParamValues, seed: u64) {
        self.params = params.clone();
        self.seed = seed;
        self.g = params.float("g");
        self.e = params.float("e");
        self.r = params.float("r");
        let n = params.int("n").clamp(1, MAX_BALLS as i64) as usize;
        let mut rng = Pcg32::new(seed);
        let r = self.r;
        self.bodies = (0..n)
            .map(|_| Body {
                x: rng.range(r, WIDTH - r),
                y: rng.range(HEIGHT * 0.4, HEIGHT - r),
                vx: rng.range(-4.0, 4.0),
                vy: rng.range(-1.0, 3.0),
            })
            .collect();
    }

    fn set_param(&mut self, key: &str, value: ParamValue) -> Result<(), ParamError> {
        let mut next = self.params.clone();
        next.set(PARAMS, key, value)?;
        if key == "n" {
            // A new ball count needs new balls: start over with the same seed.
            self.reset(&next, self.seed);
            return Ok(());
        }
        self.params = next;
        self.g = self.params.float("g");
        self.e = self.params.float("e");
        self.r = self.params.float("r");
        self.clamp_inside();
        Ok(())
    }

    fn step(&mut self, dt: f64) {
        let (g, e, r) = (self.g, self.e, self.r);
        for b in &mut self.bodies {
            b.vy -= g * dt;
            b.x += b.vx * dt;
            b.y += b.vy * dt;
            (b.x, b.vx) = Ball::bounce(b.x, b.vx, r, WIDTH - r, e);
            (b.y, b.vy) = Ball::bounce(b.y, b.vy, r, HEIGHT - r, e);
        }
    }

    fn draw(&self, raster: &mut Raster, view: &View) {
        let wall = Some(Rgb::new(110, 118, 129));
        let corners = [(0.0, 0.0), (WIDTH, 0.0), (WIDTH, HEIGHT), (0.0, HEIGHT)];
        for i in 0..4 {
            let (a, b) = (corners[i], corners[(i + 1) % 4]);
            let (x0, y0) = view.to_px(a.0, a.1);
            let (x1, y1) = view.to_px(b.0, b.1);
            // Snap the outline to pixel centres so it is one pixel thick and
            // never clipped at the raster edge.
            let snap = |v: f64, max: f64| (v.floor() + 0.5).clamp(0.5, max - 0.5);
            let (w, h) = (raster.width() as f64, raster.height() as f64);
            raster.line(snap(x0, w), snap(y0, h), snap(x1, w), snap(y1, h), 1.0, wall);
        }
        for (i, b) in self.bodies.iter().enumerate() {
            let (cx, cy) = view.to_px(b.x, b.y);
            let c = Some(PALETTE[i % PALETTE.len()]);
            raster.ellipse(cx, cy, self.r * view.scale_x(), self.r * view.scale_y(), 1.0, 0.35, c);
        }
    }

    fn metrics(&self) -> Vec<Metric> {
        let vmax = self.bodies.iter().map(|b| (b.vx * b.vx + b.vy * b.vy).sqrt()).fold(0.0, f64::max);
        vec![
            Metric { name: "energy", value: self.energy(), unit: "J" },
            Metric { name: "fastest", value: vmax, unit: "m/s" },
            Metric { name: "balls", value: self.bodies.len() as f64, unit: "" },
        ]
    }

    fn state(&self) -> Vec<f64> {
        let mut s = vec![self.g, self.e, self.r];
        for b in &self.bodies {
            s.extend([b.x, b.y, b.vx, b.vy]);
        }
        s
    }

    fn invariant(&self) -> bool {
        let r = self.r;
        (1..=MAX_BALLS).contains(&self.bodies.len())
            && self.bodies.iter().all(|b| {
                [b.x, b.y, b.vx, b.vy].iter().all(|v| v.is_finite())
                    && (r..=WIDTH - r).contains(&b.x)
                    && (r..=HEIGHT - r).contains(&b.y)
            })
    }
}
