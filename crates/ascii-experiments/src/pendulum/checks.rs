//! Acceptance checks for the double pendulum (spec: "First experiments /
//! Double pendulum / Acceptance"), run through the experiment itself.
//! Protected by `contracts.lock`.

use super::physics::{Integrator, State, System};
use super::{META, PARAMS, Pendulum};
use crate::check::{Check, CheckResult, ensure};
use ascii_core::{Experiment, ParamValue, ParamValues};
use ascii_render::{CellGrid, Mode, Raster, View, encode, pixel_aspect, pixels_per_cell};

pub static CHECKS: &[Check] = &[
    Check { name: "at the default constants, 2° swings match the linear normal modes within 1%", run: normal_modes },
    Check { name: "with RK4 and no damping, energy drifts under 0.1% over 60 s from 120°/120°", run: rk4_drift },
    Check {
        name: "at every mass and length corner, g 9.81 and 20, RK4 drifts under 0.1% over 60 s from near-upright starts; the defaults take one step per tick and the HUD shows substeps only when above 1",
        run: corners,
    },
    Check { name: "explicit Euler gains energy over 60 s from 120°/120°", run: euler_gains },
    Check {
        name: "symplectic Euler and Verlet keep energy within 5% and 0.5% with no trend over 60 s, and are not RK4",
        run: symplectic_bounded,
    },
    Check { name: "with damping 0.2, energy only falls and is under 80% after 20 s", run: damping_drains },
    Check {
        name: "ghosts start the chosen offset apart, and are more than 0.5 rad from the main run within 20 s from 120°/120°",
        run: ghosts_diverge,
    },
    Check { name: "a run that blows up freezes and is reported instead of going non-finite", run: blow_up_freezes },
    Check { name: "changing a constant live keeps every angle and angular velocity", run: live_change },
    Check { name: "every render mode draws the pendulum at 80x24", run: renders },
];

fn pendulum(params: &[(&str, ParamValue)]) -> Pendulum {
    let mut p = ParamValues::defaults(PARAMS);
    for (k, v) in params {
        p.set(PARAMS, k, *v).expect("check uses valid params");
    }
    let mut e = Pendulum::empty();
    e.reset(&p, 0);
    e
}

fn method(name: &str) -> (&'static str, ParamValue) {
    let i = ["rk4", "verlet", "symplectic-euler", "euler"].iter().position(|m| *m == name).expect("known method");
    ("method", ParamValue::Choice(i))
}

/// The main run's energy after every step for `secs` of sim time.
fn energies(e: &mut Pendulum, secs: f64) -> Vec<f64> {
    (0..(secs / META.dt).round() as usize)
        .map(|_| {
            e.step(META.dt);
            e.energy()
        })
        .collect()
}

fn mean(s: &[f64]) -> f64 {
    s.iter().sum::<f64>() / s.len() as f64
}

fn normal_modes() -> CheckResult {
    let base = pendulum(&[]);
    for (omega, ratio) in base.system().normal_modes() {
        let a2 = 2.0 * ratio;
        let mut e =
            pendulum(&[("a1", ParamValue::Float(2.0)), ("a2", ParamValue::Float(a2)), ("ghosts", ParamValue::Int(0))]);
        let (mut prev, mut t, mut crossings) = (e.main().theta1, 0.0, Vec::new());
        while crossings.len() < 6 && t < 60.0 {
            e.step(META.dt);
            t += META.dt;
            let now = e.main().theta1;
            if prev < 0.0 && now >= 0.0 {
                crossings.push(t - META.dt * now / (now - prev));
            }
            prev = now;
        }
        ensure(crossings.len() == 6, || {
            format!("mode {omega:.4} rad/s: only {} upward crossings in 60 s", crossings.len())
        })?;
        let (measured, want) = ((crossings[5] - crossings[0]) / 5.0, std::f64::consts::TAU / omega);
        ensure((measured / want - 1.0).abs() < 0.01, || format!("mode period {measured:.5} s vs linear {want:.5} s"))?;
    }
    Ok(())
}

