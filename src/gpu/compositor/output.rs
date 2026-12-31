// SPDX-License-Identifier: GPL-3.0-or-later

//! Final scene/chrome texture view returned to effect chains.

/// Final scene/chrome texture view, the insertion point for effects chains.
#[derive(Clone, Copy)]
pub struct SceneOutput<'a> {
    /// Premultiplied RGBA scene texture view (`Rgba8UnormSrgb`).
    pub view: &'a wgpu::TextureView,
    /// Backing texture of `view` (useful for copies/screenshots).
    pub texture: &'a wgpu::Texture,
    /// Monotonic generation of the backing target; changes on resize.
    pub generation: u64,
    /// Texture width in pixels.
    pub width: u32,
    /// Texture height in pixels.
    pub height: u32,
    /// Texture format (`Rgba8UnormSrgb`).
    pub format: wgpu::TextureFormat,
    /// Whether the glass blur composition ran this frame.
    pub glass_applied: bool,
    /// Whether any chrome layer was present this frame.
    pub chrome_present: bool,
}
