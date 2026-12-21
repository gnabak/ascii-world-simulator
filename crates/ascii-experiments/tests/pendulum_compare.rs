//! Comparison mode of the pendulum: a split screen with the same start under
//! two integrators (spec: "First experiments / Double pendulum").
//! Protected by `contracts.lock`.

use ascii_core::{Experiment, ParamValue, ParamValues};
use ascii_experiments::pendulum::physics::State;
use ascii_experiments::pendulum::{META, METHODS, PARAMS, Pendulum};
use ascii_render::{Raster, View};

fn pendulum(params: &[(&str, ParamValue)]) -> Pendulum {
    let mut p = ParamValues::defaults(PARAMS);
    for (k, v) in params {
        p.set(PARAMS, k, *v).unwrap();
    }
    Pendulum::new(&p)
}

fn run(e: &mut Pendulum, ticks: usize) {
    for _ in 0..ticks {
        e.step(META.dt);
    }
}

fn bits(s: State) -> [u64; 4] {
    [s.theta1, s.theta2, s.p1, s.p2].map(f64::to_bits)
}

/// Each side is bit for bit the run its integrator gives alone, for every
/// pair, at the defaults and where a tick takes several substeps.
#[test]
fn each_side_is_the_run_its_integrator_gives_alone() {
    let choice = ParamValue::Choice;
    for m1 in [1.0, 0.5] {
        for (left, (left_name, _)) in METHODS.iter().enumerate() {
            for (right, (right_name, _)) in METHODS.iter().enumerate() {
                let mass = ("m1", ParamValue::Float(m1));
                let mut both = pendulum(&[mass, ("method", choice(left)), ("versus", choice(right + 1))]);
                let mut a = pendulum(&[mass, ("method", choice(left))]);
                let mut b = pendulum(&[mass, ("method", choice(right))]);
                for _ in 0..4 {
                    run(&mut both, 150);
                    run(&mut a, 150);
                    run(&mut b, 150);
                    let sides: Vec<_> = both.runs().map(bits).collect();
                    let names = (left_name, right_name);
                    assert_eq!(sides, [bits(a.main()), bits(b.main())], "m1 {m1}, {names:?}");
                    assert_eq!(both.drift_percent(), a.drift_percent(), "m1 {m1}, {names:?}");
                    assert_eq!(both.right_drift_percent(), Some(b.drift_percent()), "m1 {m1}, {names:?}");
                }
            }
        }
    }
}

/// The same holds after a live change of any physical constant: both drifts
/// start again from 0, each against its own energy, although the sides have
/// drifted apart by then.
#[test]
fn a_live_change_of_a_constant_treats_each_side_as_if_alone() {
    let choice = ParamValue::Choice;
    for (left, right) in [(0, 3), (3, 0)] {
        for (key, v) in [("g", 5.0), ("d", 0.1), ("m1", 1.5), ("m2", 2.0), ("l1", 1.5), ("l2", 0.7)] {
            let mut both = pendulum(&[("method", choice(left)), ("versus", choice(right + 1))]);
            let mut alone = [left, right].map(|m| pendulum(&[("method", choice(m))]));
            run(&mut both, 3600);
            both.set_param(key, ParamValue::Float(v)).unwrap();
            for e in &mut alone {
                run(e, 3600);
                e.set_param(key, ParamValue::Float(v)).unwrap();
            }
            assert!(both.invariant(), "{key}: the trails no longer match");
            assert_eq!((both.drift_percent(), both.right_drift_percent()), (0.0, Some(0.0)), "{key}");
            // The state includes the right side's new start energy (last).
            let energy = both.system().energy(&both.runs().nth(1).unwrap());
            assert_eq!(both.state().last(), Some(&energy), "{key}");
            run(&mut both, 1200);
            alone.iter_mut().for_each(|e| run(e, 1200));
            let what = format!("{key}, {} against {}", METHODS[left].0, METHODS[right].0);
            assert_eq!(
                both.runs().map(bits).collect::<Vec<_>>(),
                [bits(alone[0].main()), bits(alone[1].main())],
                "{what}"
            );
            assert_eq!(both.drift_percent(), alone[0].drift_percent(), "{what}");
            assert_eq!(both.right_drift_percent(), Some(alone[1].drift_percent()), "{what}");
        }
    }
}

