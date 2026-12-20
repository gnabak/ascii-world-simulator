//! Behavioural spec for ascii-render. These tests are protected by
//! `contracts.lock`: change them only with the code owner's review.
//!
//! Every call below also runs the function's own `#[requires]`/`#[ensures]`
//! checks, so a property test that passes has also checked the contracts on
//! every generated input.

use ascii_render::*;
use proptest::prelude::*;

// ---------- contracts are live ----------

#[test]
#[should_panic(expected = "contract violation: precondition `width > 0 && height > 0` of `new` failed")]
fn raster_rejects_zero_width() {
    let _ = Raster::new(0, 5);
}

#[test]
#[should_panic(expected = "contract violation: precondition")]
fn grid_get_out_of_bounds_is_a_contract_violation() {
    let g = CellGrid::new(4, 2);
    let _ = g.get(4, 0);
}

#[test]
#[should_panic(expected = "contract violation: precondition")]
fn encode_rejects_mismatched_sizes() {
    let r = Raster::new(10, 10);
    let mut g = CellGrid::new(10, 10);
    encode(&r, Mode::Braille, 0.5, &mut g);
}

// ---------- cells and grids ----------

#[test]
fn new_grid_is_blank_and_plain_text_has_exact_shape() {
    let g = CellGrid::new(7, 3);
    assert_eq!(g.to_plain(), "       \n       \n       ");
}

#[test]
fn put_str_clips_at_right_edge_and_replaces_wide_glyphs() {
    let mut g = CellGrid::new(5, 1);
    assert_eq!(g.put_str(2, 0, "abcdef", None), 3);
    assert_eq!(g.to_plain(), "  abc");
    g.put_str(0, 0, "日x", None);
    assert_eq!(g.to_plain(), "?xabc");
    assert_eq!(g.put_str(9, 0, "zz", None), 0);
}

#[test]
fn allowed_glyphs_are_exactly_the_single_width_sets() {
    for (ch, ok) in [
        ('a', true),
        ('~', true),
        ('\u{7f}', false),
        ('\n', false),
        ('─', true),
        ('▀', true),
        ('⣿', true),
        ('日', false),
        ('é', false),
    ] {
        assert_eq!(is_allowed_glyph(ch), ok, "{ch:?}");
    }
}

// ---------- ramp ----------

#[test]
fn ramp_endpoints() {
    let n = DEFAULT_RAMP.chars().count();
    assert_eq!(ramp_index(0.0, n), 0);
    assert_eq!(ramp_index(-3.0, n), 0);
    assert_eq!(ramp_index(1.0, n), n - 1);
    assert_eq!(ramp_index(7.0, n), n - 1);
    assert_eq!(ramp_index(f32::INFINITY, n), n - 1);
}

proptest! {
    #[test]
    fn ramp_is_monotonic(a in -0.5f32..1.5, b in -0.5f32..1.5, len in 2usize..80) {
        let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
        prop_assert!(ramp_index(lo, len) <= ramp_index(hi, len));
    }
}

// ---------- braille ----------

#[test]
fn braille_bits_follow_unicode_dot_order() {
    let expected = [[0x01, 0x08], [0x02, 0x10], [0x04, 0x20], [0x40, 0x80]];
    for (dy, row) in expected.iter().enumerate() {
        for (dx, bit) in row.iter().enumerate() {
            assert_eq!(braille_bit(dx, dy), *bit, "dot ({dx},{dy})");
        }
    }
}

#[test]
fn braille_chars_are_a_bijection_onto_the_block() {
    let mut seen = std::collections::HashSet::new();
    for bits in 0..=255u8 {
        let c = braille_char(bits);
        assert!(is_allowed_glyph(c));
        assert!(seen.insert(c));
    }
    assert_eq!(braille_char(0), '\u{2800}');
    assert_eq!(braille_char(0xFF), '⣿');
}

// ---------- modes ----------

#[test]
fn pixels_per_cell_and_aspect() {
    assert_eq!(pixels_per_cell(Mode::Ramp), (1, 1));
    assert_eq!(pixels_per_cell(Mode::Braille), (2, 4));
    assert_eq!(pixels_per_cell(Mode::HalfBlock), (1, 2));
    assert_eq!(pixel_aspect(Mode::Ramp, 0.5), 0.5);
    assert_eq!(pixel_aspect(Mode::Braille, 0.5), 1.0);
    assert_eq!(pixel_aspect(Mode::HalfBlock, 0.5), 1.0);
    for m in Mode::ALL {
        assert_eq!(Mode::from_name(m.name()), Some(m));
    }
}

// ---------- raster ----------

#[test]
fn plot_inside_adds_and_saturates_outside_is_ignored() {
    let mut r = Raster::new(4, 3);
    r.plot(1.5, 2.2, 0.4, None);
    assert_eq!(r.get(1, 2), 0.4);
    r.plot(1.9, 2.9, 0.9, Some(Rgb::new(1, 2, 3)));
    assert_eq!(r.get(1, 2), 1.0);
    assert_eq!(r.color_at(1, 2), Some(Rgb::new(1, 2, 3)));
    let before = r.clone();
    r.plot(-0.1, 1.0, 1.0, None);
    r.plot(4.0, 1.0, 1.0, None);
    r.plot(1.0, 3.0, 1.0, None);
    assert_eq!(r, before);
}

