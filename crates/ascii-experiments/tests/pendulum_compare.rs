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

/// Each half of the picture is that run drawn alone in a raster half as wide,
/// apart from the dividing column.
#[test]
fn each_half_shows_its_own_run() {
    let choice = ParamValue::Choice;
    let w = META.world;
    for (width, height) in [(160, 96), (81, 97), (60, 96)] {
        let mut both = pendulum(&[("versus", choice(4))]);
        let alone = [0, 3].map(|m| {
            let mut e = pendulum(&[("method", choice(m)), ("ghosts", ParamValue::Int(0))]);
            run(&mut e, 3000);
            e
        });
        run(&mut both, 3000);
        let half = width / 2;
        let fit = |px| View::fit(w.x_min, w.x_max, w.y_min, w.y_max, px, height, 1.0);
        let mut raster = Raster::new(width, height);
        both.draw(&mut raster, &fit(width));
        for (side, e) in alone.iter().enumerate() {
            let mut want = Raster::new(half, height);
            e.draw(&mut want, &fit(half));
            let at = if side == 0 { 0 } else { width - half };
            for y in 0..height {
                for x in 0..half {
                    if at + x == width - half {
                        continue;
                    }
                    let (got, want) = (raster.get(at + x, y), want.get(x, y));
                    assert!((got - want).abs() < 1e-3, "{width}x{height} side {side} ({x}, {y}): {got} vs {want}");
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
    assert!(value("drift").abs() < 0.01, "rk4 drift {}", value("drift"));
    assert!(value("right (euler) drift") > 5.0, "euler drift {}", value("right (euler) drift"));
    let off = pendulum(&[]);
    assert!(off.metrics().iter().all(|m| !m.name.starts_with("right")), "right side shown with comparison off");
    assert_eq!(off.right_drift_percent(), None);
}

/// Both sides start alike whatever the ghost settings, and changing either
/// integrator starts them again; a physical constant changes both live.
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
    };
    alike(&e, "start");
    for (key, v) in [("versus", 3), ("method", 1), ("nudge", 0)] {
        run(&mut e, 500);
        e.set_param(key, ParamValue::Choice(v)).unwrap();
        alike(&e, key);
    }
    run(&mut e, 500);
    let before: Vec<_> = e.runs().map(bits).collect();
    e.set_param("g", ParamValue::Float(5.0)).unwrap();
    assert_eq!(e.runs().map(bits).collect::<Vec<_>>(), before, "a live change of g moved a side");
    assert!(e.invariant());
    e.set_param("versus", ParamValue::Choice(0)).unwrap();
    assert_eq!((e.runs().count(), e.ghost_count()), (6, 5), "ghosts back when the comparison ends");
}
