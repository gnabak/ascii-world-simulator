//! Runner details not pinned by `core_spec.rs` (follow-ups from the PR #4
//! review): deterministic cases for the frame tolerance and the tick cap.
//! Protected by `contracts.lock`.

use ascii_core::*;
use ascii_render::{Raster, View};

static META: ExperimentMeta = ExperimentMeta {
    id: "counter",
    title: "Step counter",
    blurb: "Counts its steps.",
    params: &[],
    dt: 1.0 / 240.0,
    world: WorldRect { x_min: -1.0, x_max: 1.0, y_min: -1.0, y_max: 1.0 },
};

/// An experiment that only counts its steps.
struct Counter(u64);

impl Experiment for Counter {
    fn meta(&self) -> &'static ExperimentMeta {
        &META
    }
    fn reset(&mut self, _: &ParamValues, _: u64) {
        self.0 = 0;
    }
    fn set_param(&mut self, key: &str, value: ParamValue) -> Result<(), ParamError> {
        ParamValues::defaults(META.params).set(META.params, key, value)
    }
    fn step(&mut self, _: f64) {
        self.0 += 1;
    }
    fn draw(&self, _: &mut Raster, _: &View) {}
    fn metrics(&self) -> Vec<Metric> {
        Vec::new()
    }
    fn state(&self) -> Vec<f64> {
        vec![self.0 as f64]
    }
    fn invariant(&self) -> bool {
        true
    }
}

fn runner() -> Runner {
    Runner::new(Box::new(Counter(0)), ParamValues::defaults(META.params), 0)
}

const DT: f64 = META.dt;

/// The floor tolerance only absorbs rounding (about 1e-9 of a tick): a frame
/// short of a whole tick by 1e-4, 1e-7 or 1e-8 of one runs nothing and keeps
/// all of its time.
#[test]
fn a_frame_just_short_of_a_tick_runs_nothing_and_keeps_its_time() {
    for short in [1e-4, 1e-7, 1e-8] {
        let mut r = runner();
        let f = DT * (1.0 - short);
        assert_eq!(r.advance(f), 0, "short by {short} of a tick");
        assert_eq!((r.tick(), r.accumulator()), (0, f), "short by {short} of a tick");
    }
}

/// Frames that add up to a whole tick in exact arithmetic pay for it in
/// floating point. Three thirds of a tick add up exactly; 11 or 49 parts fall
/// just short in floating point and are paid by the tolerance.
#[test]
fn frames_adding_up_to_a_tick_pay_for_it() {
    for parts in [3, 11, 49] {
        let mut r = runner();
        let ran: u32 = (0..parts).map(|_| r.advance(DT / parts as f64)).sum();
        assert_eq!(ran, 1, "{parts} frames of 1/{parts} tick");
    }
}

/// The cap applies from exactly 8 owed ticks: owing 8.5 runs 8 and drops the
/// half tick rather than keeping it.
#[test]
fn owing_eight_and_a_half_ticks_runs_eight_and_drops_the_rest() {
    let mut r = runner();
    assert_eq!(r.advance(DT * 8.5), MAX_TICKS_PER_FRAME);
    assert_eq!((r.tick(), r.accumulator()), (8, 0.0));
    let mut r = runner();
    assert_eq!(r.advance(DT * 7.5), 7, "below the cap");
    assert!((r.accumulator() - DT * 0.5).abs() < 1e-15, "below the cap the half tick is kept");
}

/// A long stall (10.001 s, not a whole number of ticks) runs the cap and
/// drops the whole backlog, remainder included.
#[test]
fn a_long_stall_runs_the_cap_and_drops_the_backlog() {
    let mut r = runner();
    assert_eq!(r.advance(10.001), MAX_TICKS_PER_FRAME);
    assert_eq!((r.tick(), r.accumulator()), (8, 0.0));
    assert_eq!(r.experiment().state(), vec![8.0], "the experiment stepped 8 times");
}
