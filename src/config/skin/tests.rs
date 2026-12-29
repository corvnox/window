// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_skins::{
    AccentPosition, ControlSide, ControlStyle, SkinDefinition, SkinId, SkinRegistry, TabStyle,
};

use super::{
    DEFAULT_SKIN_NAME, build_registry, cycle_skin_name, is_valid_skin_name, parse_skin,
    resolve_skin,
};

fn names(registry: &SkinRegistry) -> Vec<String> {
    registry
        .list()
        .iter()
        .map(|definition| definition.name.clone())
        .collect()
}

#[test]
fn minimal_file_inherits_kitty_defaults() {
    let definition = parse_skin("name = \"aurora\"\n").expect("minimal skin");
    let mut expected = SkinDefinition::from(SkinId::Kitty);
    expected.name = String::from("aurora");
    assert_eq!(definition, expected);
}

#[test]
fn overrides_and_style_aliases_parse() {
    let definition = parse_skin(
        r#"
        name = "aurora-2"
        label = "Aurora"
        menu_enabled = true
        status_enabled = true
        sidebar_enabled = true
        menu_labels = ["File", "Edit", "Help"]
        [titlebar]
        height = 36
        background_mix = 220
        title_scale = 2
        show_title = false
        [titlebar.controls]
        side = "left"
        style = "Traffic_Lights"
        size = 16
        spacing = 4
        margin = 12
        show_title = false
        title_centered = true
        [tabs]
        style = "mac_rounded"
        height = 24
        max_width = 200
        min_width = 100
        show_close = false
        accent = "bottom"
        separator = true
        active_mix = 200
        inactive_mix = 100
        active_accent_mix = 150
        tab_gap = 3
        [spacing]
        padding = 9
        pane_gap = 5
        pane_border = 2
        focus_border = 3
        corner_radius = 8
        "#,
    )
    .expect("overridden skin");
    assert_eq!(definition.name, "aurora-2");
    assert_eq!(definition.label, "Aurora");
    assert_eq!(definition.titlebar.height, 36);
    assert_eq!(definition.titlebar.controls.side, ControlSide::Left);
    assert_eq!(
        definition.titlebar.controls.style,
        ControlStyle::TrafficLights
    );
    assert_eq!(definition.tabs.style, TabStyle::MacRounded);
    assert_eq!(definition.tabs.accent, AccentPosition::Bottom);
    assert_eq!(definition.spacing.corner_radius, 8);
    assert!(definition.menu_enabled && definition.status_enabled && definition.sidebar_enabled);
    assert_eq!(definition.menu_labels, ["File", "Edit", "Help"]);
}

#[test]
fn rejects_unknown_keys_bad_styles_and_invalid_definitions() {
    assert!(parse_skin("name = \"x\"\nnope = 1\n").is_err());
    assert!(parse_skin("name = \"x\"\n[titlebar]\nnope = 1\n").is_err());
    assert!(parse_skin("name = \"x\"\n[tabs]\nstyle = \"neon\"\n").is_err());
    assert!(parse_skin("name = \"x\"\n[titlebar.controls]\nside = \"middle\"\n").is_err());
    assert!(parse_skin("name = \"x\"\n[tabs]\naccent = \"left\"\n").is_err());
    assert!(parse_skin("name = \"Bad Name\"\n").is_err());
    assert!(parse_skin("label = \"No name\"\n").is_err());
    assert!(parse_skin("name = \"x\"\nlabel = \"bad\\u0007label\"\n").is_err());
    assert!(parse_skin("name = \"x\"\nmenu_labels = [\"bad\\u0007\"]\n").is_err());
    assert!(parse_skin("name = \"x\"\nmenu_labels = []\n").is_err());
    assert!(parse_skin("name = \"x\"\n[titlebar]\nheight = 0\n").is_err());
    assert!(parse_skin("name = \"x\"\n[tabs]\nmin_width = 200\nmax_width = 100\n").is_err());
    assert!(parse_skin("name = \"x\"\n[spacing]\npane_border = 3\nfocus_border = 2\n").is_err());
    assert!(parse_skin("name = \"x\"\n[titlebar]\nheight = 5000\n").is_err());
}

#[test]
fn build_registry_keeps_builtins_first_and_rejects_duplicates() {
    let mut first = SkinDefinition::from(SkinId::Kitty);
    first.name = String::from("aurora");
    let mut duplicate = SkinDefinition::from(SkinId::Kitty);
    duplicate.name = String::from("aurora");
    let mut builtin_name = SkinDefinition::from(SkinId::Kitty);
    builtin_name.name = String::from("kitty");
    let (registry, warnings) = build_registry([first, duplicate, builtin_name]);
    assert_eq!(
        names(&registry),
        ["macos-terminal", "iterm2", "kitty", "powershell", "aurora"]
    );
    assert_eq!(warnings.len(), 2);
    assert!(warnings.iter().any(|line| line.contains("aurora")));
    assert!(warnings.iter().any(|line| line.contains("kitty")));
}

#[test]
fn resolve_skin_falls_back_to_kitty_with_warning() {
    let mut custom = SkinDefinition::from(SkinId::Kitty);
    custom.name = String::from("aurora");
    let (registry, warnings) = build_registry([custom]);
    assert!(warnings.is_empty());

    let (definition, warning) = resolve_skin(&registry, "aurora");
    assert_eq!(definition.name, "aurora");
    assert!(warning.is_none());

    let (alias, warning) = resolve_skin(&registry, "mac");
    assert_eq!(alias.name, "macos-terminal");
    assert!(warning.is_none());

    let (fallback, warning) = resolve_skin(&registry, "ghost");
    assert_eq!(fallback.name, DEFAULT_SKIN_NAME);
    assert!(
        warning
            .as_deref()
            .is_some_and(|text| text.contains("ghost"))
    );
}

#[test]
fn cycle_skin_name_wraps_and_handles_unknown_and_aliases() {
    let names: Vec<String> = ["macos-terminal", "iterm2", "kitty", "powershell", "aurora"]
        .into_iter()
        .map(String::from)
        .collect();
    assert_eq!(
        cycle_skin_name("kitty", &names, true).as_deref(),
        Some("powershell")
    );
    assert_eq!(
        cycle_skin_name("powershell", &names, true).as_deref(),
        Some("aurora")
    );
    assert_eq!(
        cycle_skin_name("aurora", &names, true).as_deref(),
        Some("macos-terminal")
    );
    assert_eq!(
        cycle_skin_name("macos-terminal", &names, false).as_deref(),
        Some("aurora")
    );
    assert_eq!(
        cycle_skin_name("mac", &names, true).as_deref(),
        Some("iterm2")
    );
    assert_eq!(
        cycle_skin_name("ghost", &names, true).as_deref(),
        Some("powershell")
    );
    assert_eq!(cycle_skin_name("kitty", &[], true), None);
}

#[test]
fn skin_name_syntax_matches_lowercase_bounded_id() {
    for valid in ["kitty", "a", "my-skin_2", "0", "a-b"] {
        assert!(is_valid_skin_name(valid), "{valid}");
    }
    for invalid in [
        "", "Kitty", "-kitty", "kitty-", "_kitty", "kitty_", "bad name", "bad/name", "kitty!", "é",
    ] {
        assert!(!is_valid_skin_name(invalid), "{invalid:?}");
    }
    assert!(is_valid_skin_name(&"a".repeat(64)));
    assert!(!is_valid_skin_name(&"a".repeat(65)));
}
