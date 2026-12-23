//! The controls, and how the experiment presents itself.

use super::{DOUBLE_SLIT, HEIGHT, WIDTH};
use ascii_core::{ExperimentMeta, ParamKind, ParamSpec, WorldRect};

pub static PARAMS: &[ParamSpec] = &[
    ParamSpec {
        // In the order of the constants in `mod.rs`.
        key: "scene",
        label: "Scene",
        unit: "",
        kind: ParamKind::Choice {
            options: &["double-slit", "single-slit", "two-sources", "one-source", "rain"],
            default: DOUBLE_SLIT,
        },
    },
    ParamSpec {
        key: "wavelength",
        label: "Wavelength",
        unit: "cm",
        kind: ParamKind::Float { min: 2.0, max: 8.0, step: 0.1, default: 3.0 },
    },
    ParamSpec {
        key: "c",
        label: "Wave speed",
        unit: "cm/s",
        kind: ParamKind::Float { min: 5.0, max: 40.0, step: 0.5, default: 15.0 },
    },
    ParamSpec {
        key: "gap",
        label: "Slit or source spacing",
        unit: "cm",
        kind: ParamKind::Float { min: 3.0, max: 16.0, step: 0.5, default: 9.0 },
    },
    ParamSpec {
        key: "slit",
        label: "Slit width",
        unit: "cm",
        kind: ParamKind::Float { min: 1.0, max: 10.0, step: 0.5, default: 1.5 },
    },
    ParamSpec {
        key: "edges",
        label: "Edges",
        unit: "",
        kind: ParamKind::Choice { options: &["absorb", "reflect"], default: 0 },
    },
    ParamSpec {
        key: "damping",
        label: "Damping",
        unit: "1/s",
        kind: ParamKind::Float { min: 0.0, max: 2.0, step: 0.05, default: 0.1 },
    },
    ParamSpec {
        key: "rain",
        label: "Rain",
        unit: "drops/s",
        kind: ParamKind::Float { min: 0.0, max: 10.0, step: 0.5, default: 4.0 },
    },
];

pub static META: ExperimentMeta = ExperimentMeta {
    id: "waves",
    title: "Wave tank",
    blurb: "Ripples meet two slits, bend round the edges and cancel each other out in stripes.",
    params: PARAMS,
    dt: 1.0 / 240.0,
    world: WorldRect { x_min: 0.0, x_max: WIDTH, y_min: 0.0, y_max: HEIGHT },
};
