//! The HUD's numbers as the page shows them. Protected by `contracts.lock`.

use ascii_web::app::App;

/// Counts have no decimals, and the reaction's feed rate keeps all four of
/// its own.
#[test]
fn the_hud_shows_counts_whole_and_small_rates_in_full() {
    let mut a = App::from_query("exp=reaction&rate=3").unwrap();
    a.step_once();
    let hud = a.hud();
    for part in ["tick 1 ", "steps 3 ", "feed 0.0545 ", "kill 0.0620 ", "covered "] {
        assert!(hud.contains(part), "no `{part}` in `{hud}`");
    }
    let hud = App::from_query("exp=ball&n=5").unwrap().hud();
    assert!(hud.contains("balls 5") && !hud.contains("balls 5."), "{hud}");
}
