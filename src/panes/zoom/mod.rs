// SPDX-License-Identifier: GPL-3.0-or-later

//! Zoom state and pane rectangle geometry.

mod geometry;
mod rect;
mod state;

pub use rect::{MIN_PANE_HEIGHT, MIN_PANE_WIDTH, Rect};

#[cfg(test)]
mod tests;