fn rk4_drift() -> CheckResult {
    let mut e = pendulum(&[method("rk4"), ("d", ParamValue::Float(0.0))]);
    let e0 = e.energy();
    let worst = energies(&mut e, 60.0).iter().map(|x| (x / e0 - 1.0).abs()).fold(0.0, f64::max);
    ensure(worst < 0.001, || format!("RK4 energy drift reached {:.4}%", worst * 100.0))?;
    let want = (e.energy() / e0 - 1.0) * 100.0;
    ensure((e.drift_percent() - want).abs() < 1e-9, || {
        format!("drift metric {} % vs (E/E0 − 1)·100 = {want} %", e.drift_percent())
    })?;
    ensure(e.drift_percent().abs() < 0.1, || format!("drift metric says {:.4}%", e.drift_percent()))
}

/// The slider ranges' stiff corners need substeps (see `Pendulum::substeps`);
/// the defaults must not, so the spec's numbers stay measured at 1/240 s.
fn corners() -> CheckResult {
    let defaults = pendulum(&[]);
    ensure(defaults.substeps() == 1, || format!("defaults take {} substeps", defaults.substeps()))?;
    ensure(defaults.metrics().iter().all(|m| m.name != "substeps"), || {
        "the HUD shows substeps at the defaults".into()
    })?;
    let f = ParamValue::Float;
    let stiff = pendulum(&[("m1", f(0.5)), ("m2", f(3.0)), ("l1", f(0.5)), ("l2", f(0.5)), ("g", f(20.0))]);
    let shown = stiff.metrics().iter().find(|m| m.name == "substeps").map(|m| m.value);
    ensure(stiff.substeps() > 1 && shown == Some(stiff.substeps() as f64), || {
        format!("stiff corner: {} substeps, HUD shows {shown:?}", stiff.substeps())
    })?;
    for m1 in [0.5, 3.0] {
        for m2 in [0.5, 3.0] {
            for l1 in [0.5, 2.0] {
                for l2 in [0.5, 2.0] {
                    for g in [9.81, 20.0] {
                        for (a1, a2) in [(-179.0, -179.0), (180.0, 0.0), (179.0, -179.0)] {
                            let mut e = pendulum(&[
                                ("m1", f(m1)),
                                ("m2", f(m2)),
                                ("l1", f(l1)),
                                ("l2", f(l2)),
                                ("g", f(g)),
                                ("a1", f(a1)),
                                ("a2", f(a2)),
                                ("ghosts", ParamValue::Int(0)),
                            ]);
                            let e0 = e.energy();
                            let worst = energies(&mut e, 60.0).iter().map(|x| (x / e0 - 1.0).abs()).fold(0.0, f64::max);
                            ensure(worst < 0.001, || {
                                format!(
                                    "m1 {m1} m2 {m2} l1 {l1} l2 {l2} g {g} from {a1}°/{a2}°: RK4 drift {:.4}% with {} substeps",
                                    worst * 100.0,
                                    e.substeps()
                                )
                            })?;
                        }
                    }
                }
            }
        }
    }
    Ok(())
}

fn euler_gains() -> CheckResult {
    let mut e = pendulum(&[method("euler")]);
    let e0 = e.energy();
    let s = energies(&mut e, 60.0);
    let tenth = s.len() / 10;
    let (first, last) = (mean(&s[..tenth]), mean(&s[s.len() - tenth..]));
    ensure(last > first && last / e0 - 1.0 > 0.05, || {
        format!("first 6 s {first:.3} J, last 6 s {last:.3} J, start {e0:.3} J")
    })?;
    ensure(e.drift_percent() > 5.0, || format!("drift metric says {:.2}%", e.drift_percent()))?;
    // At the real timestep nothing blows up, so nothing may freeze.
    ensure(e.diverged() == 0, || format!("{} runs froze without blowing up", e.diverged()))
}

/// Measured in PR #12: symplectic Euler peaks near 3%, Verlet near 0.14%.
/// The lower bounds fail if a method quietly runs another scheme.
fn symplectic_bounded() -> CheckResult {
    for (name, low, bound) in [("symplectic-euler", 0.005, 0.05), ("verlet", 0.0002, 0.005)] {
        let mut e = pendulum(&[method(name)]);
        let e0 = e.energy();
        let s = energies(&mut e, 60.0);
        let worst = s.iter().map(|x| (x / e0 - 1.0).abs()).fold(0.0, f64::max);
        let tenth = s.len() / 10;
        let trend = (mean(&s[s.len() - tenth..]) - mean(&s[..tenth])) / e0;
        ensure(worst < bound && worst > low, || format!("{name}: energy off by {:.3}%", worst * 100.0))?;
        ensure(trend.abs() < 0.001, || format!("{name}: energy trend {:.3}%", trend * 100.0))?;
    }
    Ok(())
}

