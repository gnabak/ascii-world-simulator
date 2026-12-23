//! What you can change in the swarm: its scenes and sliders.

use ascii_core::{ExperimentMeta, ParamKind, ParamSpec, WorldRect};

/// Scenes, by the `scene` parameter.
pub const FLOCK: usize = 0;
pub const TWO_FLOCKS: usize = 1;
pub const HAWK: usize = 2;

/// A slider for how strongly the birds follow one of the three rules.
const fn rule(key: &'static str, label: &'static str) -> ParamSpec {
    ParamSpec { key, label, unit: "x", kind: ParamKind::Float { min: 0.0, max: 3.0, step: 0.1, default: 1.0 } }
}

pub static PARAMS: &[ParamSpec] = &[
    ParamSpec {
        key: "scene",
        label: "Scene",
        unit: "",
        kind: ParamKind::Choice { options: &["flock", "two-flocks", "hawk"], default: FLOCK },
    },
    rule("separation", "Separation"),
    rule("alignment", "Alignment"),
    rule("cohesion", "Cohesion"),
    ParamSpec { key: "birds", label: "Birds", unit: "", kind: ParamKind::Int { min: 10, max: 300, default: 100 } },
];

/// The view is 3.2 wide and 2 high, and a bird flies 0.5 a second.
pub static META: ExperimentMeta = ExperimentMeta {
    id: "swarm",
    title: "Swarm",
    blurb: "No bird leads. Each follows three simple rules about its neighbours, and a flock appears.",
    params: PARAMS,
    dt: 1.0 / 120.0,
    world: WorldRect { x_min: -1.6, x_max: 1.6, y_min: -1.0, y_max: 1.0 },
};
