// SPDX-License-Identifier: GPL-3.0-or-later

//! Adapter from the system font engine to the renderer glyph contract.

use std::path::Path;

use corvnox_render::{GlyphBitmap, GlyphMetrics, GlyphSource};

/// System font source with engine-derived cell metrics.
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
        Self::from_engine(fonts::FontEngine::system(px_size).ok()?)
    }

    /// Loads an explicit font file path at `px_size` physical pixels.
    ///
    /// Returns `None` when the path cannot be read or is not a usable font so
    /// callers can fall back to family/system discovery or bitmap metrics.
    #[must_use]
    pub fn from_path(path: &Path, px_size: f32) -> Option<Self> {
        Self::from_engine(fonts::FontEngine::from_file(path, px_size).ok()?)
    }

    /// Loads the first system font matching `family` at `px_size`.
    ///
    /// Family matching is case-insensitive over filenames and embedded family
    /// names; returns `None` when nothing matches or loads.
    #[must_use]
    pub fn from_family(family: &str, px_size: f32) -> Option<Self> {
        Self::from_engine(fonts::FontEngine::from_family(family, px_size).ok()?)
    }

    fn from_engine(engine: fonts::FontEngine) -> Option<Self> {
        let metrics = engine.glyph_metrics();
        Some(Self { engine, metrics })
    }

    /// Physical pixel size of one cell derived from the font.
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

    /// Returns the primary font file path backing this glyph source.
    #[must_use]
    pub fn primary_path(&self) -> &Path {
        self.engine.primary_path()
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
