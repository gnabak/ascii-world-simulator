//! Acceptance checks for the swarm, run through the experiment itself.
//! Protected by `contracts.lock`.

use super::params::{HAWK, META, PARAMS};
use super::rules::{CRUISE, EDGE, FEAR, ROOM, SIGHT, Vec2, length, minus};
use super::{Bird, FLOCK_COLOURS, HAWK_COLOUR, MAX_SPEED, Swarm, fly};
use crate::check::{Check, CheckResult, ensure};
use ascii_core::math::{cos, sin};
use ascii_core::{Experiment, ParamValue, ParamValues};
use ascii_render::{CellGrid, Mode, Raster, View, encode, pixel_aspect, pixels_per_cell};

pub static CHECKS: &[Check] = &[
    Check { name: "a bird that sees nobody flies straight on at cruising speed", run: alone },
    Check { name: "separation alone parts birds that are too close, and only those", run: separation },
    Check { name: "alignment alone gives birds in sight one common velocity, and only those", run: alignment },
    Check { name: "cohesion alone brings birds in sight together, and only those", run: cohesion },
    Check { name: "each rule pushes in proportion to its slider", run: sliders },
    Check { name: "all birds decide before any moves: a mirrored pair stays mirrored", run: at_once },
    Check { name: "from random directions the birds come to agree; without alignment they do not", run: flocks },
    Check { name: "without separation the birds crowd together", run: crowding },
    Check { name: "two flocks keep apart: a bird follows its own flock but gives room to all", run: two_flocks },
    Check { name: "the hawk chases the nearest bird, and birds near it flee; only its scene has one", run: hawk },
    Check { name: "everyone stays in view, whatever the scene and sliders", run: in_view },
    Check { name: "the seed alone places the birds", run: seeded },
    Check { name: "rules change live; a new scene or number of birds starts over", run: live_changes },
    Check { name: "the HUD shows the seconds and how well the birds agree", run: hud },
    Check { name: "every bird and the hawk show in all three render modes, also on a phone", run: renders },
];

const SCENES: [&str; 3] = ["flock", "two-flocks", "hawk"];
const RULES: [&str; 3] = ["separation", "alignment", "cohesion"];

fn f(v: f64) -> ParamValue {
    ParamValue::Float(v)
}

fn scene(name: &str) -> (&'static str, ParamValue) {
    ("scene", PARAMS[0].parse(name).expect("scene name"))
}

fn swarm(params: &[(&str, ParamValue)], seed: u64) -> Swarm {
    let mut p = ParamValues::defaults(PARAMS);
    for (k, v) in params {
        p.set(PARAMS, k, *v).expect("check uses valid params");
    }
    Swarm::new(&p, seed)
}

/// A swarm of just these birds, with the three rules at the given strengths.
fn only(birds: &[(Vec2, Vec2)], rules: [f64; 3]) -> Swarm {
    let mut s = swarm(&[(RULES[0], f(rules[0])), (RULES[1], f(rules[1])), (RULES[2], f(rules[2]))], 0);
    s.birds = birds.iter().map(|&(position, velocity)| Bird { position, velocity, flock: 0 }).collect();
    s
}

fn run(s: &mut Swarm, seconds: f64) {
    for _ in 0..(seconds / META.dt).round() as usize {
        s.step(META.dt);
    }
}

fn gap(a: &Bird, b: &Bird) -> f64 {
    length(minus(a.position, b.position))
}

/// Two birds side by side, `gap` apart, both flying right.
fn side_by_side(gap: f64) -> [(Vec2, Vec2); 2] {
    [([-0.8, gap / 2.0], [CRUISE, 0.0]), ([-0.8, -gap / 2.0], [CRUISE, 0.0])]
}

