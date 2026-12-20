//! Mapping from world coordinates (y up) to raster pixels (y down).

use ascii_contracts::{ensures, requires};

/// Largest world coordinate `View` accepts. With the extent and raster
/// bounds below, every pixel position stays finite.
pub const MAX_COORD: f64 = 1e12;
/// Smallest allowed width or height of the world rectangle.
pub const MIN_EXTENT: f64 = 1e-9;
/// Largest allowed width or height of the world rectangle.
pub const MAX_EXTENT: f64 = 1e9;
/// Range of pixel aspect ratios `View::fit` accepts; `pixel_aspect` always
/// returns a value inside it.
pub const PIXEL_ASPECT_MIN: f64 = 1e-3;
pub const PIXEL_ASPECT_MAX: f64 = 1e3;

/// A world rectangle fitted into a pixel area with equal scale on both axes as
/// the viewer sees them, centred, never cropped.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    x_min: f64,
    y_max: f64,
    /// Raster pixels per world unit, horizontally and vertically.
    sx: f64,
    sy: f64,
    ox: f64,
    oy: f64,
    px_w: usize,
    px_h: usize,
}

impl View {
    /// Fit the world rectangle into `px_w` x `px_h` pixels. `pixel_aspect` is a
    /// pixel's displayed width divided by its displayed height (0.5 for ramp
    /// mode in a typical terminal font, about 1.0 for braille and half-block).
    #[requires(x_min.is_finite() && x_max.is_finite() && y_min.is_finite() && y_max.is_finite())]
    #[requires([x_min, x_max, y_min, y_max].iter().all(|v| v.abs() <= MAX_COORD))]
    #[requires((MIN_EXTENT..=MAX_EXTENT).contains(&(x_max - x_min)) && (MIN_EXTENT..=MAX_EXTENT).contains(&(y_max - y_min)))]
    #[requires(px_w > 0 && px_h > 0 && px_w <= 16384 && px_h <= 16384)]
    #[requires((PIXEL_ASPECT_MIN..=PIXEL_ASPECT_MAX).contains(&pixel_aspect))]
    #[ensures(|v: &View| v.contains_px(v.to_px(x_min, y_min)) && v.contains_px(v.to_px(x_max, y_max)))]
    #[ensures(|v: &View| ((v.sx * pixel_aspect) - v.sy).abs() <= 1e-9 * v.sy.max(1.0))]
    pub fn fit(x_min: f64, x_max: f64, y_min: f64, y_max: f64, px_w: usize, px_h: usize, pixel_aspect: f64) -> View {
        let (ww, wh) = (x_max - x_min, y_max - y_min);
        // Work in displayed units where a pixel is `pixel_aspect` wide and 1 tall.
        let disp_w = px_w as f64 * pixel_aspect;
        let disp_h = px_h as f64;
        let s = (disp_w / ww).min(disp_h / wh);
        let sx = s / pixel_aspect;
        let sy = s;
        let ox = (px_w as f64 - ww * sx) / 2.0;
        let oy = (px_h as f64 - wh * sy) / 2.0;
        View { x_min, y_max, sx, sy, ox, oy, px_w, px_h }
    }

    /// World point to raster pixel coordinates (continuous).
    #[requires(x.is_finite() && y.is_finite() && x.abs() <= MAX_COORD && y.abs() <= MAX_COORD)]
    #[ensures(|p: &(f64, f64)| p.0.is_finite() && p.1.is_finite())]
    pub fn to_px(&self, x: f64, y: f64) -> (f64, f64) {
        (self.ox + (x - self.x_min) * self.sx, self.oy + (self.y_max - y) * self.sy)
    }

    /// Pixels per world unit on the horizontal axis.
    pub fn scale_x(&self) -> f64 {
        self.sx
    }

    /// Pixels per world unit on the vertical axis.
    pub fn scale_y(&self) -> f64 {
        self.sy
    }

    /// True if the continuous pixel position lies inside the raster (edges
    /// included, with a small tolerance for rounding).
    pub fn contains_px(&self, p: (f64, f64)) -> bool {
        let eps = 1e-9 * (self.px_w.max(self.px_h) as f64).max(1.0);
        p.0 >= -eps && p.1 >= -eps && p.0 <= self.px_w as f64 + eps && p.1 <= self.px_h as f64 + eps
    }
}
