//! A float intensity buffer with optional colour, drawn into by experiments.

use crate::{Invariant, Rgb};
use ascii_contracts::{ensures, requires};

/// Intensity in [0, 1] per pixel, plus an optional colour. Pixel (0, 0) is the
/// top-left corner; x grows right, y grows down.
#[derive(Clone, Debug, PartialEq)]
pub struct Raster {
    width: usize,
    height: usize,
    intensity: Vec<f32>,
    color: Vec<Option<Rgb>>,
}

impl Invariant for Raster {
    fn invariant(&self) -> bool {
        self.width > 0
            && self.height > 0
            && self.intensity.len() == self.width * self.height
            && self.color.len() == self.width * self.height
            && self.intensity.iter().all(|v| v.is_finite() && (0.0..=1.0).contains(v))
    }
}

impl Raster {
    #[requires(width > 0 && height > 0)]
    #[requires(width <= 16384 && height <= 16384)]
    #[ensures(|r: &Raster| r.width() == width && r.height() == height)]
    #[ensures(|r: &Raster| r.invariant() && r.total() == 0.0)]
    pub fn new(width: usize, height: usize) -> Raster {
        Raster { width, height, intensity: vec![0.0; width * height], color: vec![None; width * height] }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    #[requires(x < self.width && y < self.height)]
    pub fn get(&self, x: usize, y: usize) -> f32 {
        self.intensity[y * self.width + x]
    }

    #[requires(x < self.width && y < self.height)]
    pub fn color_at(&self, x: usize, y: usize) -> Option<Rgb> {
        self.color[y * self.width + x]
    }

    /// Sum of all intensities.
    #[ensures(|t: &f64| t.is_finite() && *t >= 0.0)]
    pub fn total(&self) -> f64 {
        self.intensity.iter().map(|v| *v as f64).sum()
    }

    /// Add `value` to the pixel containing (x, y), saturating at 1. Points
    /// outside the raster are ignored. A colour, if given, replaces the pixel's.
    #[requires(x.is_finite() && y.is_finite())]
    #[requires(value.is_finite() && value >= 0.0)]
    // Local O(1) check: the touched pixel stays in [0, 1] and never decreases.
    #[ensures(|_: &()| self.peek(x, y).is_none_or(|v| (0.0..=1.0).contains(&v) && v >= old(self.peek(x, y)).unwrap_or(0.0)))]
    pub fn plot(&mut self, x: f64, y: f64, value: f32, color: Option<Rgb>) {
        if x < 0.0 || y < 0.0 {
            return;
        }
        let (px, py) = (x as usize, y as usize); // floor for non-negative values
        if px >= self.width || py >= self.height {
            return;
        }
        self.add(px, py, value, color);
    }

    /// Intensity of the pixel containing (x, y), or `None` outside the raster.
    pub fn peek(&self, x: f64, y: f64) -> Option<f32> {
        if !(x >= 0.0 && y >= 0.0) {
            return None;
        }
        let (px, py) = (x as usize, y as usize);
        (px < self.width && py < self.height).then(|| self.intensity[py * self.width + px])
    }

    /// Anti-aliased line (Xiaolin Wu) from (x0, y0) to (x1, y1). The end
    /// columns are rounded, so where the end with the larger coordinate (the
    /// right end, or the lower end of a steep line) sits on a pixel edge, the
    /// line lights one column past it. That is intended: chained segments
    /// share and light twice their joint column, which helps keep them visible
    /// (for a dim line that must not break, use [`Raster::stroke`]).
    #[requires(x0.is_finite() && y0.is_finite() && x1.is_finite() && y1.is_finite())]
    #[requires(value.is_finite() && value >= 0.0)]
    #[ensures(|_: &()| self.invariant())]
    pub fn line(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, value: f32, color: Option<Rgb>) {
        // Xiaolin Wu over pixel centres. Coordinates are clipped to a margin
        // around the raster first so huge inputs cannot loop for long.
        let lim = (self.width.max(self.height) as f64) * 4.0 + 8.0;
        let (mut x0, mut y0, mut x1, mut y1) = (x0, y0, x1, y1);
        if !clip_segment(&mut x0, &mut y0, &mut x1, &mut y1, -lim, lim) {
            return;
        }
        let (x0, y0, x1, y1) = (x0 - 0.5, y0 - 0.5, x1 - 0.5, y1 - 0.5);
        let steep = (y1 - y0).abs() > (x1 - x0).abs();
        let (x0, y0, x1, y1) = if steep { (y0, x0, y1, x1) } else { (x0, y0, x1, y1) };
        let (x0, y0, x1, y1) = if x0 > x1 { (x1, y1, x0, y0) } else { (x0, y0, x1, y1) };
        let dx = x1 - x0;
        let gradient = if dx.abs() < 1e-12 { 0.0 } else { (y1 - y0) / dx };
        // End columns are rounded, so a line lights the column nearest each
        // end even past it, and chained segments light every joint twice.
        // Halves round up, also below zero, so an end at 0 lights column 0.
        let xs = (x0 + 0.5).floor() as i64;
        let xe = (x1 + 0.5).floor() as i64;
        for xi in xs..=xe {
            let y = y0 + gradient * (xi as f64 - x0);
            let yf = y.floor();
            let frac = (y - yf) as f32;
            let yi = yf as i64;
            for (yy, w) in [(yi, 1.0 - frac), (yi + 1, frac)] {
                if w <= 0.0 {
                    continue;
                }
                let (px, py) = if steep { (yy, xi) } else { (xi, yy) };
                if px >= 0 && py >= 0 && (px as usize) < self.width && (py as usize) < self.height {
                    self.add(px as usize, py as usize, value * w, color);
                }
            }
        }
    }

    /// Solid line one pixel wide, from the pixel containing (x0, y0) to the one
    /// containing (x1, y1), every pixel touching the next (corners count). It
    /// raises pixels to `value` rather than adding to them, so chained strokes
    /// have no bright joints. Use it for anything dimmer than 1 that must stay
    /// unbroken in the threshold modes: [`Raster::line`] splits its brightness
    /// between two rows, which can leave both below the threshold. With an end
    /// astronomically far away (from about 1e13) rounding can cost part of the
    /// line; experiments draw small worlds in fixed views, far below that.
    #[requires(x0.is_finite() && y0.is_finite() && x1.is_finite() && y1.is_finite())]
    #[requires(value.is_finite() && (0.0..=1.0).contains(&value))]
    #[ensures(|_: &()| self.invariant())]
    #[ensures(|_: &()| self.peek(x0, y0).is_none_or(|v| v >= value) && self.peek(x1, y1).is_none_or(|v| v >= value))]
    pub fn stroke(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, value: f32, color: Option<Rgb>) {
        let lim = (self.width.max(self.height) as f64) * 4.0 + 8.0;
        let end = (x1, y1);
        let (mut x0, mut y0, mut x1, mut y1) = (x0, y0, x1, y1);
        if !clip_segment(&mut x0, &mut y0, &mut x1, &mut y1, -lim, lim) {
            return;
        }
        // Clipping computes the far end from the start, which loses it when the
        // start is astronomically far away; if it needed no clipping, keep it.
        if end.0.abs() <= lim && end.1.abs() <= lim {
            (x1, y1) = end;
        }
        let (x0, y0, x1, y1) = (x0.floor(), y0.floor(), x1.floor(), y1.floor());
        let steps = (x1 - x0).abs().max((y1 - y0).abs());
        for i in 0..=steps as usize {
            let t = i as f64 / steps.max(1.0);
            let (x, y) = ((x0 + t * (x1 - x0)).round(), (y0 + t * (y1 - y0)).round());
            if x >= 0.0 && y >= 0.0 && (x as usize) < self.width && (y as usize) < self.height {
                let i = y as usize * self.width + x as usize;
                self.intensity[i] = self.intensity[i].max(value);
                if color.is_some() {
                    self.color[i] = color;
                }
            }
        }
    }

    /// Filled disc, brightest at the centre and `edge` times as bright at the rim.
    /// A disc too small to cover any pixel centre still lights the pixel
    /// containing its centre.
    #[requires(cx.is_finite() && cy.is_finite() && r.is_finite() && r >= 0.0)]
    #[requires(value.is_finite() && value >= 0.0 && (0.0..=1.0).contains(&edge))]
    #[ensures(|_: &()| self.invariant())]
    pub fn disc(&mut self, cx: f64, cy: f64, r: f64, value: f32, edge: f32, color: Option<Rgb>) {
        self.ellipse(cx, cy, r, r, value, edge, color);
    }

    /// Filled ellipse with radii `rx`, `ry` in pixels, shaded like [`Raster::disc`].
    /// Use it to draw world-space circles when pixels are not square. Like a
    /// disc, it lights at least the pixel containing its centre.
    #[allow(clippy::too_many_arguments)]
    #[requires(cx.is_finite() && cy.is_finite() && rx.is_finite() && ry.is_finite() && rx >= 0.0 && ry >= 0.0)]
    #[requires(value.is_finite() && value >= 0.0 && (0.0..=1.0).contains(&edge))]
    #[ensures(|_: &()| self.invariant())]
    pub fn ellipse(&mut self, cx: f64, cy: f64, rx: f64, ry: f64, value: f32, edge: f32, color: Option<Rgb>) {
        let x_lo = (cx - rx).floor().max(0.0);
        let y_lo = (cy - ry).floor().max(0.0);
        let x_hi = (cx + rx).ceil().min(self.width as f64);
        let y_hi = (cy + ry).ceil().min(self.height as f64);
        let mut lit = false;
        for py in y_lo as usize..y_hi as usize {
            for px in x_lo as usize..x_hi as usize {
                let dx = (px as f64 + 0.5 - cx) / rx;
                let dy = (py as f64 + 0.5 - cy) / ry;
                let d = (dx * dx + dy * dy).sqrt();
                if d <= 1.0 {
                    let w = 1.0 - (1.0 - edge) * d as f32;
                    self.add(px, py, value * w, color);
                    lit |= w > 0.0;
                }
            }
        }
        if !lit {
            self.plot(cx, cy, value, color);
        }
    }

    /// Multiply every intensity by `factor`, leaving fading trails.
    #[requires(factor.is_finite() && (0.0..=1.0).contains(&factor))]
    #[ensures(|_: &()| self.invariant())]
    #[ensures(|_: &()| self.total() <= old(self.total()) + 1e-6)]
    pub fn decay(&mut self, factor: f32) {
        for v in &mut self.intensity {
            *v *= factor;
        }
    }

    #[ensures(|_: &()| self.invariant() && self.total() == 0.0)]
    pub fn clear(&mut self) {
        self.intensity.fill(0.0);
        self.color.fill(None);
    }

    fn add(&mut self, x: usize, y: usize, value: f32, color: Option<Rgb>) {
        let i = y * self.width + x;
        self.intensity[i] = (self.intensity[i] + value).min(1.0);
        if color.is_some() {
            self.color[i] = color;
        }
    }
}

/// Liang-Barsky clip of a segment to the square [lo, hi]^2. Returns false if
/// nothing is left.
fn clip_segment(x0: &mut f64, y0: &mut f64, x1: &mut f64, y1: &mut f64, lo: f64, hi: f64) -> bool {
    let (dx, dy) = (*x1 - *x0, *y1 - *y0);
    if !(dx.is_finite() && dy.is_finite()) {
        return clip_halves(x0, y0, x1, y1, lo, hi);
    }
    let mut t0: f64 = 0.0;
    let mut t1: f64 = 1.0;
    for (p, q) in [(-dx, *x0 - lo), (dx, hi - *x0), (-dy, *y0 - lo), (dy, hi - *y0)] {
        if p == 0.0 {
            if q < 0.0 {
                return false;
            }
        } else {
            let t = q / p;
            if p < 0.0 {
                t0 = t0.max(t);
            } else {
                t1 = t1.min(t);
            }
        }
    }
    if t0 > t1 {
        return false;
    }
    let (ox, oy) = (*x0, *y0);
    *x0 = ox + t0 * dx;
    *y0 = oy + t0 * dy;
    *x1 = ox + t1 * dx;
    *y1 = oy + t1 * dy;
    true
}

/// [`clip_segment`] for segments whose extent overflows `f64` (endpoints near
/// ±`f64::MAX`): the segment is midpoint m plus s times half-extent h for s in
/// [-1, 1], and m and h stay finite. The result is never NaN, but where the
/// midpoint is astronomically far from the clip square, cancellation in
/// m + s·h loses the clipped endpoints and nothing is drawn. `View::to_px`
/// bounds its output, so experiments never draw such lines.
fn clip_halves(x0: &mut f64, y0: &mut f64, x1: &mut f64, y1: &mut f64, lo: f64, hi: f64) -> bool {
    let (mx, my) = (*x0 * 0.5 + *x1 * 0.5, *y0 * 0.5 + *y1 * 0.5);
    let (hx, hy) = (*x1 * 0.5 - *x0 * 0.5, *y1 * 0.5 - *y0 * 0.5);
    let (mut s0, mut s1): (f64, f64) = (-1.0, 1.0);
    for (p, q) in [(-hx, mx - lo), (hx, hi - mx), (-hy, my - lo), (hy, hi - my)] {
        if p == 0.0 {
            if q < 0.0 {
                return false;
            }
        } else if p < 0.0 {
            s0 = s0.max(q / p);
        } else {
            s1 = s1.min(q / p);
        }
    }
    if s0 > s1 {
        return false;
    }
    (*x0, *y0, *x1, *y1) = (mx + s0 * hx, my + s0 * hy, mx + s1 * hx, my + s1 * hy);
    true
}
