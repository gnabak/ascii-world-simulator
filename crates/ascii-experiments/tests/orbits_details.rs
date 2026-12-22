//! Details of the planets that the acceptance checks leave open (from the
//! PR #29 review). Protected by `contracts.lock`.

use ascii_core::{Experiment, ParamValue, ParamValues};
use ascii_experiments::orbits::{Body, G, Kind, META, ORBITS, Orbits, PARAMS};
use ascii_render::{Raster, Rgb, View};
use std::f64::consts::TAU;

fn orbits(params: &[(&str, ParamValue)]) -> Orbits {
    let mut p = ParamValues::defaults(PARAMS);
    for (k, v) in params {
        p.set(PARAMS, k, *v).unwrap();
    }
    Orbits::new(&p, 0)
}

fn scene(name: &str) -> (&'static str, ParamValue) {
    ("scene", PARAMS[0].parse(name).unwrap())
}

fn gap(a: &Body, b: &Body) -> f64 {
    (a.p[0] - b.p[0]).hypot(a.p[1] - b.p[1])
}

/// The two suns circle each other one unit apart, once per 1/√1.6 years.
#[test]
fn the_two_suns_keep_their_distance_and_period() {
    let mut e = orbits(&[scene("two-suns"), ("timescale", ParamValue::Float(0.05)), ("mass", ParamValue::Float(0.0))]);
    let year = 1.0 / 1.6_f64.sqrt();
    let start = e.bodies()[0].p;
    while e.time() < year {
        e.step(META.dt);
        let d = gap(&e.bodies()[0], &e.bodies()[1]);
        assert!((d - 1.0).abs() < 1e-3, "{d} apart after {} years", e.time());
    }
    // A tick is 0.0002 years, in which this sun moves about 0.0006 units.
    let p = e.bodies()[0].p;
    assert!((p[0] - start[0]).hypot(p[1] - start[1]) < 0.005, "back at {p:?}, not {start:?}");
}

/// Every asteroid starts on a nearly round orbit whose semi-major axis (half
/// its width) is 1.2 to 2.9 units.
#[test]
fn asteroids_start_on_nearly_round_orbits() {
    let e = orbits(&[scene("belt"), ("mass", ParamValue::Float(0.0))]);
    let sun = &e.bodies()[0];
    let mut wide = (f64::MAX, 0.0_f64);
    for b in e.bodies().iter().filter(|b| b.kind == Kind::Asteroid) {
        let r = gap(b, sun);
        let v2 = b.v[0] * b.v[0] + b.v[1] * b.v[1];
        let a = 1.0 / (2.0 / r - v2 / G);
        let spin = b.p[0] * b.v[1] - b.p[1] * b.v[0];
        let round = (1.0 - spin * spin / (G * a)).max(0.0).sqrt();
        assert!((1.2..=2.9).contains(&a) && round <= 0.08 + 1e-9 && spin > 0.0, "a {a}, e {round}, spin {spin}");
        wide = (wide.0.min(a), wide.1.max(a));
    }
    assert!(wide.0 < 1.3 && wide.1 > 2.8, "the semi-major axes span only {wide:?}");
}

/// The step is short enough for a planet to be where Kepler's laws put it:
/// after 100 years the inner one is less than 0.01 units behind or ahead.
#[test]
fn the_step_is_fine_enough() {
    let mut e = orbits(&[("mass", ParamValue::Float(0.0)), ("timescale", ParamValue::Float(2.0))]);
    let (a, ecc, dir, _) = ORBITS[0];
    while e.time() < 100.0 {
        e.step(META.dt);
    }
    // Kepler's equation from the closest point, where every planet starts.
    let mean = TAU * e.time() / a.powf(1.5);
    let mut x = mean;
    for _ in 0..50 {
        x = mean + ecc * x.sin();
    }
    let (u, w) = (a * (x.cos() - ecc), a * (1.0 - ecc * ecc).sqrt() * x.sin());
    let want = [u * dir.cos() - w * dir.sin(), u * dir.sin() + w * dir.cos()];
    let p = e.bodies()[1].p;
    let off = (p[0] - want[0]).hypot(p[1] - want[1]);
    assert!(off < 0.01, "{off} off after 100 years");
}

