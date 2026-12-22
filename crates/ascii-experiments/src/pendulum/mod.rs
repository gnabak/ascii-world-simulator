//! Double pendulum (spec: "First experiments / Double pendulum").
//!
//! The main run plus up to 8 "ghost" copies whose upper angle starts nudged
//! by a tiny offset, all stepped with the chosen integrator. Chaos shows as
//! the ghosts drifting away from the main run; the HUD reports energy, its
//! drift from the start and the largest angle gap. The lower bob of the main
//! run leaves a fading trail. Physics is in [`physics`]; the start depends
//! only on the parameters (the seed is not used).
//!
//! Comparison mode (`versus`) splits the screen: the same start under two
//! integrators, `method` on the left and `versus` on the right, without
//! ghosts. The HUD then shows each side's energy drift, and `gap` is the angle
//! gap between the two sides.

pub mod checks;
pub mod physics;

use ascii_contracts::{ensures, requires};
use ascii_core::math::cos;
use ascii_core::{
    Experiment, ExperimentMeta, Metric, ParamError, ParamKind, ParamSpec, ParamValue, ParamValues, WorldRect,
};
use ascii_render::{Raster, Rgb, View};
use physics::{Integrator, State, System};
use std::collections::VecDeque;

/// Integrator choices, in the order of the `method` parameter's options.
pub const METHODS: [(&str, Integrator); 4] = [
    ("rk4", Integrator::Rk4),
    ("verlet", Integrator::Verlet),
    ("symplectic-euler", Integrator::SymplecticEuler),
    ("euler", Integrator::Euler),
];

/// HUD names of each side's energy drift in comparison mode, in the order of
/// [`METHODS`].
const LEFT_DRIFT: [&str; 4] =
    ["left (rk4) drift", "left (verlet) drift", "left (symplectic-euler) drift", "left (euler) drift"];
const RIGHT_DRIFT: [&str; 4] =
    ["right (rk4) drift", "right (verlet) drift", "right (symplectic-euler) drift", "right (euler) drift"];

/// Ghost offsets (rad) for the `nudge` parameter.
const NUDGES: [f64; 4] = [1e-12, 1e-9, 1e-6, 1e-3];

/// Most ghost copies.
pub const MAX_GHOSTS: usize = 8;

/// Trail length in steps (3 s at 240 Hz).
pub const TRAIL: usize = 720;

/// Most substeps per tick (see [`Pendulum::substeps`]).
pub const MAX_SUBSTEPS: usize = 8;

/// Reference for the stiffness proxy in [`Pendulum::substeps`]: just above
/// its value at the defaults (0.018456), so the defaults take exactly one
/// substep.
pub const PROXY_REF: f64 = 0.0185;

