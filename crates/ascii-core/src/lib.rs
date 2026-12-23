//! Core of ascii-world-simulator: everything a simulation needs except IO.
//!
//! Rules for this crate (checked in review and by `contracts.lock`):
//! * no IO, no clock, no threads, no unseeded randomness;
//! * `f64` for simulation state; transcendental functions through [`math`]
//!   (the `libm` crate) so native and WASM runs produce identical bits;
//! * no iteration over `HashMap`/`HashSet` in simulation code.

pub mod experiment;
pub mod integrate;
pub mod json;
pub mod math;
pub mod params;
pub mod rng;
pub mod runner;

pub use experiment::{Category, Experiment, ExperimentMeta, Metric, Registration, WorldRect};
pub use params::{ParamError, ParamKind, ParamSpec, ParamValue, ParamValues};
pub use rng::Pcg32;
pub use runner::{LIT, MAX_TICKS_PER_FRAME, Runner, SPEED_MAX, SPEED_MIN};

pub use ascii_render::Invariant;
