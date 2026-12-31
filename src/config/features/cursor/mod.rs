// SPDX-License-Identifier: GPL-3.0-or-later

//! Cursor shape and blink animation configuration (`[cursor]`).

mod config;
mod shape;
mod style;

pub use config::CursorConfig;
pub use shape::CursorShape;
pub use style::CursorStyle;
