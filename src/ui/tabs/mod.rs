// SPDX-License-Identifier: GPL-3.0-or-later

//! Visual tab strip geometry and hit-testing.

mod geometry;
mod layout;
mod radius;
mod scale;
mod spec;
#[cfg(test)]
mod tests;
mod visual;

pub use geometry::{TabBarGeometry, TabBarHit, TabSlotGeometry};
pub use layout::layout_tab_bar;
pub use radius::tab_radius;
pub use spec::TabBarLayoutSpec;
pub use visual::{TabVisual, layout_tabs};
