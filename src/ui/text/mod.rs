// SPDX-License-Identifier: GPL-3.0-or-later

//! Compact 5x7 built-in bitmap font for tab labels and status chrome.

mod glyphs;
mod render;
#[cfg(test)]
mod tests;

pub use render::{UiImage, render_text, render_text_fit, text_height, text_width};
