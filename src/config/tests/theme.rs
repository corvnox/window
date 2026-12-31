// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::{ThemeConfig, ThemePreset, WindowConfig, parse_hex_color};

#[test]
fn theme_presets_resolve_and_overrides_take_precedence() {
    let cfg = WindowConfig::parse("[theme]\npreset = \"dracula\"\n").expect("dracula");
    assert_eq!(cfg.theme.preset, ThemePreset::Dracula);
    assert_eq!(cfg.theme, ThemePreset::Dracula.theme());
    assert_eq!(cfg.theme.background, "#282a36");
    assert_eq!(cfg.theme.focus, "#bd93f9");

    let cfg = WindowConfig::parse(
        "[theme]\npreset = \"solarized-dark\"\nbackground = \"#010203\"\nfocus = \"#abcdef\"\n",
    )
    .expect("solarized with overrides");
    assert_eq!(cfg.theme.preset, ThemePreset::SolarizedDark);
    assert_eq!(cfg.theme.background, "#010203");
    assert_eq!(cfg.theme.focus, "#abcdef");
    assert_eq!(cfg.theme.foreground, "#839496");
    assert_eq!(cfg.theme.ui_background, "#073642");

    let cfg = WindowConfig::parse("[theme]\npreset = \"london\"\n").expect("london");
    assert_eq!(cfg.theme.preset, ThemePreset::London);
    assert_eq!(cfg.theme.background, "#ffffff");
    assert_eq!(cfg.theme.foreground, "#333333");

    let cfg = WindowConfig::parse("[theme]\npreset = \"berlin\"\n").expect("berlin");
    assert_eq!(cfg.theme.preset, ThemePreset::Berlin);
    assert_eq!(cfg.theme.background, "#000000");
    let cfg = WindowConfig::parse("[theme]\npreset = \"light\"\n").expect("light alias");
    assert_eq!(cfg.theme.preset, ThemePreset::London);
    let cfg = WindowConfig::parse("[theme]\npreset = \"default\"\n").expect("default alias");
    assert_eq!(cfg.theme.preset, ThemePreset::Berlin);

    assert!(WindowConfig::parse("[theme]\npreset = \"neon\"").is_err());
    assert!(WindowConfig::parse("[theme]\npreset = \"light\"\nbackground = \"nope\"").is_err());
    assert!(WindowConfig::parse("[theme]\npreset = \"darcula\"\n").is_ok());
}

#[test]
fn every_preset_token_is_valid_and_cycling_wraps() {
    for preset in ThemePreset::ALL {
        let theme = preset.theme();
        assert_eq!(theme.preset, preset);
        for color in [
            &theme.background,
            &theme.foreground,
            &theme.cursor,
            &theme.ui_background,
            &theme.ui_foreground,
            &theme.border,
            &theme.focus,
            &theme.selection_bg,
            &theme.selection_fg,
        ] {
            assert!(parse_hex_color(color).is_some(), "{preset:?}: {color}");
        }
        assert_eq!(preset.next().previous(), preset);
        assert_eq!(preset.as_str().parse::<ThemePreset>(), Ok(preset));
    }
    assert_eq!(ThemePreset::SolarizedDark.next(), ThemePreset::Berlin);
    assert_eq!(ThemePreset::Berlin.previous(), ThemePreset::SolarizedDark);
    assert_eq!(ThemePreset::Berlin.next(), ThemePreset::London);
    assert_eq!(ThemePreset::London.next(), ThemePreset::Dracula);
    assert_eq!("default".parse::<ThemePreset>(), Ok(ThemePreset::Berlin));
    assert_eq!("light".parse::<ThemePreset>(), Ok(ThemePreset::London));
    assert_eq!("dracula".parse::<ThemePreset>(), Ok(ThemePreset::Dracula));
    assert_eq!(
        "Solarized_Dark".parse::<ThemePreset>(),
        Ok(ThemePreset::SolarizedDark)
    );
    assert!("neon".parse::<ThemePreset>().is_err());
    let mut theme = ThemeConfig::default();
    assert_eq!(theme, ThemePreset::Berlin.theme());
    theme.apply_preset(ThemePreset::London);
    assert_eq!(theme, ThemePreset::London.theme());
}
