//! The pixels the page draws: which dots, in which colours. Protected by
//! `contracts.lock`.

use ascii_experiments::REGISTRY;
use ascii_web::app::App;
use ascii_web::paint::{contrast, dots, layout, lift};

/// The id of every experiment, so that a new one is covered automatically.
fn experiments() -> impl Iterator<Item = &'static str> {
    REGISTRY.iter().map(|r| r.meta.id)
}

fn run(exp: &str, seconds: f64) -> App {
    let mut a = App::from_query(&format!("exp={exp}")).unwrap();
    (0..(seconds * 20.0) as u32).for_each(|_| _ = a.frame(0.05));
    a
}

#[test]
fn every_dot_of_every_braille_cell_is_one_pixel_in_its_own_colour() {
    for exp in experiments() {
        let mut a = run(exp, 1.0);
        a.resize(50, 20, 0.5);
        let (chars, px) = (a.chars(), dots(&a));
        assert_eq!(px.len(), 100 * 80 * 4);
        let mut lit = 0;
        for (i, p) in px.chunks(4).enumerate() {
            let (x, y) = (i % 100, i / 100);
            let cell = chars[y / 4 * 50 + x / 2];
            // Unicode numbers the dots 1-2-3-7 down the left, 4-5-6-8 down the right.
            let dot = [[1, 2, 3, 7], [4, 5, 6, 8]][x % 2][y % 4];
            let on = cell > 0x2800 && (cell - 0x2800) & (1 << (dot - 1)) != 0;
            assert_eq!(p[3], if on { 255 } else { 0 }, "{exp}: pixel {x}, {y}");
            if let Some(c) = a.raster().color_at(x, y).filter(|_| on) {
                assert_eq!(p[..3], lift(u32::from_be_bytes([0, c.r, c.g, c.b])), "{exp}: pixel {x}, {y}");
            }
            lit += usize::from(on);
        }
        assert!(lit > 20, "{exp} is blank");
    }
}

/// Two orbits, or water and wall, can share a cell. A cell has one colour, so
/// one of them used to turn into the other's.
#[test]
fn neighbours_keep_their_own_colours() {
    // Blue (Earth) is the only colour with more blue than red, of these two
    // orbits; red (Mars) the one with far more red.
    let mut a = run("orbits", 6.0);
    let mut mixed = 0;
    // They come close enough only at some picture sizes.
    for rows in 20..60 {
        let cols = rows * 2;
        a.resize(cols, rows, 0.5);
        let px = dots(&a);
        let has = |cell: usize, want: fn(u32, u32) -> bool| {
            (0..8).any(|d| {
                let (x, y) = (cell % cols * 2 + d % 2, cell / cols * 4 + d / 2);
                let p = &px[(y * cols * 2 + x) * 4..][..4];
                p[3] > 0 && want(p[0].into(), p[2].into())
            })
        };
        mixed += (0..cols * rows).filter(|c| has(*c, |r, b| b > r) && has(*c, |r, b| 2 * r > 3 * b)).count();
    }
    assert!(mixed > 0, "no cell with both a blue and a red orbit in it");
}

#[test]
fn no_dot_is_too_dim_and_brighter_stays_brighter() {
    for exp in experiments() {
        for p in dots(&run(exp, 5.0)).chunks(4).filter(|p| p[3] > 0) {
            assert!(contrast([p[0], p[1], p[2]]) >= 3.0, "{exp}: {p:?} has {:.2}", contrast([p[0], p[1], p[2]]));
        }
    }
    let grey = |v: u32| contrast(lift(v << 16 | v << 8 | v));
    assert!((1..=255).all(|v| grey(v) >= grey(v - 1)));
    assert_eq!(lift(0xff_ff_ff), [255, 255, 255]);
    assert_eq!(lift(0), [0, 0, 0]);
}

#[test]
fn the_grid_fits_every_screen_with_dots_3_to_6_css_pixels_apart() {
    for (w, h) in [(320, 200), (390, 244), (844, 260), (1280, 700), (3840, 2000), (1, 1), (0, 0)] {
        for dpr in [1.0, 1.25, 2.0, 3.0] {
            for shape in [1.0, 1.6, 2.0] {
                let (w, h) = ((f64::from(w) * dpr) as usize, (f64::from(h) * dpr) as usize);
                let l = layout(w, h, shape, dpr);
                assert!(l.pitch >= 4 && l.pitch as f64 <= (6.0 * dpr).round() && l.cols >= 1 && l.rows >= 1, "{l:?}");
                assert!(
                    l.cols * 2 * l.pitch <= w.max(2 * l.pitch) && l.rows * 4 * l.pitch <= h.max(4 * l.pitch),
                    "{l:?}"
                );
                assert!(App::valid_size(l.cols, l.rows, 0.5));
            }
        }
    }
}
