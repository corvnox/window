// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::{ThemePreset, TitlebarMode, WindowConfig};

#[test]
fn defaults_and_samples_parse() {
    let cfg = WindowConfig::parse("").expect("empty TOML is defaults");
    assert_eq!(cfg.cell_width, 8);
    assert_eq!(cfg.padding, 10);
    assert!(!cfg.ui.focus_ring);
    assert_eq!(cfg.ui.tab_bar_height, 36);
    assert_eq!(cfg.theme.preset, ThemePreset::Berlin);
    assert_eq!(cfg.theme.background, "#000000");
    assert_eq!(cfg.theme.foreground, "#cccccc");
    assert_eq!(cfg.theme.focus, "#ffffff");
    assert_eq!(cfg.theme.selection_bg, "#333333");
    assert_eq!(cfg.theme.selection_fg, "#ffffff");
    assert_eq!(cfg.font.size, 12);
    assert_eq!(cfg.font.family, None);
    assert_eq!(cfg.font.path, None);
    assert!(cfg.system_font_enabled());
    assert_eq!(cfg.titlebar_mode, TitlebarMode::Native);
    assert!((cfg.opacity - 1.0).abs() < f32::EPSILON);
    let cfg = WindowConfig::parse(
        r##"
        cell_width = 10
        title = "Mi terminal"
        titlebar_mode = "custom"
        opacity = 0.75
        [font]
        size = 18
        use_system = false
        [ui]
        tab_bar_height = 32
        pane_gap = 4
        tab_width = 220
        [theme]
        background = "#101010"
        focus = "#ff8800"
        selection_bg = "#112233"
        selection_fg = "#ddeeff"
        "##,
    )
    .expect("valid TOML");
    assert_eq!(cfg.cell_width, 10);
    assert_eq!(cfg.title, "Mi terminal");
    assert_eq!(cfg.titlebar_mode, TitlebarMode::Custom);
    assert!((cfg.opacity - 0.75).abs() < f32::EPSILON);
    assert_eq!(cfg.font.size, 18);
    assert!(!cfg.system_font_enabled());
    assert_eq!(cfg.ui.tab_bar_height, 32);
    assert_eq!(cfg.ui.pane_gap, 4);
    assert_eq!(cfg.ui.tab_width, 220);
    assert_eq!(cfg.theme.background, "#101010");
    assert_eq!(cfg.theme.focus, "#ff8800");
    assert_eq!(cfg.theme.selection_bg, "#112233");
    assert_eq!(cfg.theme.selection_fg, "#ddeeff");
}
