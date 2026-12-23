//! The sliders, and how the experiment presents itself.

use super::MAX_GHOSTS;
use ascii_core::{ExperimentMeta, ParamKind, ParamSpec, WorldRect};

pub static PARAMS: &[ParamSpec] = &[
    ParamSpec {
        key: "sigma",
        label: "σ",
        unit: "",
        kind: ParamKind::Float { min: 1.0, max: 20.0, step: 0.1, default: 10.0 },
    },
    ParamSpec {
        key: "rho",
        label: "ρ",
        unit: "",
        kind: ParamKind::Float { min: 0.5, max: 50.0, step: 0.1, default: 28.0 },
    },
    ParamSpec {
        key: "beta",
        label: "β",
        unit: "",
        kind: ParamKind::Float { min: 0.5, max: 5.0, step: 0.01, default: 8.0 / 3.0 },
    },
    ParamSpec {
        key: "timescale",
        label: "Time scale",
        unit: "units/s",
        kind: ParamKind::Float { min: 0.1, max: 2.0, step: 0.05, default: 1.0 },
    },
    ParamSpec {
        key: "rot",
        label: "Rotation",
        unit: "rad/s",
        kind: ParamKind::Float { min: 0.0, max: 1.0, step: 0.01, default: 0.15 },
    },
    ParamSpec {
        key: "proj",
        label: "Projection",
        unit: "",
        kind: ParamKind::Choice { options: &["ortho", "perspective"], default: 0 },
    },
    ParamSpec {
        key: "color",
        label: "Colour by",
        unit: "",
        kind: ParamKind::Choice { options: &["z", "speed"], default: 0 },
    },
    ParamSpec {
        key: "trail",
        label: "Trail",
        unit: "units",
        kind: ParamKind::Float { min: 1.0, max: 20.0, step: 0.5, default: 8.0 },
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
        unit: "",
        kind: ParamKind::Choice { options: &["1e-12", "1e-10", "1e-8", "1e-6", "1e-4"], default: 2 },
    },
];

/// Drawn with z − 25 vertical and the rotated x/y horizontal.
///
/// The width leaves room for the attractor at any view angle in both
/// projections. The largest values found in parameter sweeps (the motion is
/// chaotic, so these are not bounds): |u| about 35.7 orthographic and 38.3
/// in perspective, v from about −26.2 to 30.4. So a rare perspective peak
/// can pass the top edge by about 0.4 for a moment. Lowering σ, ρ or β
/// mid-run can also leave the point or the old trail outside until it
/// settles.
pub static META: ExperimentMeta = ExperimentMeta {
    id: "lorenz",
    title: "Lorenz attractor",
    blurb: "Three equations, two wings: ghosts a hundred-millionth apart end up on opposite sides.",
    params: PARAMS,
    dt: 1.0 / 240.0,
    world: WorldRect { x_min: -40.0, x_max: 40.0, y_min: -30.0, y_max: 30.0 },
};
