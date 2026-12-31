// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::{TitlebarMode, WindowConfig};

#[test]
fn font_use_system_alias_overrides_table() {
    let cfg = WindowConfig::parse("[font]\nuse_system = false\n").expect("font false");
    assert!(!cfg.system_font_enabled());
    let cfg = WindowConfig::parse("use_system_font = false\n[font]\nuse_system = true\n")
        .expect("alias false overrides");
    assert!(!cfg.system_font_enabled());
    let cfg = WindowConfig::parse("use_system_font = true\n[font]\nuse_system = false\n")
        .expect("alias true overrides");
    assert!(cfg.system_font_enabled());

    let mut cfg = WindowConfig::default();
    cfg.set_system_font(false);
    assert!(!cfg.system_font_enabled());
    assert_eq!(cfg.use_system_font, None);
    assert!(!cfg.font.use_system);
    cfg.set_system_font(true);
    assert!(cfg.system_font_enabled());
    assert!(cfg.font.use_system);
}

#[test]
fn font_family_and_path_parse_and_validate() {
    let cfg = WindowConfig::parse(
        "[font]\nfamily = \"JetBrains Mono\"\npath = \"/usr/share/fonts/TTF/DejaVuSansMono.ttf\"\n",
    )
    .expect("valid font selection");
    assert_eq!(cfg.font.family.as_deref(), Some("JetBrains Mono"));
    assert_eq!(
        cfg.font.path.as_deref(),
        Some("/usr/share/fonts/TTF/DejaVuSansMono.ttf")
    );
    let serialized = toml::to_string(&cfg).expect("serialize");
    let roundtrip = WindowConfig::parse(&serialized).expect("roundtrip");
    assert_eq!(roundtrip.font, cfg.font);
    let defaults = WindowConfig::parse("[font]\nfamily = \"\"\n");
    assert!(defaults.is_err());
    let max_family = "f".repeat(128);
    assert!(WindowConfig::parse(&format!("[font]\nfamily = \"{max_family}\"\n")).is_ok());
    let max_path = format!("/{}", "p".repeat(511));
    assert!(WindowConfig::parse(&format!("[font]\npath = \"{max_path}\"\n")).is_ok());
}

#[test]
fn titlebar_modes_and_opacity_parse_and_cycle() {
    for mode in TitlebarMode::ALL {
        let cfg = WindowConfig::parse(&format!("titlebar_mode = \"{mode}\"\n"))
            .unwrap_or_else(|error| panic!("{mode}: {error}"));
        assert_eq!(cfg.titlebar_mode, mode);
        assert_eq!(mode.next().previous(), mode);
        assert!(!mode.as_str().is_empty());
    }
    assert!(TitlebarMode::Custom.is_custom());
    assert!(!TitlebarMode::Hidden.is_custom());
    assert_eq!(TitlebarMode::Native.next(), TitlebarMode::Custom);
    assert_eq!(TitlebarMode::Native.previous(), TitlebarMode::Hidden);

    for opacity in [0.2, 0.5, 1.0] {
        let cfg = WindowConfig::parse(&format!("opacity = {opacity}\n")).expect("opacity");
        assert!((cfg.opacity - opacity).abs() < 1.0e-6);
    }
}
