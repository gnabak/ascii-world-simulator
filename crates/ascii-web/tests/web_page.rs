//! What the page relies on beyond `web_spec.rs`: every control redraws at
//! once (so a paused page updates), the cell aspect is used, and the HUD and
//! controls JSON carry the live values. Protected by `contracts.lock`.

use ascii_web::app::App;

fn paused(query: &str) -> App {
    let mut a = App::from_query(query).unwrap();
    a.toggle_pause();
    a
}

/// The frame on screen is already the frame `redraw` would draw.
fn assert_fresh(a: &mut App, what: &str) {
    let shown = a.chars();
    a.redraw();
    assert_eq!(shown, a.chars(), "{what} did not redraw");
}

#[test]
fn every_control_redraws_while_paused() {
    let mut a = paused("");
    let mut changed = false;
    for _ in 0..40 {
        let before = a.chars();
        a.step_once();
        changed |= a.chars() != before;
        assert_fresh(&mut a, "step_once");
    }
    assert!(changed, "40 single steps never changed the frame");

    let moved = a.chars();
    a.reset();
    assert_ne!(a.chars(), moved, "reset frame equals the moved frame");
    assert_fresh(&mut a, "reset");

    let before = a.chars();
    a.reseed(9);
    assert_ne!(a.chars(), before, "reseed frame unchanged");
    assert_fresh(&mut a, "reseed");

    let before = a.chars();
    a.set_param("n", "8").unwrap();
    assert_ne!(a.chars(), before, "set_param n frame unchanged");
    assert_fresh(&mut a, "set_param");
}

#[test]
fn the_cell_aspect_changes_the_frame() {
    let mut a = paused("");
    a.resize(40, 12, 0.25);
    let narrow = a.chars();
    a.resize(40, 12, 1.0);
    assert_ne!(a.chars(), narrow);
}

#[test]
fn hud_and_controls_show_live_values() {
    let mut a = paused("?g=2.5");
    let hud = a.hud();
    assert!(
        hud.starts_with("tick 0") && hud.contains("energy ") && hud.contains(" J") && hud.ends_with("[paused]"),
        "{hud}"
    );
    a.step_once();
    assert!(a.hud().starts_with("tick 1 "), "{}", a.hud());
    let p = a.params_json();
    assert!(p.contains("\"key\":\"g\"") && p.contains("\"value\":2.5"), "{p}");
    a.set_param("g", "4").unwrap();
    assert!(a.params_json().contains("\"value\":4"), "{}", a.params_json());
}
