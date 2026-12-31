// SPDX-License-Identifier: GPL-3.0-or-later

//! System UI font state and construction.

use fonts::FontEngine;

use crate::ui::text::text_height;

/// Maximum number of clusters measured or drawn per UI text line.
pub(super) const MAX_UI_CLUSTERS: usize = 256;

/// System proportional UI font with graceful bitmap fallback.
pub struct UiFont {
    pub(super) engine: Option<FontEngine>,
    pub(super) px_size: f32,
    pub(super) fallback_scale: u32,
    pub(super) ascent: u32,
    pub(super) height: u32,
}

impl UiFont {
    /// Loads the best system sans-serif UI font at `px_logical * scale`.
    #[must_use]
    pub fn system(px_logical: f32, scale: f64) -> Self {
        let scale_ok = if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        };
        let px = (f64::from(px_logical) * scale_ok).clamp(7.0, 72.0) as f32;
        let engine = FontEngine::system_ui(px).ok();
        let (ascent, height) = match &engine {
            Some(font) => {
                let metrics = font.metrics();
                (
                    metrics.ascent,
                    metrics.ascent + metrics.descent + metrics.line_gap,
                )
            }
            None => {
                let fallback = (px / 8.0).round().clamp(1.0, 3.0) as u32;
                (text_height(fallback), text_height(fallback))
            }
        };
        Self {
            engine,
            px_size: px,
            fallback_scale: (px / 8.0).round().clamp(1.0, 3.0) as u32,
            ascent,
            height: height.max(1),
        }
    }

    /// Line height in pixels.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// Baseline offset from the top of a line.
    #[must_use]
    pub const fn ascent(&self) -> u32 {
        self.ascent
    }

    /// Returns the loaded pixel size.
    #[must_use]
    pub const fn px_size(&self) -> f32 {
        self.px_size
    }

    /// Returns the primary font path when a system font is loaded.
    #[must_use]
    pub fn primary_path(&self) -> Option<&std::path::Path> {
        self.engine.as_ref().map(|font| font.primary_path())
    }
}