fn damping_drains() -> CheckResult {
    let mut e = pendulum(&[("d", ParamValue::Float(0.2))]);
    let e0 = e.energy();
    let s = energies(&mut e, 20.0);
    let rise = s.windows(2).position(|w| w[1] > w[0] + 1e-9 * w[0].abs().max(1.0));
    ensure(rise.is_none(), || format!("energy rose at step {}", rise.unwrap_or(0) + 1))?;
    ensure(s[s.len() - 1] < 0.8 * e0, || format!("energy {:.3} J after 20 s from {e0:.3} J", s[s.len() - 1]))
}

fn ghosts_diverge() -> CheckResult {
    // Ghost k starts with the upper angle k·offset larger, the lower angle
    // equal, for the offset chosen.
    for (i, offset) in [1e-12, 1e-9, 1e-6, 1e-3].into_iter().enumerate() {
        let e = pendulum(&[("nudge", ParamValue::Choice(i)), ("ghosts", ParamValue::Int(3))]);
        let main = e.main();
        for (k, g) in e.runs().enumerate() {
            let want = State::at_rest(main.theta1 + k as f64 * offset, main.theta2);
            ensure(g == want, || format!("offset {offset:e}: ghost {k} starts at {g:?}, not {want:?}"))?;
        }
        ensure((e.gap() / (3.0 * offset) - 1.0).abs() < 1e-3, || {
            format!("offset {offset:e}: ghosts start {:e} rad apart", e.gap())
        })?;
    }
    let mut e = pendulum(&[]);
    ensure(e.ghost_count() > 0, || "ghosts are off by default".into())?;
    // The metric is the largest wrapped gap over both angles, every tick.
    let wrap = |a: f64, b: f64| {
        let d = (a - b).rem_euclid(std::f64::consts::TAU);
        d.min(std::f64::consts::TAU - d)
    };
    let mut apart = None;
    for t in 1..=(20.0 / META.dt) as usize {
        e.step(META.dt);
        let main = e.main();
        let want =
            e.runs().skip(1).map(|g| wrap(g.theta1, main.theta1).max(wrap(g.theta2, main.theta2))).fold(0.0, f64::max);
        ensure(e.gap() == want, || {
            format!("tick {t}: gap metric {} rad, largest gap over both angles {want} rad", e.gap())
        })?;
        if apart.is_none() && e.gap() > 0.5 {
            apart = Some(t);
        }
    }
    ensure(apart.is_some(), || format!("largest gap after 20 s: {:.3e} rad", e.gap()))
}

fn blow_up_freezes() -> CheckResult {
    // Explicit Euler with a far too large step blows up within a few steps.
    let mut e = pendulum(&[method("euler")]);
    for t in 0..2000 {
        e.step(0.2);
        ensure(e.invariant(), || format!("invariant false at step {t}"))?;
        ensure(e.state().iter().all(|v| v.is_finite()), || format!("non-finite state at step {t}"))?;
    }
    let runs = e.ghost_count() + 1;
    ensure(e.diverged() == runs, || format!("{} of {runs} runs blew up; expected all", e.diverged()))?;
    let frozen: Vec<u64> = e.state().iter().map(|v| v.to_bits()).collect();
    e.step(0.2);
    ensure(e.state().iter().map(|v| v.to_bits()).eq(frozen), || "a frozen run moved".into())?;
    // Live changes do not thaw a frozen run; only a restart does.
    e.set_param("g", ParamValue::Float(5.0)).map_err(|err| format!("g: {err}"))?;
    e.set_param("m2", ParamValue::Float(2.0)).map_err(|err| format!("m2: {err}"))?;
    ensure(e.diverged() == runs, || format!("a live change thawed runs: {} of {runs} frozen", e.diverged()))?;
    let held: Vec<u64> = e.state().iter().map(|v| v.to_bits()).collect();
    e.step(META.dt);
    ensure(e.state().iter().map(|v| v.to_bits()).eq(held), || "a frozen run moved after a live change".into())?;
    ensure(e.metrics().iter().any(|m| m.name == "diverged" && m.value >= 1.0), || "blow-up not reported".into())?;
    e.reset(&ParamValues::defaults(PARAMS), 0);
    ensure(e.diverged() == 0 && e.state().iter().all(|v| v.is_finite()), || "reset did not clear the blow-up".into())?;
    ensure(e.metrics().iter().all(|m| m.name != "diverged"), || "the HUD still reports a blow-up after reset".into())
}

