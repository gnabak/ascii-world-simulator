//! `Raster::stroke`: a solid line that never breaks up, however dim.
//! Protected by `contracts.lock`.

use ascii_render::*;
use proptest::prelude::*;

fn lit(r: &Raster) -> Vec<(usize, usize)> {
    (0..r.height()).flat_map(|y| (0..r.width()).map(move |x| (x, y))).filter(|&(x, y)| r.get(x, y) > 0.0).collect()
}

/// Strokes raise pixels to their value: crossings and joints are no brighter,
/// brighter pixels stay, and the newest colour wins.
#[test]
fn a_stroke_raises_to_its_value_and_does_not_add() {
    let (red, blue) = (Rgb::new(255, 0, 0), Rgb::new(0, 0, 255));
    let mut r = Raster::new(9, 3);
    r.plot(4.5, 1.5, 0.9, None);
    r.stroke(1.5, 1.5, 5.5, 1.5, 0.55, Some(red));
    r.stroke(5.5, 1.5, 7.5, 1.5, 0.6, Some(blue));
    let row: Vec<f32> = (0..9).map(|x| r.get(x, 1)).collect();
    assert_eq!(row, [0.0, 0.55, 0.55, 0.55, 0.9, 0.6, 0.6, 0.6, 0.0]);
    assert_eq!([1, 4, 5, 7].map(|x| r.color_at(x, 1)), [Some(red), Some(red), Some(blue), Some(blue)]);
    assert_eq!(lit(&r).len(), 7, "nothing outside row 1");
}

/// Lines that start outside or touch the first column draw their part inside
/// the raster, and nothing wraps round. An end inside is lit however far away
/// the other end is.
#[test]
fn a_stroke_is_clipped_to_the_raster() {
    let row = |x0: f64, x1: f64| {
        let mut r = Raster::new(6, 3);
        r.stroke(x0, 1.5, x1, 1.5, 0.55, None);
        lit(&r)
    };
    let all: Vec<_> = (0..6).map(|x| (x, 1)).collect();
    assert_eq!(row(-20.0, 20.0), all);
    assert_eq!(row(-1e6, 1e6), all);
    for far in [1e6, 1e300, f64::MAX] {
        assert!(row(far, 2.5).contains(&(2, 1)) && row(2.5, far).contains(&(2, 1)), "far end {far}");
    }
    assert_eq!(row(0.0, 0.0), [(0, 1)], "a point on the left edge");
    assert_eq!(row(-0.2, -0.1), [], "just outside");
    assert_eq!(row(6.0, 9.0), [], "just past the right edge");
}

proptest! {
    /// Inside the raster a stroke lights one pixel per step along its longer
    /// axis, from the pixel of one end to the pixel of the other, each
    /// touching the next, and every pixel centre within 1.5 of the true line.
    #[test]
    fn a_stroke_is_one_unbroken_pixel_wide_line(x0 in 0.0f64..60.0, y0 in 0.0f64..40.0, x1 in 0.0f64..60.0, y1 in 0.0f64..40.0) {
        let mut r = Raster::new(60, 40);
        r.stroke(x0, y0, x1, y1, 0.5, None);
        let px = lit(&r);
        let (a, b) = ((x0 as usize, y0 as usize), (x1 as usize, y1 as usize));
        let steps = a.0.abs_diff(b.0).max(a.1.abs_diff(b.1));
        prop_assert_eq!(px.len(), steps + 1);
        prop_assert!(px.contains(&a) && px.contains(&b));
        // One pixel per step along the longer axis, in order.
        let steep = a.1.abs_diff(b.1) > a.0.abs_diff(b.0);
        let mut along: Vec<_> = px.iter().map(|&(x, y)| if steep { (y, x) } else { (x, y) }).collect();
        along.sort();
        for w in along.windows(2) {
            prop_assert!(w[1].0 == w[0].0 + 1 && w[1].1.abs_diff(w[0].1) <= 1, "gap between {:?} and {:?}", w[0], w[1]);
        }
        let len = ((x1 - x0).powi(2) + (y1 - y0).powi(2)).sqrt();
        if len > 1.0 {
            for &(x, y) in &px {
                let off = ((x1 - x0) * (y as f64 + 0.5 - y0) - (y1 - y0) * (x as f64 + 0.5 - x0)).abs() / len;
                prop_assert!(off <= 1.5, "({x}, {y}) is {off} from the line");
            }
        }
    }
}
