//! Behavioural spec for ascii-core. Protected by `contracts.lock`.

use ascii_core::integrate::{euler, rk4, semi_implicit_euler, velocity_verlet};
use ascii_core::*;
use proptest::prelude::*;

// ---------- RNG ----------

#[test]
fn pcg32_matches_reference_sequence() {
    // Reference values for PCG32 (XSH-RR) seeded via the canonical
    // pcg32_srandom(seed, 54) procedure used by `Pcg32::new`.
    let mut a = Pcg32::new(42);
    let mut b = Pcg32::new(42);
    let first: Vec<u32> = (0..6).map(|_| a.next_u32()).collect();
    let again: Vec<u32> = (0..6).map(|_| b.next_u32()).collect();
    assert_eq!(first, again);
    assert_eq!(first, vec![0xa15c02b7, 0x7b47f409, 0xba1d3330, 0x83d2f293, 0xbfa4784b, 0xcbed606e]);
}

#[test]
fn different_seeds_give_different_streams() {
    let mut a = Pcg32::new(1);
    let mut b = Pcg32::new(2);
    assert_ne!((0..4).map(|_| a.next_u32()).collect::<Vec<_>>(), (0..4).map(|_| b.next_u32()).collect::<Vec<_>>());
}

proptest! {
    #[test]
    fn rng_ranges_hold(seed in any::<u64>(), lo in -1e6f64..1e6, w in 1e-6f64..1e6) {
        let mut r = Pcg32::new(seed);
        for _ in 0..64 {
            let x = r.range(lo, lo + w);
            prop_assert!(x >= lo && x < lo + w);
        }
    }
}

// ---------- params ----------

static SPECS: &[ParamSpec] = &[
    ParamSpec {
        key: "g",
        label: "Gravity",
        unit: "m/s²",
        kind: ParamKind::Float { min: 0.0, max: 30.0, step: 0.1, default: 9.81 },
    },
    ParamSpec { key: "n", label: "Count", unit: "", kind: ParamKind::Int { min: 1, max: 12, default: 5 } },
    ParamSpec { key: "trails", label: "Trails", unit: "", kind: ParamKind::Bool { default: true } },
    ParamSpec {
        key: "integrator",
        label: "Integrator",
        unit: "",
        kind: ParamKind::Choice { options: &["euler", "rk4"], default: 1 },
    },
];

#[test]
fn defaults_are_valid_and_complete() {
    assert!(SPECS.iter().all(|s| s.is_well_formed()));
    let v = ParamValues::defaults(SPECS);
    assert!(v.is_valid_for(SPECS));
    assert_eq!(v.float("g"), 9.81);
    assert_eq!(v.int("n"), 5);
    assert!(v.bool("trails"));
    assert_eq!(v.choice("integrator"), 1);
    assert_eq!(v.to_query(SPECS), "");
}

#[test]
fn malformed_specs_are_detected() {
    let bad = [
        ParamSpec { key: "Bad Key", label: "", unit: "", kind: ParamKind::Bool { default: false } },
        ParamSpec {
            key: "x",
            label: "",
            unit: "",
            kind: ParamKind::Float { min: 1.0, max: 0.0, step: 0.1, default: 0.5 },
        },
        ParamSpec {
            key: "x",
            label: "",
            unit: "",
            kind: ParamKind::Float { min: 0.0, max: 1.0, step: 0.0, default: 0.5 },
        },
        ParamSpec {
            key: "x",
            label: "",
            unit: "",
            kind: ParamKind::Float { min: 0.0, max: f64::INFINITY, step: 0.1, default: 0.5 },
        },
        ParamSpec { key: "x", label: "", unit: "", kind: ParamKind::Int { min: 0, max: 3, default: 4 } },
        ParamSpec { key: "x", label: "", unit: "", kind: ParamKind::Choice { options: &[], default: 0 } },
    ];
    for s in bad {
        assert!(!s.is_well_formed(), "{s:?}");
    }
}

