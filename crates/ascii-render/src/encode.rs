//! Encoders: raster pixels to character cells.

// `Invariant` is only used by contracts, which release builds leave out.
#[cfg_attr(not(debug_assertions), allow(unused_imports))]
use crate::Invariant;
use crate::{Cell, CellGrid, Raster, Rgb};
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

/// Range of cell aspect ratios (displayed width / height) frontends may pass.
/// Every mode maps it inside `View::fit`'s accepted pixel aspects.
pub const CELL_ASPECT_MIN: f64 = 1e-2;
pub const CELL_ASPECT_MAX: f64 = 1e2;

/// Raster pixels per cell as (columns, rows).
#[ensures(|p: &(usize, usize)| p.0 >= 1 && p.1 >= 1 && p.0 <= 2 && p.1 <= 4)]
pub fn pixels_per_cell(mode: Mode) -> (usize, usize) {
    match mode {
        Mode::Ramp => (1, 1),
        Mode::Braille => (2, 4),
        Mode::HalfBlock => (1, 2),
    }
}

/// Displayed width / height of one raster pixel, given a cell's
/// width / height.
#[requires((CELL_ASPECT_MIN..=CELL_ASPECT_MAX).contains(&cell_aspect))]
#[ensures(|a: &f64| (crate::view::PIXEL_ASPECT_MIN..=crate::view::PIXEL_ASPECT_MAX).contains(a))]
pub fn pixel_aspect(mode: Mode, cell_aspect: f64) -> f64 {
    let (pw, ph) = pixels_per_cell(mode);
    cell_aspect * ph as f64 / pw as f64
}

/// Ramp level for an intensity. Monotonic; 0 and below map to 0, 1 and above
/// map to `len - 1`.
#[requires(len >= 2)]
#[requires(!v.is_nan())]
#[ensures(|i: &usize| *i < len)]
#[ensures(|i: &usize| v > 0.0 || *i == 0)]
#[ensures(|i: &usize| v < 1.0 || *i == len - 1)]
pub fn ramp_index(v: f32, len: usize) -> usize {
    if v <= 0.0 {
        return 0;
    }
    if v >= 1.0 {
        return len - 1;
    }
    ((v * len as f32) as usize).min(len - 1)
}

/// Bit for the dot at (dx, dy) inside a braille cell, in Unicode dot order
/// (dots 1-2-3 down the left column, 4-5-6 down the right, then 7 and 8).
#[requires(dx < 2 && dy < 4)]
#[ensures(|b: &u8| b.count_ones() == 1)]
pub fn braille_bit(dx: usize, dy: usize) -> u8 {
    const BITS: [[u8; 2]; 4] = [[0x01, 0x08], [0x02, 0x10], [0x04, 0x20], [0x40, 0x80]];
    BITS[dy][dx]
}

/// The braille character whose raised dots are `bits`.
#[ensures(|c: &char| *c as u32 == 0x2800 + bits as u32)]
pub fn braille_char(bits: u8) -> char {
    // Every value in U+2800..=U+28FF is a valid scalar value.
    char::from_u32(0x2800 + bits as u32).unwrap_or('\u{2800}')
}

/// Encode `raster` into `grid` using `mode`. Pixels at or above `threshold`
/// count as "on" for braille and half-block modes.
#[requires({ let (pw, ph) = pixels_per_cell(mode); raster.width() == grid.cols() * pw && raster.height() == grid.rows() * ph })]
#[requires(threshold.is_finite() && threshold > 0.0 && threshold <= 1.0)]
#[ensures(|_: &()| grid.invariant())]
#[ensures(|_: &()| grid.cells().iter().all(|c| glyph_belongs_to(mode, c.ch)))]
pub fn encode(raster: &Raster, mode: Mode, threshold: f32, grid: &mut CellGrid) {
    let ramp: Vec<char> = DEFAULT_RAMP.chars().collect();
    for row in 0..grid.rows() {
        for col in 0..grid.cols() {
            let cell = match mode {
                Mode::Ramp => {
                    let v = raster.get(col, row);
                    Cell { ch: ramp[ramp_index(v, ramp.len())], fg: raster.color_at(col, row), bg: None }
                }
                Mode::Braille => {
                    let mut bits = 0u8;
                    let mut best: (f32, Option<Rgb>) = (0.0, None);
                    for dy in 0..4 {
                        for dx in 0..2 {
                            let (x, y) = (col * 2 + dx, row * 4 + dy);
                            let v = raster.get(x, y);
                            if v >= threshold {
                                bits |= braille_bit(dx, dy);
                                if v > best.0 {
                                    best = (v, raster.color_at(x, y));
                                }
                            }
                        }
                    }
                    if bits == 0 { Cell::BLANK } else { Cell { ch: braille_char(bits), fg: best.1, bg: None } }
                }
                Mode::HalfBlock => {
                    let (top, bot) = (row * 2, row * 2 + 1);
                    let t_on = raster.get(col, top) >= threshold;
                    let b_on = raster.get(col, bot) >= threshold;
                    let (tc, bc) = (raster.color_at(col, top), raster.color_at(col, bot));
                    match (t_on, b_on) {
                        (false, false) => Cell::BLANK,
                        (true, false) => Cell { ch: '▀', fg: tc, bg: None },
                        (false, true) => Cell { ch: '▄', fg: bc, bg: None },
                        // An uncoloured lower half cannot be a background, so
                        // the cell takes the upper colour rather than losing it.
                        (true, true) if tc == bc || bc.is_none() => Cell { ch: '█', fg: tc, bg: None },
                        (true, true) => Cell { ch: '▀', fg: tc, bg: bc },
                    }
                }
            };
            grid.set(col, row, cell);
        }
    }
}

/// The glyphs each mode may emit.
pub fn glyph_belongs_to(mode: Mode, ch: char) -> bool {
    match mode {
        Mode::Ramp => DEFAULT_RAMP.contains(ch),
        Mode::Braille => ch == ' ' || (0x2800..=0x28FF).contains(&(ch as u32)),
        Mode::HalfBlock => matches!(ch, ' ' | '▀' | '▄' | '█'),
    }
}

/// Kani proofs: run with `cargo kani -p ascii-render -Z function-contracts`.
/// Not yet run in CI: the contract macro needs a Kani-compatible expansion first.
/// They check every input, not a sample: all 256 braille patterns, every dot
/// position, and every `f32` for the ramp contract.
#[cfg(kani)]
mod proofs {
    use super::*;

    #[kani::proof]
    fn braille_char_is_the_unicode_offset() {
        let bits: u8 = kani::any();
        assert_eq!(braille_char(bits) as u32, 0x2800 + bits as u32);
    }

    #[kani::proof]
    fn braille_bits_are_single_and_distinct() {
        let (dx, dy, ex, ey): (usize, usize, usize, usize) = (kani::any(), kani::any(), kani::any(), kani::any());
        kani::assume(dx < 2 && dy < 4 && ex < 2 && ey < 4);
        assert_eq!(braille_bit(dx, dy).count_ones(), 1);
        if (dx, dy) != (ex, ey) {
            assert_ne!(braille_bit(dx, dy), braille_bit(ex, ey));
        }
    }

    #[kani::proof_for_contract(ramp_index)]
    fn ramp_index_meets_its_contract() {
        let v: f32 = kani::any();
        let len: usize = kani::any();
        kani::assume(len <= 128);
        let _ = ramp_index(v, len);
    }
}
