// SPDX-License-Identifier: GPL-3.0-or-later

//! Font discovery and selection precedence for system glyphs.

use std::path::Path;

use crate::config::FontConfig;
use crate::fonts_bridge::WindowGlyphs;

/// Resolves explicit path, then family preference, then system discovery.
pub(super) fn load_glyphs(font: &FontConfig, px_size: f32) -> Option<WindowGlyphs> {
    let from_path = font
        .path
        .as_deref()
        .map(str::trim)
        .filter(|path| !path.is_empty())
        .and_then(|path| WindowGlyphs::from_path(Path::new(path), px_size));
    if from_path.is_some() {
        return from_path;
    }
    let from_family = font
        .family
        .as_deref()
        .map(str::trim)
        .filter(|family| !family.is_empty())
        .and_then(|family| WindowGlyphs::from_family(family, px_size));
    from_family.or_else(|| WindowGlyphs::system(px_size))
}
