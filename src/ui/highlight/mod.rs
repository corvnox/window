// SPDX-License-Identifier: GPL-3.0-or-later

//! Software selection highlight painted over a rendered terminal surface.
//!
//! The renderer crate is read-only from this host's perspective, so selection
//! is applied afterwards through [`Surface::pixel`] and [`Surface::set_pixel`].
//! Each selected cell is classified by its most frequent pixel color: pixels
//! matching that color (the cell background) become the selection background,
//! while other pixels (glyphs, cursors and decorations) become the selection
//! foreground. This keeps selected text visible and works for ANSI-colored
//! cell backgrounds too.

mod cell;
mod colors;
mod paint;
#[cfg(test)]
mod tests;

pub use colors::SelectionColors;
pub use paint::paint_selection;
