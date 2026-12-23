//! Swarm: birds that flock although none of them leads.
//!
//! Where to read what:
//! * `rules.rs`: what each bird wants, one short function per rule;
//! * `mod.rs` (here): the birds, and one step of time;
//! * `params.rs`: the scenes and sliders;
//! * `draw.rs`: the picture;
//! * `checks.rs`: what must be true of it all.

pub mod checks;
mod draw;
pub mod params;
pub mod rules;

pub use draw::{FLOCK_COLOURS, HAWK_COLOUR};
pub use params::{META, PARAMS};

use ascii_core::math::{cos, sin};
use ascii_core::{Experiment, ExperimentMeta, Metric, ParamError, ParamValue, ParamValues, Pcg32};
use ascii_render::{Raster, View};
use params::{HAWK, TWO_FLOCKS};
use rules::{CRUISE, SIGHT, Vec2, at_most, average, length, minus, plus, times};

/// How strongly a bird follows each rule while its slider is at 1. The numbers
/// were chosen by eye.
const SEPARATION: f64 = 2.0;
const ALIGNMENT: f64 = 1.5;
const COHESION: f64 = 1.5;
const FLEE: f64 = 6.0;
const PACE: f64 = 2.0;

/// The hardest a bird or the hawk can push itself.
const MAX_PUSH: f64 = 3.0;
/// The fastest anything flies.
pub const MAX_SPEED: f64 = 1.0;
/// Strength of the turn at the edge. Slowing down from `MAX_SPEED` while
/// pushing outwards with `MAX_PUSH` needs at least 9 to stop within `EDGE`.
const TURN_BACK: f64 = 12.0;

/// The hawk flies faster than the birds cruise, but is slow to change course,
/// so it shoots past them when they turn.
const HAWK_SPEED: f64 = 0.8;
const HAWK_TURN: f64 = 1.5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bird {
    pub position: Vec2,
    pub velocity: Vec2,
    /// Which flock it belongs to: 0, or 1 in the scene with two.
    pub flock: usize,
}

/// The experiment: the birds, perhaps a hawk, and the clock.
pub struct Swarm {
    params: ParamValues,
    seed: u64,
    birds: Vec<Bird>,
    hawk: Option<Bird>,
    /// Seconds since the start.
    time: f64,
}

/// What one bird sees of its neighbours.
struct Seen {
    /// The way to every bird in sight, whatever its flock.
    everyone: Vec<Vec2>,
    /// The way to those of its own flock, and their velocities.
    mates: Vec<Vec2>,
    mates_velocity: Vec<Vec2>,
}

impl Swarm {
    /// The swarm at the default parameters, for the registry.
    pub fn boxed() -> Box<dyn Experiment> {
        Box::new(Swarm::new(&ParamValues::defaults(PARAMS), 0))
    }

    pub fn new(params: &ParamValues, seed: u64) -> Swarm {
        let mut swarm = Swarm { params: params.clone(), seed, birds: Vec::new(), hawk: None, time: 0.0 };
        swarm.reset(params, seed);
        swarm
    }

    pub fn birds(&self) -> &[Bird] {
        &self.birds
    }

    pub fn hawk(&self) -> Option<Bird> {
        self.hawk
    }

    /// What bird number `i` sees around it. It looks at every other bird, so
    /// one step takes birds × birds looks: fine for the 300 the slider allows.
    fn look_around(&self, i: usize) -> Seen {
        let me = self.birds[i];
        let mut seen = Seen { everyone: Vec::new(), mates: Vec::new(), mates_velocity: Vec::new() };
        for (j, other) in self.birds.iter().enumerate() {
            let to = minus(other.position, me.position);
            if j == i || length(to) >= SIGHT {
                continue;
            }
            seen.everyone.push(to);
            if other.flock == me.flock {
                seen.mates.push(to);
                seen.mates_velocity.push(other.velocity);
            }
        }
        seen
    }

    /// Everything bird number `i` wants, added up. It keeps its distance from
    /// every bird, but follows only its own flock.
    fn push_on_bird(&self, i: usize) -> Vec2 {
        let me = self.birds[i];
        let seen = self.look_around(i);
        let slider = |key: &str| self.params.float(key);

        let mut push = times(rules::separation(&seen.everyone), SEPARATION * slider("separation"));
        push = plus(push, times(rules::alignment(me.velocity, &seen.mates_velocity), ALIGNMENT * slider("alignment")));
        push = plus(push, times(rules::cohesion(&seen.mates), COHESION * slider("cohesion")));
        push = plus(push, times(rules::pace(me.velocity, CRUISE), PACE));
        if let Some(hawk) = self.hawk {
            push = plus(push, times(rules::flee(minus(hawk.position, me.position)), FLEE));
        }
        push
    }

