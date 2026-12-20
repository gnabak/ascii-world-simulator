//! Encoders: raster pixels to character cells.

use crate::{Cell, CellGrid, Invariant, Raster, Rgb};
use ascii_contracts::{ensures, requires};

/// Ten levels, darkest first. Index 0 is a space so faint pixels stay blank.
pub const DEFAULT_RAMP: &str = " .:-=+*#%@";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mode {
    /// One pixel per cell; intensity picks a glyph from [`DEFAULT_RAMP`].
    Ramp,
    /// 2 x 4 pixels per cell as braille dots (U+2800..U+28FF).
    Braille,
    /// 1 x 2 pixels per cell as half blocks.
    HalfBlock,
}

impl Mode {
    pub const ALL: [Mode; 3] = [Mode::Ramp, Mode::Braille, Mode::HalfBlock];

    pub fn name(self) -> &'static str {
        match self {
            Mode::Ramp => "ramp",
            Mode::Braille => "braille",
            Mode::HalfBlock => "half",
        }
    }

    pub fn from_name(name: &str) -> Option<Mode> {
        Mode::ALL.into_iter().find(|m| m.name() == name)
    }
}

/// Raster pixels per cell as (columns, rows).
#[ensures(|p: &(usize, usize)| p.0 >= 1 && p.1 >= 1 && p.0 <= 2 && p.1 <= 4)]
pub fn pixels_per_cell(mode: Mode) -> (usize, usize) {
    todo!()
}

/// Displayed width / height of one raster pixel, given a cell's
/// width / height.
#[requires(cell_aspect.is_finite() && cell_aspect > 0.0)]
#[ensures(|a: &f64| a.is_finite() && *a > 0.0)]
pub fn pixel_aspect(mode: Mode, cell_aspect: f64) -> f64 {
    todo!()
}

/// Ramp level for an intensity. Monotonic; 0 and below map to 0, 1 and above
/// map to `len - 1`.
#[requires(len >= 2)]
#[requires(!v.is_nan())]
#[ensures(|i: &usize| *i < len)]
#[ensures(|i: &usize| v > 0.0 || *i == 0)]
#[ensures(|i: &usize| v < 1.0 || *i == len - 1)]
pub fn ramp_index(v: f32, len: usize) -> usize {
    todo!()
}

/// Bit for the dot at (dx, dy) inside a braille cell, in Unicode dot order
/// (dots 1-2-3 down the left column, 4-5-6 down the right, then 7 and 8).
#[requires(dx < 2 && dy < 4)]
#[ensures(|b: &u8| b.count_ones() == 1)]
pub fn braille_bit(dx: usize, dy: usize) -> u8 {
    todo!()
}

/// The braille character whose raised dots are `bits`.
#[ensures(|c: &char| *c as u32 == 0x2800 + bits as u32)]
pub fn braille_char(bits: u8) -> char {
    todo!()
}

/// Encode `raster` into `grid` using `mode`. Pixels at or above `threshold`
/// count as "on" for braille and half-block modes.
#[requires({ let (pw, ph) = pixels_per_cell(mode); raster.width() == grid.cols() * pw && raster.height() == grid.rows() * ph })]
#[requires(threshold.is_finite() && threshold > 0.0 && threshold <= 1.0)]
#[ensures(|_: &()| grid.invariant())]
#[ensures(|_: &()| grid.cells().iter().all(|c| glyph_belongs_to(mode, c.ch)))]
pub fn encode(raster: &Raster, mode: Mode, threshold: f32, grid: &mut CellGrid) {
    todo!()
}

/// The glyphs each mode may emit.
pub fn glyph_belongs_to(mode: Mode, ch: char) -> bool {
    match mode {
        Mode::Ramp => DEFAULT_RAMP.contains(ch),
        Mode::Braille => ch == ' ' || (0x2800..=0x28FF).contains(&(ch as u32)),
        Mode::HalfBlock => matches!(ch, ' ' | '▀' | '▄' | '█'),
    }
}
