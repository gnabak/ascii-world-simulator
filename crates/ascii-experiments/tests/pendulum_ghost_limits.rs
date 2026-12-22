//! When a ghost pendulum freezes (gap left by the PR #27 review). Protected by
//! `contracts.lock`.

use ascii_core::{Experiment, ParamValue, ParamValues};
use ascii_experiments::pendulum::physics::Integrator;
use ascii_experiments::pendulum::{PARAMS, Pendulum};

/// A ghost freezes by the main run's rule: before a state that is not finite
/// or whose energy is over 1000 times the larger of the main run's energy at
/// the start (or when a constant last changed) and the energy of both rods
/// pointing straight up. Each ghost is followed by hand, step by step, with
/// explicit Euler, which blows up.
#[test]
fn ghosts_freeze_at_1000_times_the_main_runs_energy() {
    let (mut just_kept, mut just_froze, mut apart) = (0, 0, 0);
    for (start, g_off_after) in (20..=170).step_by(2).flat_map(|s| [(s, usize::MAX), (s, 3), (s, 5)]) {
        let mut p = ParamValues::defaults(PARAMS);
        for (k, v) in [
            ("a1", ParamValue::Float(start as f64)),
            ("a2", ParamValue::Float(start as f64)),
            ("method", ParamValue::Choice(3)),
            ("ghosts", ParamValue::Int(3)),
            ("nudge", ParamValue::Choice(3)),
        ] {
            p.set(PARAMS, k, v).unwrap();
        }
        let mut e = Pendulum::new(&p);
        let limit_of = |e: &Pendulum| {
            let sys = e.system();
            let upright = 2.0 * sys.g * ((sys.m1 + sys.m2) * sys.l1 + sys.m2 * sys.l2);
            1000.0 * upright.max(e.energy().abs())
        };
        let mut limit = limit_of(&e);
        let mut by_hand: Vec<_> = e.runs().map(|s| (s, None::<usize>)).collect();
        assert_eq!(by_hand.len(), 4);
        for step in 0..300 {
            if step == g_off_after {
                e.set_param("g", ParamValue::Float(0.0)).unwrap();
                limit = limit_of(&e);
                by_hand.iter_mut().zip(e.runs()).for_each(|(b, s)| b.0 = s);
            }
            e.step(0.3);
            let (sys, n) = (e.system(), e.substeps());
            for (i, (s, froze)) in by_hand.iter_mut().enumerate() {
                for _ in 0..n {
                    if froze.is_some() {
                        break;
                    }
                    let next = Integrator::Euler.step(&sys, s, 0.3 / n as f64);
                    let part = sys.energy(&next).abs() / limit;
                    if next.is_finite() && part <= 1.0 {
                        *s = next;
                        just_kept += usize::from(i > 0 && part > 0.9);
                    } else {
                        *froze = Some(step);
                        just_froze += usize::from(i > 0 && part < 1.1);
                    }
                }
            }
            let got: Vec<_> = e.runs().collect();
            let want: Vec<_> = by_hand.iter().map(|b| b.0).collect();
            assert_eq!(got, want, "start {start}, g off after {g_off_after}, step {step}");
            assert_eq!(
                e.diverged(),
                by_hand.iter().filter(|b| b.1.is_some()).count(),
                "start {start}, g off after {g_off_after}, step {step}"
            );
        }
        apart += by_hand[1..].iter().filter(|b| b.1 != by_hand[0].1).count();
    }
    assert!(just_kept > 0 && just_froze > 0, "no ghost comes within a tenth of the limit: {just_kept}, {just_froze}");
    assert!(apart > 0, "every ghost froze together with the main run");
}
