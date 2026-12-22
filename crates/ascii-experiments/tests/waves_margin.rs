//! How much of a wave the tank's absorbing edges throw back (gap left by the
//! PR #28 review). Protected by `contracts.lock`.

use ascii_core::{Experiment, ParamValue, ParamValues};
use ascii_experiments::waves::{H, HEIGHT, META, ONE_SOURCE, PARAMS, SOURCE_X, WIDTH, Waves};

/// Waves from one source weaken as 1/√r. Echoes from the edges add a ripple
/// to that along the axis; its size against the wave is about the share
/// thrown back, all edges together. It is under 3% for the shortest and the
/// longest wave, at the default speed and without damping.
#[test]
fn absorbing_edges_throw_back_under_3_percent() {
    for wavelength in [2.0, 8.0] {
        let mut p = ParamValues::defaults(PARAMS);
        for (k, v) in [
            ("scene", ParamValue::Choice(ONE_SOURCE)),
            ("wavelength", ParamValue::Float(wavelength)),
            ("damping", ParamValue::Float(0.0)),
        ] {
            p.set(PARAMS, k, v).unwrap();
        }
        let mut e = Waves::new(&p, 0);
        // Long enough for echoes to cross the tank several times.
        for _ in 0..(8.0 / META.dt) as usize {
            e.step(META.dt);
        }
        // Mean square height over four periods, from 12 cm off the source.
        let from = SOURCE_X + 12.0;
        let xs: Vec<f64> = (0..((WIDTH - 2.0 - from) / H) as usize).map(|i| from + i as f64 * H).collect();
        let mut sum = vec![0.0; xs.len()];
        for _ in 0..(4.0 / e.frequency() / META.dt).round() as usize {
            e.step(META.dt);
            for (s, x) in sum.iter_mut().zip(&xs) {
                *s += e.height(*x, HEIGHT / 2.0).powi(2);
            }
        }
        let evened: Vec<f64> = sum.iter().zip(&xs).map(|(s, x)| (s * (x - SOURCE_X)).sqrt()).collect();
        let (low, high) = evened.iter().fold((f64::MAX, 0.0_f64), |m, v| (m.0.min(*v), m.1.max(*v)));
        let share = (high - low) / (high + low);
        assert!(low > 0.0 && share < 0.03, "wavelength {wavelength} cm: {:.1}% thrown back", 100.0 * share);
    }
}
