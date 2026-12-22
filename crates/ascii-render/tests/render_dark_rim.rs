//! A dark-rimmed shape gets no extra pixel when it already shows (gap left
//! by the PR #26 review). Protected by `contracts.lock`.

use ascii_render::Raster;

/// Drawn at half brightness, so an unwanted second plot at the centre would
/// add to it instead of being lost at full brightness.
#[test]
fn a_dark_rim_does_not_brighten_the_centre() {
    let mut r = Raster::new(10, 10);
    r.disc(5.5, 5.5, 2.0, 0.5, 0.0, None);
    assert_eq!((r.get(5, 5), r.get(6, 5), r.get(7, 5)), (0.5, 0.25, 0.0));
}
