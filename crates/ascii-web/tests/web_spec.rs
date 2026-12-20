//! Behavioural spec for the web app state (run natively). Protected by
//! `contracts.lock`.

use ascii_core::MAX_TICKS_PER_FRAME;
use ascii_render::{CELL_ASPECT_MAX, CELL_ASPECT_MIN, Rgb};
use ascii_web::app::{App, MAX_GRID_SIDE, NO_COLOR};

fn packed(c: Option<Rgb>) -> u32 {
    c.map_or(NO_COLOR, |c| u32::from(c.r) << 16 | u32::from(c.g) << 8 | u32::from(c.b))
}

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
    assert_eq!((a.grid().cols(), a.grid().rows()), (60, 20));
}

#[test]
fn flat_arrays_are_row_major_with_packed_colours() {
    let mut a = App::from_query("").unwrap();
    a.resize(37, 11, 0.5); // not square, so a transposed layout cannot match
    a.frame(1.0 / 60.0);
    let (chars, fg, bg) = (a.chars(), a.fg(), a.bg());
    let g = a.grid();
    assert_eq!((g.cols(), g.rows()), (37, 11));
    for row in 0..11 {
        for col in 0..37 {
            let (i, cell) = (row * 37 + col, g.get(col, row));
            assert_eq!(chars[i], cell.ch as u32, "char at {col},{row}");
            assert_eq!(fg[i], packed(cell.fg), "fg at {col},{row}");
            assert_eq!(bg[i], packed(cell.bg), "bg at {col},{row}");
        }
    }
    assert!(fg.iter().any(|&c| c != NO_COLOR));
}

#[test]
fn size_and_aspect_from_the_page_are_checked() {
    let mut a = App::from_query("").unwrap();
    for (c, r, asp) in [
        (0, 24, 0.5),
        (80, 0, 0.5),
        (MAX_GRID_SIDE + 1, 24, 0.5),
        (80, MAX_GRID_SIDE + 1, 0.5),
        (80, 24, 150.0),
        (80, 24, 1e-3),
        (80, 24, 0.0),
        (80, 24, -0.5),
        (80, 24, f64::NAN),
        (80, 24, f64::INFINITY),
    ] {
        assert!(!App::valid_size(c, r, asp), "{c}x{r} @ {asp}");
        assert!(!a.try_resize(c, r, asp), "{c}x{r} @ {asp}");
        a.frame(1.0 / 60.0);
        assert_eq!((a.grid().cols(), a.grid().rows()), (80, 24));
    }
    for (c, r, asp) in
        [(1, 1, 0.5), (MAX_GRID_SIDE, MAX_GRID_SIDE, 0.5), (5, 3, CELL_ASPECT_MIN), (5, 3, CELL_ASPECT_MAX)]
    {
        assert!(a.try_resize(c, r, asp), "{c}x{r} @ {asp}");
        a.frame(1.0 / 60.0);
        assert_eq!((a.grid().cols(), a.grid().rows()), (c, r));
    }
}

#[test]
fn the_first_frame_and_a_resize_draw_at_once() {
    let mut a = App::from_query("").unwrap();
    assert!(a.chars().iter().any(|&c| c != ' ' as u32), "drawn before the first frame");
    a.toggle_pause();
    a.resize(40, 12, 0.5);
    assert!(a.chars().iter().any(|&c| c != ' ' as u32), "drawn right after resize");
}

#[test]
fn a_frame_advances_the_simulation() {
    let mut a = App::from_query("").unwrap();
    let n = a.frame(1.0 / 60.0);
    assert!(n > 0);
    assert_eq!(a.tick(), u64::from(n));
    let mut b = App::from_query("").unwrap();
    assert_eq!(b.frame(1e9), MAX_TICKS_PER_FRAME);
}

#[test]
fn odd_frame_times_are_harmless() {
    let mut a = App::from_query("").unwrap();
    for dt in [f64::NAN, -1.0, f64::INFINITY, 0.0, 1e9] {
        a.frame(dt);
    }
    assert_eq!(a.tick(), u64::from(MAX_TICKS_PER_FRAME), "only the huge frame runs, and it is capped");
}

#[test]
fn controls() {
    let mut a = App::from_query("").unwrap();
    assert!(a.toggle_pause());
    assert!(a.hud().ends_with("[paused]"));
    a.frame(1.0);
    assert_eq!(a.tick(), 0);
    a.step_once();
    assert_eq!(a.tick(), 1);
    assert_eq!(a.set_speed(99.0), 10.0);
    assert_eq!(a.speed(), 10.0);
    assert_eq!(a.set_speed(f64::NAN), 1.0);
    assert_eq!(a.speed(), 1.0);
    let braille = a.chars();
    assert!(a.set_mode("ramp").is_ok());
    assert_ne!(a.chars(), braille, "set_mode redraws");
    assert!(a.set_mode("nope").is_err());
    assert!(a.set_param("g", "2.5").is_ok());
    assert!(a.set_param("g", "abc").is_err());
    assert!(a.set_param("zz", "1").is_err());
    assert!(a.to_query().contains("g=2.5"));
    a.reseed(9);
    assert!(a.to_query().contains("seed=9"));
    a.reset();
    assert_eq!(a.tick(), 0);
    assert!(!a.toggle_pause());
}

#[test]
fn json_for_the_page_is_well_shaped() {
    let list = App::experiments_json();
    assert!(list.starts_with("[{") && list.contains("\"id\":\"ball\""));
    let p = App::from_query("").unwrap().params_json();
    assert!(p.starts_with("{\"id\":\"ball\"") && p.contains("\"kind\":\"float\"") && p.contains("\"kind\":\"int\""));
    assert!(App::from_query("").unwrap().hud().starts_with("tick 0"));
}
