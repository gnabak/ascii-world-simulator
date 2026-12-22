//! Wave tank: water seen from above.
//!
//! The height u of the surface follows the damped wave equation
//! u_tt = c²·∇²u − 2γ·u_t, stepped with the leapfrog scheme on a square grid.
//! Walls reflect (no flow through them). With absorbing edges, a hidden margin
//! around the visible tank soaks up what leaves it.

pub mod checks;

use ascii_contracts::{ensures, requires};
use ascii_core::math::{cos, exp};
use ascii_core::{
    Experiment, ExperimentMeta, Metric, ParamError, ParamKind, ParamSpec, ParamValue, ParamValues, Pcg32, WorldRect,
};
use ascii_render::{Raster, Rgb, View};
use std::f64::consts::TAU;

/// Tank size (cm).
pub const WIDTH: f64 = 48.0;
pub const HEIGHT: f64 = 30.0;
/// Grid cell (cm): 8 cells in the shortest wavelength.
pub const H: f64 = 0.25;
/// Hidden cells on each side: 12 cm, half as long again as the longest wave,
/// so that its loss sets in gently and little is thrown back.
const MARGIN: usize = 48;
const NX: usize = (WIDTH / H) as usize + 2 * MARGIN;
const NY: usize = (HEIGHT / H) as usize + 2 * MARGIN;

/// The plane wave starts at x = `SHEET`; the slits are in a wall at `BARRIER`.
const SHEET: f64 = 1.0;
pub const BARRIER: f64 = 14.0;
/// Wall thickness (cm).
const THICK: f64 = 0.5;
/// Where the point sources sit.
pub const SOURCE_X: f64 = 10.0;

/// Depth of the dip under a falling drop, in the drive's units (its plane
/// wave is 1 high).
const DROP: f64 = 6.0;

/// What drives the water, by the `scene` parameter.
pub const DOUBLE_SLIT: usize = 0;
pub const SINGLE_SLIT: usize = 1;
pub const TWO_SOURCES: usize = 2;
pub const ONE_SOURCE: usize = 3;
pub const RAIN: usize = 4;

