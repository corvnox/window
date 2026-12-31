// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::{ModuleId, SkinId, WindowConfig};

#[test]
fn skin_and_module_overrides_parse_and_resolve() {
    let cfg = WindowConfig::parse(
        "[ui]\nskin = \"iterm2\"\n[ui.modules]\nmenu_bar = false\nsidebar = true\n",
    )
    .expect("skin config");
    assert_eq!(cfg.ui.skin, "iterm2");
    let modules = cfg.ui.resolved_modules();
    assert!(!modules.contains(ModuleId::MenuBar));
    assert!(modules.contains(ModuleId::StatusBar));
    assert!(modules.contains(ModuleId::Sidebar));
    assert!(modules.contains(ModuleId::TabBar));

    let default_iterm =
        WindowConfig::parse("[ui]\nskin = \"iterm2\"\n").expect("default skin config");
    assert!(default_iterm.ui.module_enabled(ModuleId::MenuBar));
    assert!(default_iterm.ui.module_enabled(ModuleId::StatusBar));
    assert!(!default_iterm.ui.module_enabled(ModuleId::Sidebar));

    let kitty = WindowConfig::default();
    assert_eq!(kitty.ui.skin, "kitty");
    assert!(kitty.ui.module_enabled(ModuleId::TabBar));
    assert!(!kitty.ui.module_enabled(ModuleId::MenuBar));

    // Custom names are syntactically accepted in config; unknown names
    // resolve to kitty at runtime, so resolved_modules keeps kitty defaults.
    let custom = WindowConfig::parse("[ui]\nskin = \"neon\"\n").expect("custom name accepted");
    assert_eq!(custom.ui.skin, "neon");
    assert!(custom.ui.module_enabled(ModuleId::TabBar));
    assert!(!custom.ui.module_enabled(ModuleId::MenuBar));
    assert!(WindowConfig::parse("[ui.modules]\nnope = true\n").is_err());
    for invalid in ["", "Kitty", "bad name", "-bad", "bad-", "bad/name", "bad!"] {
        let text = format!("[ui]\nskin = \"{invalid}\"\n");
        assert!(WindowConfig::parse(&text).is_err(), "{invalid:?}");
    }
    let too_long = "x".repeat(65);
    assert!(WindowConfig::parse(&format!("[ui]\nskin = \"{too_long}\"\n")).is_err());
    for skin in SkinId::ALL {
        let text = format!("[ui]\nskin = \"{}\"\n", skin.as_str());
        let parsed = WindowConfig::parse(&text).expect("all skins parse");
        assert_eq!(parsed.ui.skin, skin.as_str());
    }
    let serialized = toml::to_string(&kitty).expect("serialize");
    let roundtrip = WindowConfig::parse(&serialized).expect("roundtrip");
    assert_eq!(roundtrip.ui.skin, "kitty");
}