/// A side freezes at the step where it would alone, while the other side
/// goes on: with steps of 0.1 s Euler blows up within 2 s and RK4 does not.
#[test]
fn a_side_that_blows_up_freezes_as_it_would_alone() {
    let choice = ParamValue::Choice;
    for (left, right) in [(0, 3), (3, 0)] {
        let mut both = pendulum(&[("method", choice(left)), ("versus", choice(right + 1))]);
        let mut alone = [left, right].map(|m| pendulum(&[("method", choice(m)), ("ghosts", ParamValue::Int(0))]));
        for step in 1..=200 {
            both.step(0.1);
            alone.iter_mut().for_each(|e| e.step(0.1));
            let what = format!("{} against {}, step {step}", METHODS[left].0, METHODS[right].0);
            assert_eq!(
                both.runs().map(bits).collect::<Vec<_>>(),
                [bits(alone[0].main()), bits(alone[1].main())],
                "{what}"
            );
            assert_eq!(both.diverged(), alone[0].diverged() + alone[1].diverged(), "{what}");
        }
        for (e, m) in alone.iter().zip([left, right]) {
            assert_eq!(e.diverged(), usize::from(m == 3), "{} alone", METHODS[m].0);
        }
    }
}

/// The energy limit for freezing is each side's own: with gravity switched
/// off, the limit rests on the energy a side has left, and neither side takes
/// the other's.
#[test]
fn each_side_has_its_own_freeze_limit() {
    let (f, choice) = (ParamValue::Float, ParamValue::Choice);
    let start = [("a1", f(30.0)), ("a2", f(30.0))];
    for (left, right) in [(0, 3), (3, 0)] {
        for ticks in (6980..7100).step_by(6) {
            let mut both = pendulum(&[start[0], start[1], ("method", choice(left)), ("versus", choice(right + 1))]);
            let mut alone = [left, right]
                .map(|m| pendulum(&[start[0], start[1], ("method", choice(m)), ("ghosts", ParamValue::Int(0))]));
            for e in alone.iter_mut().chain([&mut both]) {
                run(e, ticks);
                e.set_param("g", f(0.0)).unwrap();
                run(e, 480);
            }
            let what = format!("{} against {}, g off after {ticks} ticks", METHODS[left].0, METHODS[right].0);
            assert_eq!(
                both.runs().map(bits).collect::<Vec<_>>(),
                [bits(alone[0].main()), bits(alone[1].main())],
                "{what}"
            );
            assert_eq!(both.diverged(), alone[0].diverged() + alone[1].diverged(), "{what}");
        }
    }
}

/// The HUD names both integrators, for every pair.
#[test]
fn the_hud_names_both_sides() {
    let choice = ParamValue::Choice;
    for (left, (l, _)) in METHODS.iter().enumerate() {
        for (right, (r, _)) in METHODS.iter().enumerate() {
            let e = pendulum(&[("method", choice(left)), ("versus", choice(right + 1))]);
            let names: Vec<_> = e.metrics().iter().map(|m| m.name.to_string()).collect();
            assert_eq!(names, [format!("left ({l}) drift"), format!("right ({r}) drift"), "gap".into()]);
        }
    }
}

/// Each half of the picture is that run drawn alone in a raster half as wide,
/// brightness and colour, with a dividing line down the right half's first
/// column.
#[test]
fn each_half_shows_its_own_run() {
    let choice = ParamValue::Choice;
    let w = META.world;
    for (width, height, aspect) in [(160, 96, 1.0), (81, 97, 1.0), (160, 48, 0.5), (60, 96, 1.7)] {
        let mut both = pendulum(&[("versus", choice(4))]);
        let alone = [0, 3].map(|m| {
            let mut e = pendulum(&[("method", choice(m)), ("ghosts", ParamValue::Int(0))]);
            run(&mut e, 3000);
            e
        });
        run(&mut both, 3000);
        let half = width / 2;
        let fit = |px| View::fit(w.x_min, w.x_max, w.y_min, w.y_max, px, height, aspect);
        let mut raster = Raster::new(width, height);
        both.draw(&mut raster, &fit(width));
        for (side, e) in alone.iter().enumerate() {
            let mut want = Raster::new(half, height);
            e.draw(&mut want, &fit(half));
            let at = if side == 0 { 0 } else { width - half };
            for y in 0..height {
                for x in 0..half {
                    if at + x == width - half {
                        assert!(raster.get(at + x, y) >= 0.5, "{width}x{height}: no divider at row {y}");
                        continue;
                    }
                    let colours = (raster.color_at(at + x, y), want.color_at(x, y));
                    let (got, want) = (raster.get(at + x, y), want.get(x, y));
                    assert!((got - want).abs() < 1e-3, "{width}x{height} side {side} ({x}, {y}): {got} vs {want}");
                    assert!(
                        want < 1e-3 || colours.0 == colours.1,
                        "{width}x{height} side {side} ({x}, {y}): {colours:?}"
                    );
                }
            }
        }
    }
}

