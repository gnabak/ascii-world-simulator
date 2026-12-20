//! Behavioural spec for the web app state (run natively). Protected by
//! `contracts.lock`.

use ascii_web::app::{App, NO_COLOR};

#[test]
fn defaults_from_an_empty_query() {
    let a = App::from_query("").unwrap();
    assert_eq!(a.to_query(), "exp=ball&seed=42&mode=braille");
}

#[test]
fn query_round_trips_through_the_url() {
    let a = App::from_query("?exp=ball&seed=7&mode=half&g=3.5&n=8").unwrap();
    assert_eq!(a.to_query(), "exp=ball&seed=7&mode=half&g=3.5&n=8");
    let b = App::from_query(&a.to_query()).unwrap();
    assert_eq!(b.to_query(), a.to_query());
}

#[test]
fn bad_query_values_are_errors_not_panics() {
    assert!(App::from_query("exp=ball&g=1000").is_err());
    assert!(App::from_query("exp=ball&seed=-1").is_err());
    assert!(App::from_query("exp=ball&n=abc").is_err());
    // Unknown experiment and mode fall back to defaults.
    assert!(App::from_query("exp=nope&mode=fancy").is_ok());
}

#[test]
fn frame_draws_and_flat_arrays_match_the_grid() {
    let mut a = App::from_query("").unwrap();
    a.resize(60, 20, 0.5);
    a.frame(1.0 / 60.0);
    let chars = a.chars();
    assert_eq!(chars.len(), 60 * 20);
    assert_eq!(a.fg().len(), chars.len());
    assert_eq!(a.bg().len(), chars.len());
    assert!(chars.iter().any(|c| *c != ' ' as u32));
    assert!(a.fg().iter().any(|c| *c != NO_COLOR));
}

#[test]
fn odd_frame_times_are_harmless() {
    let mut a = App::from_query("").unwrap();
    for dt in [f64::NAN, -1.0, f64::INFINITY, 0.0, 1e9] {
        a.frame(dt);
    }
    assert!(a.tick() <= 8, "a huge frame runs at most one capped batch");
}

#[test]
fn controls() {
    let mut a = App::from_query("").unwrap();
    assert!(a.toggle_pause());
    a.frame(1.0);
    assert_eq!(a.tick(), 0);
    a.step_once();
    assert_eq!(a.tick(), 1);
    assert_eq!(a.set_speed(99.0), 10.0);
    assert_eq!(a.set_speed(f64::NAN), 1.0);
    assert!(a.set_mode("ramp").is_ok());
    assert!(a.set_mode("nope").is_err());
    assert!(a.set_param("g", "2.5").is_ok());
    assert!(a.set_param("g", "abc").is_err());
    assert!(a.set_param("zz", "1").is_err());
    assert!(a.to_query().contains("g=2.5"));
    a.reset();
    assert_eq!(a.tick(), 0);
}

#[test]
fn json_for_the_page_is_well_shaped() {
    let list = App::experiments_json();
    assert!(list.starts_with("[{") && list.contains("\"id\":\"ball\""));
    let p = App::from_query("").unwrap().params_json();
    assert!(p.starts_with("{\"id\":\"ball\"") && p.contains("\"kind\":\"float\"") && p.contains("\"kind\":\"int\""));
    assert!(App::from_query("").unwrap().hud().starts_with("tick 0"));
}
