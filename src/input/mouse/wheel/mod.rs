// SPDX-License-Identifier: GPL-3.0-or-later

//! Scroll wheel delta quantization and event emission.

mod events;
mod steps;

pub use events::map_mouse_wheel;
pub(crate) use events::vertical_wheel_lines;

#[cfg(test)]
mod tests;
