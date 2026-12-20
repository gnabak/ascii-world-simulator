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
        todo!()
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    #[requires(x < self.width && y < self.height)]
    pub fn get(&self, x: usize, y: usize) -> f32 {
        todo!()
    }

    #[requires(x < self.width && y < self.height)]
    pub fn color_at(&self, x: usize, y: usize) -> Option<Rgb> {
        todo!()
    }

    /// Sum of all intensities.
    #[ensures(|t: &f64| t.is_finite() && *t >= 0.0)]
    pub fn total(&self) -> f64 {
        todo!()
    }

    /// Add `value` to the pixel containing (x, y), saturating at 1. Points
    /// outside the raster are ignored. A colour, if given, replaces the pixel's.
    #[requires(x.is_finite() && y.is_finite())]
    #[requires(value.is_finite() && value >= 0.0)]
    #[ensures(|_: &()| self.invariant())]
    #[ensures(|_: &()| self.total() >= old(self.total()) - 1e-6)]
    pub fn plot(&mut self, x: f64, y: f64, value: f32, color: Option<Rgb>) {
        todo!()
    }

    /// Anti-aliased line (Xiaolin Wu) from (x0, y0) to (x1, y1).
    #[requires(x0.is_finite() && y0.is_finite() && x1.is_finite() && y1.is_finite())]
    #[requires(value.is_finite() && value >= 0.0)]
    #[ensures(|_: &()| self.invariant())]
    pub fn line(&mut self, x0: f64, y0: f64, x1: f64, y1: f64, value: f32, color: Option<Rgb>) {
        todo!()
    }

    /// Filled disc, brightest at the centre and `edge` times as bright at the rim.
    #[requires(cx.is_finite() && cy.is_finite() && r.is_finite() && r >= 0.0)]
    #[requires(value.is_finite() && value >= 0.0 && (0.0..=1.0).contains(&edge))]
    #[ensures(|_: &()| self.invariant())]
    pub fn disc(&mut self, cx: f64, cy: f64, r: f64, value: f32, edge: f32, color: Option<Rgb>) {
        todo!()
    }

    /// Filled ellipse with radii `rx`, `ry` in pixels, shaded like [`Raster::disc`].
    /// Use it to draw world-space circles when pixels are not square.
    #[allow(clippy::too_many_arguments)]
    #[requires(cx.is_finite() && cy.is_finite() && rx.is_finite() && ry.is_finite() && rx >= 0.0 && ry >= 0.0)]
    #[requires(value.is_finite() && value >= 0.0 && (0.0..=1.0).contains(&edge))]
    #[ensures(|_: &()| self.invariant())]
    pub fn ellipse(&mut self, cx: f64, cy: f64, rx: f64, ry: f64, value: f32, edge: f32, color: Option<Rgb>) {
        todo!()
    }

    /// Multiply every intensity by `factor`, leaving fading trails.
    #[requires(factor.is_finite() && (0.0..=1.0).contains(&factor))]
    #[ensures(|_: &()| self.invariant())]
    #[ensures(|_: &()| self.total() <= old(self.total()) + 1e-6)]
    pub fn decay(&mut self, factor: f32) {
        todo!()
    }

    #[ensures(|_: &()| self.invariant() && self.total() == 0.0)]
    pub fn clear(&mut self) {
        todo!()
    }
}
