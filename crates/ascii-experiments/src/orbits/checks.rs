//! Acceptance checks for the planets, run through the experiment itself.
//! Protected by `contracts.lock`.

use super::{ASTEROID, ASTEROIDS, Body, Kind, META, ORBITS, Orbits, PARAMS, STAR};
use crate::check::{Check, CheckResult, ensure};
use ascii_core::math::atan2;
use ascii_core::{Experiment, ParamValue, ParamValues};
use ascii_render::{CellGrid, Mode, Raster, View, encode, pixel_aspect, pixels_per_cell};
use std::f64::consts::TAU;

pub static CHECKS: &[Check] = &[
    Check { name: "without mass, each planet's year squared is its distance cubed, to 0.1%", run: third_law },
    Check { name: "without mass, each planet keeps its ellipse for 100 years, to 0.1%", run: ellipses },
    Check { name: "the figure eight closes after 1.0068 years and all three stars share it", run: figure_eight },
    Check {
        name: "energy, momentum and centre of mass are kept for 100 years in every scene but the belt",
        run: conserved,
    },
    Check { name: "at their own mass the planets keep apart for 200 years; 60 times heavier they collide", run: heavy },
    Check { name: "a merger keeps mass and momentum", run: merger },
    Check { name: "only the belt uses the seed, and its asteroids pull on nothing", run: belt },
    Check { name: "every body stays in view for 50 years at planet mass 1", run: in_view },
    Check { name: "mass, time scale and trail change live; a new scene starts over", run: live_changes },
    Check { name: "stars, planets, trails and asteroids show in all three render modes at 80x24", run: renders },
];

const SCENES: [&str; 4] = ["planets", "figure-eight", "two-suns", "belt"];

fn f(v: f64) -> ParamValue {
    ParamValue::Float(v)
}

fn scene(name: &str) -> (&'static str, ParamValue) {
    ("scene", PARAMS[0].parse(name).expect("scene name"))
}

fn orbits(params: &[(&str, ParamValue)], seed: u64) -> Orbits {
    let mut p = ParamValues::defaults(PARAMS);
    for (k, v) in params {
        p.set(PARAMS, k, *v).expect("check uses valid params");
    }
    Orbits::new(&p, seed)
}

/// Runs until `years` have passed since the start.
fn run_to(e: &mut Orbits, years: f64, mut each: impl FnMut(&Orbits) -> CheckResult) -> CheckResult {
    while e.time() < years {
        e.step(META.dt);
        each(e)?;
    }
    Ok(())
}

fn radius(b: &Body) -> f64 {
    (b.p[0] * b.p[0] + b.p[1] * b.p[1]).sqrt()
}

fn third_law() -> CheckResult {
    let mut e = orbits(&[("mass", f(0.0)), ("timescale", f(1.0))], 0);
    let angle = |b: &Body| atan2(b.p[1], b.p[0]);
    let mut last: Vec<f64> = e.bodies()[1..].iter().map(angle).collect();
    let (mut swept, mut year) = ([0.0; 5], [f64::NAN; 5]);
    run_to(&mut e, 12.0, |e| {
        for (i, b) in e.bodies()[1..].iter().enumerate() {
            let turn = (angle(b) - last[i]).rem_euclid(TAU);
            // The moment within this tick at which the turn is complete.
            if swept[i] < TAU && swept[i] + turn >= TAU {
                year[i] = e.time() - META.dt * (swept[i] + turn - TAU) / turn;
            }
            swept[i] += turn;
            last[i] = angle(b);
        }
        Ok(())
    })?;
    for ((a, ..), t) in ORBITS.iter().zip(year) {
        ensure((t * t / (a * a * a) - 1.0).abs() < 1e-3, || format!("at {a} AU a year takes {t:.4}"))?;
    }
    Ok(())
}

