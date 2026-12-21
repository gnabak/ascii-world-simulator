//! The double pendulum's physics against the spec's acceptance numbers
//! (spec: "First experiments / Double pendulum"). Protected by `contracts.lock`.

use ascii_experiments::pendulum::physics::{Integrator, State, System};
use std::f64::consts::PI;

const DT: f64 = 1.0 / 240.0;

fn deg(d: f64) -> f64 {
    d * PI / 180.0
}

/// m1 = m2 = 1 kg, l1 = l2 = 1 m, g = 9.81 m/s², no damping.
fn unit() -> System {
    System { m1: 1.0, m2: 1.0, l1: 1.0, l2: 1.0, g: 9.81, damping: 0.0 }
}

/// Runs `secs` of sim time; returns the energy after every step.
fn energies(sys: &System, mut s: State, how: Integrator, secs: f64) -> Vec<f64> {
    let n = (secs / DT).round() as usize;
    (0..n)
        .map(|_| {
            s = how.step(sys, &s, DT);
            sys.energy(&s)
        })
        .collect()
}

#[test]
fn hamilton_equations_match_finite_differences_of_the_energy() {
    // Unequal masses and lengths so no term cancels by symmetry.
    let sys = System { m1: 1.3, m2: 0.7, l1: 0.9, l2: 1.4, g: 9.81, damping: 0.0 };
    let s = State { theta1: 0.7, theta2: -1.9, p1: 0.8, p2: -0.35 };
    let h = 1e-6;
    let (dth, dp) = (sys.dh_dtheta(&s), sys.dh_dp(&s));
    let num = |which: usize| {
        let (mut a, mut b) = (s, s);
        let (fa, fb): (&mut f64, &mut f64) = match which {
            0 => (&mut a.theta1, &mut b.theta1),
            1 => (&mut a.theta2, &mut b.theta2),
            2 => (&mut a.p1, &mut b.p1),
            _ => (&mut a.p2, &mut b.p2),
        };
        *fa += h;
        *fb -= h;
        (sys.energy(&a) - sys.energy(&b)) / (2.0 * h)
    };
    let analytic = [dth[0], dth[1], dp[0], dp[1]];
    for (i, want) in analytic.iter().enumerate() {
        let got = num(i);
        assert!((got - want).abs() < 1e-6, "dH/d{} analytic {want} vs numeric {got}", ["θ1", "θ2", "p1", "p2"][i]);
    }
}

#[test]
fn bob_positions_keep_the_rod_lengths() {
    let sys = System { m1: 1.0, m2: 2.0, l1: 0.8, l2: 1.3, g: 9.81, damping: 0.0 };
    for (t1, t2) in [(0.0, 0.0), (deg(120.0), deg(-45.0)), (3.0, 9.0)] {
        let ((x1, y1), (x2, y2)) = sys.positions(&State { theta1: t1, theta2: t2, p1: 0.0, p2: 0.0 });
        assert!((x1.hypot(y1) - 0.8).abs() < 1e-12);
        assert!(((x2 - x1).hypot(y2 - y1) - 1.3).abs() < 1e-12);
    }
    // Hanging straight down: both bobs on the axis below the pivot, zero energy.
    let down = State::at_rest(0.0, 0.0);
    let ((x1, y1), (x2, y2)) = sys.positions(&down);
    assert_eq!((x1, x2), (0.0, 0.0));
    assert!((y1 + 0.8).abs() < 1e-12 && (y2 + 2.1).abs() < 1e-12, "{y1} {y2}");
    assert_eq!(sys.energy(&down), 0.0);
    // Angles are counter-clockwise from straight down: +90° points along +x.
    let ((x1, y1), (x2, y2)) = sys.positions(&State::at_rest(deg(90.0), deg(-90.0)));
    assert!((x1 - 0.8).abs() < 1e-12 && y1.abs() < 1e-12 && (x2 + 0.5).abs() < 1e-12 && y2.abs() < 1e-12);
}