#[test]
fn set_rejects_bad_input_and_changes_nothing() {
    let mut v = ParamValues::defaults(SPECS);
    let before = v.clone();
    assert!(matches!(v.set(SPECS, "g", ParamValue::Float(31.0)), Err(ParamError::OutOfRange { .. })));
    assert!(matches!(v.set(SPECS, "g", ParamValue::Float(f64::NAN)), Err(ParamError::OutOfRange { .. })));
    assert!(matches!(v.set(SPECS, "g", ParamValue::Int(3)), Err(ParamError::WrongType { .. })));
    assert!(matches!(v.set(SPECS, "zzz", ParamValue::Int(3)), Err(ParamError::UnknownKey(_))));
    assert!(matches!(v.set(SPECS, "integrator", ParamValue::Choice(2)), Err(ParamError::OutOfRange { .. })));
    assert_eq!(v, before);
    v.set(SPECS, "n", ParamValue::Int(12)).unwrap();
    assert_eq!(v.int("n"), 12);
}

#[test]
fn query_parsing() {
    let v = ParamValues::from_query(SPECS, "exp=ball&g=1.5&n=3&trails=0&integrator=euler&seed=9").unwrap();
    assert_eq!(v.float("g"), 1.5);
    assert_eq!(v.int("n"), 3);
    assert!(!v.bool("trails"));
    assert_eq!(v.choice("integrator"), 0);
    assert_eq!(v.to_query(SPECS), "g=1.5&n=3&trails=0&integrator=euler");
    assert!(ParamValues::from_query(SPECS, "g=abc").is_err());
    assert!(ParamValues::from_query(SPECS, "g=99").is_err());
    assert!(ParamValues::from_query(SPECS, "integrator=nope").is_err());
    assert_eq!(ParamValues::from_query(SPECS, "").unwrap(), ParamValues::defaults(SPECS));
}

proptest! {
    #[test]
    fn query_round_trips_exactly(g in 0.0f64..=30.0, n in 1i64..=12, t in any::<bool>(), c in 0usize..2) {
        let mut v = ParamValues::defaults(SPECS);
        v.set(SPECS, "g", ParamValue::Float(g)).unwrap();
        v.set(SPECS, "n", ParamValue::Int(n)).unwrap();
        v.set(SPECS, "trails", ParamValue::Bool(t)).unwrap();
        v.set(SPECS, "integrator", ParamValue::Choice(c)).unwrap();
        let back = ParamValues::from_query(SPECS, &v.to_query(SPECS)).unwrap();
        prop_assert_eq!(back, v);
    }
}

// ---------- integrators ----------

/// Harmonic oscillator x'' = -x, exact solution x = cos t, v = -sin t.
fn osc(y: &[f64; 2]) -> [f64; 2] {
    [y[1], -y[0]]
}

fn rk4_error(dt: f64) -> f64 {
    let steps = (1.0 / dt).round() as usize;
    let mut y = [1.0, 0.0];
    for _ in 0..steps {
        y = rk4(&y, dt, osc);
    }
    ((y[0] - 1f64.cos()).powi(2) + (y[1] + 1f64.sin()).powi(2)).sqrt()
}

#[test]
fn rk4_is_fourth_order() {
    let ratio = rk4_error(0.02) / rk4_error(0.01);
    assert!((14.0..18.0).contains(&ratio), "halving dt should cut error ~16x, got {ratio}");
}

fn energy(q: f64, v: f64) -> f64 {
    0.5 * (q * q + v * v)
}

#[test]
fn explicit_euler_gains_energy_symplectic_methods_do_not_drift() {
    let dt = 0.05;
    let mut e = [1.0, 0.0];
    let (mut q1, mut v1) = ([1.0], [0.0]);
    let (mut q2, mut v2) = ([1.0], [0.0]);
    let mut max_dev_si: f64 = 0.0;
    let mut max_dev_vv: f64 = 0.0;
    for _ in 0..4000 {
        e = euler(&e, dt, osc);
        (q1, v1) = semi_implicit_euler(&q1, &v1, dt, |q| [-q[0]]);
        (q2, v2) = velocity_verlet(&q2, &v2, dt, |q| [-q[0]]);
        max_dev_si = max_dev_si.max((energy(q1[0], v1[0]) - 0.5).abs());
        max_dev_vv = max_dev_vv.max((energy(q2[0], v2[0]) - 0.5).abs());
    }
    assert!(energy(e[0], e[1]) > 1.0, "explicit Euler should gain energy");
    assert!(max_dev_si < 0.02, "symplectic Euler energy error should stay bounded: {max_dev_si}");
    assert!(max_dev_vv < 0.001, "velocity Verlet energy error should stay bounded: {max_dev_vv}");
}

