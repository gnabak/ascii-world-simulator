//! The trait every simulation implements.

use crate::params::{ParamError, ParamSpec, ParamValue, ParamValues};
use ascii_render::{Raster, View};

/// The world-space rectangle an experiment wants on screen.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WorldRect {
    pub x_min: f64,
    pub x_max: f64,
    pub y_min: f64,
    pub y_max: f64,
}

impl WorldRect {
    pub fn is_well_formed(&self) -> bool {
        use ascii_render::{MAX_COORD, MAX_EXTENT, MIN_EXTENT};
        // Exactly what `View::fit` accepts, so every well-formed world can be drawn.
        [self.x_min, self.x_max, self.y_min, self.y_max].iter().all(|v| v.is_finite() && v.abs() <= MAX_COORD)
            && (MIN_EXTENT..=MAX_EXTENT).contains(&(self.x_max - self.x_min))
            && (MIN_EXTENT..=MAX_EXTENT).contains(&(self.y_max - self.y_min))
    }
}

/// Static description of an experiment.
#[derive(Debug)]
pub struct ExperimentMeta {
    /// URL-safe id: lowercase letters, digits and `-`.
    pub id: &'static str,
    pub title: &'static str,
    pub blurb: &'static str,
    pub params: &'static [ParamSpec],
    /// Fixed simulation timestep in seconds of simulated time.
    pub dt: f64,
    pub world: WorldRect,
}

impl ExperimentMeta {
    pub fn is_well_formed(&self) -> bool {
        !self.id.is_empty()
            && self.id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
            && self.dt.is_finite()
            && self.dt > 0.0
            && self.world.is_well_formed()
            && self.params.iter().all(|p| p.is_well_formed())
            && {
                let mut keys: Vec<_> = self.params.iter().map(|p| p.key).collect();
                keys.sort_unstable();
                keys.windows(2).all(|w| w[0] != w[1])
            }
    }
}

/// A named number an experiment reports each tick.
#[derive(Clone, Debug, PartialEq)]
pub struct Metric {
    pub name: &'static str,
    pub value: f64,
    pub unit: &'static str,
}

/// A simulation. Implementations must be deterministic: the same params, seed
/// and number of `step` calls give bit-identical `state()`.
///
/// Obligations (checked by the shared conformance tests in
/// `ascii-experiments/tests/conformance.rs` for every registered experiment):
/// * `reset` fully determines the state from `(params, seed)`;
/// * `step` keeps `invariant()` true;
/// * `state()` is finite;
/// * `draw` only reads state.
pub trait Experiment {
    fn meta(&self) -> &'static ExperimentMeta;

    /// Start over with these parameters and seed.
    fn reset(&mut self, params: &ParamValues, seed: u64);

    /// Change one parameter live. Must validate and return `Err` on bad input,
    /// and on `Err` leave the experiment exactly as it was.
    fn set_param(&mut self, key: &str, value: ParamValue) -> Result<(), ParamError>;

    /// Advance by exactly one fixed timestep `dt` (seconds of simulated time).
    fn step(&mut self, dt: f64);

    /// Draw the current state. Must not change it.
    fn draw(&self, raster: &mut Raster, view: &View);

    /// Values to show in the HUD and the headless CLI.
    fn metrics(&self) -> Vec<Metric>;

    /// The full simulation state as numbers, for determinism checks.
    fn state(&self) -> Vec<f64>;

    /// The experiment's own structural invariant (e.g. "every ball is inside
    /// the box"). Checked after every step by the conformance tests.
    fn invariant(&self) -> bool;
}

/// What kind of simulation an experiment is. Groups the website's menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Physics,
    Maths,
    Ai,
    Algorithms,
}

impl Category {
    /// Every category, in menu order.
    pub const ALL: [Category; 4] = [Category::Physics, Category::Maths, Category::Ai, Category::Algorithms];

    pub fn title(self) -> &'static str {
        match self {
            Category::Physics => "Physics",
            Category::Maths => "Maths",
            Category::Ai => "AI",
            Category::Algorithms => "Algorithms",
        }
    }
}

/// Entry in the experiment registry.
pub struct Registration {
    pub category: Category,
    pub meta: &'static ExperimentMeta,
    pub build: fn() -> Box<dyn Experiment>,
}