fn ellipses() -> CheckResult {
    let mut e = orbits(&[("mass", f(0.0)), ("timescale", f(2.0))], 0);
    let mut seen = [(f64::MAX, 0.0_f64); 5];
    run_to(&mut e, 100.0, |e| {
        for (s, b) in seen.iter_mut().zip(&e.bodies()[1..]) {
            *s = (s.0.min(radius(b)), s.1.max(radius(b)));
        }
        Ok(())
    })?;
    for ((a, ecc, ..), (near, far)) in ORBITS.iter().zip(seen) {
        let (n, f) = (near / (a * (1.0 - ecc)), far / (a * (1.0 + ecc)));
        ensure((n - 1.0).abs() < 1e-3 && (f - 1.0).abs() < 1e-3, || {
            format!("the orbit at {a} AU ranged from {near:.4} to {far:.4}")
        })?;
    }
    Ok(())
}

fn figure_eight() -> CheckResult {
    let mut e = orbits(&[scene("figure-eight"), ("timescale", f(0.05))], 0);
    let period = 6.32591398 / TAU;
    let at = |e: &Orbits| [0, 1, 2].map(|i| e.bodies()[i].p);
    let start = at(&e);
    let gap = |a: [f64; 2], b: [f64; 2]| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt();
    // A tick is 0.0002 years, in which a star moves about 0.002 AU.
    run_to(&mut e, period / 3.0, |_| Ok(()))?;
    let third = at(&e);
    for (i, p) in third.iter().enumerate() {
        let (j, d) = (0..3).map(|j| (j, gap(*p, start[j]))).min_by(|a, b| a.1.total_cmp(&b.1)).expect("three stars");
        ensure(d < 0.005 && j != i, || format!("after a third of a period star {i} is {d:.4} from where {j} began"))?;
    }
    run_to(&mut e, period, |_| Ok(()))?;
    for (i, p) in at(&e).iter().enumerate() {
        ensure(gap(*p, start[i]) < 0.005, || format!("star {i} came back {:.4} off", gap(*p, start[i])))?;
    }
    Ok(())
}

/// Centre of mass (AU).
fn centre(e: &Orbits) -> [f64; 2] {
    let m = e.momentum().0;
    [0, 1].map(|k| e.bodies().iter().map(|b| b.m * b.p[k]).sum::<f64>() / m)
}

fn conserved() -> CheckResult {
    for name in ["planets", "figure-eight", "two-suns"] {
        let mut e = orbits(&[scene(name), ("timescale", f(2.0))], 0);
        run_to(&mut e, 100.0, |e| {
            let (p, d) = (e.momentum().1, e.drift_percent());
            ensure(d.abs() < 0.01, || format!("{name}: energy off by {d:.4}% at {:.1} years", e.time()))?;
            ensure(p[0].abs().max(p[1].abs()) < 1e-9, || format!("{name}: momentum {p:?} at {:.1} years", e.time()))
        })?;
        let c = centre(&e);
        ensure(c[0].abs().max(c[1].abs()) < 1e-9, || format!("{name}: centre of mass at {c:?}"))?;
        ensure(e.merged() == 0, || format!("{name}: bodies merged"))?;
    }
    Ok(())
}

fn heavy() -> CheckResult {
    let mut e = orbits(&[("timescale", f(2.0))], 0);
    run_to(&mut e, 200.0, |e| {
        for (b, (a, ecc, ..)) in e.bodies()[1..].iter().zip(ORBITS) {
            let r = radius(b) / a;
            ensure((r - 1.0).abs() < ecc + 0.05, || {
                format!("the planet at {a} AU is {:.2} AU out at {:.0} years", radius(b), e.time())
            })?;
        }
        ensure(e.merged() == 0, || "planets merged at their own mass".into())
    })?;
    let mut e = orbits(&[("timescale", f(2.0)), ("mass", f(60.0))], 0);
    run_to(&mut e, 200.0, |_| Ok(()))?;
    ensure(e.merged() > 0, || "nothing collided in 200 years at 60 times the mass".into())
}

