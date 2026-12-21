//! Render details not pinned by `render_spec.rs` (follow-ups from the PR #3
//! review). Protected by `contracts.lock`.

use ascii_render::*;
use proptest::prelude::*;

const RED: Rgb = Rgb::new(255, 0, 0);
const BLUE: Rgb = Rgb::new(0, 0, 255);

#[test]
#[should_panic(expected = "contract violation: precondition")]
fn pixel_aspect_rejects_a_cell_aspect_just_below_the_range() {
    pixel_aspect(Mode::Braille, CELL_ASPECT_MIN.next_down());
}

#[test]
#[should_panic(expected = "contract violation: precondition")]
fn pixel_aspect_rejects_a_cell_aspect_just_above_the_range() {
    pixel_aspect(Mode::Ramp, CELL_ASPECT_MAX.next_up());
}

/// Ten levels split [0, 1) into tenths.
#[test]
fn ramp_levels_are_tenths() {
    for (v, i) in [(0.05, 0), (0.15, 1), (0.5, 5), (0.85, 8), (0.95, 9), (0.999, 9)] {
        assert_eq!(ramp_index(v, 10), i, "intensity {v}");
    }
}

fn encoded(raster: &Raster, mode: Mode) -> CellGrid {
    let (pw, ph) = pixels_per_cell(mode);
    let mut grid = CellGrid::new(raster.width() / pw, raster.height() / ph);
    encode(raster, mode, 0.5, &mut grid);
    grid
}

/// Ramp keeps each pixel's colour; braille takes the colour of the first
/// brightest lit dot (dot order: down the left column, then the right).
#[test]
fn ramp_and_braille_cells_take_their_pixels_colour() {
    let mut r = Raster::new(2, 4);
    r.plot(0.5, 0.5, 0.5, Some(RED)); // dot 1
    r.plot(1.5, 3.5, 0.75, Some(BLUE)); // dot 8
    let g = encoded(&r, Mode::Ramp);
    assert_eq!((g.get(0, 0).fg, g.get(1, 3).fg, g.get(1, 0).fg), (Some(RED), Some(BLUE), None));
    let g = encoded(&r, Mode::Braille);
    assert_eq!(g.get(0, 0).fg, Some(BLUE), "the brighter dot's colour");
    r.plot(0.5, 0.5, 0.25, Some(RED)); // dot 1 now ties dot 8 at exactly 0.75
    assert_eq!(encoded(&r, Mode::Braille).get(0, 0).fg, Some(RED), "ties go to the first dot");
}

/// Half blocks: one lit half takes its colour; two lit halves of one colour
/// make a full block; two colours make a top block over a background, which
/// plain text writes as a full block since it shows no colour.
#[test]
fn half_blocks_keep_both_colours_and_plain_text_shows_both_halves() {
    let cell = |top: Option<Rgb>, bot: Option<Rgb>| {
        let mut r = Raster::new(1, 2);
        if top.is_some() {
            r.plot(0.5, 0.5, 1.0, top);
        }
        if bot.is_some() {
            r.plot(0.5, 1.5, 1.0, bot);
        }
        let g = encoded(&r, Mode::HalfBlock);
        (g.get(0, 0), g.to_plain())
    };
    let c = |ch, fg, bg| Cell { ch, fg, bg };
    assert_eq!(cell(Some(RED), None), (c('▀', Some(RED), None), "▀".into()));
    assert_eq!(cell(None, Some(BLUE)), (c('▄', Some(BLUE), None), "▄".into()));
    assert_eq!(cell(Some(RED), Some(RED)), (c('█', Some(RED), None), "█".into()));
    assert_eq!(cell(Some(RED), Some(BLUE)), (c('▀', Some(RED), Some(BLUE)), "█".into()));
}

/// A line's end columns are rounded (see `Raster::line`): one from the left
/// edge of pixel 2 to the left edge of pixel 8 lights 2 to 8, in either
/// direction and steep too; centre to centre lights 2 to 7.
#[test]
fn a_lines_end_columns_are_rounded() {
    let lit = |x0: f64, x1: f64| {
        let mut r = Raster::new(12, 3);
        r.line(x0, 1.5, x1, 1.5, 1.0, None);
        (0..12).filter(|&x| r.get(x, 1) > 0.0).collect::<Vec<_>>()
    };
    assert_eq!(lit(2.0, 8.0), (2..=8).collect::<Vec<_>>());
    assert_eq!(lit(8.0, 2.0), (2..=8).collect::<Vec<_>>(), "reversed");
    assert_eq!(lit(2.5, 7.5), (2..=7).collect::<Vec<_>>(), "centre to centre");
    assert_eq!(lit(5.1, 5.3), vec![5], "a line inside one pixel lights it");
    assert_eq!(lit(2.2, 7.8), (2..=7).collect::<Vec<_>>(), "ends inside pixels");
    assert_eq!(lit(7.8, 2.2), (2..=7).collect::<Vec<_>>(), "ends inside pixels, reversed");
    let mut r = Raster::new(3, 12);
    r.line(1.5, 2.0, 1.5, 8.0, 1.0, None);
    assert_eq!((0..12).filter(|&y| r.get(1, y) > 0.0).collect::<Vec<_>>(), (2..=8).collect::<Vec<_>>(), "steep");
}

