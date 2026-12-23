//! The solid style: braille's cells, which the page draws as filled squares.
//! Protected by `contracts.lock`.

use ascii_web::app::App;

#[test]
fn solid_has_the_cells_of_braille_and_its_own_name() {
    for exp in ["ball", "waves", "lorenz"] {
        let open = |mode: &str| {
            let mut a = App::from_query(&format!("exp={exp}&mode={mode}")).unwrap();
            (0..200).for_each(|_| a.step_once());
            a
        };
        let (solid, braille) = (open("solid"), open("braille"));
        assert_eq!((solid.mode(), braille.mode()), ("solid", "braille"));
        assert!(solid.to_query().contains("mode=solid"), "{}", solid.to_query());
        assert!(solid.chars().iter().any(|c| *c > 0x2800), "{exp} is blank");
        assert_eq!((solid.chars(), solid.fg(), solid.bg()), (braille.chars(), braille.fg(), braille.bg()), "{exp}");
    }
}

#[test]
fn the_style_can_be_switched_both_ways() {
    let mut a = App::from_query("").unwrap();
    for mode in ["solid", "braille", "solid", "ramp"] {
        a.set_mode(mode).unwrap();
        assert_eq!(a.mode(), mode);
        assert!(a.to_query().contains(&format!("mode={mode}")), "{}", a.to_query());
    }
    // A refused name changes nothing.
    a.set_mode("solid").unwrap();
    assert!(a.set_mode("Solid").is_err());
    assert_eq!(a.mode(), "solid");
}
