//! Registered experiments.
//!
//! To add one: copy `ball/`, implement
//! `Experiment`, write its acceptance checks in `checks.rs`, and add it to
//! [`REGISTRY`]. The conformance tests run every registered experiment
//! automatically.

pub mod ball;
pub mod check;
pub mod lorenz;
pub mod orbits;
pub mod pendulum;
pub mod reaction;
pub mod swarm;
pub mod waves;

use ascii_core::{Experiment, ParamValues, Registration, Runner};
pub use check::{Check, CheckResult};

/// Every experiment, in gallery order.
pub static REGISTRY: &[Registration] = &[
    Registration { meta: &ball::META, build: ball::Ball::boxed },
    Registration { meta: &pendulum::META, build: pendulum::Pendulum::boxed },
    Registration { meta: &lorenz::META, build: lorenz::Lorenz::boxed },
    Registration { meta: &waves::META, build: waves::Waves::boxed },
    Registration { meta: &orbits::META, build: orbits::Orbits::boxed },
    Registration { meta: &reaction::META, build: reaction::Reaction::boxed },
    Registration { meta: &swarm::META, build: swarm::Swarm::boxed },
];

/// Acceptance checks per experiment id.
pub fn checks_for(id: &str) -> &'static [Check] {
    match id {
        "ball" => ball::checks::CHECKS,
        "pendulum" => pendulum::checks::CHECKS,
        "lorenz" => lorenz::checks::CHECKS,
        "waves" => waves::checks::CHECKS,
        "orbits" => orbits::checks::CHECKS,
        "reaction" => reaction::checks::CHECKS,
        "swarm" => swarm::checks::CHECKS,
        _ => &[],
    }
}

pub fn find(id: &str) -> Option<&'static Registration> {
    REGISTRY.iter().find(|r| r.meta.id == id)
}

/// A runner for a registered experiment with the given params and seed.
pub fn runner(reg: &Registration, params: ParamValues, seed: u64) -> Runner {
    let exp: Box<dyn Experiment> = (reg.build)();
    Runner::new(exp, params, seed)
}
