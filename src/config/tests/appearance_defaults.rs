// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::{BackgroundMode, TransparencyFallback, WindowConfig};

#[test]
fn window_appearance_rendering_tabs_and_effects_defaults() {
    let cfg = WindowConfig::default();
    assert_eq!(cfg.ui.window.background, BackgroundMode::Solid);
    assert!((cfg.ui.window.opacity - 1.0).abs() < f32::EPSILON);
    assert!(!cfg.ui.window.blur);
    assert!(!cfg.ui.window.transparent_cells);
    assert!(cfg.ui.window.transparency.respect_reduced_transparency);
    assert_eq!(
        cfg.ui.window.transparency.fallback,
        TransparencyFallback::Solid
    );
    assert_eq!(cfg.ui.window.transparency.prefer, None);
    assert!(!cfg.ui.rendering.prefer_font);
    assert!(cfg.ui.rendering.box_drawing);
    assert!(cfg.ui.rendering.block_elements);
    assert!(cfg.ui.rendering.braille);
    assert!(cfg.ui.tabs.enabled);
    assert!(cfg.ui.tabs.show_new_button);
    assert!(cfg.ui.tabs.show_close_button);
    assert!(cfg.effects.enabled);
    assert!(cfg.effects.shaders.is_empty());
    assert!(cfg.effects.shader_dir.is_none());
    assert!(cfg.effects.allow_user_shaders);
    assert_eq!(cfg.effects.animation_step_ms, 8);

    let parsed = WindowConfig::parse("").expect("empty TOML defaults");
    assert_eq!(parsed.ui.window, cfg.ui.window);
    assert_eq!(parsed.ui.rendering, cfg.ui.rendering);
    assert!(parsed.ui.tabs.enabled);
    assert!(parsed.ui.tabs.show_new_button);
    assert!(parsed.ui.tabs.show_close_button);
    assert_eq!(parsed.effects, cfg.effects);
}