/// Slider ranges. Their stiff corners (light upper bob under a heavy lower
/// one, short rods, strong gravity) are too fast for one 1/240 s step even
/// with RK4, so [`Pendulum::substeps`] splits each tick there. Damping is
/// capped so the symplectic schemes' explicit damping kick stays dissipative:
/// dt·d·λmax(M⁻¹) ≤ 0.05 over these ranges (the limit is 2).
pub static PARAMS: &[ParamSpec] = &[
    ParamSpec {
        key: "m1",
        label: "Upper mass",
        unit: "kg",
        kind: ParamKind::Float { min: 0.5, max: 3.0, step: 0.1, default: 1.0 },
    },
    ParamSpec {
        key: "m2",
        label: "Lower mass",
        unit: "kg",
        kind: ParamKind::Float { min: 0.5, max: 3.0, step: 0.1, default: 1.0 },
    },
    ParamSpec {
        key: "l1",
        label: "Upper rod",
        unit: "m",
        kind: ParamKind::Float { min: 0.5, max: 2.0, step: 0.05, default: 1.0 },
    },
    ParamSpec {
        key: "l2",
        label: "Lower rod",
        unit: "m",
        kind: ParamKind::Float { min: 0.5, max: 2.0, step: 0.05, default: 1.0 },
    },
    ParamSpec {
        key: "g",
        label: "Gravity",
        unit: "m/s²",
        kind: ParamKind::Float { min: 0.0, max: 20.0, step: 0.01, default: 9.81 },
    },
    ParamSpec {
        key: "d",
        label: "Damping",
        unit: "N·m·s",
        kind: ParamKind::Float { min: 0.0, max: 0.5, step: 0.01, default: 0.0 },
    },
    ParamSpec {
        key: "a1",
        label: "Start angle 1",
        unit: "°",
        kind: ParamKind::Float { min: -180.0, max: 180.0, step: 1.0, default: 120.0 },
    },
    ParamSpec {
        key: "a2",
        label: "Start angle 2",
        unit: "°",
        kind: ParamKind::Float { min: -180.0, max: 180.0, step: 1.0, default: 120.0 },
    },
    ParamSpec {
        key: "method",
        label: "Integrator",
        unit: "",
        kind: ParamKind::Choice { options: &["rk4", "verlet", "symplectic-euler", "euler"], default: 0 },
    },
    ParamSpec {
        key: "ghosts",
        label: "Ghosts",
        unit: "",
        kind: ParamKind::Int { min: 0, max: MAX_GHOSTS as i64, default: 2 },
    },
    ParamSpec {
        key: "nudge",
        label: "Ghost offset",
        unit: "rad",
        kind: ParamKind::Choice { options: &["1e-12", "1e-9", "1e-6", "1e-3"], default: 1 },
    },
    ParamSpec {
        key: "versus",
        label: "Compare with",
        unit: "",
        kind: ParamKind::Choice { options: &["off", "rk4", "verlet", "symplectic-euler", "euler"], default: 0 },
    },
];

/// Drawn in units of the total rod length, pivot at the origin.
pub static META: ExperimentMeta = ExperimentMeta {
    id: "pendulum",
    title: "Double pendulum",
    blurb: "Two rods, one hinge, chaos: ghost copies nudged by a billionth of a radian drift away.",
    params: PARAMS,
    dt: 1.0 / 240.0,
    world: WorldRect { x_min: -1.15, x_max: 1.15, y_min: -1.15, y_max: 1.15 },
};

/// Rods and pivot of the main run.
pub const ROD: Rgb = Rgb::new(200, 205, 214);
/// Upper bob of the main run.
pub const BOB1: Rgb = Rgb::new(120, 220, 170);
/// Lower bob of the main run: yellow, so it stands out on the muted
/// trail it draws.
pub const BOB2: Rgb = Rgb::new(255, 225, 90);
/// Line between the two halves in comparison mode.
const DIVIDER: Rgb = Rgb::new(42, 47, 54);
/// Ghost colours, in order.
pub const GHOSTS: [Rgb; 4] =
    [Rgb::new(110, 140, 200), Rgb::new(170, 120, 190), Rgb::new(110, 160, 160), Rgb::new(160, 150, 110)];

/// Trail colour at age `age` (0 oldest, 1 newest): a muted clay that fades to
/// a dim warm grey, so the trail stays behind the rods and bobs.
pub fn trail_color(age: f32) -> Rgb {
    Rgb::new((52.0 + 113.0 * age) as u8, (46.0 + 49.0 * age) as u8, (45.0 + 27.0 * age) as u8)
}

/// One pendulum: its state, and whether it blew up (then it stays frozen).
#[derive(Clone, Copy, Debug)]
struct Run {
    s: State,
    diverged: bool,
}

/// The experiment: constants, integrator, the main run and its ghosts.
pub struct Pendulum {
    params: ParamValues,
    sys: System,
    how: Integrator,
    /// In comparison mode, the right side's index in [`METHODS`].
    versus: Option<usize>,
    /// Main run first, then the ghosts; in comparison mode, left then right.
    runs: Vec<Run>,
    /// Main run's energy when the run (or the constants) last changed.
    e0: f64,
    /// The same for the right side in comparison mode, otherwise 0. After a
    /// live change the two sides no longer have equal energies.
    right_e0: f64,
    /// Lower bob of the main run, oldest first, in metres.
    trail: VecDeque<(f64, f64)>,
    /// The right side's trail in comparison mode, otherwise empty.
    right_trail: VecDeque<(f64, f64)>,
}