fn merger() -> CheckResult {
    let mut e = orbits(&[("timescale", f(2.0)), ("mass", f(100.0))], 0);
    let start = e.momentum();
    let bodies = e.bodies().len();
    while e.merged() == 0 && e.time() < 200.0 {
        e.step(META.dt);
    }
    ensure(e.merged() > 0, || "nothing merged in 200 years".into())?;
    ensure(e.bodies().len() + e.merged() == bodies, || format!("{} bodies left", e.bodies().len()))?;
    let (m, p) = e.momentum();
    ensure((m - start.0).abs() < 1e-12 && p[0].abs().max(p[1].abs()) < 1e-9, || {
        format!("mass {} became {m}, momentum {p:?}", start.0)
    })?;
    // The drift starts again from the merged bodies' energy.
    ensure(e.drift_percent().abs() < 0.01, || format!("drift {:.4}% after the merger", e.drift_percent()))?;
    // Two planets, then a planet and the sun. The planet mass setting keeps
    // scaling a merged planet, but not what the sun has swallowed.
    for (a, b) in [(1, 2), (0, 4)] {
        let mut e = orbits(&[("mass", f(10.0))], 0);
        // Just touching: 0.03 AU for planets, 0.09 AU for the sun.
        let gap = if a == 0 { 0.09 } else { 0.03 };
        e.bodies[b].p = [e.bodies[a].p[0] + gap, e.bodies[a].p[1]];
        let m = e.bodies[a].m + e.bodies[b].m;
        e.step(META.dt);
        ensure(e.merged() == 1 && (e.bodies[a].m - m).abs() < 1e-15, || format!("{a} and {b} did not merge"))?;
        e.set_param("mass", f(20.0)).map_err(|err| format!("{err:?}"))?;
        let want = if a == 0 { m } else { 2.0 * m };
        ensure((e.bodies[a].m - want).abs() < 1e-15, || format!("merged {a} weighs {}, not {want}", e.bodies[a].m))?;
        e.reset(&e.params.clone(), 0);
        ensure(e.merged() == 0 && e.bodies().len() == 6, || "a reset kept the merger".into())?;
    }
    Ok(())
}

fn bits(e: &Orbits) -> Vec<u64> {
    e.state().iter().map(|v| v.to_bits()).collect()
}

fn belt() -> CheckResult {
    for name in SCENES {
        let mut e = [1, 1, 2].map(|seed| orbits(&[scene(name)], seed));
        for e in &mut e {
            run_to(e, 0.5, |_| Ok(()))?;
        }
        ensure(bits(&e[0]) == bits(&e[1]), || format!("{name}: same seed, different run"))?;
        ensure((bits(&e[0]) == bits(&e[2])) == (name != "belt"), || format!("{name}: wrong use of the seed"))?;
        if name == "belt" {
            // The sun and the giant move alike whatever the asteroids do.
            let big = |e: &Orbits| [0, 1].map(|i| (e.bodies()[i].p, e.bodies()[i].v));
            ensure(big(&e[0]) == big(&e[2]), || "the asteroids moved the sun or the giant".into())?;
            let rocks = e[0].bodies().iter().filter(|b| b.kind == Kind::Asteroid);
            ensure(rocks.count() == ASTEROIDS, || format!("{} bodies", e[0].bodies().len()))?;
        }
    }
    Ok(())
}

fn in_view() -> CheckResult {
    for name in SCENES {
        let years = if name == "belt" { 5.0 } else { 50.0 };
        let mut e = orbits(&[scene(name), ("timescale", f(2.0))], 0);
        run_to(&mut e, years, |e| {
            let r = e.view_radius();
            let out = e.bodies().iter().find(|b| b.p[0].abs() > 1.6 * r || b.p[1].abs() > r);
            ensure(out.is_none(), || format!("{name}: {out:?} is out of view at {:.1} years", e.time()))
        })?;
    }
    Ok(())
}

