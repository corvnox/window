// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::{BackgroundMode, TransparencyFallback, WindowConfig};

#[test]
fn window_appearance_rendering_tabs_and_effects_parse() {
    let cfg = WindowConfig::parse(
        r#"
        [ui.window]
        background = "acrylic"
        opacity = 0.65
        blur = true
        transparent_cells = true
        [ui.window.transparency]
        respect_reduced_transparency = false
        fallback = "dim"
        prefer = "mica"
        [ui.rendering]
        prefer_font = true
        box_drawing = false
        block_elements = false
        braille = false
        [ui.tabs]
        enabled = false
        show_new_button = false
        show_close_button = false
        [effects]
        enabled = false
        shaders = ["crt", "glow.v2", "scan-lines_1"]
        shader_dir = "/tmp/shaders"
        allow_user_shaders = false
        animation_step_ms = 16
        "#,
    )
    .expect("valid new options");
    assert_eq!(cfg.ui.window.background, BackgroundMode::Acrylic);
    assert!((cfg.ui.window.opacity - 0.65).abs() < 1.0e-6);
    assert!(cfg.ui.window.blur);
    assert!(cfg.ui.window.transparent_cells);
    assert!(!cfg.ui.window.transparency.respect_reduced_transparency);
    assert_eq!(
        cfg.ui.window.transparency.fallback,
        TransparencyFallback::Dim
    );
    assert_eq!(
        cfg.ui.window.transparency.prefer,
        Some(BackgroundMode::Mica)
    );
    assert!(cfg.ui.rendering.prefer_font);
    assert!(!cfg.ui.rendering.box_drawing);
    assert!(!cfg.ui.rendering.block_elements);
    assert!(!cfg.ui.rendering.braille);
    assert!(!cfg.ui.tabs.enabled);
    assert!(!cfg.ui.tabs.show_new_button);
    assert!(!cfg.ui.tabs.show_close_button);
    assert!(!cfg.effects.enabled);
    assert_eq!(cfg.effects.shaders, ["crt", "glow.v2", "scan-lines_1"]);
    assert_eq!(
        cfg.effects.shader_dir.as_deref(),
        Some(std::path::Path::new("/tmp/shaders"))
    );
    assert!(!cfg.effects.allow_user_shaders);
    assert_eq!(cfg.effects.animation_step_ms, 16);

    let serialized = toml::to_string(&cfg).expect("serialize");
    let roundtrip = WindowConfig::parse(&serialized).expect("roundtrip");
    assert_eq!(roundtrip.ui.window, cfg.ui.window);
    assert_eq!(roundtrip.ui.rendering, cfg.ui.rendering);
    assert_eq!(roundtrip.ui.tabs, cfg.ui.tabs);
    assert_eq!(roundtrip.effects, cfg.effects);

    for mode in BackgroundMode::ALL {
        let text = format!("[ui.window]\nbackground = \"{}\"\n", mode.as_str());
        let parsed = WindowConfig::parse(&text).expect("background mode");
        assert_eq!(parsed.ui.window.background, mode);
    }
    for fallback in TransparencyFallback::ALL {
        let text = format!(
            "[ui.window.transparency]\nfallback = \"{}\"\n",
            fallback.as_str()
        );
        let parsed = WindowConfig::parse(&text).expect("fallback mode");
        assert_eq!(parsed.ui.window.transparency.fallback, fallback);
    }
}