fn alone() -> CheckResult {
    let mut s = only(&[([-0.5, -0.3], [0.8 * CRUISE, 0.6 * CRUISE])], [3.0; 3]);
    run(&mut s, 1.0);
    let b = s.birds()[0];
    let off = length(minus(b.position, [-0.5 + 0.8 * CRUISE, -0.3 + 0.6 * CRUISE]));
    ensure(off < 1e-9, || format!("{off} off its line after a second"))?;
    // A slow and a fast bird both return to cruising speed.
    for start in [0.1, 0.9] {
        let mut s = only(&[([-1.2, 0.0], [start, 0.0])], [3.0; 3]);
        run(&mut s, 2.5);
        let v = s.birds()[0].velocity;
        ensure((v[0] - CRUISE).abs() < 0.01 && v[1] == 0.0, || format!("from {start} to velocity {v:?}"))?;
    }
    Ok(())
}

fn separation() -> CheckResult {
    for (start, parts) in [(0.4 * ROOM, true), (0.9 * ROOM, true), (1.01 * ROOM, false)] {
        let mut s = only(&side_by_side(start), [1.0, 0.0, 0.0]);
        run(&mut s, 2.0);
        let end = gap(&s.birds()[0], &s.birds()[1]);
        ensure(if parts { end > ROOM } else { (end - start).abs() < 1e-9 }, || {
            format!("birds {start:.3} apart were {end:.3} apart 2 seconds later")
        })?;
    }
    Ok(())
}

fn alignment() -> CheckResult {
    for (apart, joins) in [(0.5 * SIGHT, true), (1.3 * SIGHT, false)] {
        // Flying away from each other at a small angle.
        let [a, b] = side_by_side(apart).map(|b| b.0);
        let mut s = only(&[(a, [0.45, 0.1]), (b, [0.45, -0.1])], [0.0, 1.0, 0.0]);
        run(&mut s, 2.0);
        let differ = length(minus(s.birds()[0].velocity, s.birds()[1].velocity));
        ensure(if joins { differ < 0.01 } else { differ > 0.2 }, || {
            format!("birds {apart:.3} apart: velocities differ by {differ:.4} after 2 seconds")
        })?;
    }
    Ok(())
}

fn cohesion() -> CheckResult {
    for (start, nears) in [(0.95 * SIGHT, true), (1.01 * SIGHT, false)] {
        let mut s = only(&side_by_side(start), [0.0, 0.0, 1.0]);
        run(&mut s, 1.0);
        let end = gap(&s.birds()[0], &s.birds()[1]);
        ensure(if nears { end < 0.5 * start } else { (end - start).abs() < 1e-9 }, || {
            format!("birds {start:.3} apart were {end:.3} apart a second later")
        })?;
    }
    // Towards the middle of the group, not the nearest bird: two on the left,
    // one closer on the right.
    let still = |x: f64| ([x, 0.0], [0.0, 0.0]);
    let mut s = only(&[still(0.0), still(-0.4), still(-0.4), still(0.3)], [0.0, 0.0, 1.0]);
    s.step(META.dt);
    let v = s.birds()[0].velocity;
    ensure(v[0] < 0.0, || format!("the bird left the middle of the group: {v:?}"))
}

fn sliders() -> CheckResult {
    let birds = [([0.0, 0.0], [0.0, 0.0]), ([0.6 * ROOM, 0.0], [0.0, 0.1])];
    let speed_after = |rule: usize, strength: f64| {
        let mut rules = [0.0; 3];
        rules[rule] = strength;
        let mut s = only(&birds, rules);
        s.step(META.dt);
        length(s.birds()[0].velocity)
    };
    for (i, rule) in RULES.iter().enumerate() {
        let (zero, one, two) = (speed_after(i, 0.0), speed_after(i, 1.0), speed_after(i, 2.0));
        ensure(zero == 0.0 && one > 1e-4 && (two / one - 2.0).abs() < 1e-9, || {
            format!("{rule} at 0, 1 and 2 gives speed {zero}, {one} and {two}")
        })?;
    }
    Ok(())
}

fn at_once() -> CheckResult {
    let mut s = only(&[([-0.05, 0.0], [0.1, 0.3]), ([0.05, 0.0], [-0.1, 0.3])], [1.0; 3]);
    run(&mut s, 0.5);
    let [a, b] = [0, 1].map(|i| s.birds()[i]);
    let same = a.position[0] == -b.position[0] && a.position[1] == b.position[1];
    ensure(same, || format!("the pair is no longer mirrored: {:?} and {:?}", a.position, b.position))
}

