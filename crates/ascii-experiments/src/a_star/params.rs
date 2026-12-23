//! What you can change in the search: the map and how strongly the goal pulls.

use super::map::{NX, NY};
use ascii_core::{ExperimentMeta, ParamKind, ParamSpec, WorldRect};

/// Maps, by the `scene` parameter.
pub const ROCKS: usize = 0;
pub const TRAP: usize = 1;
pub const MAZE: usize = 2;

pub static PARAMS: &[ParamSpec] = &[
    ParamSpec {
        key: "scene",
        label: "Scene",
        unit: "",
        kind: ParamKind::Choice { options: &["rocks", "trap", "maze"], default: ROCKS },
    },
    // 0 is Dijkstra's algorithm, 1 is A*, and more is greedy: see `search.rs`.
    ParamSpec {
        key: "pull",
        label: "Goal pull",
        unit: "x",
        kind: ParamKind::Float { min: 0.0, max: 5.0, step: 0.5, default: 1.0 },
    },
];

/// One square of the map is 1 wide, and one is searched per tick.
pub static META: ExperimentMeta = ExperimentMeta {
    id: "a-star",
    title: "A* pathfinding",
    blurb: "Finds the shortest way by looking first where the goal seems near. Goal pull 0 looks evenly all round; above 1 it rushes, and may take a longer way.",
    params: PARAMS,
    dt: 1.0 / 60.0,
    world: WorldRect { x_min: 0.0, x_max: NX as f64, y_min: 0.0, y_max: NY as f64 },
};