fn system_from(p: &ParamValues) -> System {
    System {
        m1: p.float("m1"),
        m2: p.float("m2"),
        l1: p.float("l1"),
        l2: p.float("l2"),
        g: p.float("g"),
        damping: p.float("d"),
    }
}

impl Pendulum {
    /// A pendulum at the default parameters, for the registry.
    pub fn boxed() -> Box<dyn Experiment> {
        Box::new(Pendulum::new(&ParamValues::defaults(PARAMS)))
    }

    /// A pendulum reset to `params`.
    pub fn new(params: &ParamValues) -> Pendulum {
        let mut e = Pendulum::empty();
        e.reset(params, 0);
        e
    }

    /// Points in the main run's trail (one per tick, at most [`TRAIL`]).
    pub fn trail_len(&self) -> usize {
        self.trail.len()
    }

    pub(crate) fn empty() -> Pendulum {
        let params = ParamValues::defaults(PARAMS);
        Pendulum {
            sys: system_from(&params),
            how: Integrator::Rk4,
            versus: None,
            runs: vec![Run { s: State::at_rest(0.0, 0.0), diverged: false }],
            e0: 0.0,
            right_e0: 0.0,
            trail: VecDeque::new(),
            right_trail: VecDeque::new(),
            params,
        }
    }

    /// The current physical constants.
    pub fn system(&self) -> System {
        self.sys
    }

    /// The main run's state.
    pub fn main(&self) -> State {
        self.runs[0].s
    }

