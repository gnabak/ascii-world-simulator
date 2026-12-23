//! The controls, and how the experiment presents itself.

use super::scenes::PLANETS;
use ascii_core::{ExperimentMeta, ParamKind, ParamSpec, WorldRect};

pub static PARAMS: &[ParamSpec] = &[
    ParamSpec {
        // In the order of the constants in `scenes.rs`.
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
