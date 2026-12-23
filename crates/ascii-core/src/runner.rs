//! The fixed-timestep loop shared by every frontend.
//!
//! The state machine here is modelled in `spec/tla/Runner.tla` (with the
//! tick cap pinned in `spec/tla/RunnerCap.tla`) and checked with TLC. `runner_conforms_to_the_tla_model` in `tests/core_spec.rs` replays random action sequences against
//! this implementation and asserts the same invariants, so the model and the
//! code cannot drift apart silently.

use crate::experiment::{Experiment, Metric};
use crate::params::{ParamError, ParamValue, ParamValues};
use ascii_contracts::{ensures, requires};
use ascii_render::{CellGrid, Invariant, Mode, Raster, View, encode, pixel_aspect, pixels_per_cell};

/// Most ticks one frame may run. Extra backlog is dropped so a slow frame
/// can never make the next one slower ("spiral of death").
pub const MAX_TICKS_PER_FRAME: u32 = 8;
/// Intensity from which a pixel is on, in modes where it is on or off.
pub const LIT: f32 = 0.5;

pub const SPEED_MIN: f64 = 0.1;
pub const SPEED_MAX: f64 = 10.0;

pub struct Runner {
    exp: Box<dyn Experiment>,
    params: ParamValues,
    seed: u64,
    tick: u64,
    paused: bool,
    speed: f64,
    /// Simulated time owed but not yet stepped, in seconds. Always in [0, dt).
    acc: f64,
}

impl Invariant for Runner {
    fn invariant(&self) -> bool {
        let dt = self.exp.meta().dt;
        self.acc.is_finite()
            && self.acc >= 0.0
            && self.acc < dt
            && (SPEED_MIN..=SPEED_MAX).contains(&self.speed)
            && self.params.is_valid_for(self.exp.meta().params)
    }
}

impl Runner {
    /// Build and reset the experiment.
    #[requires(params.is_valid_for(exp.meta().params))]
    #[requires(exp.meta().is_well_formed())]
    #[ensures(|r: &Runner| r.invariant() && r.tick() == 0 && !r.paused() && r.speed() == 1.0)]
    pub fn new(exp: Box<dyn Experiment>, params: ParamValues, seed: u64) -> Runner {
        let mut r = Runner { exp, params, seed, tick: 0, paused: false, speed: 1.0, acc: 0.0 };
        r.exp.reset(&r.params, r.seed);
        r
    }

    pub fn tick(&self) -> u64 {
        self.tick
    }

    pub fn paused(&self) -> bool {
        self.paused
    }

    pub fn speed(&self) -> f64 {
        self.speed
    }

    pub fn seed(&self) -> u64 {
        self.seed
    }

    pub fn params(&self) -> &ParamValues {
        &self.params
    }

    pub fn experiment(&self) -> &dyn Experiment {
        self.exp.as_ref()
    }

    pub fn accumulator(&self) -> f64 {
        self.acc
    }

    /// Account for `real_dt` seconds of wall-clock time and run the ticks it
    /// pays for, at most [`MAX_TICKS_PER_FRAME`]. Returns the ticks run.
    #[requires(real_dt.is_finite() && real_dt >= 0.0)]
    #[ensures(|n: &u32| *n <= MAX_TICKS_PER_FRAME)]
    #[ensures(|n: &u32| !self.paused || *n == 0)]
    #[ensures(|n: &u32| self.tick == old(self.tick) + *n as u64)]
    #[ensures(|_: &u32| self.paused == old(self.paused) && self.invariant())]
    pub fn advance(&mut self, real_dt: f64) -> u32 {
        if self.paused {
            return 0;
        }
        let dt = self.exp.meta().dt;
        let acc = self.acc + real_dt * self.speed;
        // A tiny tolerance so frame times that add up to a whole tick in exact
        // arithmetic also pay for it in floating point.
        let owed = (acc / dt + 1e-9).floor();
        let n = if owed >= MAX_TICKS_PER_FRAME as f64 {
            self.acc = 0.0; // drop the backlog
            MAX_TICKS_PER_FRAME
        } else {
            let n = owed.max(0.0) as u32;
            let rest = acc - n as f64 * dt;
            // Guard the [0, dt) invariant against rounding.
            self.acc = if rest.is_finite() && rest >= 0.0 && rest < dt { rest } else { 0.0 };
            n
        };
        for _ in 0..n {
            self.exp.step(dt);
        }
        self.tick += n as u64;
        n
    }