    /// Every run's state, main first.
    pub fn runs(&self) -> impl Iterator<Item = State> + '_ {
        self.runs.iter().map(|r| r.s)
    }

    /// How many ghost runs there are (0 to [`MAX_GHOSTS`]; none in comparison
    /// mode).
    pub fn ghost_count(&self) -> usize {
        if self.versus.is_some() { 0 } else { self.runs.len() - 1 }
    }

    /// How many runs blew up and froze.
    pub fn diverged(&self) -> usize {
        self.runs.iter().filter(|r| r.diverged).count()
    }

    /// The main run's energy (J).
    pub fn energy(&self) -> f64 {
        self.sys.energy(&self.main())
    }

    /// Energy now against the start, as a percentage of the start energy (or
    /// of a millionth of the system's energy scale, near zero energy).
    pub fn drift_percent(&self) -> f64 {
        self.drift_of(&self.main(), self.e0)
    }

    /// The right side's energy drift in comparison mode, as in
    /// [`Pendulum::drift_percent`] but against its own start.
    pub fn right_drift_percent(&self) -> Option<f64> {
        self.versus.map(|_| self.drift_of(&self.runs[1].s, self.right_e0))
    }

    /// Measure energy drift from the current states on.
    fn rebase(&mut self) {
        self.e0 = self.energy();
        self.right_e0 = if self.versus.is_some() { self.sys.energy(&self.runs[1].s) } else { 0.0 };
    }

    fn drift_of(&self, s: &State, e0: f64) -> f64 {
        (self.sys.energy(s) - e0) / e0.abs().max(1e-6 * self.energy_scale()) * 100.0
    }

    /// Largest angle difference (rad, wrapped to [0, π]) between the main run
    /// and any ghost (or between the two sides in comparison mode), over both
    /// angles; 0 without ghosts.
    #[ensures(|g: &f64| (0.0..=std::f64::consts::PI + 1e-12).contains(g))]
    pub fn gap(&self) -> f64 {
        let m = self.main();
        let wrap = |a: f64, b: f64| {
            let d = (a - b).rem_euclid(std::f64::consts::TAU);
            d.min(std::f64::consts::TAU - d)
        };
        self.runs[1..].iter().map(|r| wrap(r.s.theta1, m.theta1).max(wrap(r.s.theta2, m.theta2))).fold(0.0, f64::max)
    }

    /// Both bobs in world units (fractions of the total rod length).
    pub fn bob_positions(&self, s: &State) -> ((f64, f64), (f64, f64)) {
        let k = 1.0 / (self.sys.l1 + self.sys.l2);
        let ((x1, y1), (x2, y2)) = self.sys.positions(s);
        ((x1 * k, y1 * k), (x2 * k, y2 * k))
    }

    /// Integration substeps per 1/240 s tick: 1 at the default constants (so
    /// the spec's acceptance numbers are measured at exactly dt = 1/240 s),
    /// more where the system is stiffer. The stiffness proxy is
    /// dt·√(g / min(l1, l2))·√((m1 + m2) / m1), divided by [`PROXY_REF`] and
    /// raised to the power 1.5 (as r·√r: only correctly rounded operations,
    /// so the CLI and the browser agree). Over the slider corners this keeps
    /// RK4's 60 s energy drift under 0.011% with at most [`MAX_SUBSTEPS`].
    /// Small moves off the defaults (g ≥ 9.86, or m1 = 0.9) already take 2.
    #[ensures(|n: &usize| (1..=MAX_SUBSTEPS).contains(n))]
    pub fn substeps(&self) -> usize {
        let s = &self.sys;
        let proxy = META.dt * (s.g / s.l1.min(s.l2)).sqrt() * ((s.m1 + s.m2) / s.m1).sqrt();
        let r = proxy / PROXY_REF;
        ((r * r.sqrt()).ceil() as usize).clamp(1, MAX_SUBSTEPS)
    }

    /// 2·g·((m1+m2)·l1 + m2·l2): the energy of both rods pointing straight up.
    fn energy_scale(&self) -> f64 {
        (2.0 * self.sys.g * ((self.sys.m1 + self.sys.m2) * self.sys.l1 + self.sys.m2 * self.sys.l2)).max(1e-9)
    }

    /// Momenta that give angular velocities `w` at these angles.
    #[requires(sys.is_valid() && w.iter().all(|v| v.is_finite()))]
    #[ensures(|p: &[f64; 2]| {
        let back = sys.dh_dp(&State { theta1, theta2, p1: p[0], p2: p[1] });
        (0..2).all(|i| (back[i] - w[i]).abs() <= 1e-9 * (1.0 + w[i].abs()))
    })]
    fn momenta(sys: &System, theta1: f64, theta2: f64, w: [f64; 2]) -> [f64; 2] {
        let a = (sys.m1 + sys.m2) * sys.l1 * sys.l1;
        let b = sys.m2 * sys.l2 * sys.l2;
        let c = sys.m2 * sys.l1 * sys.l2 * cos(theta1 - theta2);
        [a * w[0] + c * w[1], c * w[0] + b * w[1]]
    }

    fn draw_bob(&self, raster: &mut Raster, view: &View, at: (f64, f64), mass: f64, value: f32, c: Rgb) {
        let r = 0.035 * mass.sqrt();
        raster.ellipse(at.0, at.1, r * view.scale_x(), r * view.scale_y(), value, 0.6, Some(c));
    }

    /// A ghost: dimmer than the main run, and drawn underneath it.
    fn draw_ghost(&self, raster: &mut Raster, view: &View, s: &State, c: Rgb) {
        let (b1, b2) = self.bob_positions(s);
        let (pivot, b1, b2) = (view.to_px(0.0, 0.0), view.to_px(b1.0, b1.1), view.to_px(b2.0, b2.1));
        raster.stroke(pivot.0, pivot.1, b1.0, b1.1, 0.6, Some(c));
        raster.stroke(b1.0, b1.1, b2.0, b2.1, 0.6, Some(c));
        self.draw_bob(raster, view, b2, self.sys.m2, 0.7, c);
    }

    /// One pendulum with its trail, `shift` pixels to the right of where
    /// `view` puts it.
    fn draw_run(&self, raster: &mut Raster, view: &View, shift: f64, s: &State, trail: &VecDeque<(f64, f64)>) {
        let k = 1.0 / (self.sys.l1 + self.sys.l2);
        let px = |(x, y): (f64, f64)| {
            let (px, py) = view.to_px(x, y);
            (px + shift, py)
        };
        // Newer is brighter (colour), all above the 0.5 threshold so braille
        // and half-block modes show it too.
        let n = trail.len();
        for (i, (a, b)) in trail.iter().zip(trail.iter().skip(1)).enumerate() {
            let age = (i + 1) as f32 / n.max(1) as f32;
            let (a, b) = (px((a.0 * k, a.1 * k)), px((b.0 * k, b.1 * k)));
            raster.stroke(a.0, a.1, b.0, b.1, 0.55 + 0.35 * age, Some(trail_color(age)));
        }
        let (b1, b2) = self.bob_positions(s);
        let (pivot, b1, b2) = (px((0.0, 0.0)), px(b1), px(b2));
        raster.line(pivot.0, pivot.1, b1.0, b1.1, 1.0, Some(ROD));
        raster.line(b1.0, b1.1, b2.0, b2.1, 1.0, Some(ROD));
        self.draw_bob(raster, view, b1, self.sys.m1, 1.0, BOB1);
        self.draw_bob(raster, view, b2, self.sys.m2, 1.0, BOB2);
        raster.ellipse(pivot.0, pivot.1, 0.015 * view.scale_x(), 0.015 * view.scale_y(), 1.0, 1.0, Some(ROD));
    }
}