#[test]
#[should_panic(expected = "contract violation: precondition")]
fn integrators_reject_non_positive_dt() {
    let _ = rk4(&[1.0, 0.0], 0.0, osc);
}

// ---------- runner ----------

mod toy {
    use super::*;
    use ascii_render::{Raster, View};

    pub static META: ExperimentMeta = ExperimentMeta {
        id: "toy",
        title: "Toy oscillator",
        blurb: "x'' = -k x",
        params: &[ParamSpec {
            key: "k",
            label: "Stiffness",
            unit: "",
            kind: ParamKind::Float { min: 0.1, max: 10.0, step: 0.1, default: 1.0 },
        }],
        dt: 1.0 / 240.0,
        world: WorldRect { x_min: -2.0, x_max: 2.0, y_min: -1.0, y_max: 1.0 },
    };

    pub struct Toy {
        k: f64,
        q: [f64; 1],
        v: [f64; 1],
    }

    impl Toy {
        pub fn boxed() -> Box<dyn Experiment> {
            Box::new(Toy { k: 1.0, q: [0.0], v: [0.0] })
        }
    }

    impl Experiment for Toy {
        fn meta(&self) -> &'static ExperimentMeta {
            &META
        }
        fn reset(&mut self, p: &ParamValues, seed: u64) {
            let mut r = Pcg32::new(seed);
            self.k = p.float("k");
            self.q = [r.range(-1.0, 1.0)];
            self.v = [0.0];
        }
        fn set_param(&mut self, key: &str, value: ParamValue) -> Result<(), ParamError> {
            let mut p = ParamValues::defaults(META.params);
            p.set(META.params, key, value)?;
            self.k = p.float("k");
            Ok(())
        }
        fn step(&mut self, dt: f64) {
            let k = self.k;
            (self.q, self.v) = ascii_core::integrate::velocity_verlet(&self.q, &self.v, dt, |q| [-k * q[0]]);
        }
        fn draw(&self, raster: &mut Raster, view: &View) {
            let (x, y) = view.to_px(self.q[0], 0.0);
            raster.disc(x, y, 0.2 * view.scale_y(), 1.0, 0.5, None);
        }
        fn metrics(&self) -> Vec<Metric> {
            vec![Metric { name: "x", value: self.q[0], unit: "m" }]
        }
        fn state(&self) -> Vec<f64> {
            vec![self.q[0], self.v[0]]
        }
        fn invariant(&self) -> bool {
            self.q[0].is_finite() && self.v[0].is_finite()
        }
    }
}

fn runner(seed: u64) -> Runner {
    Runner::new(toy::Toy::boxed(), ParamValues::defaults(toy::META.params), seed)
}

#[test]
fn advance_pays_whole_ticks_and_keeps_the_remainder() {
    let mut r = runner(1);
    let dt = toy::META.dt;
    assert_eq!(r.advance(dt * 2.5), 2);
    assert_eq!(r.tick(), 2);
    assert!((r.accumulator() - dt * 0.5).abs() < 1e-12);
    assert_eq!(r.advance(dt * 0.5), 1);
}

#[test]
fn advance_caps_ticks_and_drops_backlog() {
    let mut r = runner(1);
    assert_eq!(r.advance(10.0), MAX_TICKS_PER_FRAME);
    assert_eq!(r.accumulator(), 0.0);
}

#[test]
fn paused_runner_only_moves_by_single_steps() {
    let mut r = runner(1);
    r.toggle_pause();
    assert_eq!(r.advance(1.0), 0);
    r.step_once();
    r.step_once();
    assert_eq!(r.tick(), 2);
    assert!(r.paused());
}

#[test]
fn speed_scales_simulated_time() {
    let mut r = runner(1);
    r.set_speed(2.0);
    assert_eq!(r.advance(toy::META.dt * 3.0), 6);
}

#[test]
#[should_panic(expected = "contract violation: precondition")]
fn speed_outside_range_is_a_contract_violation() {
    runner(1).set_speed(20.0);
}

#[test]
fn reset_reproduces_a_fresh_runner_bit_for_bit() {
    let fresh = runner(7);
    let mut r = runner(7);
    for _ in 0..100 {
        r.advance(1.0 / 60.0);
    }
    assert_ne!(r.state_hash(), fresh.state_hash());
    r.reset();
    assert_eq!(r.state_hash(), fresh.state_hash());
    assert_eq!(r.tick(), 0);
}

