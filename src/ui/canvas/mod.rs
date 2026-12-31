// SPDX-License-Identifier: GPL-3.0-or-later

//! Anti-aliased RGBA software canvas for modern chrome.

mod blend;
mod circle;
mod color;
mod line;
mod mask;
mod round_box;
mod rounded;
mod shadow;
mod stroke;
mod surface;
#[cfg(test)]
mod tests;
mod text;

pub use color::Color;
pub use surface::Canvas;
