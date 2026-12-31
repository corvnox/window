// SPDX-License-Identifier: GPL-3.0-or-later

//! Hit-testing geometry for the client-side titlebar strip, driven by skins.

mod buttons;
mod geometry;
mod hit;
#[cfg(test)]
mod tests;

pub use buttons::TitlebarButton;
pub use geometry::TitlebarGeometry;
pub use hit::TitlebarHit;