#[test]
fn small_swings_match_the_linear_normal_modes_within_1_percent() {
    let sys = unit();
    let modes = sys.normal_modes();
    for (omega, ratio) in modes {
        // Start in the pure mode at 2°: theta2 / theta1 = ratio, at rest.
        let mut s = State { theta1: deg(2.0), theta2: deg(2.0) * ratio, p1: 0.0, p2: 0.0 };
        let mut crossings = Vec::new();
        let mut t = 0.0;
        let mut prev = s.theta1;
        while crossings.len() < 6 && t < 60.0 {
            s = Integrator::Rk4.step(&sys, &s, DT);
            t += DT;
            if prev < 0.0 && s.theta1 >= 0.0 {
                crossings.push(t - DT * s.theta1 / (s.theta1 - prev));
            }
            prev = s.theta1;
        }
        assert!(crossings.len() == 6, "mode {omega} rad/s: only {} crossings", crossings.len());
        let measured = (crossings[5] - crossings[0]) / 5.0;
        let want = 2.0 * PI / omega;
        assert!((measured / want - 1.0).abs() < 0.01, "mode period {measured} s vs linear {want} s");
    }
    // For equal masses and lengths: ω² = (g/l)(2 ∓ √2), shapes ±√2.
    let mut w: Vec<f64> = modes.iter().map(|m| m.0).collect();
    w.sort_by(f64::total_cmp);
    assert!((w[0] - (9.81 * (2.0 - 2f64.sqrt())).sqrt()).abs() < 1e-9);
    assert!((w[1] - (9.81 * (2.0 + 2f64.sqrt())).sqrt()).abs() < 1e-9);
}

fn start_120() -> State {
    State { theta1: deg(120.0), theta2: deg(120.0), p1: 0.0, p2: 0.0 }
}

#[test]
fn rk4_drifts_less_than_a_tenth_of_a_percent_in_60_s() {
    let sys = unit();
    let e0 = sys.energy(&start_120());
    let worst =
        energies(&sys, start_120(), Integrator::Rk4, 60.0).iter().map(|e| (e / e0 - 1.0).abs()).fold(0.0, f64::max);
    assert!(worst < 0.001, "RK4 energy drift {:.4}%", worst * 100.0);
}

#[test]
fn explicit_euler_gains_energy() {
    let sys = unit();
    let e0 = sys.energy(&start_120());
    let e = energies(&sys, start_120(), Integrator::Euler, 60.0);
    let mean = |s: &[f64]| s.iter().sum::<f64>() / s.len() as f64;
    let tenth = e.len() / 10;
    let (first, last) = (mean(&e[..tenth]), mean(&e[e.len() - tenth..]));
    assert!(last > first && last / e0 - 1.0 > 0.05, "Euler: first 6 s {first} J, last 6 s {last} J, start {e0} J");
}

/// Symplectic schemes oscillate around the true energy instead of drifting.
/// Measured from 120°/120° over 60 s: symplectic Euler peaks near 3% (first
/// order), Verlet near 0.14%; both trends are under 0.03%, and the peaks stay
/// the same over 600 s. The lower bounds pin that each is really that scheme
/// (a silent fallback to RK4 would be far more accurate).
#[test]
fn symplectic_methods_keep_energy_bounded_without_a_trend() {
    let sys = unit();
    let e0 = sys.energy(&start_120());
    for (how, low, bound) in [(Integrator::SymplecticEuler, 0.005, 0.05), (Integrator::Verlet, 0.0002, 0.005)] {
        let e = energies(&sys, start_120(), how, 60.0);
        let worst = e.iter().map(|x| (x / e0 - 1.0).abs()).fold(0.0, f64::max);
        let mean = |s: &[f64]| s.iter().sum::<f64>() / s.len() as f64;
        let tenth = e.len() / 10;
        let trend = (mean(&e[e.len() - tenth..]) - mean(&e[..tenth])) / e0;
        assert!(worst < bound && worst > low, "{how:?}: energy off by {:.3}%", worst * 100.0);
        assert!(trend.abs() < 0.001, "{how:?}: energy trend {:.3}%", trend * 100.0);
    }
}

#[test]
fn damping_only_removes_energy() {
    let sys = System { damping: 0.2, ..unit() };
    for how in Integrator::ALL {
        if how == Integrator::Euler {
            continue; // explicit Euler gains energy whatever the damping term does
        }
        let e = energies(&sys, start_120(), how, 20.0);
        assert!(e.windows(2).all(|w| w[1] <= w[0] + 1e-9 * w[0].abs().max(1.0)), "{how:?} gained energy with damping");
        assert!(e[e.len() - 1] < 0.8 * sys.energy(&start_120()), "{how:?} lost too little energy");
    }
}

