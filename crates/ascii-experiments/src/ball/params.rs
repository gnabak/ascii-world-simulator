//! The sliders, and how the experiment presents itself.

use super::{HEIGHT, MAX_BALLS, WIDTH};
use ascii_core::{ExperimentMeta, ParamKind, ParamSpec, WorldRect};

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
