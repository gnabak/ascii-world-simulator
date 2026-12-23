//! What you can change: the algorithm, the order it starts from and how many
//! bars there are.

use ascii_core::{ExperimentMeta, ParamKind, ParamSpec, WorldRect};

/// Algorithms, by the `sort` parameter.
pub const BUBBLE: usize = 0;
pub const INSERTION: usize = 1;
pub const MERGE: usize = 2;
pub const QUICK: usize = 3;
pub const HEAP: usize = 4;

/// Orders to start from, by the `start` parameter.
pub const SHUFFLED: usize = 0;
pub const NEARLY: usize = 1;
pub const REVERSED: usize = 2;

pub static PARAMS: &[ParamSpec] = &[
    ParamSpec {
        key: "sort",
        label: "Algorithm",
        unit: "",
        kind: ParamKind::Choice { options: &["bubble", "insertion", "merge", "quick", "heap"], default: QUICK },
    },
    ParamSpec {
        key: "start",
        label: "Start order",
        unit: "",
        kind: ParamKind::Choice { options: &["shuffled", "nearly-sorted", "reversed"], default: SHUFFLED },
    },
    ParamSpec { key: "bars", label: "Bars", unit: "", kind: ParamKind::Int { min: 8, max: 40, default: 30 } },
];

/// The bars share the width, and the tallest is as high as the world.
pub static META: ExperimentMeta = ExperimentMeta {
    id: "sorting",
    title: "Sorting",
    blurb: "Puts bars in order, one comparison or move at a time. Every algorithm gets the same bars, so compare the counts. Then try nearly sorted bars: bubble and insertion sort get much faster, quick sort much slower.",
    params: PARAMS,
    dt: 1.0 / 60.0,
    world: WorldRect { x_min: 0.0, x_max: 3.0, y_min: 0.0, y_max: 2.0 },
};
