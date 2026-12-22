//! Reaction-diffusion: the Gray-Scott model.
//!
//! Two chemicals share a dish that wraps round at its edges. Food u is fed
//! in, v eats it (u + 2v → 3v) and dies off, and u spreads twice as fast:
//!
//! u_t = ∇²u − u·v² + F·(1 − u),  v_t = ½·∇²v + u·v² − (F + k)·v
//!
//! Small changes of the feed rate F and the kill rate k decide between
//! dividing spots, mazes and coral.

pub mod checks;

use ascii_contracts::ensures;
use ascii_core::math::sqrt;
use ascii_core::{
    Experiment, ExperimentMeta, Metric, ParamError, ParamKind, ParamSpec, ParamValue, ParamValues, Pcg32, WorldRect,
};
use ascii_render::{Raster, Rgb, View};

/// Dish size in cells.
pub const NX: usize = 192;
pub const NY: usize = 120;
/// Row length in memory: one extra cell on each side holds a copy of the
/// opposite edge.
const W: usize = NX + 2;

/// v above this counts as covered, and is lit in braille and half-block.
pub const COVERED: f64 = 0.15;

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

/// Colour from no v (dark blue-green) through orange to a lot (cream).
pub fn color(s: f64) -> Rgb {
    let s = s.clamp(0.0, 1.0);
    Rgb::new((25.0 + 230.0 * sqrt(s)) as u8, (60.0 + 160.0 * s) as u8, (75.0 + 90.0 * s * s) as u8)
}

/// The experiment: both chemicals in every cell.
pub struct Reaction {
    params: ParamValues,
    u: Vec<f64>,
    v: Vec<f64>,
    /// The next step is written here, then swapped in.
    next_u: Vec<f64>,
    next_v: Vec<f64>,
    steps: u64,
    seed: u64,
}

/// Row `y` in memory.
fn row(c: &[f64], y: usize) -> &[f64; W] {
    c[y * W..(y + 1) * W].try_into().expect("a whole row")
}

/// Index of a cell of the dish.
fn at(x: usize, y: usize) -> usize {
    (y + 1) * W + x + 1
}

impl Reaction {
    /// The dish at the default parameters, for the registry.
    pub fn boxed() -> Box<dyn Experiment> {
        Box::new(Reaction::new(&ParamValues::defaults(PARAMS), 0))
    }

    pub fn new(params: &ParamValues, seed: u64) -> Reaction {
        let empty = Vec::new;
        let mut e = Reaction {
            params: params.clone(),
            u: empty(),
            v: empty(),
            next_u: empty(),
            next_v: empty(),
            steps: 0,
            seed,
        };
        e.reset(params, seed);
        e
    }

    /// Feed and kill rate in use.
    pub fn rates(&self) -> (f64, f64) {
        let custom = (self.params.float("feed"), self.params.float("kill"));
        PATTERNS.get(self.params.choice("pattern")).copied().unwrap_or(custom)
    }

    /// Steps since the start.
    pub fn steps(&self) -> u64 {
        self.steps
    }

    /// Both chemicals in cell (x, y), with x < NX and y < NY.
    pub fn cell(&self, x: usize, y: usize) -> (f64, f64) {
        (self.u[at(x % NX, y % NY)], self.v[at(x % NX, y % NY)])
    }

    /// Share of the dish where v is above [`COVERED`].
    #[ensures(|c: &f64| (0.0..=1.0).contains(c))]
    pub fn cover(&self) -> f64 {
        let n = (0..NY).flat_map(|y| (0..NX).map(move |x| at(x, y))).filter(|i| self.v[*i] > COVERED).count();
        n as f64 / (NX * NY) as f64
    }

    /// Copies each edge of the dish next to the opposite one.
    fn wrap(&mut self) {
        for c in [&mut self.u, &mut self.v] {
            for y in 1..=NY {
                c[y * W] = c[y * W + NX];
                c[y * W + NX + 1] = c[y * W + 1];
            }
            c.copy_within(NY * W..(NY + 1) * W, 0);
            c.copy_within(W..2 * W, (NY + 1) * W);
        }
    }