/// The average of `measure` from 10 to 20 seconds, over two seeds.
fn average(params: &[(&str, ParamValue)], measure: fn(&Swarm) -> f64) -> f64 {
    let mut sum = 0.0;
    for seed in 1..=2 {
        let mut s = swarm(params, seed);
        run(&mut s, 10.0);
        for _ in 0..10 {
            run(&mut s, 1.0);
            sum += measure(&s);
        }
    }
    sum / 20.0
}

fn flocks() -> CheckResult {
    let start = swarm(&[], 1).agreement_percent();
    ensure(start.abs() < 25.0, || format!("the birds already agree to {start:.0}% at the start"))?;
    let on = average(&[], Swarm::agreement_percent);
    let off = average(&[("alignment", f(0.0))], Swarm::agreement_percent);
    ensure(on > 80.0 && off < 50.0, || format!("agreement {on:.0}% with alignment, {off:.0}% without"))
}

/// The average distance from a bird to the one nearest to it.
fn spacing(s: &Swarm) -> f64 {
    let nearest = |(i, a): (usize, &Bird)| {
        s.birds().iter().enumerate().filter(|(j, _)| *j != i).map(|(_, b)| gap(a, b)).fold(f64::MAX, f64::min)
    };
    s.birds().iter().enumerate().map(nearest).sum::<f64>() / s.birds().len() as f64
}

fn crowding() -> CheckResult {
    let on = average(&[], spacing);
    let off = average(&[("separation", f(0.0))], spacing);
    ensure(on > 0.4 * ROOM && off < 0.5 * on, || format!("spacing {on:.3} with separation, {off:.3} without"))
}

fn two_flocks() -> CheckResult {
    let count = |s: &Swarm, flock: usize| s.birds().iter().filter(|b| b.flock == flock).count();
    let s = swarm(&[scene("two-flocks")], 0);
    ensure((count(&s, 0), count(&s, 1)) == (50, 50), || "the flocks are not half each".into())?;
    let one = swarm(&[], 0);
    ensure(count(&one, 0) == 100, || "the first scene has more than one flock".into())?;

    let strangers = |apart: f64, rules: [f64; 3], down: f64| {
        let [a, b] = side_by_side(apart).map(|b| b.0);
        let mut s = only(&[(a, [CRUISE, 0.0]), (b, [CRUISE, down])], rules);
        s.birds[1].flock = 1;
        s
    };
    let mut s = strangers(0.5 * SIGHT, [0.0, 3.0, 3.0], -0.1);
    s.step(META.dt);
    let v = s.birds()[0].velocity;
    ensure(v == [CRUISE, 0.0], || format!("a bird followed the other flock: {v:?}"))?;
    let mut s = strangers(0.5 * ROOM, [1.0, 0.0, 0.0], 0.0);
    run(&mut s, 2.0);
    let end = gap(&s.birds()[0], &s.birds()[1]);
    ensure(end > ROOM, || format!("birds of two flocks stayed {end:.3} apart"))
}

