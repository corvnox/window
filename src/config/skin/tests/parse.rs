// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_skins::{AccentPosition, ControlSide, ControlStyle, SkinDefinition, SkinId, TabStyle};

use crate::config::skin::parse_skin;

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
