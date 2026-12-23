//! The controls, the named patterns, and how the experiment presents itself.

use super::{NX, NY};
use ascii_core::{ExperimentMeta, ParamKind, ParamSpec, WorldRect};

/// Feed and kill rate of each named pattern, in the order of the options;
/// the last option, `custom`, uses the sliders.
pub const PATTERNS: [(f64, f64); 5] =
    [(0.0545, 0.062), (0.0367, 0.0649), (0.029, 0.057), (0.039, 0.058), (0.018, 0.051)];

pub static PARAMS: &[ParamSpec] = &[
    ParamSpec {
        key: "pattern",
        label: "Pattern",
        unit: "",
        kind: ParamKind::Choice { options: &["coral", "dividing", "maze", "holes", "waves", "custom"], default: 0 },
    },
    ParamSpec {
        key: "feed",
        label: "Feed (custom)",
        unit: "",
        kind: ParamKind::Float { min: 0.0, max: 0.1, step: 0.001, default: 0.03 },
    },
    ParamSpec {
        key: "kill",
        label: "Kill (custom)",
        unit: "",
        kind: ParamKind::Float { min: 0.03, max: 0.08, step: 0.001, default: 0.06 },
    },
    ParamSpec { key: "rate", label: "Steps per tick", unit: "", kind: ParamKind::Int { min: 1, max: 8, default: 3 } },
    ParamSpec {
        key: "blobs",
        label: "Starting drops",
        unit: "",
        kind: ParamKind::Int { min: 1, max: 40, default: 12 },
    },
];

pub static META: ExperimentMeta = ExperimentMeta {
    id: "reaction",
    title: "Reaction-diffusion",
    blurb: "Two chemicals, one eating the other, draw coral, mazes and dots that divide like cells.",
    params: PARAMS,
    dt: 1.0 / 240.0,
    world: WorldRect { x_min: 0.0, x_max: NX as f64, y_min: 0.0, y_max: NY as f64 },
};
