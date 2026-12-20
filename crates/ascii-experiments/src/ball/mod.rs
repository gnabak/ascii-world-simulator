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
        let mut b = Ball::empty();
        b.reset(&ParamValues::defaults(PARAMS), 0);
        Box::new(b)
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
        todo!()
    }

    /// One wall collision: reflect and damp the velocity component, clamp the
    /// position inside. Returns (position, velocity).
    #[requires(lo < hi && p.is_finite() && v.is_finite() && (0.0..=1.0).contains(&e))]
    #[ensures(|r: &(f64, f64)| r.0 >= lo && r.0 <= hi)]
    #[ensures(|r: &(f64, f64)| r.1.abs() <= v.abs())]
    fn bounce(p: f64, v: f64, lo: f64, hi: f64, e: f64) -> (f64, f64) {
        todo!()
    }
}

impl Experiment for Ball {
    fn meta(&self) -> &'static ExperimentMeta {
        &META
    }

    fn reset(&mut self, params: &ParamValues, seed: u64) {
        todo!()
    }

    fn set_param(&mut self, key: &str, value: ParamValue) -> Result<(), ParamError> {
        todo!()
    }

    fn step(&mut self, dt: f64) {
        todo!()
    }

    fn draw(&self, raster: &mut Raster, view: &View) {
        todo!()
    }

    fn metrics(&self) -> Vec<Metric> {
        todo!()
    }

    fn state(&self) -> Vec<f64> {
        todo!()
    }

    fn invariant(&self) -> bool {
        todo!()
    }
}

#[allow(unused)]
const _: [Rgb; 6] = PALETTE;
#[allow(unused)]
fn _unused(_: Pcg32) {}
