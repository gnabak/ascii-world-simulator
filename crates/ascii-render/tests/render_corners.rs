//! Drawing corner cases left by the PR #17 review. Protected by
//! `contracts.lock`.

use ascii_render::*;

fn lit(r: &Raster) -> Vec<(usize, usize)> {
    (0..r.height()).flat_map(|y| (0..r.width()).map(move |x| (x, y))).filter(|&(x, y)| r.get(x, y) > 0.0).collect()
}

/// A line that ends exactly on the left or top edge lights the first column
/// or row, as an end on any other pixel edge does; one that stops short of
/// the edge does not.
#[test]
fn a_line_ending_on_the_first_edge_lights_the_first_pixel() {
    let line = |x0, y0, x1, y1| {
        let mut r = Raster::new(5, 5);
        r.line(x0, y0, x1, y1, 1.0, None);
        lit(&r)
    };
    assert_eq!(line(0.0, 2.5, 0.0, 2.5), [(0, 2)], "a point on the left edge");
    assert_eq!(line(-3.0, 2.5, 0.0, 2.5), [(0, 2)], "from the left");
    assert_eq!(line(0.0, 2.5, -3.0, 2.5), [(0, 2)], "from the left, reversed");
    assert_eq!(line(2.5, -3.0, 2.5, 0.0), [(2, 0)], "from above");
    assert_eq!(line(-3.0, 2.5, -0.1, 2.5), [], "short of the edge");
    assert_eq!(line(-3.0, 2.5, 2.5, 2.5), [(0, 2), (1, 2), (2, 2)], "across the edge");
}

/// A shape that fades to nothing at its rim still shows when the only pixel
/// centre it covers lies exactly on that rim.
#[test]
fn a_shape_with_a_dark_rim_does_not_vanish() {
    let mut r = Raster::new(10, 10);
    r.ellipse(5.0, 5.5, 0.5, 0.3, 1.0, 0.0, None);
    assert_eq!((lit(&r), r.get(5, 5)), (vec![(5, 5)], 1.0));
    // Where it does cover something, the rim stays dark.
    let mut r = Raster::new(10, 10);
    r.disc(5.5, 5.5, 2.0, 1.0, 0.0, None);
    assert_eq!((r.get(5, 5), r.get(6, 5), r.get(7, 5)), (1.0, 0.5, 0.0));
}

/// Half blocks show both halves whichever of them has a colour.
#[test]
fn half_blocks_show_both_halves_with_or_without_colour() {
    let red = Some(Rgb::new(255, 0, 0));
    let cell = |top, bottom| {
        let mut r = Raster::new(1, 2);
        r.plot(0.5, 0.5, 1.0, top);
        r.plot(0.5, 1.5, 1.0, bottom);
        let mut g = CellGrid::new(1, 1);
        encode(&r, Mode::HalfBlock, 0.5, &mut g);
        g.get(0, 0)
    };
    assert_eq!(cell(red, None), Cell { ch: '█', fg: red, bg: None }, "only the top coloured");
    assert_eq!(cell(None, red), Cell { ch: '▀', fg: None, bg: red }, "only the bottom coloured");
    assert_eq!(cell(None, None), Cell { ch: '█', fg: None, bg: None }, "no colour");
}
