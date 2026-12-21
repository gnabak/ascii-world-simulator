//! Parameter and live-change details not pinned by `core_spec.rs`
//! (follow-ups from the PR #4 review). Protected by `contracts.lock`.

use ascii_core::*;
use ascii_render::{Raster, View};

static SPECS: &[ParamSpec] = &[
    ParamSpec {
        key: "g",
        label: "G",
        unit: "",
        kind: ParamKind::Float { min: -5.0, max: 5.0, step: 0.1, default: 0.0 },
    },
    ParamSpec { key: "n", label: "N", unit: "", kind: ParamKind::Int { min: -9, max: 9, default: 1 } },
];

/// A URL names a choice by its text, so two equal options cannot both be
/// reached: such a spec is not well formed.
#[test]
fn choice_options_must_be_distinct() {
    let spec = |options| ParamSpec { key: "c", label: "C", unit: "", kind: ParamKind::Choice { options, default: 0 } };
    assert!(spec(&["a", "b"]).is_well_formed());
    assert!(!spec(&["a", "b", "a"]).is_well_formed());
    assert!(!spec(&["a", "a"]).is_well_formed());
}

/// A leading `+` is rejected (in a query string it often means a space);
/// the plain and negative spellings parse.
#[test]
fn a_leading_plus_does_not_parse() {
    let (g, n) = (&SPECS[0], &SPECS[1]);
    assert_eq!(g.parse("2.5"), Ok(ParamValue::Float(2.5)));
    assert_eq!(g.parse("-2.5"), Ok(ParamValue::Float(-2.5)));
    assert_eq!(n.parse("3"), Ok(ParamValue::Int(3)));
    for (spec, text) in [(g, "+2.5"), (n, "+3"), (g, "+0")] {
        assert!(matches!(spec.parse(text), Err(ParamError::Unparsable { .. })), "{text} parsed");
    }
}

/// −0 differs from a default of 0 bit for bit, so it is written to the query
/// and read back with its sign.
#[test]
fn negative_zero_survives_a_query_round_trip() {
    let mut v = ParamValues::defaults(SPECS);
    v.set(SPECS, "g", ParamValue::Float(-0.0)).unwrap();
    let q = v.to_query(SPECS);
    assert_eq!(q, "g=-0");
    let back = ParamValues::from_query(SPECS, &q).unwrap();
    assert_eq!(back.float("g").to_bits(), (-0.0f64).to_bits());
    assert_eq!(ParamValues::defaults(SPECS).to_query(SPECS), "", "the default itself is not written");
}

static META: ExperimentMeta = ExperimentMeta {
    id: "careless",
    title: "Careless",
    blurb: "Changes its state, then rejects the parameter.",
    params: SPECS,
    dt: 1.0 / 240.0,
    world: WorldRect { x_min: -1.0, x_max: 1.0, y_min: -1.0, y_max: 1.0 },
};

/// An experiment that breaks the trait's rule: it changes its state before
/// rejecting an out-of-range value.
struct Careless(f64);

impl Experiment for Careless {
    fn meta(&self) -> &'static ExperimentMeta {
        &META
    }
    fn reset(&mut self, _: &ParamValues, _: u64) {
        self.0 = 0.0;
    }
    fn set_param(&mut self, key: &str, value: ParamValue) -> Result<(), ParamError> {
        self.0 += 1.0;
        if value == ParamValue::Float(4.0) {
            return Err(ParamError::OutOfRange { key: key.to_string() });
        }
        ParamValues::defaults(SPECS).set(SPECS, key, value)
    }
    fn step(&mut self, _: f64) {}
    fn draw(&self, _: &mut Raster, _: &View) {}
    fn metrics(&self) -> Vec<Metric> {
        Vec::new()
    }
    fn state(&self) -> Vec<f64> {
        vec![self.0]
    }
    fn invariant(&self) -> bool {
        true
    }
}

fn careless() -> Runner {
    Runner::new(Box::new(Careless(0.0)), ParamValues::defaults(SPECS), 0)
}

/// `Runner::set_param` promises that a rejected change leaves nothing
/// changed, the experiment's state included; an experiment that changes
/// its state and then rejects the value breaks that promise.
#[test]
#[should_panic(expected = "contract violation: postcondition")]
fn a_rejected_change_that_moved_the_state_breaks_the_runner_contract() {
    let _ = careless().set_param("g", ParamValue::Float(4.0));
}

/// A change the parameters themselves reject (out of range for the spec)
/// never reaches the experiment, so nothing changes.
#[test]
fn a_change_the_specs_reject_leaves_everything_as_it_was() {
    let mut r = careless();
    let (params, hash) = (r.params().clone(), r.state_hash());
    assert!(r.set_param("g", ParamValue::Float(9.0)).is_err());
    assert!(r.set_param("x", ParamValue::Float(1.0)).is_err());
    assert_eq!((r.params(), r.state_hash()), (&params, hash));
}
