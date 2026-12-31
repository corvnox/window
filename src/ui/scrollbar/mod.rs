// SPDX-License-Identifier: GPL-3.0-or-later

//! Read-only scrollbar geometry and canvas overlay.
//!
//! Geometry adapted from the `lnn882700-code` window contribution.

mod drag;
mod geometry;
mod model;
mod paint;
mod scale;
#[cfg(test)]
mod tests;

pub use model::Scrollbar;
