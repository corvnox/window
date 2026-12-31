// SPDX-License-Identifier: GPL-3.0-or-later

//! View identifiers and frame views submitted to the GPU compositor.

use corvnox_types::Rgb8;

/// Stable identifier for a cached presentation view.
///
/// Callers reuse the same id for the same logical element (tab strip, pane,
/// label, chrome canvas) across frames so its texture and bind group stay in
/// the GPU cache; changing the id allocates a new cache entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ViewId(u64);

impl ViewId {
    /// Creates a view id from its raw value.
    #[must_use]
    pub const fn new(raw: u64) -> Self {
        Self(raw)
    }

    /// Returns the raw id value.
    #[must_use]
    pub const fn get(self) -> u64 {
        self.0
    }
}

/// Layer ordering for a frame view inside the offscreen scene.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum FrameLayer {
    /// Terminal content (panes) composited over the cleared background.
    Content,
    /// Window chrome (tabs, borders, menus, overlays) composited above content.
    Chrome,
}

/// Format used for uploaded view textures and offscreen scene targets.
pub const TEXTURE_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8UnormSrgb;

/// One pane or chrome frame positioned in window pixels.
#[derive(Clone, Copy, Debug)]
pub struct FrameView<'a> {
    /// Stable id selecting this view's cached GPU resources.
    pub id: ViewId,
    /// RGB pixels for the surface (used unless `rgba` is `Some`).
    pub pixels: &'a [Rgb8],
    /// Optional straight-alpha RGBA8 pixels (`width * height * 4` bytes). When
    /// present the view is composited over earlier views with source-over
    /// alpha blending.
    pub rgba: Option<&'a [u8]>,
    /// Layer that decides whether the view is terminal content or chrome.
    pub layer: FrameLayer,
    /// Source width in pixels.
    pub width: u32,
    /// Source height in pixels.
    pub height: u32,
    /// Destination x in window pixels.
    pub x: u32,
    /// Destination y in window pixels.
    pub y: u32,
    /// Destination width in window pixels.
    pub w: u32,
    /// Destination height in window pixels.
    pub h: u32,
    /// Whether the pixels changed since the previous frame. Clean views with a
    /// matching cached texture skip the RGBA conversion and GPU upload.
    pub dirty: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_id_roundtrips_and_hashes_by_value() {
        let id = ViewId::new(42);
        assert_eq!(id.get(), 42);
        assert_eq!(id, ViewId::new(42));
        assert_ne!(id, ViewId::new(43));
    }
}
