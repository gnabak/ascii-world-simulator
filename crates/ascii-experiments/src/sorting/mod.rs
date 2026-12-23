//! Sorting: five ways to put bars in order, one step at a time.
//!
//! Where to read what:
//! * `sorts.rs`: the algorithms;
//! * `mod.rs` (here): the bars to start from, and what happens over time:
//!   play the steps, rest, play them again;
//! * `params.rs`: the choices and the slider;
//! * `draw.rs`: the picture;
//! * `checks.rs`: what must be true of it all.

pub mod checks;
mod draw;
pub mod params;
pub mod sorts;

pub use params::{META, PARAMS};

use ascii_core::{Experiment, ExperimentMeta, Metric, ParamError, ParamValue, ParamValues, Pcg32};
use ascii_render::{Raster, View};
use params::{NEARLY, REVERSED};
use sorts::{Step, apply, steps};

/// Ticks to look at the sorted bars before it all plays again: 5 seconds.
const REST: usize = 300;

/// The experiment: the bars, and the steps that sort them.
pub struct Sorting {
    params: ParamValues,
    seed: u64,
    /// The height of the bar in each place: 1, 2, 3 and so on, mixed up.
    bars: Vec<usize>,
    /// All it takes to sort them, worked out at the start.
    steps: Vec<Step>,
    /// Ticks since the start. Each one plays a step until there are none left.
    ticks: usize,
}

/// The bars to start from. The algorithm has no say in them, so all of them
/// get the same.
pub fn start_bars(order: usize, count: usize, seed: u64) -> Vec<usize> {
    let mut rng = Pcg32::new(seed);
    let mut below = |n: usize| rng.range(0.0, n as f64) as usize;
    let mut bars: Vec<usize> = (1..=count).collect();
    match order {
        // Two neighbours in every eight bars change places.
        NEARLY => (0..count / 8).map(|i| 8 * i + below(7)).for_each(|place| bars.swap(place, place + 1)),
        REVERSED => bars.reverse(),
        // Fisher-Yates: each place, from the last, gets one of the bars up to it.
        _ => (1..count).rev().for_each(|place| bars.swap(place, below(place + 1))),
    }
    bars
}

impl Sorting {
    /// Sorting at the default parameters, for the registry.
    pub fn boxed() -> Box<dyn Experiment> {
        Box::new(Sorting::new(&ParamValues::defaults(PARAMS), 0))
    }

    pub fn new(params: &ParamValues, seed: u64) -> Sorting {
        let bars = start_bars(params.choice("start"), params.int("bars") as usize, seed);
        let steps = steps(params.choice("sort"), &bars);
        Sorting { params: params.clone(), seed, bars, steps, ticks: 0 }
    }

    /// The steps played so far.
    fn played(&self) -> &[Step] {
        &self.steps[..self.ticks.min(self.steps.len())]
    }

    pub fn is_done(&self) -> bool {
        self.ticks >= self.steps.len()
    }
}

impl Experiment for Sorting {
    fn meta(&self) -> &'static ExperimentMeta {
        &META
    }

    fn reset(&mut self, params: &ParamValues, seed: u64) {
        *self = Sorting::new(params, seed);
    }

    /// Any change starts over. The seed stays, so another algorithm gets the
    /// same bars.
    fn set_param(&mut self, key: &str, value: ParamValue) -> Result<(), ParamError> {
        self.params.set(PARAMS, key, value)?;
        self.reset(&self.params.clone(), self.seed);
        Ok(())
    }

    /// Play one step; once the bars are sorted, rest, then play it again.
    fn step(&mut self, _dt: f64) {
        if let Some(&step) = self.steps.get(self.ticks) {
            apply(&mut self.bars, step);
        }
        self.ticks += 1;
        if self.ticks > self.steps.len() + REST {
            self.reset(&self.params.clone(), self.seed);
        }
    }

    fn draw(&self, raster: &mut Raster, view: &View) {
        draw::draw(self, raster, view);
    }

    fn metrics(&self) -> Vec<Metric> {
        let (mut comparisons, mut writes) = (0, 0);
        // A write puts a bar in a place. Merge sort often writes one back where it was.
        for step in self.played() {
            match step {
                Step::Compare(..) => comparisons += 1,
                Step::Swap(..) => writes += 2,
                Step::Write(..) => writes += 1,
            }
        }
        vec![
            Metric { name: "comparisons", value: f64::from(comparisons), unit: "" },
            Metric { name: "writes", value: f64::from(writes), unit: "" },
        ]
    }

    fn state(&self) -> Vec<f64> {
        [self.ticks].iter().chain(&self.bars).map(|&n| n as f64).collect()
    }

    /// No bar is higher than there are bars, and in the end they are in order.
    fn invariant(&self) -> bool {
        let count = self.bars.len();
        self.bars.iter().all(|bar| (1..=count).contains(bar)) && (!self.is_done() || self.bars.is_sorted())
    }
}
