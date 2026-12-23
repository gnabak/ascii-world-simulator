//! The sliders, and how the experiment presents itself.

use super::MAX_GHOSTS;
#[cfg(doc)]
use super::Pendulum;
use ascii_core::{ExperimentMeta, ParamKind, ParamSpec, WorldRect};

/// Slider ranges. Their stiff corners (light upper bob under a heavy lower
/// one, short rods, strong gravity) are too fast for one 1/240 s step even
/// with RK4, so [`Pendulum::substeps`] splits each tick there. Damping is
/// capped so the symplectic schemes' explicit damping kick stays dissipative:
/// dt·d·λmax(M⁻¹) ≤ 0.05 over these ranges (the limit is 2).
pub static PARAMS: &[ParamSpec] = &[
    ParamSpec {
        key: "m1",
        label: "Upper mass",
        unit: "kg",
        kind: ParamKind::Float { min: 0.5, max: 3.0, step: 0.1, default: 1.0 },
    },
    ParamSpec {
        key: "m2",
        label: "Lower mass",
        unit: "kg",
        kind: ParamKind::Float { min: 0.5, max: 3.0, step: 0.1, default: 1.0 },
    },
    ParamSpec {
        key: "l1",
        label: "Upper rod",
        unit: "m",
        kind: ParamKind::Float { min: 0.5, max: 2.0, step: 0.05, default: 1.0 },
    },
    ParamSpec {
        key: "l2",
        label: "Lower rod",
        unit: "m",
        kind: ParamKind::Float { min: 0.5, max: 2.0, step: 0.05, default: 1.0 },
    },
    ParamSpec {
        key: "g",
        label: "Gravity",
        unit: "m/s²",
        kind: ParamKind::Float { min: 0.0, max: 20.0, step: 0.01, default: 9.81 },
    },
    ParamSpec {
        key: "d",
        label: "Damping",
        unit: "N·m·s",
        kind: ParamKind::Float { min: 0.0, max: 0.5, step: 0.01, default: 0.0 },
    },
    ParamSpec {
        key: "a1",
        label: "Start angle 1",
        unit: "°",
        kind: ParamKind::Float { min: -180.0, max: 180.0, step: 1.0, default: 120.0 },
    },
    ParamSpec {
        key: "a2",
        label: "Start angle 2",
        unit: "°",
        kind: ParamKind::Float { min: -180.0, max: 180.0, step: 1.0, default: 120.0 },
    },
    ParamSpec {
        // In the order of `METHODS` in `mod.rs`; so is `versus`, after "off".
        key: "method",
        label: "Integrator",
        unit: "",
        kind: ParamKind::Choice { options: &["rk4", "verlet", "symplectic-euler", "euler"], default: 0 },
    },
    ParamSpec {
        key: "ghosts",
        label: "Ghosts",
        unit: "",
        kind: ParamKind::Int { min: 0, max: MAX_GHOSTS as i64, default: 2 },
    },
    ParamSpec {
        // In the order of `NUDGES` in `mod.rs`.
        key: "nudge",
        label: "Ghost offset",
        unit: "rad",
        kind: ParamKind::Choice { options: &["1e-12", "1e-9", "1e-6", "1e-3"], default: 1 },
    },
    ParamSpec {
        key: "versus",
        label: "Compare with",
        unit: "",
        kind: ParamKind::Choice { options: &["off", "rk4", "verlet", "symplectic-euler", "euler"], default: 0 },
    },
];

/// Drawn in units of the total rod length, pivot at the origin.
pub static META: ExperimentMeta = ExperimentMeta {
    id: "pendulum",
    title: "Double pendulum",
    blurb: "Two rods, one hinge, chaos: ghost copies nudged by a billionth of a radian drift away.",
    params: PARAMS,
    dt: 1.0 / 240.0,
    world: WorldRect { x_min: -1.15, x_max: 1.15, y_min: -1.15, y_max: 1.15 },
};
