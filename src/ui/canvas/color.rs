// SPDX-License-Identifier: GPL-3.0-or-later

//! Straight-alpha RGBA color.

use corvnox_types::Rgb8;

/// Straight-alpha RGBA color.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Color {
    /// Red channel.
    pub r: u8,
    /// Green channel.
    pub g: u8,
    /// Blue channel.
    pub b: u8,
    /// Alpha channel (`0` transparent, `255` opaque).
    pub a: u8,
}

impl Color {
    /// Opaque RGB color.
    #[must_use]
    pub const fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// Straight RGBA color.
    #[must_use]
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    /// Converts an opaque [`Rgb8`].
    #[must_use]
    pub const fn from_rgb(color: Rgb8) -> Self {
        Self {
            r: color.r,
            g: color.g,
            b: color.b,
            a: 255,
        }
    }

    /// Returns this color with a new alpha.
    #[must_use]
    pub const fn with_alpha(self, a: u8) -> Self {
        Self { a, ..self }
    }

    /// Linear blend toward `other` by `percent` (`0..=100` share of `other`).
    #[must_use]
    pub fn mix(self, other: Self, percent: u8) -> Self {
        let p = u16::from(percent.min(100));
        let mix = |a: u8, b: u8| -> u8 {
            let a = u16::from(a);
            let b = u16::from(b);
            u8::try_from((a * (100 - p) + b * p) / 100).unwrap_or(a as u8)
        };
        Self {
            r: mix(self.r, other.r),
            g: mix(self.g, other.g),
            b: mix(self.b, other.b),
            a: mix(self.a, other.a),
        }
    }

    /// Perceived luminance (`0..=255`).
    #[must_use]
    pub const fn luminance(self) -> u16 {
        ((self.r as u32 * 299 + self.g as u32 * 587 + self.b as u32 * 114) / 1000) as u16
    }

    /// Whether this color is perceptually light.
    #[must_use]
    pub const fn is_light(self) -> bool {
        self.luminance() > 140
    }

    /// Black color.
    pub const BLACK: Self = Self::rgb(0, 0, 0);
    /// White color.
    pub const WHITE: Self = Self::rgb(255, 255, 255);
    /// Transparent color.
    pub const TRANSPARENT: Self = Self::rgba(0, 0, 0, 0);
}