fn live_changes() -> CheckResult {
    let set = |e: &mut Orbits, k: &str, v: ParamValue| e.set_param(k, v).map_err(|err| format!("{err:?}"));
    let mut e = orbits(&[], 0);
    run_to(&mut e, 3.0, |_| Ok(()))?;
    let apart = |e: &Orbits| {
        let (s, p) = (&e.bodies()[0], &e.bodies()[4]);
        [p.p[0] - s.p[0], p.p[1] - s.p[1], p.v[0] - s.v[0], p.v[1] - s.v[1]]
    };
    let (before, t) = (apart(&e), e.time());
    set(&mut e, "mass", f(50.0))?;
    ensure(apart(&e).iter().zip(before).all(|(a, b)| (a - b).abs() < 1e-12) && e.time() == t, || {
        "a new mass moved the planet against the sun".into()
    })?;
    let (p, giant) = (e.momentum().1, e.bodies()[4].m);
    ensure(giant == 0.05 && p[0].abs().max(p[1].abs()) < 1e-12 && e.drift_percent() == 0.0, || {
        format!("after the new mass: giant {giant}, momentum {p:?}, drift {}", e.drift_percent())
    })?;
    let c = centre(&e);
    ensure(c[0].abs().max(c[1].abs()) < 1e-12, || format!("centre of mass at {c:?} after the new mass"))?;
    // The trail moves along: its newest point is still next to the body.
    let (b, q) = (&e.bodies()[0], e.bodies()[0].trail.back().ok_or("no trail")?.1);
    ensure((b.p[0] - q[0]).abs().max((b.p[1] - q[1]).abs()) < 0.01, || "the trail stayed behind".into())?;
    set(&mut e, "timescale", f(1.5))?;
    e.step(META.dt);
    ensure((e.time() - t - 1.5 * META.dt).abs() < 1e-12, || format!("{} years in a tick", e.time() - t))?;
    let trail = e.bodies()[1].trail.len();
    ensure(trail > 300, || format!("only {trail} trail points in 3 years"))?;
    set(&mut e, "trail", f(1.0))?;
    let cut = &e.bodies()[1].trail;
    ensure(cut.len() < trail / 2 && !cut.is_empty() && cut.iter().all(|q| q.0 >= e.time() - 1.0), || {
        format!("trail of {trail} points cut to {}", cut.len())
    })?;
    let (key, v) = scene("belt");
    set(&mut e, key, v)?;
    ensure(bits(&e) == bits(&Orbits::new(&e.params, 0)), || "a new scene did not start over".into())
}

fn renders() -> CheckResult {
    let (cols, rows) = (80, 24);
    for name in SCENES {
        let mut e = orbits(&[scene(name)], 0);
        run_to(&mut e, 2.0, |_| Ok(()))?;
        for m in Mode::ALL {
            let (pw, ph) = pixels_per_cell(m);
            let w = META.world;
            let view = View::fit(w.x_min, w.x_max, w.y_min, w.y_max, cols * pw, rows * ph, pixel_aspect(m, 0.5));
            let draw = |e: &Orbits| {
                let mut raster = Raster::new(cols * pw, rows * ph);
                e.draw(&mut raster, &view);
                let mut grid = CellGrid::new(cols, rows);
                encode(&raster, m, 0.5, &mut grid);
                grid
            };
            let grid = draw(&e);
            let what = format!("{name}, {} mode", m.name());
            let cell = |p: [f64; 2]| {
                let (x, y) = view.to_px(p[0] / e.view_radius(), p[1] / e.view_radius());
                grid.get(x as usize / pw, y as usize / ph)
            };
            for b in e.bodies().iter().filter(|b| b.kind != Kind::Asteroid) {
                let c = cell(b.p);
                ensure(c.ch != ' ' && [c.fg, c.bg].contains(&Some(b.color)), || {
                    format!("{what}: {:?} drawn as {c:?}", b.kind)
                })?;
            }
            let lit = |g: &CellGrid| g.cells().iter().filter(|c| c.ch != ' ').count();
            let mut short = orbits(&[scene(name), ("trail", f(0.0))], 0);
            run_to(&mut short, 2.0, |_| Ok(()))?;
            ensure(lit(&grid) > lit(&draw(&short)) + 20, || format!("{what}: no trails"))?;
            let rocks = grid.cells().iter().filter(|c| c.fg == Some(ASTEROID)).count();
            ensure(if name == "belt" { rocks > 100 } else { rocks == 0 }, || {
                format!("{what}: {rocks} asteroid cells")
            })?;
        }
        ensure(e.bodies()[0].color == STAR, || format!("{name}: no star first"))?;
    }
    Ok(())
}