/// A trail gets lighter and brighter from its old end to its body.
#[test]
fn trails_fade_with_age() {
    let mut e = orbits(&[("trail", ParamValue::Float(4.0))]);
    let mut path = Vec::new();
    while e.time() < 4.0 {
        e.step(META.dt);
        path.push(e.on_screen(&e.bodies()[5]));
    }
    let mut r = Raster::new(640, 400);
    let w = META.world;
    let view = View::fit(w.x_min, w.x_max, w.y_min, w.y_max, 640, 400, 1.0);
    e.draw(&mut r, &view);
    let light = |c: Rgb| c.r as u32 + c.g as u32 + c.b as u32;
    // The outer planet's path does not cross itself in 4 years. The samples
    // stop at 96% of it, just before the planet's own disc. A position can
    // fall beside the one-pixel line, so the pixels around it count too.
    let seen: Vec<(u32, f32)> = (1..=12)
        .map(|k| {
            let [x, y] = path[k * path.len() * 8 / 100 - 1];
            let (x, y) = view.to_px(x, y);
            let around = (0..9).map(|n| (x as usize + n % 3 - 1, y as usize + n / 3 - 1));
            let best = around.max_by(|a, b| r.get(a.0, a.1).total_cmp(&r.get(b.0, b.1))).unwrap();
            (r.color_at(best.0, best.1).map_or(0, light), r.get(best.0, best.1))
        })
        .collect();
    assert!(seen.windows(2).all(|w| w[1].0 > w[0].0 && w[1].1 > w[0].1), "colour and brightness by age: {seen:?}");
}

/// The sun reaches 0.08 units and a planet 0.02: at the end of every tick all
/// bodies are at least their reaches apart, and none merged from further away.
#[test]
fn bodies_merge_when_they_touch_and_not_before() {
    let reach = |b: &Body| if b.kind == Kind::Star { 0.08 } else { 0.02 };
    let mut merged = [0; 2];
    // Planets collide early at 65 and 73 times the mass. At 86 one falls into
    // the sun, the only mass from 40 to 100 where that happens so soon.
    for (mass, years) in [(65, 7.0), (73, 10.0), (86, 10.0)] {
        // Short ticks, so that little happens unseen between two of them.
        let mut e = orbits(&[("mass", ParamValue::Float(mass as f64)), ("timescale", ParamValue::Float(0.05))]);
        while e.time() < years {
            let before = e.bodies().to_vec();
            e.step(META.dt);
            let pairs = |b: &[Body]| (0..b.len()).flat_map(|i| (0..i).map(move |j| (j, i))).collect::<Vec<_>>();
            for (i, j) in pairs(e.bodies()) {
                let (a, b) = (&e.bodies()[i], &e.bodies()[j]);
                assert!(gap(a, b) >= reach(a) + reach(b), "mass {mass}: {} apart and not merged", gap(a, b));
            }
            if e.bodies().len() < before.len() {
                // The closest pair of the tick before is the one that met. It
                // can have come nearer by its speed times the tick, or a bit
                // more as it speeds up.
                let room = |&(i, j): &(usize, usize)| {
                    let (a, b): (&Body, &Body) = (&before[i], &before[j]);
                    let speed = (a.v[0] - b.v[0]).hypot(a.v[1] - b.v[1]);
                    gap(a, b) - reach(a) - reach(b) - 1.5 * speed * 0.05 * META.dt
                };
                let pair = pairs(&before).into_iter().min_by(|a, b| room(a).total_cmp(&room(b))).unwrap();
                assert!(room(&pair) <= 0.0, "mass {mass}: merged from {} too far away", room(&pair));
                merged[usize::from(before[pair.0].kind == Kind::Star)] += 1;
            }
        }
    }
    assert!(merged.iter().all(|n| *n > 0), "planets with planets and with the sun merged {merged:?} times");
}