/// What the mode is for: from the same start, Euler's energy grows while
/// RK4's does not, and the HUD says so.
#[test]
fn the_hud_shows_eulers_energy_gain_next_to_rk4() {
    let mut e = pendulum(&[("versus", ParamValue::Choice(4))]);
    run(&mut e, 15 * 240);
    let m = e.metrics();
    let value = |name: &str| m.iter().find(|m| m.name == name).unwrap_or_else(|| panic!("no `{name}`")).value;
    assert!(value("left (rk4) drift").abs() < 0.01, "rk4 drift {}", value("left (rk4) drift"));
    assert!(value("right (euler) drift") > 5.0, "euler drift {}", value("right (euler) drift"));
    let [a, b] = [0, 1].map(|i| e.runs().nth(i).unwrap());
    let apart = |x: f64, y: f64| {
        let d = (x - y).rem_euclid(std::f64::consts::TAU);
        d.min(std::f64::consts::TAU - d)
    };
    let gap = apart(a.theta1, b.theta1).max(apart(a.theta2, b.theta2));
    assert!(gap > 0.1 && (value("gap") - gap).abs() < 1e-12, "gap {} but the sides are {gap} apart", value("gap"));
    // `gap` covers both angles: at times the lower rods differ more.
    let mut early = pendulum(&[("versus", ParamValue::Choice(4))]);
    let mut lower_was_wider = false;
    for _ in 0..2400 {
        early.step(META.dt);
        let [a, b] = [0, 1].map(|i| early.runs().nth(i).unwrap());
        let (d1, d2) = (apart(a.theta1, b.theta1), apart(a.theta2, b.theta2));
        assert!((early.gap() - d1.max(d2)).abs() < 1e-12);
        lower_was_wider |= d2 > d1 + 0.01;
    }
    assert!(lower_was_wider, "the lower rods never differed more than the upper ones");
    let off: Vec<_> = pendulum(&[]).metrics().iter().map(|m| m.name).collect();
    assert_eq!(off, ["energy", "drift", "gap"], "comparison off");
    assert_eq!(pendulum(&[]).right_drift_percent(), None);
}

/// Both sides start alike whatever the ghost settings, and changing either
/// integrator starts them again.
#[test]
fn both_sides_start_alike_and_restart_with_either_integrator() {
    let mut e = pendulum(&[
        ("versus", ParamValue::Choice(4)),
        ("ghosts", ParamValue::Int(5)),
        ("nudge", ParamValue::Choice(3)),
    ]);
    let alike = |e: &Pendulum, what: &str| {
        let r: Vec<_> = e.runs().map(bits).collect();
        assert_eq!((r.len(), e.trail_len(), e.ghost_count()), (2, 0, 0), "{what}");
        assert_eq!(r[0], r[1], "{what}");
        // Both trails are empty: the invariant wants them equally long.
        assert!(e.invariant(), "{what}");
    };
    alike(&e, "start");
    for (key, v) in [("versus", 3), ("method", 1)] {
        run(&mut e, 500);
        e.set_param(key, ParamValue::Choice(v)).unwrap();
        alike(&e, key);
    }
    // The ghost settings are kept for later and disturb nothing now.
    run(&mut e, 500);
    let before = (e.state(), e.trail_len());
    e.set_param("ghosts", ParamValue::Int(4)).unwrap();
    e.set_param("nudge", ParamValue::Choice(0)).unwrap();
    assert_eq!((e.state(), e.trail_len()), before, "a ghost setting disturbed the comparison");
    e.set_param("versus", ParamValue::Choice(0)).unwrap();
    assert_eq!((e.runs().count(), e.ghost_count()), (5, 4), "ghosts back when the comparison ends");
}
