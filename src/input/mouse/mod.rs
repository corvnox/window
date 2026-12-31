// SPDX-License-Identifier: GPL-3.0-or-later

//! Winit pointer events mapped to terminal mouse events.

mod buttons;
mod grid;
mod wheel;

pub use buttons::{map_cursor_moved, map_mouse_input};
pub use grid::MouseGrid;
pub use wheel::map_mouse_wheel;
pub(crate) use wheel::vertical_wheel_lines;

#[cfg(test)]
mod tests;