    /// One step of the equations, with the usual nine-cell ∇².
    fn advance(&mut self) {
        self.wrap();
        let (feed, kill) = self.rates();
        for y in 1..=NY {
            // Rows cut to one length let the compiler drop bounds checks.
            let [ud, u, ua] = [y - 1, y, y + 1].map(|y| row(&self.u, y));
            let [vd, v, va] = [y - 1, y, y + 1].map(|y| row(&self.v, y));
            let next_u: &mut [f64; W] = (&mut self.next_u[y * W..(y + 1) * W]).try_into().expect("a row");
            let next_v: &mut [f64; W] = (&mut self.next_v[y * W..(y + 1) * W]).try_into().expect("a row");
            for i in 1..=NX {
                let spread_u = 0.2 * (u[i - 1] + u[i + 1] + ud[i] + ua[i])
                    + 0.05 * (ud[i - 1] + ud[i + 1] + ua[i - 1] + ua[i + 1])
                    - u[i];
                let spread_v = 0.2 * (v[i - 1] + v[i + 1] + vd[i] + va[i])
                    + 0.05 * (vd[i - 1] + vd[i + 1] + va[i - 1] + va[i + 1])
                    - v[i];
                // No more is eaten than there is, so u never falls below 0.
                let food = u[i] + spread_u;
                let eaten = (u[i] * v[i] * v[i]).min(food);
                next_u[i] = food - eaten + feed * (1.0 - u[i]);
                let w = v[i] + 0.5 * spread_v + eaten - (feed + kill) * v[i];
                // Denormal numbers are slow.
                next_v[i] = if w < 1e-30 { 0.0 } else { w };
            }
        }
        std::mem::swap(&mut self.u, &mut self.next_u);
        std::mem::swap(&mut self.v, &mut self.next_v);
        self.steps += 1;
    }
}

impl Experiment for Reaction {
    fn meta(&self) -> &'static ExperimentMeta {
        &META
    }

    /// Food everywhere, and `blobs` round drops of v at places set by the
    /// seed. A drop is slightly uneven: a perfectly even one can settle into
    /// a ring that never divides.
    fn reset(&mut self, params: &ParamValues, seed: u64) {
        self.params = params.clone();
        self.seed = seed;
        self.steps = 0;
        let n = W * (NY + 2);
        (self.u, self.v) = (vec![1.0; n], vec![0.0; n]);
        (self.next_u, self.next_v) = (vec![1.0; n], vec![0.0; n]);
        let mut rng = Pcg32::new(seed);
        for _ in 0..params.int("blobs") {
            let (cx, cy, r) = (rng.range(0.0, NX as f64), rng.range(0.0, NY as f64), rng.range(3.0, 4.0));
            // Every cell whose centre is within r of the drop's.
            for y in (cy - r).floor() as i64..=(cy + r) as i64 {
                for x in (cx - r).floor() as i64..=(cx + r) as i64 {
                    let (ox, oy) = (x as f64 + 0.5 - cx, y as f64 + 0.5 - cy);
                    if ox * ox + oy * oy <= r * r {
                        let i = at(x.rem_euclid(NX as i64) as usize, y.rem_euclid(NY as i64) as usize);
                        (self.u[i], self.v[i]) = (0.5, rng.range(0.3, 0.5));
                    }
                }
            }
        }
    }

    /// The feed and kill sliders act on the dish as it is. Another pattern or
    /// number of drops starts over: most patterns die if the rates jump to
    /// another's.
    fn set_param(&mut self, key: &str, value: ParamValue) -> Result<(), ParamError> {
        self.params.set(PARAMS, key, value)?;
        if matches!(key, "pattern" | "blobs") {
            self.reset(&self.params.clone(), self.seed);
        }
        Ok(())
    }

    /// Takes `rate` steps. The model has its own unit of time, so `dt` only
    /// marks the tick.
    fn step(&mut self, _dt: f64) {
        for _ in 0..self.params.int("rate") {
            self.advance();
        }
    }

    fn draw(&self, raster: &mut Raster, view: &View) {
        let (left, top) = view.to_px(0.0, NY as f64);
        for py in 0..raster.height() {
            for px in 0..raster.width() {
                let (cx, cy) = (px as f64 + 0.5, py as f64 + 0.5);
                let (x, y) = ((cx - left) / view.scale_x(), (cy - top) / view.scale_y());
                if !(0.0..NX as f64).contains(&x) || !(0.0..NY as f64).contains(&y) {
                    continue;
                }
                let s = self.v[at(x as usize, NY - 1 - y as usize)] / (2.0 * COVERED);
                raster.plot(cx, cy, s.min(1.0) as f32, Some(color(s)));
            }
        }
    }

    fn metrics(&self) -> Vec<Metric> {
        let (feed, kill) = self.rates();
        vec![
            Metric { name: "steps", value: self.steps as f64, unit: "" },
            Metric { name: "feed", value: feed, unit: "" },
            Metric { name: "kill", value: kill, unit: "" },
            Metric { name: "covered", value: 100.0 * self.cover(), unit: "%" },
        ]
    }

    fn state(&self) -> Vec<f64> {
        let mut s = vec![self.steps as f64];
        for y in 0..NY {
            s.extend(&self.u[at(0, y)..at(0, y) + NX]);
            s.extend(&self.v[at(0, y)..at(0, y) + NX]);
        }
        s
    }

    fn invariant(&self) -> bool {
        // v stays below 1 in practice (the highest found is 0.99); 1.2 leaves
        // room.
        self.u.iter().all(|u| (0.0..=1.0 + 1e-9).contains(u)) && self.v.iter().all(|v| (0.0..=1.2).contains(v))
    }
}
