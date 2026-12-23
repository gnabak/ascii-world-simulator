//! Registered experiments.
//!
//! To add one: copy `ball/`, implement
//! `Experiment`, write its acceptance checks in `checks.rs`, and add it to
//! [`REGISTRY`] with its category. The conformance tests run every registered
//! experiment automatically.

pub mod a_star;
pub mod ball;
pub mod check;
pub mod lorenz;
pub mod orbits;
pub mod pendulum;
pub mod reaction;
pub mod sorting;
pub mod swarm;
pub mod waves;

use ascii_core::{Category, Experiment, ParamValues, Registration, Runner};
pub use check::{Check, CheckResult};

/// Every experiment, in gallery order.
pub static REGISTRY: &[Registration] = &[
    Registration { category: Category::Physics, meta: &ball::META, build: ball::Ball::boxed },
    Registration { category: Category::Physics, meta: &pendulum::META, build: pendulum::Pendulum::boxed },
    Registration { category: Category::Maths, meta: &lorenz::META, build: lorenz::Lorenz::boxed },
    Registration { category: Category::Physics, meta: &waves::META, build: waves::Waves::boxed },
    Registration { category: Category::Physics, meta: &orbits::META, build: orbits::Orbits::boxed },
    Registration { category: Category::Maths, meta: &reaction::META, build: reaction::Reaction::boxed },
    Registration { category: Category::Ai, meta: &swarm::META, build: swarm::Swarm::boxed },
    Registration { category: Category::Algorithms, meta: &a_star::META, build: a_star::AStar::boxed },
    Registration { category: Category::Algorithms, meta: &sorting::META, build: sorting::Sorting::boxed },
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
        "a-star" => a_star::checks::CHECKS,
        "sorting" => sorting::checks::CHECKS,
        _ => &[],
    }
}

/// The experiments of one category, in gallery order.
pub fn in_category(category: Category) -> impl Iterator<Item = &'static Registration> {
    REGISTRY.iter().filter(move |r| r.category == category)
}

pub fn find(id: &str) -> Option<&'static Registration> {
    REGISTRY.iter().find(|r| r.meta.id == id)
}

/// A runner for a registered experiment with the given params and seed.
pub fn runner(reg: &Registration, params: ParamValues, seed: u64) -> Runner {
    let exp: Box<dyn Experiment> = (reg.build)();
    Runner::new(exp, params, seed)
}