#[test]
fn a_1e9_nudge_grows_to_a_visible_gap_within_20_s() {
    let sys = unit();
    let mut a = start_120();
    let mut b = State { theta1: a.theta1 + 1e-9, ..a };
    let mut gap = 0.0f64;
    for _ in 0..(20.0 / DT) as usize {
        a = Integrator::Rk4.step(&sys, &a, DT);
        b = Integrator::Rk4.step(&sys, &b, DT);
        gap = gap.max((a.theta1 - b.theta1).abs().max((a.theta2 - b.theta2).abs()));
    }
    assert!(gap > 0.5, "largest angle gap in 20 s: {gap} rad");
}

/// Bit-identical repeats for every scheme. Explicit Euler is run only 1 s:
/// with these extreme constants it diverges to infinity within 10 s, which is
/// what it does (the experiment has to cope with that); the others must stay
/// finite for 10 s.
#[test]
fn steps_are_deterministic_and_finite() {
    let sys = System { m1: 0.3, m2: 2.5, l1: 0.2, l2: 1.8, g: 20.0, damping: 0.05 };
    for how in Integrator::ALL {
        let steps = if how == Integrator::Euler { 240 } else { 2400 };
        let run = || {
            let mut s = State { theta1: 3.0, theta2: -2.0, p1: 0.4, p2: -1.1 };
            for _ in 0..steps {
                s = how.step(&sys, &s, DT);
            }
            s
        };
        let (a, b) = (run(), run());
        let bits = |s: State| [s.theta1, s.theta2, s.p1, s.p2].map(f64::to_bits);
        assert_eq!(bits(a), bits(b), "{how:?}");
        assert!(a.is_finite(), "{how:?}");
    }
}

/// A light upper bob makes the mass matrix nearly singular and the implicit
/// equations get spurious roots. Plain fixed-point iteration went NaN on the
/// first system; Newton without the near-predictor check jumped energy by
/// ~2·10⁶ J on the second (energy scale ~90 J) within 60 s. The solver must
/// stay finite and on the physical root: energy error under the system's
/// maximum potential energy.
#[test]
fn a_light_upper_bob_does_not_break_the_implicit_schemes() {
    let cases = [
        (
            System { m1: 0.3, m2: 2.5, l1: 0.2, l2: 1.8, g: 20.0, damping: 0.0 },
            State { theta1: 3.0, theta2: -2.0, p1: 0.4, p2: -1.1 },
        ),
        (
            System { m1: 0.1845, m2: 4.199, l1: 0.2782, l2: 1.346, g: 6.7326, damping: 0.0 },
            State::at_rest(-2.624, -1.061),
        ),
    ];
    for (sys, s0) in cases {
        let scale = 2.0 * sys.g * ((sys.m1 + sys.m2) * sys.l1 + sys.m2 * sys.l2);
        let e0 = sys.energy(&s0);
        for how in [Integrator::SymplecticEuler, Integrator::Verlet] {
            let mut s = s0;
            for t in 0..(60.0 / DT) as usize {
                s = how.step(&sys, &s, DT);
                assert!(s.is_finite(), "{how:?} non-finite at step {t}");
                let err = (sys.energy(&s) - e0).abs();
                assert!(err < scale, "{how:?} energy off by {err} J (scale {scale} J) at step {t}");
            }
        }
    }
}

/// Where a full step's solve fails, the step is two half steps of the same
/// scheme (still symplectic), not a switch to another method.
#[test]
fn a_failed_implicit_step_is_split_in_half() {
    let sys = System { m1: 0.1845, m2: 4.199, l1: 0.2782, l2: 1.346, g: 6.7326, damping: 0.0 };
    for how in [Integrator::SymplecticEuler, Integrator::Verlet] {
        let mut s = State::at_rest(-2.624, -1.061);
        let mut split = 0;
        for _ in 0..(60.0 / DT) as usize {
            let next = how.step(&sys, &s, DT);
            if how.try_step(&sys, &s, DT).is_none() {
                if let Some(mid) = how.try_step(&sys, &s, DT / 2.0) {
                    if let Some(two) = how.try_step(&sys, &mid, DT / 2.0) {
                        let bits = |s: State| [s.theta1, s.theta2, s.p1, s.p2].map(f64::to_bits);
                        assert_eq!(bits(next), bits(two), "{how:?}: a failed step is not two half steps");
                        split += 1;
                    }
                }
            }
            s = next;
        }
        assert!(split > 0, "{how:?}: no step needed splitting, so the test checks nothing");
    }
}