/// A trail drawn as a chain of short segments at 0.55 (as the experiments
/// draw theirs) has a pixel at or above the encoders' 0.5 threshold in every
/// column it crosses, so braille and half-block modes show it unbroken.
#[test]
fn a_chained_trail_stays_above_the_threshold_in_every_column() {
    let mut r = Raster::new(200, 40);
    let y = |x: f64| 5.0 + 0.002 * (x - 100.0) * (x - 100.0);
    let mut x = 6.0;
    while x < 194.0 {
        r.line(x, y(x), x + 0.7, y(x + 0.7), 0.55, None);
        x += 0.7;
    }
    for col in 7..193 {
        assert!((0..40).any(|row| r.get(col, row) >= 0.5), "column {col} has no pixel at 0.5");
    }
}

/// A long line far beyond the raster, clipped first, still draws its part
/// inside; at ±f64::MAX the clip must not overflow into NaN. (Only segments
/// whose midpoint is near the raster: far-off midpoints lose the clipped
/// ends to cancellation, see `clip_halves`.)
#[test]
fn clipped_lines_still_draw_the_part_inside() {
    for (x0, x1) in [(-1e6, 1e6), (-f64::MAX, f64::MAX), (f64::MAX, -f64::MAX)] {
        let mut r = Raster::new(20, 10);
        r.line(x0, 5.5, x1, 5.5, 1.0, None);
        assert!((0..20).all(|x| r.get(x, 5) == 1.0), "{x0} to {x1}: row 5 not fully lit");
        assert_eq!(r.total(), 20.0, "{x0} to {x1}: other rows lit");
    }
    let mut r = Raster::new(10, 10);
    r.line(-f64::MAX, -f64::MAX, f64::MAX, f64::MAX, 1.0, None);
    assert!((0..10).all(|i| r.get(i, i) > 0.9), "diagonal at ±f64::MAX not drawn");
}

/// A disc or ellipse too small to cover a pixel centre still lights the
/// pixel containing its centre; one that covers centres is not brightened
/// there by the fallback.
#[test]
fn a_tiny_disc_or_ellipse_does_not_vanish() {
    let mut r = Raster::new(10, 10);
    r.disc(5.5, 5.5, 2.0, 0.4, 0.5, None);
    assert_eq!(r.get(5, 5), 0.4, "centre pixel of a normal disc");
    let mut r = Raster::new(10, 10);
    r.disc(5.0, 5.0, 0.3, 1.0, 0.5, Some(RED));
    assert_eq!((r.get(5, 5), r.color_at(5, 5), r.total()), (1.0, Some(RED), 1.0));
    let mut r = Raster::new(10, 10);
    r.ellipse(2.0, 7.0, 0.2, 0.45, 0.7, 0.5, None);
    assert_eq!((r.get(2, 7), r.total()), (0.7, 0.7f32 as f64));
}

proptest! {
    /// An ellipse keeps the raster valid, lights nothing outside its bounding
    /// box (or the centre pixel), and lights something whenever its centre
    /// is on the raster.
    #[test]
    fn ellipses_stay_in_their_box(w in 1usize..40, h in 1usize..40, cx in -20.0f64..60.0, cy in -20.0f64..60.0,
                                  rx in 0.0f64..15.0, ry in 0.0f64..15.0, v in 0.0f32..2.0, edge in 0.0f32..=1.0) {
        let mut r = Raster::new(w, h);
        r.ellipse(cx, cy, rx, ry, v, edge, None);
        prop_assert!(r.invariant());
        for y in 0..h {
            for x in 0..w {
                let inside = (x as f64 + 1.0 >= cx - rx && x as f64 <= cx + rx && y as f64 + 1.0 >= cy - ry && y as f64 <= cy + ry)
                    || (x == cx.floor() as usize && y == cy.floor() as usize && cx >= 0.0 && cy >= 0.0);
                prop_assert!(inside || r.get(x, y) == 0.0, "pixel ({x}, {y}) lit outside the box");
            }
        }
        if v > 0.0 && (0.0..w as f64).contains(&cx) && (0.0..h as f64).contains(&cy) {
            prop_assert!(r.total() > 0.0, "nothing drawn");
        }
    }
}
