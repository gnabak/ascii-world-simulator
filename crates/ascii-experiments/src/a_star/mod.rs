//! A*: finding the shortest way to a goal without looking everywhere.
//!
//! Where to read what:
//! * `search.rs`: the algorithm, one square at a time;
//! * `map.rs`: the walls;
//! * `mod.rs` (here): what happens over time: search, trace the way, rest;
//! * `params.rs`: the scenes and the slider;
//! * `draw.rs`: the picture;
//! * `checks.rs`: what must be true of it all.

pub mod checks;
mod draw;
pub mod map;
pub mod params;
pub mod search;

pub use params::{META, PARAMS};

use ascii_core::{Experiment, ExperimentMeta, Metric, ParamError, ParamValue, ParamValues};
use ascii_render::{Raster, View};
use map::{Map, Square};
use search::{Search, solve};

/// Ticks to look at the finished way before the search plays again: 4 seconds.
const REST: usize = 240;

/// The experiment: a map, the search on it, and how much of the way is drawn.
pub struct AStar {
    params: ParamValues,
    seed: u64,
    map: Map,
    /// Steps in the shortest way there is, to compare with.
    shortest: usize,
    search: Search,
    /// Ticks since the goal was reached.
    since_found: usize,
}

impl AStar {
    /// The search at the default parameters, for the registry.
    pub fn boxed() -> Box<dyn Experiment> {
        Box::new(AStar::new(&ParamValues::defaults(PARAMS), 0))
    }

    pub fn new(params: &ParamValues, seed: u64) -> AStar {
        let map = Map::new(params.choice("scene"), seed);
        // Without a pull the first way found is a shortest one.
        let shortest = solve(&map, 0.0).map_or(0, |way| way.len() - 1);
        let search = Search::new(&map, params.float("pull"));
        AStar { params: params.clone(), seed, map, shortest, search, since_found: 0 }
    }

    /// The part of the way that is drawn so far. It grows from the goal back
    /// to the start, one square per tick, since that is how A* reads it off.
    pub fn traced(&self) -> Vec<Square> {
        let mut way = self.search.way_back(&self.map);
        way.truncate(self.since_found);
        way
    }

    fn search_again(&mut self) {
        self.search = Search::new(&self.map, self.params.float("pull"));
        self.since_found = 0;
    }
}

impl Experiment for AStar {
    fn meta(&self) -> &'static ExperimentMeta {
        &META
    }

    fn reset(&mut self, params: &ParamValues, seed: u64) {
        *self = AStar::new(params, seed);
    }

    /// Another pull searches the same map again, so that you can compare.
    fn set_param(&mut self, key: &str, value: ParamValue) -> Result<(), ParamError> {
        self.params.set(PARAMS, key, value)?;
        if key == "scene" {
            self.reset(&self.params.clone(), self.seed);
        } else {
            self.search_again();
        }
        Ok(())
    }

    /// Search one square; once the goal is found, trace the way and rest, then
    /// play it again.
    fn step(&mut self, _dt: f64) {
        if !self.search.found() {
            self.search.look_at_next(&self.map);
        } else if self.since_found < self.search.way_back(&self.map).len() + REST {
            self.since_found += 1;
        } else {
            self.search_again();
        }
    }

    fn draw(&self, raster: &mut Raster, view: &View) {
        draw::draw(self, raster, view);
    }

    fn metrics(&self) -> Vec<Metric> {
        // The first square of the way is the start, which takes no step.
        let steps = self.search.way_back(&self.map).len().saturating_sub(1);
        vec![
            Metric { name: "searched", value: self.search.count_searched() as f64, unit: "squares" },
            Metric { name: "way found", value: steps as f64, unit: "steps" },
            Metric { name: "shortest", value: self.shortest as f64, unit: "steps" },
        ]
    }

    fn state(&self) -> Vec<f64> {
        let mut state = vec![self.since_found as f64];
        state.extend(self.map.walls.iter().map(|&wall| f64::from(u8::from(wall))));
        state.extend(self.search.state());
        state
    }

    /// Nothing that was searched is a wall, and the way is never shorter than
    /// the shortest.
    fn invariant(&self) -> bool {
        let way = self.search.way_back(&self.map).len();
        self.map
            .walls
            .iter()
            .enumerate()
            .all(|(i, &wall)| !(wall && self.search.is_searched((i % map::NX, i / map::NX))))
            && (way == 0 || way > self.shortest)
    }
}
