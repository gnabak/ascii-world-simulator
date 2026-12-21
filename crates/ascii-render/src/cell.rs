//! Character cells and the grid every frontend presents.

use crate::Invariant;
use ascii_contracts::{ensures, requires};

/// 24-bit colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }
}

/// One character cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cell {
    pub ch: char,
    pub fg: Option<Rgb>,
    pub bg: Option<Rgb>,
}

impl Cell {
    pub const BLANK: Cell = Cell { ch: ' ', fg: None, bg: None };

    pub const fn plain(ch: char) -> Self {
        Cell { ch, fg: None, bg: None }
    }
}

/// True for glyphs that occupy exactly one column in any monospace font:
/// printable ASCII, block elements (U+2580..U+259F), box drawing
/// (U+2500..U+257F) and braille patterns (U+2800..U+28FF).
pub fn is_allowed_glyph(ch: char) -> bool {
    matches!(ch as u32, 0x20..=0x7E | 0x2500..=0x257F | 0x2580..=0x259F | 0x2800..=0x28FF)
}

/// A rectangular grid of cells, row-major.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CellGrid {
    cols: usize,
    rows: usize,
    cells: Vec<Cell>,
}

impl Invariant for CellGrid {
    fn invariant(&self) -> bool {
        self.cols > 0
            && self.rows > 0
            && self.cells.len() == self.cols * self.rows
            && self.cells.iter().all(|c| is_allowed_glyph(c.ch))
    }
}

impl CellGrid {
    /// A blank grid.
    #[requires(cols > 0 && rows > 0)]
    #[requires(cols <= 4096 && rows <= 4096)]
    #[ensures(|g: &CellGrid| g.cols() == cols && g.rows() == rows)]
    #[ensures(|g: &CellGrid| g.invariant() && g.cells().iter().all(|c| *c == Cell::BLANK))]
    pub fn new(cols: usize, rows: usize) -> CellGrid {
        CellGrid { cols, rows, cells: vec![Cell::BLANK; cols * rows] }
    }

    pub fn cols(&self) -> usize {
        self.cols
    }

    pub fn rows(&self) -> usize {
        self.rows
    }

    pub fn cells(&self) -> &[Cell] {
        &self.cells
    }

    #[requires(col < self.cols && row < self.rows)]
    pub fn get(&self, col: usize, row: usize) -> Cell {
        self.cells[row * self.cols + col]
    }

    /// Write one cell.
    #[requires(col < self.cols && row < self.rows)]
    #[requires(is_allowed_glyph(cell.ch))]
    #[ensures(|_: &()| self.get(col, row) == cell)]
    pub fn set(&mut self, col: usize, row: usize, cell: Cell) {
        self.cells[row * self.cols + col] = cell;
    }

    /// Write text starting at (col, row), clipped at the right edge. Characters
    /// that are not allowed glyphs are written as `?`. Returns the number of
    /// cells written.
    #[ensures(|n: &usize| *n <= self.cols.saturating_sub(col) && self.invariant())]
    pub fn put_str(&mut self, col: usize, row: usize, text: &str, fg: Option<Rgb>) -> usize {
        if row >= self.rows || col >= self.cols {
            return 0;
        }
        let mut written = 0;
        for (i, ch) in text.chars().enumerate() {
            let c = col + i;
            if c >= self.cols {
                break;
            }
            let ch = if is_allowed_glyph(ch) { ch } else { '?' };
            self.cells[row * self.cols + c] = Cell { ch, fg, bg: None };
            written += 1;
        }
        written
    }

    /// Reset every cell to blank.
    #[ensures(|_: &()| self.cells.iter().all(|c| *c == Cell::BLANK) && self.invariant())]
    pub fn clear(&mut self) {
        self.cells.fill(Cell::BLANK);
    }

    /// The frame as plain text: `rows` lines of exactly `cols` characters,
    /// joined by `\n`, with no escape codes and no trailing newline.
    /// Colours are dropped, so a top half block over a different-coloured
    /// bottom half (both halves lit) is written as a full block.
    #[ensures(|s: &String| s.lines().count() == self.rows)]
    #[ensures(|s: &String| s.lines().all(|l| l.chars().count() == self.cols))]
    #[ensures(|s: &String| !s.contains('\u{1b}'))]
    pub fn to_plain(&self) -> String {
        let mut out = String::with_capacity((self.cols + 1) * self.rows * 3);
        for row in 0..self.rows {
            if row > 0 {
                out.push('\n');
            }
            for col in 0..self.cols {
                let c = self.cells[row * self.cols + col];
                // A top half block over a coloured background is two lit
                // halves in different colours; without colour it is a full block.
                out.push(if c.ch == '▀' && c.bg.is_some() { '█' } else { c.ch });
            }
        }
        out
    }
}