fn hawk() -> CheckResult {
    for name in SCENES {
        ensure(swarm(&[scene(name)], 0).hawk().is_some() == (name == "hawk"), || format!("{name}: wrong hawk"))?;
    }
    // One bird outside the hawk's reach, one inside it, with the rules off.
    // The nearest is not the first, so a hawk after the first bird fails.
    let still = |x: f64, y: f64| ([x, y], [0.0, 0.0]);
    let mut s = only(&[still(0.0, -1.1 * FEAR), still(0.5 * FEAR, 0.0)], [0.0; 3]);
    s.params.set(PARAMS, "scene", ParamValue::Choice(HAWK)).expect("scene");
    s.hawk = Some(Bird { position: [0.0, 0.0], velocity: [0.0, 0.0], flock: 0 });
    s.step(META.dt);
    let (far, near) = (s.birds()[0].velocity, s.birds()[1].velocity);
    ensure(near[0] > 0.0 && near[1] == 0.0 && far == [0.0, 0.0], || format!("near bird {near:?}, far bird {far:?}"))?;
    let v = s.hawk().expect("hawk").velocity;
    ensure(v[0] > 0.0 && v[1] == 0.0, || format!("the hawk flew {v:?}, not at the nearest bird"))?;

    // In flight the birds leave a gap round it that they do not leave each other.
    let clear = |s: &Swarm| {
        let hawk = s.hawk().expect("hawk");
        s.birds().iter().map(|b| gap(b, &hawk)).fold(f64::MAX, f64::min)
    };
    let (gap, usual) = (average(&[scene("hawk")], clear), average(&[scene("hawk")], spacing));
    ensure(gap > 1.3 * usual, || format!("birds keep {gap:.3} from the hawk and {usual:.3} from each other"))?;

    // With a bird always far ahead it gets faster than they cruise, to 0.8.
    let mut s = only(&[still(1.5, 0.0)], [0.0; 3]);
    s.hawk = Some(Bird { position: [-1.3, 0.0], velocity: [0.0, 0.0], flock: 0 });
    let mut top = 0.0_f64;
    for _ in 0..240 {
        s.step(META.dt);
        top = top.max(length(s.hawk().expect("hawk").velocity));
    }
    ensure(top > 0.75 && top < 0.81, || format!("the hawk reaches speed {top:.2}"))
}

fn in_view() -> CheckResult {
    // The worst case: top speed into the edge, pushing outwards all the way.
    let mut b = Bird { position: [META.world.x_max - EDGE, 0.0], velocity: [MAX_SPEED, 0.0], flock: 0 };
    for _ in 0..240 {
        fly(&mut b, [100.0, 0.0], META.dt);
        ensure(b.position[0] < META.world.x_max, || format!("pushed out of view to x = {}", b.position[0]))?;
    }
    for name in SCENES {
        for corner in 0..8 {
            let at = |i: usize| f(if corner >> i & 1 == 1 { 3.0 } else { 0.0 });
            let birds = ("birds", ParamValue::Int(40));
            let mut s = swarm(&[scene(name), birds, (RULES[0], at(0)), (RULES[1], at(1)), (RULES[2], at(2))], corner);
            for tick in 0..2400 {
                s.step(META.dt);
                ensure(s.invariant(), || format!("{name}, sliders {corner:03b}: out of bounds at tick {tick}"))?;
            }
        }
    }
    Ok(())
}

fn bits(s: &Swarm) -> Vec<u64> {
    s.state().iter().map(|v| v.to_bits()).collect()
}

fn seeded() -> CheckResult {
    for name in SCENES {
        let mut s = [1, 1, 2].map(|seed| swarm(&[scene(name)], seed));
        for s in &mut s {
            run(s, 2.0);
        }
        ensure(bits(&s[0]) == bits(&s[1]), || format!("{name}: same seed, different run"))?;
        ensure(bits(&s[0]) != bits(&s[2]), || format!("{name}: another seed, same run"))?;
    }
    Ok(())
}

fn live_changes() -> CheckResult {
    let set = |s: &mut Swarm, k: &str, v: ParamValue| s.set_param(k, v).map_err(|err| format!("{err:?}"));
    let mut s = swarm(&[], 5);
    run(&mut s, 3.0);
    let before = bits(&s);
    for rule in RULES {
        set(&mut s, rule, f(2.0))?;
    }
    ensure(bits(&s) == before, || "a rule's slider moved the birds".into())?;
    s.step(META.dt);
    let mut unchanged = swarm(&[], 5);
    run(&mut unchanged, 3.0 + META.dt);
    ensure(bits(&s) != bits(&unchanged), || "the sliders do nothing in flight".into())?;
    for (key, v) in [scene("hawk"), ("birds", ParamValue::Int(30))] {
        run(&mut s, 1.0);
        set(&mut s, key, v)?;
        ensure(bits(&s) == bits(&Swarm::new(&s.params, 5)), || format!("a new {key} did not start over"))?;
    }
    ensure(s.birds().len() == 30 && s.hawk().is_some(), || format!("{} birds", s.birds().len()))
}

