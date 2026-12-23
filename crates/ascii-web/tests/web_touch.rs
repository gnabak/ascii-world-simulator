//! Scrolling the page past a slider must not change it: that can restart the
//! simulation. Protected by `contracts.lock`.

use ascii_web::touch::{Gesture, Verdict};

/// A finger that lands on a slider showing 5 and moves 120 px in steps, at an
/// angle from straight up. The last verdict that is not `Wait`.
fn swipe(degrees: f64, step: f64) -> Verdict {
    let (mut g, mut got) = (Gesture::default(), Verdict::Wait);
    let (dx, dy) = degrees.to_radians().sin_cos();
    g.down(1, 100.0, 500.0, 5.0);
    let steps = (120.0 / step) as i32;
    for i in 1..=steps {
        let far = f64::from(i) * step;
        if got == Verdict::Wait {
            got = g.moved(1, 100.0 + dx * far, 500.0 - dy * far);
        }
    }
    if got == Verdict::Wait { g.up(1, 500.0 - dy * 120.0) } else { got }
}

#[test]
fn only_mostly_sideways_swipes_change_the_slider() {
    for step in [2.0, 9.0, 25.0] {
        for degrees in 0..=44 {
            for side in [-1.0, 1.0] {
                assert_eq!(swipe(side * f64::from(degrees), step), Verdict::Undo(5.0), "{degrees} degrees, {step} px");
            }
        }
        for degrees in 46..=90 {
            assert_eq!(swipe(f64::from(degrees), step), Verdict::Apply, "{degrees} degrees, {step} px");
        }
    }
}

#[test]
fn a_tap_counts_and_a_scroll_the_browser_takes_over_does_not() {
    let mut g = Gesture::default();
    g.down(1, 100.0, 500.0, 5.0);
    assert!(g.undecided());
    assert_eq!(g.moved(1, 104.0, 503.0), Verdict::Wait);
    assert_eq!(g.up(1, 503.0), Verdict::Apply);
    assert!(!g.undecided());

    g.down(1, 100.0, 500.0, 5.0);
    assert_eq!(g.cancel(1), Verdict::Undo(5.0));
    assert!(!g.undecided());
    // Decided as a drag: a later cancel or lift changes nothing.
    g.down(1, 100.0, 500.0, 5.0);
    assert_eq!(g.moved(1, 120.0, 505.0), Verdict::Apply);
    assert_eq!((g.moved(1, 140.0, 500.0), g.up(1, 900.0), g.cancel(1)), (Verdict::Wait, Verdict::Wait, Verdict::Wait));
}

#[test]
fn a_second_finger_is_ignored() {
    let mut g = Gesture::default();
    g.down(1, 100.0, 500.0, 5.0);
    g.down(2, 300.0, 500.0, 9.0);
    assert_eq!(g.moved(2, 380.0, 500.0), Verdict::Wait);
    assert_eq!(g.up(2, 500.0), Verdict::Wait);
    assert_eq!(g.up(1, 300.0), Verdict::Undo(5.0), "the first finger's value, not the second's");
}
