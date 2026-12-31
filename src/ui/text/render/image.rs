// SPDX-License-Identifier: GPL-3.0-or-later

//! Opaque rendered text image.

use corvnox_types::Rgb8;

/// An opaque RGB image produced by [`render_text`] or [`render_text_fit`].
///
/// [`render_text`]: super::render_text
/// [`render_text_fit`]: super::render_text_fit
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UiImage {
    /// Image width in pixels.
    pub width: u32,
    /// Image height in pixels.
    pub height: u32,
    /// Row-major pixels, `width * height` entries.
    pub pixels: Vec<Rgb8>,
}