pub static PARAMS: &[ParamSpec] = &[
    ParamSpec {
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

pub const WALL: Rgb = Rgb::new(200, 160, 110);
pub const SOURCE: Rgb = Rgb::new(255, 120, 90);

/// Water colour for a height squashed to −1 (deep trough) … 1 (high crest).
pub fn water_color(s: f64) -> Rgb {
    let x = (s.clamp(-1.0, 1.0) + 1.0) / 2.0;
    Rgb::new((20.0 + 190.0 * x * x) as u8, (50.0 + 190.0 * x) as u8, (130.0 + 125.0 * x) as u8)
}

/// The experiment: two time levels of the water, and the tank's shape.
pub struct Waves {
    params: ParamValues,
    /// Height at the last two ticks, row by row from the bottom.
    now: Vec<f64>,
    before: Vec<f64>,
    /// 1 for water, 0 for wall. The outermost cells are always wall.
    open: Vec<f64>,
    /// Loss in the absorbing margin per cm travelled.
    sponge: Vec<f64>,
    /// Cells the drive pushes up and down.
    driven: Vec<usize>,
    /// Water cells in a closed tank, which share out what the drive adds.
    /// `None` with absorbing edges.
    closed: Option<usize>,
    /// Phase of the drive (rad), and time (s).
    phase: f64,
    t: f64,
    rng: Pcg32,
    next_drop: f64,
}

/// Position of the centre of cell column or row `i` (cm).
fn centre(i: usize) -> f64 {
    (i as f64 - MARGIN as f64 + 0.5) * H
}

impl Waves {
    /// A tank at the default parameters, for the registry.
    pub fn boxed() -> Box<dyn Experiment> {
        Box::new(Waves::new(&ParamValues::defaults(PARAMS), 0))
    }

    /// A still tank with the given parameters.
    pub fn new(params: &ParamValues, seed: u64) -> Waves {
        let mut e = Waves {
            params: params.clone(),
            now: Vec::new(),
            before: Vec::new(),
            open: Vec::new(),
            sponge: Vec::new(),
            driven: Vec::new(),
            closed: None,
            phase: 0.0,
            t: 0.0,
            rng: Pcg32::new(seed),
            next_drop: 0.0,
        };
        e.reset(params, seed);
        e
    }

    fn scene(&self) -> usize {
        self.params.choice("scene")
    }

    /// Time since the start (s).
    pub fn time(&self) -> f64 {
        self.t
    }

    /// The drive's frequency (Hz): speed over wavelength.
    pub fn frequency(&self) -> f64 {
        self.params.float("c") / self.params.float("wavelength")
    }

    /// The point sources' positions (cm).
    pub fn sources(&self) -> Vec<(f64, f64)> {
        let half = self.params.float("gap") / 2.0;
        match self.scene() {
            TWO_SOURCES => vec![(SOURCE_X, HEIGHT / 2.0 - half), (SOURCE_X, HEIGHT / 2.0 + half)],
            ONE_SOURCE => vec![(SOURCE_X, HEIGHT / 2.0)],
            _ => Vec::new(),
        }
    }

    /// The solid parts of the slit wall, bottom to top (cm). A slit wider
    /// than the spacing joins its neighbour. The wall goes on past the tank's
    /// edge, through the hidden margin.
    fn barrier(&self) -> Vec<(f64, f64)> {
        let (mid, gap, slit) = (HEIGHT / 2.0, self.params.float("gap"), self.params.float("slit"));
        let (outer, inner) = match self.scene() {
            DOUBLE_SLIT => ((gap + slit) / 2.0, (gap - slit) / 2.0),
            SINGLE_SLIT => (slit / 2.0, 0.0),
            _ => return Vec::new(),
        };
        let mut parts = vec![(-HEIGHT, mid - outer), (mid + outer, 2.0 * HEIGHT)];
        if inner > 0.0 {
            parts.insert(1, (mid - inner, mid + inner));
        }
        parts
    }

    /// The cell holding a point of the tank.
    #[requires((0.0..=WIDTH).contains(&x) && (0.0..=HEIGHT).contains(&y))]
    #[ensures(|i: &usize| *i < NX * NY)]
    fn cell(x: f64, y: f64) -> usize {
        (MARGIN + (y / H) as usize) * NX + MARGIN + (x / H) as usize
    }

    /// Water height at a point of the tank (0 inside a wall).
    #[requires((0.0..=WIDTH).contains(&x) && (0.0..=HEIGHT).contains(&y))]
    pub fn height(&self, x: f64, y: f64) -> f64 {
        self.now[Waves::cell(x, y)]
    }

    /// True if (x, y) is inside a wall.
    #[requires((0.0..=WIDTH).contains(&x) && (0.0..=HEIGHT).contains(&y))]
    pub fn is_wall(&self, x: f64, y: f64) -> bool {
        self.open[Waves::cell(x, y)] == 0.0
    }

    /// Energy of the leapfrog scheme, in units of height² · cm²/s². Without
    /// drive, damping or absorbing edges it is constant up to rounding.
    #[ensures(|e: &f64| e.is_finite())]
    pub fn energy(&self) -> f64 {
        let (c, dt) = (self.params.float("c"), META.dt);
        let (mut kinetic, mut stretch) = (0.0, 0.0);
        for i in NX..NX * (NY - 1) {
            let v = self.now[i] - self.before[i];
            kinetic += v * v;
            for j in [i + 1, i + NX] {
                let both = self.open[i] * self.open[j];
                stretch += both * (self.now[j] - self.now[i]) * (self.before[j] - self.before[i]);
            }
        }
        0.5 * (kinetic * H * H / (dt * dt) + stretch * c * c)
    }

    /// A drop falls at (x, y): a dip with a raised rim that adds no water.
    #[requires((0.0..=WIDTH).contains(&x) && (0.0..=HEIGHT).contains(&y))]
    pub fn splash(&mut self, x: f64, y: f64) {
        let mut dips = Vec::new();
        for j in 0..NY {
            for i in 0..NX {
                let q = ((centre(i) - x).powi(2) + (centre(j) - y).powi(2)) / (2.0 * 0.7 * 0.7);
                let k = j * NX + i;
                if q < 20.0 && self.open[k] == 1.0 {
                    dips.push((k, -DROP * (1.0 - q) * exp(-q)));
                }
            }
        }
        // Next to a wall part of the rim is missing: spread the difference.
        let extra = dips.iter().map(|d| d.1).sum::<f64>() / dips.len().max(1) as f64;
        for (k, dip) in dips {
            self.now[k] += dip - extra;
            self.before[k] += dip - extra;
        }
    }

    /// Builds the walls, the absorbing margin and the drive for the current
    /// parameters.
    fn build(&mut self) {
        let absorb = self.params.choice("edges") == 0;
        let n = NX * NY;
        self.open = vec![0.0; n];
        self.sponge = vec![0.0; n];
        self.driven.clear();
        let barrier = self.barrier();
        let in_barrier = |x: f64, y: f64| {
            (x - BARRIER).abs() < THICK / 2.0 && barrier.iter().any(|(y0, y1)| (*y0..*y1).contains(&y))
        };
        for j in 1..NY - 1 {
            for i in 1..NX - 1 {
                let (x, y) = (centre(i), centre(j));
                // How far outside the visible tank (cm).
                let out = (-x).max(x - WIDTH).max(-y).max(y - HEIGHT).max(0.0);
                let k = j * NX + i;
                self.open[k] = if in_barrier(x, y) || (out > 0.0 && !absorb) { 0.0 } else { 1.0 };
                self.sponge[k] = (out / (MARGIN as f64 * H)).powi(3);
                if matches!(self.scene(), DOUBLE_SLIT | SINGLE_SLIT) && (x - SHEET - H / 2.0).abs() < H / 2.0 {
                    self.driven.push(k);
                }
            }
        }
        // At the slider's steps a point source sits on a corner of the grid.
        // It drives the four cells around it, so its waves are centred on it.
        for (x, y) in self.sources() {
            let (a, b) = (H / 2.0, -H / 2.0);
            self.driven.extend([(a, a), (a, b), (b, a), (b, b)].map(|d| Waves::cell(x + d.0, y + d.1)));
        }
        let open = &self.open;
        self.driven.retain(|&k| open[k] == 1.0);
        self.closed = (!absorb).then(|| self.open.iter().filter(|o| **o == 1.0).count());
    }

    /// One leapfrog step. Stable while a wave crosses less than 1/√2 of a
    /// cell per step; the margin's pull tightens that a little, but
    /// even the fastest waves, c = 40, stay inside (3.58, limit 4).
    #[requires(dt > 0.0 && self.params.float("c") * dt / H < std::f64::consts::FRAC_1_SQRT_2)]
    fn advance(&mut self, dt: f64) {
        let (c, damping) = (self.params.float("c"), self.params.float("damping"));
        let k2 = (c * dt / H).powi(2);
        // A line source of strength 2cω/h sends out waves about 1 high (up to a
        // fifth more at 2 cm, where the grid is coarse, and less at 8 cm); a point source is set to give
        // about 0.7 one wavelength away, from four cells.
        let omega = TAU * self.frequency();
        let push = if self.sources().is_empty() { 2.0 * c * omega / H } else { 2.25 * c * c / (H * H) };
        // Pushing at the phase halfway through the step makes the pushes add up
        // to a pure wave; from the start of the step they would also lift it.
        let kick = push * dt * dt * cos(self.phase + 0.5 * omega * dt);
        // In a closed tank the drive only moves water: what it adds in one
        // place is drawn evenly from the whole tank, or the level would rise.
        let ebb = self.closed.map_or(0.0, |cells| kick * self.driven.len() as f64 / cells as f64);
        let (u, o) = (&self.now, &self.open);
        for i in NX..NX * (NY - 1) {
            if o[i] == 0.0 {
                continue;
            }
            // Flow from each neighbour, none from a wall.
            let (l, r, d, a, h) = (i - 1, i + 1, i - NX, i + NX, u[i]);
            let flow = o[l] * (u[l] - h) + o[r] * (u[r] - h) + o[d] * (u[d] - h) + o[a] * (u[a] - h);
            // The margin slows the water down and pulls it back to level 0:
            // u_tt + 2σu_t + σ²u. Without the pull, rain would raise the level.
            let soak = c * self.sponge[i] * dt;
            let g = damping * dt + soak;
            let next = (2.0 * h - (1.0 - g) * self.before[i] + k2 * flow - soak * soak * h - ebb) / (1.0 + g);
            // Drop the vanishing front of a wave: denormal numbers are slow.
            self.before[i] = if next < 1e-30 && next > -1e-30 { 0.0 } else { next };
        }
        std::mem::swap(&mut self.now, &mut self.before);
        for &i in &self.driven {
            self.now[i] += kick / (1.0 + damping * dt);
        }
        self.phase = (self.phase + omega * dt).rem_euclid(TAU);
        self.t += dt;
    }
}

/// Squashes a height to −1 … 1 so faint far waves still show.
fn squash(u: f64) -> f64 {
    u / (u.abs() + 0.2)
}

impl Experiment for Waves {
    fn meta(&self) -> &'static ExperimentMeta {
        &META
    }

    fn reset(&mut self, params: &ParamValues, seed: u64) {
        self.params = params.clone();
        self.now = vec![0.0; NX * NY];
        self.before = vec![0.0; NX * NY];
        self.build();
        self.phase = 0.0;
        self.t = 0.0;
        self.rng = Pcg32::new(seed);
        self.next_drop = 0.0;
    }

    /// Wavelength, speed, damping and rain change the moving water; the
    /// others change the tank, so the water starts again from rest.
    fn set_param(&mut self, key: &str, value: ParamValue) -> Result<(), ParamError> {
        self.params.set(PARAMS, key, value)?;
        if matches!(key, "scene" | "gap" | "slit" | "edges") {
            self.now.fill(0.0);
            self.before.fill(0.0);
            self.build();
            self.phase = 0.0;
        }
        Ok(())
    }

    fn step(&mut self, dt: f64) {
        self.advance(dt);
        let rate = self.params.float("rain");
        if self.scene() == RAIN && rate > 0.0 {
            self.next_drop -= dt * rate;
            if self.next_drop <= 0.0 {
                let (x, y) = (self.rng.range(0.0, WIDTH), self.rng.range(0.0, HEIGHT));
                self.splash(x, y);
                // One drop per 1/rate seconds on average, unevenly spaced.
                self.next_drop += self.rng.range(0.5, 1.5);
            }
        }
    }

    fn draw(&self, raster: &mut Raster, view: &View) {
        let (left, top) = view.to_px(0.0, HEIGHT);
        for py in 0..raster.height() {
            for px in 0..raster.width() {
                let (cx, cy) = (px as f64 + 0.5, py as f64 + 0.5);
                let (x, y) = ((cx - left) / view.scale_x(), HEIGHT - (cy - top) / view.scale_y());
                if !(0.0..=WIDTH).contains(&x) || !(0.0..=HEIGHT).contains(&y) {
                    continue;
                }
                if self.is_wall(x, y) {
                    raster.plot(cx, cy, 1.0, Some(WALL));
                    continue;
                }
                // Still water is a faint 0.2; only crests pass the 0.5 that
                // braille and half-block show.
                let s = squash(self.height(x, y));
                let v = if s > 0.0 { 0.2 + 0.8 * s } else { 0.2 * (1.0 + s) };
                raster.plot(cx, cy, v as f32, Some(water_color(s)));
            }
        }
        // The wall can be thinner than a pixel, so it is also drawn as a line.
        for (y0, y1) in self.barrier() {
            let (a, b) = (view.to_px(BARRIER, y0.max(0.0)), view.to_px(BARRIER, y1.min(HEIGHT)));
            raster.stroke(a.0, a.1, b.0, b.1, 1.0, Some(WALL));
        }
        for (x, y) in self.sources() {
            let (cx, cy) = view.to_px(x, y);
            let r = |scale: f64| (0.5 * scale).max(0.75);
            raster.ellipse(cx, cy, r(view.scale_x()), r(view.scale_y()), 1.0, 1.0, Some(SOURCE));
        }
    }

    fn metrics(&self) -> Vec<Metric> {
        let mut m = vec![Metric { name: "t", value: self.t, unit: "s" }];
        if self.scene() != RAIN {
            m.push(Metric { name: "frequency", value: self.frequency(), unit: "Hz" });
        }
        m.push(Metric { name: "energy", value: self.energy(), unit: "" });
        m
    }

    fn state(&self) -> Vec<f64> {
        let mut v = vec![self.phase, self.t, self.next_drop];
        v.extend(&self.now);
        v.extend(&self.before);
        v
    }

    fn invariant(&self) -> bool {
        self.now.iter().zip(&self.open).all(|(u, o)| u.is_finite() && (*o == 1.0 || *u == 0.0))
    }
}
