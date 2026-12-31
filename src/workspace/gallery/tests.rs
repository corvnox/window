// SPDX-License-Identifier: GPL-3.0-or-later

use super::*;
use crate::config::{GalleryConfig, ThemePreset, WindowConfig};

#[test]
fn gallery_bounds_preview_and_apply() {
    let config = GalleryConfig {
        enabled: true,
        live_preview: true,
        max_skins: 4,
    };
    let mut gallery = Gallery::build(&config, &["kitty".into(), "iterm2".into()]);
    assert_eq!(gallery.len(), 4);
    assert_eq!(gallery.current().unwrap().preset, ThemePreset::Berlin);
    assert_eq!(gallery.next_entry().unwrap().skin, "iterm2");
    let base = WindowConfig::default();
    let preview = gallery.preview_config(&base).unwrap();
    assert_eq!(preview.theme.preset, ThemePreset::Berlin);
    assert_eq!(preview.ui.skin, "iterm2");
    for _ in 0..2 {
        gallery.next_entry();
    }
    assert_eq!(gallery.current().unwrap().skin, "iterm2");
    assert_eq!(gallery.current().unwrap().preset, ThemePreset::London);
    let disabled = GalleryConfig {
        enabled: false,
        max_skins: 0,
        ..config
    };
    let empty = Gallery::build(&disabled, &[]);
    assert!(!empty.enabled());
    assert!(!empty.is_empty());
}
