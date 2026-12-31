// SPDX-License-Identifier: GPL-3.0-or-later

//! Theme/skin gallery preview and apply model.

use crate::config::{GalleryConfig, ThemePreset};

/// One gallery entry combining theme preset and optional skin id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GalleryEntry {
    /// Theme preset token.
    pub preset: ThemePreset,
    /// Skin name.
    pub skin: String,
}

/// Bounded gallery state with live preview index.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Gallery {
    pub(super) entries: Vec<GalleryEntry>,
    pub(super) index: usize,
    live_preview: bool,
    enabled: bool,
}

impl Gallery {
    /// Builds a bounded gallery from built-in presets and registered skins.
    #[must_use]
    pub fn build(config: &GalleryConfig, skins: &[String]) -> Self {
        let mut entries = Vec::new();
        let presets = ThemePreset::ALL;
        let skins_nonempty: Vec<String> = if skins.is_empty() {
            vec!["kitty".to_owned()]
        } else {
            skins
                .iter()
                .take(config.max_skins.max(1))
                .cloned()
                .collect()
        };
        for preset in presets {
            for skin in &skins_nonempty {
                if entries.len() >= config.max_skins.max(1) {
                    break;
                }
                entries.push(GalleryEntry {
                    preset,
                    skin: skin.clone(),
                });
            }
        }
        Self {
            entries,
            index: 0,
            live_preview: config.live_preview,
            enabled: config.enabled,
        }
    }

    /// Whether gallery actions are enabled.
    #[must_use]
    pub const fn enabled(&self) -> bool {
        self.enabled
    }

    /// Whether preview applies immediately through the config registry.
    #[must_use]
    pub const fn live_preview(&self) -> bool {
        self.live_preview
    }

    /// Number of gallery entries.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Whether gallery has no entries.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Current preview entry.
    #[must_use]
    pub fn current(&self) -> Option<&GalleryEntry> {
        self.entries.get(self.index)
    }
}
