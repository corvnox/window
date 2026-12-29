// SPDX-License-Identifier: GPL-3.0-or-later

//! Host keyboard events to terminal input events.

mod actions;
mod keymap;
mod keys;
mod mouse;
mod shortcuts;

pub use actions::Action;
pub use keymap::{map_key_event, modifiers};
pub use keys::{UiKey, overlay_key};
pub(crate) use mouse::vertical_wheel_lines;
pub use mouse::{MouseGrid, map_cursor_moved, map_mouse_input, map_mouse_wheel};
pub use shortcuts::resolve;
