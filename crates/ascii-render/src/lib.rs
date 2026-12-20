//! Rendering for ascii-world-simulator.
//!
//! Pipeline: an experiment draws into a [`Raster`] through a [`View`]; an
//! encoder turns the raster into a [`CellGrid`]; a frontend presents the grid.
//! Nothing in this crate knows about physics, terminals or browsers.
//!
//! Every public function that can be misused carries `#[requires]` /
//! `#[ensures]` contracts. They are recorded in `contracts.lock`; see
//! `AGENTS.md` before changing one.

pub mod cell;
pub mod encode;
pub mod raster;
pub mod view;

pub use cell::{Cell, CellGrid, Rgb, is_allowed_glyph};
pub use encode::{
    CELL_ASPECT_MAX, CELL_ASPECT_MIN, DEFAULT_RAMP, Mode, braille_bit, braille_char, encode, glyph_belongs_to,
    pixel_aspect, pixels_per_cell, ramp_index,
};
pub use raster::Raster;
pub use view::{MAX_COORD, MAX_EXTENT, MIN_EXTENT, PIXEL_ASPECT_MAX, PIXEL_ASPECT_MIN, View};

/// Implemented by types with a structural invariant. Contracts call
/// `invariant()` in their postconditions; tests call it after every operation.
pub trait Invariant {
    fn invariant(&self) -> bool;
}
