// SPDX-License-Identifier: GPL-3.0-or-later

//! Inputs for one offscreen scene composition pass.

use corvnox_types::Rgb8;

/// Inputs for one offscreen scene composition pass.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SceneParams {
    /// Offscreen target width in pixels.
    pub width: u32,
    /// Offscreen target height in pixels.
    pub height: u32,
    /// Theme background color in sRGB.
    pub background: Rgb8,
    /// Background layer opacity (`ui.window.opacity` after fallbacks).
    pub background_alpha: f32,
    /// Whether internal glass blur runs under translucent chrome.
    pub glass: bool,
}
