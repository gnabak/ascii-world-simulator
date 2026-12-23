//! The frame as pixels, without a browser: one per dot, which the page then
//! enlarges, and the colours those pixels get.

use crate::app::App;
use ascii_core::LIT;

/// Page background, `--background` in `style/page.css`.
pub const BACKGROUND: u32 = 0x0a_0a_0a;
/// Dots without a colour of their own.
const DEFAULT_FG: u32 = 0xd6_db_e2;

fn channels(c: u32) -> [u8; 3] {
    [(c >> 16) as u8, (c >> 8) as u8, c as u8]
}

fn linear(v: u8) -> f64 {
    let v = f64::from(v) / 255.0;
    if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
}

fn encoded(v: f64) -> u8 {
    let v = if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
    (v * 255.0).round() as u8
}

fn luminance([r, g, b]: [f64; 3]) -> f64 {
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

/// WCAG contrast of a colour against the page background.
pub fn contrast(c: [u8; 3]) -> f64 {
    (luminance(c.map(linear)) + 0.05) / (luminance(channels(BACKGROUND).map(linear)) + 0.05)
}

/// Raises dim colours, such as old trail points: the dimmest that the
/// experiments use reach 3:1 against the background. Contrast c becomes
/// 2.6 c^0.67, so brighter stays brighter, trails still fade, and the
/// brightest colours hardly change.
pub fn lift(c: u32) -> [u8; 3] {
    let from = channels(c).map(linear);
    let had = luminance(from);
    if had <= 0.0 {
        return channels(c);
    }
    let dark = luminance(channels(BACKGROUND).map(linear)) + 0.05;
    let want = 2.6 * ((had + 0.05) / dark).powf(0.67) * dark - 0.05;
    let up = (want / had).max(1.0);
    from.map(|v| encoded((v * up).min(1.0)))
}

/// The frame as RGBA pixels, one per dot: lit dots in their own colour, the
/// rest see-through. Not from the frame's cells: a cell has one colour for its
/// eight dots, so where two orbits meet, one would take the other's.
pub fn dots(app: &App) -> Vec<u8> {
    let raster = app.raster();
    let mut out = vec![0; raster.width() * raster.height() * 4];
    // Neighbours differ a little, but a frame has few colours in all, and
    // `lift` is slow: remember the last one for each hash.
    let mut seen = [(DEFAULT_FG, lift(DEFAULT_FG)); 1024];
    for (i, pixel) in out.chunks_exact_mut(4).enumerate() {
        let (x, y) = (i % raster.width(), i / raster.width());
        if raster.get(x, y) < LIT {
            continue;
        }
        let color = raster.color_at(x, y).map_or(DEFAULT_FG, |c| u32::from_be_bytes([0, c.r, c.g, c.b]));
        let slot = &mut seen[(color.wrapping_mul(0x9e37_79b1) >> 22) as usize];
        if slot.0 != color {
            *slot = (color, lift(color));
        }
        let [r, g, b] = slot.1;
        pixel.copy_from_slice(&[r, g, b, 255]);
    }
    out
}

/// Size of the dot grid for a picture `width` x `height` device pixels.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    /// Device pixels from one dot to the next.
    pub pitch: usize,
    pub cols: usize,
    pub rows: usize,
}

/// The picture is about this many dots wide, so shapes keep the same detail on
/// every screen; the distance between dots stays within 3 to 6 CSS pixels.
const DOTS_ACROSS: f64 = 200.0;

/// `shape` is the simulation's width over height, `dpr` device pixels per CSS
/// pixel. A whole number of device pixels between dots keeps every dot equally
/// sharp; under 4 they are too few to draw a round one.
pub fn layout(width: usize, height: usize, shape: f64, dpr: f64) -> Layout {
    let css = (width as f64).min(height as f64 * shape) / dpr / DOTS_ACROSS;
    let pitch = ((css.clamp(3.0, 6.0) * dpr).round() as usize).max(4);
    let side = |pixels: usize, dots: usize| (pixels / (pitch * dots)).clamp(1, crate::app::MAX_GRID_SIDE);
    Layout { pitch, cols: side(width, 2), rows: side(height, 4) }
}
