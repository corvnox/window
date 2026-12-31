// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::{CursorShape, CursorStyle, WindowConfig};

#[test]
fn feature_defaults_preserve_current_behavior() {
    let cfg = WindowConfig::default();
    assert!(cfg.blocks.enabled && cfg.blocks.max_blocks == 256);
    assert!(cfg.shell_integration.enabled);
    assert!(cfg.search.default_case_sensitive && cfg.search.max_matches == 2048);
    assert!(cfg.copy_mode.enabled && cfg.copy_mode.page_lines == 10);
    assert!(cfg.links.enabled && cfg.links.require_confirmation);
    assert_eq!(cfg.links.allowed_schemes, ["http", "https", "mailto"]);
    assert!(cfg.notifications.enabled && cfg.notifications.max_items == 64);
    assert!(!cfg.restore.enabled && cfg.restore.max_tabs == 16);
    assert_eq!(cfg.panes.divider_hit_px, 4);
    assert!(cfg.tabs.rename_enabled && cfg.tabs.pin_blocks_close);
    assert!(cfg.profiles.enabled && cfg.profiles.max_profiles == 32);
    assert!(cfg.a11y.enabled && !cfg.a11y.atspi_bridge);
    assert!(!cfg.quake.enabled && cfg.quake.width_percent == 80);
    assert!(!cfg.broadcast.enabled && cfg.broadcast.max_panes == 8);
    assert!(cfg.export.enabled && cfg.export.max_bytes == 262_144);
    assert!(!cfg.ssh_panel.enabled && !cfg.ssh_panel.allow_network);
    assert!(!cfg.plugins.enabled);
    assert!(cfg.shortcuts.enabled && cfg.gallery.enabled);
    assert_eq!(cfg.cursor.shape, CursorShape::Block);
    assert_eq!(cfg.cursor.style, CursorStyle::Compress);
    assert_eq!(cfg.cursor.blink_period_ms, 1000);
    assert!(cfg.cursor.blink);
    assert!(cfg.motion.respect_reduced_motion && !cfg.motion.reduced);
}