#[test]
fn same_seed_same_hash_different_seed_different_hash() {
    let mut a = runner(3);
    let mut b = runner(3);
    let mut c = runner(4);
    for _ in 0..500 {
        a.advance(1.0 / 60.0);
        b.advance(1.0 / 60.0);
        c.advance(1.0 / 60.0);
    }
    assert_eq!(a.state_hash(), b.state_hash());
    assert_ne!(a.state_hash(), c.state_hash());
}

#[test]
fn bad_param_changes_nothing() {
    let mut r = runner(1);
    assert!(r.set_param("k", ParamValue::Float(100.0)).is_err());
    assert_eq!(r.params().float("k"), 1.0);
    r.set_param("k", ParamValue::Float(4.0)).unwrap();
    assert_eq!(r.params().float("k"), 4.0);
}

#[test]
fn render_has_requested_shape_in_every_mode() {
    let r = runner(1);
    for m in ascii_render::Mode::ALL {
        let g = r.render(40, 12, m, 0.5);
        assert_eq!((g.cols(), g.rows()), (40, 12));
        assert!(g.cells().iter().any(|c| c.ch != ' '), "{m:?} drew nothing");
    }
}

/// Model-based test: the same actions as `spec/tla/Runner.tla`, applied in
/// random order to the real Runner. The contracts check the invariants after
/// every action; the test checks the TLA+ properties that span actions.
#[derive(Debug, Clone)]
enum Action {
    Frame(f64),
    TogglePause,
    StepOnce,
    Reset,
    Speed(f64),
}

fn action() -> impl Strategy<Value = Action> {
    prop_oneof![
        3 => (0.0f64..0.25).prop_map(Action::Frame),
        // Mostly below the cap, where the remainder arithmetic matters.
        3 => (0.0f64..10.0 * toy::META.dt).prop_map(Action::Frame),
        1 => Just(Action::TogglePause),
        1 => Just(Action::StepOnce),
        1 => Just(Action::Reset),
        1 => (SPEED_MIN..=SPEED_MAX).prop_map(Action::Speed),
    ]
}

proptest! {
    #[test]
    fn runner_conforms_to_the_tla_model(seed in any::<u64>(), actions in prop::collection::vec(action(), 1..200)) {
        let mut r = runner(seed);
        for a in actions {
            let (tick0, paused0, acc0, speed0) = (r.tick(), r.paused(), r.accumulator(), r.speed());
            let dt = toy::META.dt;
            match a {
                Action::Frame(real_dt) => {
                    let n = r.advance(real_dt);
                    prop_assert!(n <= MAX_TICKS_PER_FRAME);
                    prop_assert!(!paused0 || n == 0);           // PausedMeansFrozen
                    prop_assert_eq!(r.tick(), tick0 + n as u64);
                    if paused0 {
                        prop_assert_eq!(r.accumulator(), acc0);
                    } else {
                        // FrameMakesProgress
                        prop_assert!(real_dt * speed0 < dt || n >= 1);
                        // No invented ticks, capped or not.
                        prop_assert!(n as f64 * dt <= acc0 + real_dt * speed0 + 4e-9 * dt);
                        // Conservation: below the cap, simulated time is neither lost nor invented.
                        if n < MAX_TICKS_PER_FRAME {
                            let err = (n as f64 * dt + r.accumulator() - (acc0 + real_dt * speed0)).abs();
                            prop_assert!(err <= 4e-9 * dt, "time not conserved: error {err:e}");
                        }
                    }
                }
                Action::TogglePause => {
                    r.toggle_pause();
                    prop_assert_eq!(r.paused(), !paused0);
                    prop_assert_eq!(r.accumulator(), acc0);
                }
                Action::StepOnce => {
                    r.step_once();
                    prop_assert_eq!(r.tick(), tick0 + 1);
                    prop_assert_eq!(r.accumulator(), acc0);
                }
                Action::Reset => {
                    r.reset();
                    prop_assert_eq!(r.tick(), 0);
                    prop_assert_eq!(r.accumulator(), 0.0);
                    prop_assert_eq!(r.paused(), paused0);
                }
                Action::Speed(s) => {
                    r.set_speed(s);
                    prop_assert_eq!(r.tick(), tick0);
                    prop_assert_eq!(r.accumulator(), acc0);
                }
            }
            prop_assert!(r.accumulator() >= 0.0 && r.accumulator() < toy::META.dt); // AccBounded
        }
    }
}
