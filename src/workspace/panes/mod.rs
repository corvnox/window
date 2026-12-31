// SPDX-License-Identifier: GPL-3.0-or-later

//! Pane divider hit geometry, keyboard resize wiring models and saved layouts.

mod divider;
mod menu;
mod resize_actions;

#[cfg(test)]
mod tests;

pub use divider::{DividerDrag, DividerHandle, divider_handles, drag_ratio, hit_divider};
pub use menu::{PaneMenuAction, pane_menu_items};
pub use resize_actions::{Direction, resize_target};
