// SPDX-License-Identifier: GPL-3.0-or-later

//! DPI-scaled chrome geometry for titlebar, menu bar, tab strip, status bar,
//! sidebar, pane borders and gaps.
//!
//! [`ChromeGeometry`] holds the resolved built-in or custom skin definition.

mod geometry;

#[cfg(test)]
mod tests;

pub use geometry::{ChromeGeometry, TITLEBAR_HEIGHT};