    /// The hawk flies at the bird nearest to it. Nothing happens when it
    /// reaches one.
    fn push_on_hawk(&self, hawk: Bird) -> Vec2 {
        let ways = self.birds.iter().map(|b| minus(b.position, hawk.position));
        let nearest = ways.min_by(|a, b| length(*a).total_cmp(&length(*b))).unwrap_or([0.0; 2]);
        let wanted = times(nearest, HAWK_SPEED / length(nearest).max(1e-9));
        times(minus(wanted, hawk.velocity), HAWK_TURN)
    }

    /// How well the birds agree on a direction with the mates they see, from
    /// -100% (against each other) through 0 (no order) to 100% (all alike).
    pub fn agreement_percent(&self) -> f64 {
        let agree = |(i, bird): (usize, &Bird)| {
            let mates = average(&self.look_around(i).mates_velocity);
            let speeds = length(mates) * length(bird.velocity);
            (speeds > 0.0).then(|| (mates[0] * bird.velocity[0] + mates[1] * bird.velocity[1]) / speeds)
        };
        let all: Vec<f64> = self.birds.iter().enumerate().filter_map(agree).collect();
        100.0 * all.iter().sum::<f64>() / all.len().max(1) as f64
    }
}

/// Moves one bird, or the hawk, by one step of time.
fn fly(bird: &mut Bird, push: Vec2, dt: f64) {
    let push = plus(at_most(push, MAX_PUSH), times(rules::turn_back(bird.position), TURN_BACK));
    bird.velocity = at_most(plus(bird.velocity, times(push, dt)), MAX_SPEED);
    bird.position = plus(bird.position, times(bird.velocity, dt));
}

/// A bird anywhere away from the edges, flying in any direction.
fn random_bird(rng: &mut Pcg32, flock: usize) -> Bird {
    let w = META.world;
    let position = [w.x_max, w.y_max].map(|half| rng.range(-1.0, 1.0) * (half - rules::EDGE));
    let direction = rng.range(0.0, std::f64::consts::TAU);
    let velocity = times([cos(direction), sin(direction)], CRUISE);
    Bird { position, velocity, flock }
}

impl Experiment for Swarm {
    fn meta(&self) -> &'static ExperimentMeta {
        &META
    }

    fn reset(&mut self, params: &ParamValues, seed: u64) {
        let scene = params.choice("scene");
        let flocks = if scene == TWO_FLOCKS { 2 } else { 1 };
        let mut rng = Pcg32::new(seed);
        self.birds = (0..params.int("birds") as usize).map(|i| random_bird(&mut rng, i % flocks)).collect();
        self.hawk = (scene == HAWK).then(|| random_bird(&mut rng, 0));
        self.params = params.clone();
        self.seed = seed;
        self.time = 0.0;
    }

    /// The rules change for the birds as they fly. Another scene or number of
    /// birds starts over.
    fn set_param(&mut self, key: &str, value: ParamValue) -> Result<(), ParamError> {
        self.params.set(PARAMS, key, value)?;
        if key == "scene" || key == "birds" {
            self.reset(&self.params.clone(), self.seed);
        }
        Ok(())
    }

    /// Everyone decides first and moves after, so no bird reacts to where
    /// another will be.
    fn step(&mut self, dt: f64) {
        let pushes: Vec<Vec2> = (0..self.birds.len()).map(|i| self.push_on_bird(i)).collect();
        let hawk_push = self.hawk.map(|hawk| self.push_on_hawk(hawk));
        for (bird, push) in self.birds.iter_mut().zip(pushes) {
            fly(bird, push, dt);
        }
        if let (Some(hawk), Some(push)) = (&mut self.hawk, hawk_push) {
            fly(hawk, push, dt);
        }
        self.time += dt;
    }

    fn draw(&self, raster: &mut Raster, view: &View) {
        draw::draw(self, raster, view);
    }

    fn metrics(&self) -> Vec<Metric> {
        vec![
            Metric { name: "t", value: self.time, unit: "s" },
            Metric { name: "agreement", value: self.agreement_percent(), unit: "%" },
        ]
    }

    fn state(&self) -> Vec<f64> {
        let mut state = vec![self.time];
        for b in self.birds.iter().chain(&self.hawk) {
            state.extend([b.position[0], b.position[1], b.velocity[0], b.velocity[1], b.flock as f64]);
        }
        state
    }

    /// Everyone is in view and within the speed limit.
    fn invariant(&self) -> bool {
        let w = META.world;
        !self.birds.is_empty()
            && self.birds.iter().chain(&self.hawk).all(|b| {
                (w.x_min..=w.x_max).contains(&b.position[0])
                    && (w.y_min..=w.y_max).contains(&b.position[1])
                    && length(b.velocity) <= MAX_SPEED * (1.0 + 1e-9)
            })
    }
}