impl Experiment for Pendulum {
    fn meta(&self) -> &'static ExperimentMeta {
        &META
    }

    fn reset(&mut self, params: &ParamValues, _seed: u64) {
        self.params = params.clone();
        self.sys = system_from(params);
        self.how = METHODS[params.choice("method").min(METHODS.len() - 1)].1;
        let (a1, a2) = (params.float("a1").to_radians(), params.float("a2").to_radians());
        let nudge = NUDGES[params.choice("nudge").min(NUDGES.len() - 1)];
        let ghosts = (params.int("ghosts").clamp(0, MAX_GHOSTS as i64)) as usize;
        self.versus = params.choice("versus").checked_sub(1).map(|i| i.min(METHODS.len() - 1));
        // Comparison mode: the same start twice, no ghosts.
        let (ghosts, nudge) = if self.versus.is_some() { (1, 0.0) } else { (ghosts, nudge) };
        self.runs =
            (0..=ghosts).map(|k| Run { s: State::at_rest(a1 + k as f64 * nudge, a2), diverged: false }).collect();
        self.rebase();
        self.trail.clear();
        self.right_trail.clear();
    }

    fn set_param(&mut self, key: &str, value: ParamValue) -> Result<(), ParamError> {
        let mut next = self.params.clone();
        next.set(PARAMS, key, value)?;
        match key {
            // A comparison is of the same start, so changing either
            // integrator begins it again.
            "method" if self.versus.is_some() => self.reset(&next, 0),
            // No ghosts to change while comparing: kept for afterwards.
            "ghosts" | "nudge" if self.versus.is_some() => self.params = next,
            // Constants and the integrator change live: angles and angular
            // velocities carry over, energy drift restarts from here.
            "m1" | "m2" | "l1" | "l2" | "g" | "d" | "method" => {
                let new_sys = system_from(&next);
                // Only masses and lengths enter the mass matrix; for g, damping
                // and the integrator the momenta carry over exactly.
                let (o, n) = (self.sys, new_sys);
                if (o.m1, o.m2, o.l1, o.l2) != (n.m1, n.m2, n.l1, n.l2) {
                    for r in &mut self.runs {
                        let w = self.sys.dh_dp(&r.s);
                        let p = Pendulum::momenta(&new_sys, r.s.theta1, r.s.theta2, w);
                        r.s = State { p1: p[0], p2: p[1], ..r.s };
                    }
                }
                if new_sys.l1 != self.sys.l1 || new_sys.l2 != self.sys.l2 {
                    self.trail.clear();
                    self.right_trail.clear();
                }
                self.params = next;
                self.sys = new_sys;
                self.how = METHODS[self.params.choice("method").min(METHODS.len() - 1)].1;
                self.rebase();
            }
            // Start angles, ghosts and the comparison define a new start.
            _ => self.reset(&next, 0),
        }
        Ok(())
    }

    /// Advances every run by `dt` in [`Pendulum::substeps`] equal substeps.
    /// A run whose next state is not finite, or whose energy leaves 1000× the
    /// system's energy scale (explicit Euler can do this), freezes instead;
    /// it stays frozen through live changes until the run restarts.
    fn step(&mut self, dt: f64) {
        let limit = |e0: f64| 1e3 * self.energy_scale().max(e0.abs());
        let (main_limit, right_limit) = (limit(self.e0), limit(self.right_e0));
        let n = self.substeps();
        let h = dt / n as f64;
        let left = (self.how, main_limit);
        let right = self.versus.map_or(left, |i| (METHODS[i].1, right_limit));
        for (i, r) in self.runs.iter_mut().enumerate().filter(|(_, r)| !r.diverged) {
            let (how, limit) = if i == 1 { right } else { left };
            for _ in 0..n {
                let next = how.step(&self.sys, &r.s, h);
                if next.is_finite() && self.sys.energy(&next).abs() <= limit {
                    r.s = next;
                } else {
                    r.diverged = true;
                    break;
                }
            }
        }
        let follow = |trail: &mut VecDeque<(f64, f64)>, r: &Run| {
            trail.push_back(self.sys.positions(&r.s).1);
            while trail.len() > TRAIL {
                trail.pop_front();
            }
        };
        follow(&mut self.trail, &self.runs[0]);
        if self.versus.is_some() {
            follow(&mut self.right_trail, &self.runs[1]);
        }
    }

    fn draw(&self, raster: &mut Raster, view: &View) {
        if self.versus.is_none() {
            for (i, r) in self.runs[1..].iter().enumerate() {
                self.draw_ghost(raster, view, &r.s, GHOSTS[i % GHOSTS.len()]);
            }
            self.draw_run(raster, view, 0.0, &self.main(), &self.trail);
            return;
        }
        // Each side gets the whole world rectangle, fitted into its half.
        let (w, h) = (raster.width(), raster.height());
        let half = (w / 2).max(1);
        let world = META.world;
        let aspect = view.scale_y() / view.scale_x();
        let side = View::fit(world.x_min, world.x_max, world.y_min, world.y_max, half, h, aspect);
        let right = (w - half) as f64;
        for y in 0..h {
            raster.plot(right, y as f64 + 0.5, 0.6, Some(DIVIDER));
        }
        self.draw_run(raster, &side, 0.0, &self.runs[0].s, &self.trail);
        self.draw_run(raster, &side, right, &self.runs[1].s, &self.right_trail);
    }

    fn metrics(&self) -> Vec<Metric> {
        let mut m = match (self.versus, self.right_drift_percent()) {
            (Some(right), Some(drift)) => {
                let left = self.params.choice("method").min(METHODS.len() - 1);
                vec![
                    Metric { name: LEFT_DRIFT[left], value: self.drift_percent(), unit: "%" },
                    Metric { name: RIGHT_DRIFT[right], value: drift, unit: "%" },
                ]
            }
            _ => vec![
                Metric { name: "energy", value: self.energy(), unit: "J" },
                Metric { name: "drift", value: self.drift_percent(), unit: "%" },
            ],
        };
        m.push(Metric { name: "gap", value: self.gap(), unit: "rad" });
        if self.substeps() > 1 {
            m.push(Metric { name: "substeps", value: self.substeps() as f64, unit: "" });
        }
        if self.diverged() > 0 {
            m.push(Metric { name: "diverged", value: self.diverged() as f64, unit: "" });
        }
        m
    }

    fn state(&self) -> Vec<f64> {
        let s = self.sys;
        let mut v = vec![s.m1, s.m2, s.l1, s.l2, s.g, s.damping, self.e0, self.trail.len() as f64];
        for r in &self.runs {
            v.extend([r.s.theta1, r.s.theta2, r.s.p1, r.s.p2, if r.diverged { 1.0 } else { 0.0 }]);
        }
        if self.versus.is_some() {
            v.push(self.right_e0);
        }
        v
    }

    fn invariant(&self) -> bool {
        self.sys.is_valid()
            && (1..=MAX_GHOSTS + 1).contains(&self.runs.len())
            && self.runs.iter().all(|r| r.s.is_finite())
            && self.e0.is_finite()
            && self.right_e0.is_finite()
            && self.trail.len() <= TRAIL
            && self.right_trail.len() == if self.versus.is_some() { self.trail.len() } else { 0 }
            && self.trail.iter().chain(&self.right_trail).all(|(x, y)| x.is_finite() && y.is_finite())
    }
}