    /// Run exactly one tick, paused or not.
    #[ensures(|_: &()| self.tick == old(self.tick) + 1)]
    #[ensures(|_: &()| self.paused == old(self.paused) && self.invariant())]
    pub fn step_once(&mut self) {
        self.exp.step(self.exp.meta().dt);
        self.tick += 1;
    }

    #[ensures(|_: &()| self.paused != old(self.paused) && self.tick == old(self.tick))]
    pub fn toggle_pause(&mut self) {
        self.paused = !self.paused;
    }

    #[requires(speed.is_finite() && (SPEED_MIN..=SPEED_MAX).contains(&speed))]
    #[ensures(|_: &()| self.speed == speed && self.invariant())]
    pub fn set_speed(&mut self, speed: f64) {
        self.speed = speed;
    }

    /// Back to tick 0 with the current params and seed. Afterwards the state
    /// equals a freshly built runner's.
    #[ensures(|_: &()| self.tick == 0 && self.acc == 0.0 && self.paused == old(self.paused) && self.invariant())]
    pub fn reset(&mut self) {
        self.exp.reset(&self.params, self.seed);
        self.tick = 0;
        self.acc = 0.0;
    }

    /// Change the seed and reset.
    #[ensures(|_: &()| self.seed == seed && self.tick == 0)]
    pub fn reseed(&mut self, seed: u64) {
        self.seed = seed;
        self.reset();
    }

    /// Change one parameter live. On error nothing changes: neither the
    /// parameters nor the experiment's state.
    #[ensures(|r: &Result<(), ParamError>| self.invariant() && (r.is_err() || self.params.get(key) == Some(value)))]
    #[ensures(|r: &Result<(), ParamError>| r.is_ok() || (self.params == old(self.params.clone()) && self.state_hash() == old(self.state_hash())))]
    pub fn set_param(&mut self, key: &str, value: ParamValue) -> Result<(), ParamError> {
        let mut next = self.params.clone();
        next.set(self.exp.meta().params, key, value)?;
        self.exp.set_param(key, value)?;
        self.params = next;
        Ok(())
    }

    pub fn metrics(&self) -> Vec<Metric> {
        self.exp.metrics()
    }

    /// FNV-1a hash of the experiment's state bits; equal hashes on two
    /// platforms mean bit-identical simulations.
    pub fn state_hash(&self) -> u64 {
        let mut h: u64 = 0xcbf29ce484222325;
        for v in self.exp.state() {
            for b in v.to_bits().to_le_bytes() {
                h ^= b as u64;
                h = h.wrapping_mul(0x100000001b3);
            }
        }
        h
    }

    /// Draw the current state into a fresh grid. `cell_aspect` is a cell's
    /// displayed width / height (about 0.5 for most monospace fonts).
    #[requires(cols > 0 && rows > 0 && cols <= 1024 && rows <= 1024)]
    #[requires((ascii_render::CELL_ASPECT_MIN..=ascii_render::CELL_ASPECT_MAX).contains(&cell_aspect))]
    #[ensures(|g: &CellGrid| g.cols() == cols && g.rows() == rows && g.invariant())]
    pub fn render(&self, cols: usize, rows: usize, mode: Mode, cell_aspect: f64) -> CellGrid {
        let mut grid = CellGrid::new(cols, rows);
        encode(&self.raster(cols, rows, mode, cell_aspect), mode, LIT, &mut grid);
        grid
    }

    /// The pixels `render` turns into cells. A cell has one colour; here each
    /// pixel has its own. Those at [`LIT`] and above are on.
    #[requires(cols > 0 && rows > 0 && cols <= 1024 && rows <= 1024)]
    #[requires((ascii_render::CELL_ASPECT_MIN..=ascii_render::CELL_ASPECT_MAX).contains(&cell_aspect))]
    #[ensures(|r: &Raster| (r.width(), r.height()) == { let (pw, ph) = pixels_per_cell(mode); (cols * pw, rows * ph) })]
    pub fn raster(&self, cols: usize, rows: usize, mode: Mode, cell_aspect: f64) -> Raster {
        let (pw, ph) = pixels_per_cell(mode);
        let mut raster = Raster::new(cols * pw, rows * ph);
        let w = self.exp.meta().world;
        let view = View::fit(w.x_min, w.x_max, w.y_min, w.y_max, cols * pw, rows * ph, pixel_aspect(mode, cell_aspect));
        self.exp.draw(&mut raster, &view);
        raster
    }
}
