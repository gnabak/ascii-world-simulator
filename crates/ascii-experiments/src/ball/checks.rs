//! Acceptance checks for the bouncing-ball experiment. Protected by
//! `contracts.lock`.

use super::{Ball, META, PARAMS};
use crate::check::{Check, CheckResult, ensure};
use ascii_core::{Experiment, ParamValue, ParamValues};
use ascii_render::Mode;

pub static CHECKS: &[Check] = &[
    Check { name: "balls never leave the box", run: stays_inside },
    Check { name: "with restitution 0 every ball comes to rest on the floor", run: comes_to_rest },
    Check { name: "with no gravity and restitution 1 kinetic energy is conserved", run: elastic_conserves_energy },
    Check {
        name: "with restitution 0.85 energy falls by more than half in 60 s and never rises above 101%",
        run: damped_loses_energy,
    },
    Check { name: "same seed gives the same run; another seed gives another", run: deterministic },
    Check { name: "every render mode draws the balls at 80x24", run: renders },
];

fn ball(params: &[(&str, ParamValue)], seed: u64) -> Ball {
    let mut p = ParamValues::defaults(PARAMS);
    for (k, v) in params {
        p.set(PARAMS, k, *v).expect("check uses valid params");
    }
    let mut b = Ball::empty();
    b.reset(&p, seed);
    b
}

fn run(b: &mut Ball, ticks: usize) -> CheckResult {
    for t in 0..ticks {
        b.step(META.dt);
        ensure(b.invariant(), || format!("invariant broken at tick {}", t + 1))?;
    }
    Ok(())
}

fn stays_inside() -> CheckResult {
    for seed in [1, 2, 3] {
        for (g, e, r) in [(30.0, 1.0, 2.0), (9.81, 0.85, 0.2), (0.0, 1.0, 0.6)] {
            let mut b = ball(
                &[
                    ("g", ParamValue::Float(g)),
                    ("e", ParamValue::Float(e)),
                    ("r", ParamValue::Float(r)),
                    ("n", ParamValue::Int(12)),
                ],
                seed,
            );
            run(&mut b, 20_000)?;
        }
    }
    Ok(())
}

fn comes_to_rest() -> CheckResult {
    let mut b = ball(&[("e", ParamValue::Float(0.0))], 7);
    run(&mut b, 2_400)?; // 10 s
    for (i, body) in b.bodies().iter().enumerate() {
        ensure(body.vy.abs() < 1e-9 && (body.y - b.r).abs() < 1e-9, || {
            format!("ball {i} still moving vertically: y={} vy={}", body.y, body.vy)
        })?;
    }
    Ok(())
}

fn kinetic(b: &Ball) -> f64 {
    b.bodies().iter().map(|p| 0.5 * (p.vx * p.vx + p.vy * p.vy)).sum()
}

fn elastic_conserves_energy() -> CheckResult {
    let mut b = ball(&[("g", ParamValue::Float(0.0)), ("e", ParamValue::Float(1.0))], 11);
    let k0 = kinetic(&b);
    run(&mut b, 10_000)?;
    let rel = (kinetic(&b) - k0).abs() / k0;
    ensure(rel < 1e-9, || format!("kinetic energy changed by {rel:e}"))
}

fn damped_loses_energy() -> CheckResult {
    let mut b = ball(&[], 5);
    let e0 = b.energy();
    for t in 0..14_400 {
        b.step(META.dt);
        let e = b.energy();
        ensure(e <= e0 * 1.01, || format!("energy rose to {:.3}% of start at tick {}", 100.0 * e / e0, t + 1))?;
    }
    let e1 = b.energy();
    ensure(e1 < 0.5 * e0, || format!("energy only fell to {:.1}% of start", 100.0 * e1 / e0))
}

fn deterministic() -> CheckResult {
    let mut a = ball(&[], 42);
    let mut b = ball(&[], 42);
    let mut c = ball(&[], 43);
    run(&mut a, 3_000)?;
    run(&mut b, 3_000)?;
    run(&mut c, 3_000)?;
    let bits = |x: &Ball| x.state().iter().map(|v| v.to_bits()).collect::<Vec<_>>();
    ensure(bits(&a) == bits(&b), || "same seed diverged".into())?;
    ensure(bits(&a) != bits(&c), || "different seeds gave identical runs".into())
}

fn renders() -> CheckResult {
    let reg = crate::find("ball").ok_or("ball is not registered")?;
    let r = crate::runner(reg, ParamValues::defaults(PARAMS), 42);
    for m in Mode::ALL {
        let g = r.render(80, 24, m, 0.5);
        let lit = g.cells().iter().filter(|c| c.ch != ' ').count();
        ensure(lit >= 5, || format!("{} mode drew only {lit} cells", m.name()))?;
    }
    Ok(())
}