#[test]
fn line_lights_both_endpoints_and_stays_in_bounds() {
    let mut r = Raster::new(20, 10);
    r.line(2.5, 2.5, 17.5, 7.5, 1.0, None);
    assert!(r.get(2, 2) > 0.3);
    assert!(r.get(17, 7) > 0.3);
    r.line(-50.0, -50.0, 80.0, 90.0, 1.0, None); // clipped, must not panic
    assert!(r.invariant());
}

#[test]
fn disc_is_brightest_at_centre() {
    let mut r = Raster::new(21, 21);
    r.disc(10.5, 10.5, 8.0, 1.0, 0.25, None);
    assert!(r.get(10, 10) > r.get(16, 10));
    assert!(r.get(16, 10) > 0.0);
    assert_eq!(r.get(0, 0), 0.0);
}

#[test]
fn ellipse_is_wider_than_tall_when_rx_exceeds_ry() {
    let mut r = Raster::new(40, 20);
    r.ellipse(20.0, 10.0, 16.0, 4.0, 1.0, 1.0, None);
    assert!(r.get(33, 10) > 0.0, "inside along x");
    assert_eq!(r.get(20, 16), 0.0, "outside along y");
}

#[test]
fn decay_and_clear() {
    let mut r = Raster::new(3, 3);
    r.plot(1.0, 1.0, 1.0, None);
    r.decay(1.0);
    assert_eq!(r.get(1, 1), 1.0);
    r.decay(0.5);
    assert_eq!(r.get(1, 1), 0.5);
    r.clear();
    assert_eq!(r.total(), 0.0);
}

#[derive(Debug, Clone)]
enum Op {
    Plot(f64, f64, f32),
    Line(f64, f64, f64, f64, f32),
    Disc(f64, f64, f64, f32),
    Decay(f32),
}

fn op() -> impl Strategy<Value = Op> {
    let c = -40.0f64..80.0;
    prop_oneof![
        (c.clone(), c.clone(), 0.0f32..3.0).prop_map(|(x, y, v)| Op::Plot(x, y, v)),
        (c.clone(), c.clone(), c.clone(), c.clone(), 0.0f32..2.0).prop_map(|(a, b, d, e, v)| Op::Line(a, b, d, e, v)),
        (c.clone(), c.clone(), 0.0f64..20.0, 0.0f32..2.0).prop_map(|(x, y, r, v)| Op::Disc(x, y, r, v)),
        (0.0f32..=1.0).prop_map(Op::Decay),
    ]
}

proptest! {
    #[test]
    fn any_sequence_of_drawing_ops_keeps_the_raster_valid(w in 1usize..48, h in 1usize..48, ops in prop::collection::vec(op(), 0..40)) {
        let mut r = Raster::new(w, h);
        for o in ops {
            match o {
                Op::Plot(x, y, v) => r.plot(x, y, v, None),
                Op::Line(a, b, c, d, v) => r.line(a, b, c, d, v, None),
                Op::Disc(x, y, rad, v) => r.disc(x, y, rad, v, 0.3, None),
                Op::Decay(f) => r.decay(f),
            }
            prop_assert!(r.invariant());
        }
    }
}

// ---------- view ----------

#[test]
fn view_maps_corners_and_flips_y() {
    let v = View::fit(0.0, 10.0, 0.0, 5.0, 100, 50, 1.0);
    let (x0, y0) = v.to_px(0.0, 0.0);
    let (x1, y1) = v.to_px(10.0, 5.0);
    assert!((x0 - 0.0).abs() < 1e-9 && (y0 - 50.0).abs() < 1e-9);
    assert!((x1 - 100.0).abs() < 1e-9 && (y1 - 0.0).abs() < 1e-9);
}

#[test]
fn view_centres_and_preserves_displayed_aspect() {
    // A square world in a wide area: horizontally centred.
    let v = View::fit(-1.0, 1.0, -1.0, 1.0, 200, 50, 1.0);
    let (cx, cy) = v.to_px(0.0, 0.0);
    assert!((cx - 100.0).abs() < 1e-9 && (cy - 25.0).abs() < 1e-9);
    // Ramp mode: pixels are half as wide as tall, so twice as many columns per unit.
    let v = View::fit(0.0, 1.0, 0.0, 1.0, 100, 100, 0.5);
    assert!((v.scale_x() - 2.0 * v.scale_y()).abs() < 1e-9);
}

proptest! {
    #[test]
    fn fit_contract_holds(x0 in -1e3f64..1e3, w in 1e-3f64..1e3, y0 in -1e3f64..1e3, h in 1e-3f64..1e3,
                          pw in 1usize..800, ph in 1usize..800, aspect in 0.1f64..4.0) {
        let v = View::fit(x0, x0 + w, y0, y0 + h, pw, ph, aspect);
        prop_assert!(v.contains_px(v.to_px(x0 + w / 2.0, y0 + h / 2.0)));
    }
}

