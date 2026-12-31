// SPDX-License-Identifier: GPL-3.0-or-later

//! Canvas allocation and pixel access.

use super::color::Color;

/// Straight-alpha RGBA software canvas used for one full-window chrome overlay.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Canvas {
    pub(super) width: u32,
    pub(super) height: u32,
    pub(super) pixels: Vec<u8>,
}

impl Canvas {
    /// Allocates a transparent canvas.
    #[must_use]
    pub fn new(width: u32, height: u32) -> Self {
        let width = width.max(1);
        let height = height.max(1);
        let len = usize::try_from(width)
            .ok()
            .and_then(|w| {
                usize::try_from(height)
                    .ok()
                    .and_then(|h| w.checked_mul(h))
                    .and_then(|p| p.checked_mul(4))
            })
            .unwrap_or(4);
        Self {
            width,
            height,
            pixels: vec![0; len],
        }
    }

    /// Canvas width in pixels.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// Canvas height in pixels.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// Straight-alpha RGBA8 pixel buffer, row-major.
    #[must_use]
    pub fn rgba(&self) -> &[u8] {
        &self.pixels
    }

    /// Returns the pixel at `(x, y)`.
    #[must_use]
    pub fn pixel(&self, x: u32, y: u32) -> Option<Color> {
        let index = self.index(x as i32, y as i32)?;
        let p = &self.pixels[index..index + 4];
        Some(Color::rgba(p[0], p[1], p[2], p[3]))
    }

    pub(super) fn index(&self, x: i32, y: i32) -> Option<usize> {
        if x < 0 || y < 0 || x as u32 >= self.width || y as u32 >= self.height {
            return None;
        }
        let x = x as usize;
        let y = y as usize;
        Some((y * self.width as usize + x) * 4)
    }
}