fn live_change() -> CheckResult {
    let mut e = pendulum(&[]);
    for _ in 0..500 {
        e.step(META.dt);
    }
    // Each mass and length on its own, then g: angles bit-equal, ω kept.
    for (key, v) in [("m1", 1.7), ("m2", 2.5), ("l1", 0.7), ("l2", 1.4), ("g", 3.0)] {
        let before: Vec<(f64, f64, [f64; 2])> = e.runs().map(|s| (s.theta1, s.theta2, e.system().dh_dp(&s))).collect();
        e.set_param(key, ParamValue::Float(v)).map_err(|err| format!("{key}: {err}"))?;
        let sys = e.system();
        for (i, (s, b)) in e.runs().zip(before).enumerate() {
            let w = sys.dh_dp(&s);
            let close = |a: f64, b: f64| (a - b).abs() <= 1e-9 * (1.0 + b.abs());
            ensure(s.theta1 == b.0 && s.theta2 == b.1, || format!("{key}: run {i}: angles changed"))?;
            ensure(close(w[0], b.2[0]) && close(w[1], b.2[1]), || format!("{key}: run {i}: ω {w:?} was {:?}", b.2))?;
        }
        ensure(e.drift_percent().abs() < 1e-9, || format!("{key}: drift does not restart: {}%", e.drift_percent()))?;
    }
    let sys: System = e.system();
    ensure(sys.m1 == 1.7 && sys.m2 == 2.5 && sys.l1 == 0.7 && sys.l2 == 1.4 && sys.g == 3.0, || {
        format!("constants not applied: {sys:?}")
    })?;
    // The integrator and damping also change live: same angles and momenta
    // (the constants that set p did not change), then the new scheme steps.
    let mut e = pendulum(&[]);
    for _ in 0..500 {
        e.step(META.dt);
    }
    let before: Vec<State> = e.runs().collect();
    e.set_param("method", method("euler").1).map_err(|err| format!("method: {err}"))?;
    e.set_param("d", ParamValue::Float(0.1)).map_err(|err| format!("d: {err}"))?;
    ensure(e.runs().eq(before.iter().copied()), || "switching method or damping moved the runs".into())?;
    let sys = e.system();
    ensure(sys.damping == 0.1, || format!("damping not applied: {}", sys.damping))?;
    e.step(META.dt);
    for (i, (got, s)) in e.runs().zip(before).enumerate() {
        let want = Integrator::Euler.step(&sys, &s, META.dt);
        ensure(got == want, || format!("run {i}: the next step is not explicit Euler with damping 0.1"))?;
    }
    ensure(e.set_param("m1", ParamValue::Float(99.0)).is_err(), || "out-of-range mass accepted".into())
}

fn renders() -> CheckResult {
    let e = pendulum(&[]);
    let w = META.world;
    for mode in Mode::ALL {
        let (pw, ph) = pixels_per_cell(mode);
        let mut raster = Raster::new(80 * pw, 24 * ph);
        let view = View::fit(w.x_min, w.x_max, w.y_min, w.y_max, 80 * pw, 24 * ph, pixel_aspect(mode, 0.5));
        e.draw(&mut raster, &view);
        let mut grid = CellGrid::new(80, 24);
        encode(&raster, mode, 0.5, &mut grid);
        // The lower bob of the main run must be drawn where it is.
        let ((_, _), (x2, y2)) = e.bob_positions(&e.main());
        let (px, py) = view.to_px(x2, y2);
        let (col, row) = ((px / pw as f64) as usize, (py / ph as f64) as usize);
        ensure(col < 80 && row < 24, || format!("{}: lower bob off screen", mode.name()))?;
        ensure(grid.get(col, row).ch != ' ', || {
            format!("{}: nothing drawn at the lower bob ({col}, {row})", mode.name())
        })?;
        // In ramp mode a cell is one pixel and keeps the last colour drawn
        // there, so the bob itself (drawn after rods and trail) must show.
        if mode == Mode::Ramp {
            ensure(grid.get(col, row).fg == Some(super::BOB2), || {
                format!("ramp: the lower bob's colour is not at ({col}, {row})")
            })?;
        }
    }
    Ok(())
}
