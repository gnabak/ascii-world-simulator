//! Obligations every registered experiment must meet (see the `Experiment`
//! trait docs). New experiments are covered automatically. Protected by
//! `contracts.lock`.

use ascii_core::{Experiment, ParamValues};
use ascii_experiments::{REGISTRY, checks_for, runner};
use ascii_render::{Mode, Raster, View};

#[test]
fn registry_ids_are_unique_and_metas_well_formed() {
    let mut ids: Vec<_> = REGISTRY.iter().map(|r| r.meta.id).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), REGISTRY.len(), "duplicate experiment id");
    for r in REGISTRY {
        assert!(r.meta.is_well_formed(), "{} meta is malformed", r.meta.id);
        assert!(std::ptr::eq((r.build)().meta(), r.meta), "{} build() returns another meta", r.meta.id);
        assert!(!checks_for(r.meta.id).is_empty(), "{} has no acceptance checks", r.meta.id);
    }
}

#[test]
fn stepping_keeps_invariant_and_state_finite() {
    for r in REGISTRY {
        let mut e = (r.build)();
        e.reset(&ParamValues::defaults(r.meta.params), 1);
        assert!(e.invariant(), "{} invariant false after reset", r.meta.id);
        for t in 0..2_000 {
            e.step(r.meta.dt);
            assert!(e.invariant(), "{} invariant false at tick {}", r.meta.id, t + 1);
            assert!(e.state().iter().all(|v| v.is_finite()), "{} non-finite state at tick {}", r.meta.id, t + 1);
        }
    }
}

#[test]
fn draw_does_not_change_state() {
    for r in REGISTRY {
        let mut e = (r.build)();
        e.reset(&ParamValues::defaults(r.meta.params), 2);
        for _ in 0..100 {
            e.step(r.meta.dt);
        }
        let before: Vec<u64> = e.state().iter().map(|v| v.to_bits()).collect();
        let w = r.meta.world;
        let mut raster = Raster::new(160, 96);
        e.draw(&mut raster, &View::fit(w.x_min, w.x_max, w.y_min, w.y_max, 160, 96, 1.0));
        let after: Vec<u64> = e.state().iter().map(|v| v.to_bits()).collect();
        assert_eq!(before, after, "{} draw changed state", r.meta.id);
    }
}

#[test]
fn reset_is_reproducible() {
    for r in REGISTRY {
        let p = ParamValues::defaults(r.meta.params);
        let mut a = (r.build)();
        let mut b = (r.build)();
        a.reset(&p, 9);
        for _ in 0..500 {
            a.step(r.meta.dt);
        }
        a.reset(&p, 9);
        b.reset(&p, 9);
        let bits = |e: &dyn Experiment| e.state().iter().map(|v| v.to_bits()).collect::<Vec<_>>();
        assert_eq!(bits(a.as_ref()), bits(b.as_ref()), "{} reset depends on history", r.meta.id);
    }
}

#[test]
fn every_acceptance_check_passes() {
    for r in REGISTRY {
        for c in checks_for(r.meta.id) {
            if let Err(msg) = (c.run)() {
                panic!("{}: check `{}` failed: {msg}", r.meta.id, c.name);
            }
        }
    }
}

#[test]
fn runner_renders_every_mode() {
    for r in REGISTRY {
        let run = runner(r, ParamValues::defaults(r.meta.params), 3);
        for m in Mode::ALL {
            let g = run.render(80, 24, m, 0.5);
            assert_eq!((g.cols(), g.rows()), (80, 24));
        }
    }
}