#[test]
fn view_contracts_hold_at_their_bounds() {
    for (lo, w) in [(-MAX_COORD, 1.0), (MAX_COORD - MAX_EXTENT, MAX_EXTENT), (0.0, MIN_EXTENT), (0.0, MAX_EXTENT)] {
        for aspect in [1e-3, 1.0, 1e3] {
            for (pw, ph) in [(1, 1), (16384, 1), (1, 16384)] {
                let v = View::fit(lo, lo + w, lo, lo + w, pw, ph, aspect);
                for p in [(MAX_COORD, MAX_COORD), (-MAX_COORD, -MAX_COORD), (lo, lo)] {
                    let (x, y) = v.to_px(p.0, p.1);
                    assert!(x.is_finite() && y.is_finite());
                }
            }
        }
    }
}

#[test]
fn pixel_aspect_always_feeds_view_fit() {
    for m in Mode::ALL {
        for ca in [CELL_ASPECT_MIN, 0.5, CELL_ASPECT_MAX] {
            let v = View::fit(0.0, 1.0, 0.0, 1.0, 80, 24, pixel_aspect(m, ca));
            assert!(v.to_px(0.5, 0.5).0.is_finite());
        }
    }
}

#[test]
fn peek_matches_plot() {
    let mut r = Raster::new(4, 3);
    r.plot(2.7, 1.2, 0.5, None);
    assert_eq!(r.peek(2.7, 1.2), Some(r.get(2, 1)));
    assert_eq!(r.peek(2.0, 1.99), Some(0.5));
    for (x, y) in [(-0.1, 1.0), (4.0, 0.0), (0.0, 3.0), (f64::NAN, 0.0)] {
        assert_eq!(r.peek(x, y), None);
    }
}

#[test]
#[should_panic(expected = "contract violation: precondition")]
fn view_rejects_an_extent_that_overflows() {
    let _ = View::fit(-1e308, 1e308, 0.0, 1.0, 100, 100, 1.0);
}

#[test]
#[should_panic(expected = "contract violation: precondition")]
fn to_px_rejects_coordinates_beyond_the_bound() {
    let _ = View::fit(0.0, 1.0, 0.0, 1.0, 100, 100, 1.0).to_px(1e307, 0.0);
}

// ---------- encoders ----------

fn filled(w: usize, h: usize) -> Raster {
    let mut r = Raster::new(w, h);
    for y in 0..h {
        for x in 0..w {
            r.plot(x as f64 + 0.5, y as f64 + 0.5, 1.0, None);
        }
    }
    r
}

#[test]
fn empty_raster_encodes_to_spaces_in_every_mode() {
    for m in Mode::ALL {
        let (pw, ph) = pixels_per_cell(m);
        let mut g = CellGrid::new(6, 3);
        encode(&Raster::new(6 * pw, 3 * ph), m, 0.5, &mut g);
        assert!(g.cells().iter().all(|c| c.ch == ' '), "{m:?}");
    }
}

#[test]
fn full_raster_encodes_to_the_densest_glyph() {
    for (m, ch) in [(Mode::Ramp, '@'), (Mode::Braille, '⣿'), (Mode::HalfBlock, '█')] {
        let (pw, ph) = pixels_per_cell(m);
        let mut g = CellGrid::new(4, 2);
        encode(&filled(4 * pw, 2 * ph), m, 0.5, &mut g);
        assert!(g.cells().iter().all(|c| c.ch == ch), "{m:?}");
    }
}

#[test]
fn half_block_picks_upper_or_lower_half() {
    let mut r = Raster::new(2, 2);
    r.plot(0.5, 0.5, 1.0, None); // top of column 0
    r.plot(1.5, 1.5, 1.0, None); // bottom of column 1
    let mut g = CellGrid::new(2, 1);
    encode(&r, Mode::HalfBlock, 0.5, &mut g);
    assert_eq!(g.to_plain(), "▀▄");
}

#[test]
fn braille_places_a_single_dot() {
    let mut r = Raster::new(2, 4);
    r.plot(1.5, 3.5, 1.0, None); // dot 8
    let mut g = CellGrid::new(1, 1);
    encode(&r, Mode::Braille, 0.5, &mut g);
    assert_eq!(g.get(0, 0).ch, braille_char(0x80));
}

proptest! {
    #[test]
    fn encoders_only_emit_their_own_glyphs(cols in 1usize..12, rows in 1usize..8, seed in any::<u64>(), mode_i in 0usize..3, thr in 0.05f32..=1.0) {
        let mode = Mode::ALL[mode_i];
        let (pw, ph) = pixels_per_cell(mode);
        let mut r = Raster::new(cols * pw, rows * ph);
        let mut s = seed;
        for y in 0..rows * ph {
            for x in 0..cols * pw {
                s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                r.plot(x as f64, y as f64, (s >> 40) as f32 / (1u64 << 24) as f32, None);
            }
        }
        let mut g = CellGrid::new(cols, rows);
        encode(&r, mode, thr, &mut g);
        prop_assert!(g.invariant());
        prop_assert!(g.cells().iter().all(|c| glyph_belongs_to(mode, c.ch)));
    }
}