fn hud() -> CheckResult {
    let agree = |a: Vec2, b: Vec2| {
        let s = only(&[([0.0, 0.1], a), ([0.0, -0.1], b)], [0.0; 3]);
        s.metrics().iter().map(|m| (m.name, m.value, m.unit)).collect::<Vec<_>>()
    };
    for (b, want) in [([0.2, 0.0], 100.0), ([0.0, 0.5], 0.0), ([-0.5, 0.0], -100.0)] {
        let shown = agree([0.5, 0.0], b);
        ensure(shown == [("t", 0.0, "s"), ("agreement", want, "%")], || format!("{b:?}: {shown:?}"))?;
    }
    let mut s = swarm(&[], 0);
    run(&mut s, 2.0);
    let t = s.metrics()[0].value;
    ensure((t - 2.0).abs() < 1e-9, || format!("the clock shows {t} after 2 seconds"))
}

fn renders() -> CheckResult {
    for (cols, rows) in [(80, 24), (45, 28)] {
        for name in SCENES {
            let mut s = swarm(&[scene(name)], 0);
            run(&mut s, 5.0);
            ensure(s.invariant(), || format!("{name}: a bird is out of view"))?;
            for m in Mode::ALL {
                let (pw, ph) = pixels_per_cell(m);
                let w = META.world;
                let view = View::fit(w.x_min, w.x_max, w.y_min, w.y_max, cols * pw, rows * ph, pixel_aspect(m, 0.5));
                let mut raster = Raster::new(cols * pw, rows * ph);
                s.draw(&mut raster, &view);
                let mut grid = CellGrid::new(cols, rows);
                encode(&raster, m, 0.5, &mut grid);
                let what = format!("{name}, {} mode, {cols}x{rows}", m.name());
                for b in s.birds().iter().chain(&s.hawk()) {
                    let (x, y) = view.to_px(b.position[0], b.position[1]);
                    let c = grid.get(x as usize / pw, y as usize / ph);
                    ensure(c.ch != ' ', || format!("{what}: {b:?} is not drawn"))?;
                }
                let shows = |colour| grid.cells().iter().any(|c| [c.fg, c.bg].contains(&Some(colour)));
                ensure(shows(FLOCK_COLOURS[0]), || format!("{what}: no first flock"))?;
                ensure(shows(FLOCK_COLOURS[1]) == (name == "two-flocks"), || format!("{what}: wrong second flock"))?;
                ensure(shows(HAWK_COLOUR) == (name == "hawk"), || format!("{what}: wrong hawk"))?;
            }
        }
    }
    // At phone size a lone bird is a dash, not a dot, and the hawk is bigger.
    for turn in 0..16 {
        let angle = turn as f64 * std::f64::consts::TAU / 16.0;
        let mut s = only(&[([0.0, 0.0], [CRUISE * cos(angle), CRUISE * sin(angle)])], [0.0; 3]);
        let lit = |s: &Swarm| {
            let mut raster = Raster::new(90, 112);
            s.draw(&mut raster, &View::fit(-1.6, 1.6, -1.0, 1.0, 90, 112, 1.0));
            (0..90 * 112).filter(|i| raster.get(i % 90, i / 90) > 0.5).count()
        };
        let bird = lit(&s);
        s.hawk = Some(Bird { position: [1.0, 0.5], ..s.birds()[0] });
        let hawk = lit(&s) - bird;
        ensure(bird >= 3 && hawk >= 2 * bird, || format!("turned {turn}/16: bird {bird} dots, hawk {hawk}"))?;
    }
    // The dash points back from the head, against the flight.
    let s = only(&[([0.0, 0.0], [CRUISE, 0.0])], [0.0; 3]);
    let mut raster = Raster::new(320, 200);
    s.draw(&mut raster, &View::fit(-1.6, 1.6, -1.0, 1.0, 320, 200, 1.0));
    let (behind, ahead) = (raster.get(156, 100), raster.get(163, 100));
    ensure(behind > 0.5 && ahead == 0.0, || format!("lit {behind} behind the head and {ahead} ahead of it"))?;
    let (head, tail) = (raster.color_at(160, 100), raster.color_at(156, 100));
    ensure(head == Some(FLOCK_COLOURS[0]) && tail.is_some_and(|c| c.g < 180), || {
        format!("the head is {head:?} and the tail {tail:?}")
    })
}
