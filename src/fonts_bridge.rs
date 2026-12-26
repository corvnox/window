// SPDX-License-Identifier: GPL-3.0-or-later

//! Adapter from the system font engine to the renderer glyph contract.

use corvnox_render::{GlyphBitmap, GlyphMetrics, GlyphSource};

/// System monospace font source with engine-derived cell metrics.
pub struct WindowGlyphs {
    engine: fonts::FontEngine,
    metrics: GlyphMetrics,
}

impl WindowGlyphs {
    /// Loads the system monospace font at `px_size` physical pixels.
    ///
    /// Cell geometry comes from the engine's integer font metrics so the
    /// renderer grid matches the rasterized glyphs. Returns `None` when no
    /// usable system font exists; callers then fall back to the configured
    /// fallback cell size and built-in bitmap font.
    #[must_use]
    pub fn system(px_size: f32) -> Option<Self> {
        let engine = fonts::FontEngine::system(px_size).ok()?;
        let metrics = engine.glyph_metrics();
        Some(Self { engine, metrics })
    }

    /// Physical pixel size of one cell derived from the system font.
    #[must_use]
    pub fn cell_metrics(&self) -> (u32, u32) {
        (
            self.metrics.cell_width.max(1),
            self.metrics.cell_height.max(1),
        )
    }

    /// Glyph grid metrics used by the renderer.
    #[must_use]
    pub const fn glyph_metrics(&self) -> GlyphMetrics {
        self.metrics
    }
}

impl GlyphSource for WindowGlyphs {
    fn metrics(&self) -> GlyphMetrics {
        self.metrics
    }

    fn glyph_for(&mut self, cluster: &str) -> Option<GlyphBitmap<'_>> {
        GlyphSource::glyph_for(&mut self.engine, cluster)
    }
}
