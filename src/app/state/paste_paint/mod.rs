// SPDX-License-Identifier: GPL-3.0-or-later

//! Unsafe-paste confirmation modal painting.
//!
//! Draws a compact panel over a dimmed backdrop using the same [`Canvas`] and
//! [`UiFont`] chrome style as the palette and settings modals.

mod overlay;
mod panel;
mod preview;

#[cfg(test)]
mod tests;

pub(crate) use overlay::paint_paste_overlay;
