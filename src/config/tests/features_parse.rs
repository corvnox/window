// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::{CursorShape, WindowConfig};

#[test]
fn feature_tables_parse_and_roundtrip() {
    let cfg = WindowConfig::parse(
        r#"
        [blocks]
        max_blocks = 32
        [search]
        default_whole_word = true
        max_matches = 128
        [copy_mode]
        page_lines = 4
        [links]
        allowed_schemes = ["irc"]
        require_confirmation = true
        hover_underline = false
        [notifications]
        max_items = 8
        quiet_bells = false
        [restore]
        enabled = true
        save_on_change = true
        max_tabs = 4
        max_panes_per_tab = 2
        [panes]
        keyboard_step = 0.1
        divider_hit_px = 8
        max_saved_layouts = 4
        max_panes_per_tab = 4
        per_pane_zoom = false
        [tabs]
        rename_enabled = false
        max_title_chars = 32
        pin_keep_first = false
        quick_selector_max = 6
        detach_spawn = false
        [profiles]
        max_profiles = 2
        max_file_bytes = 1024
        [[profiles.entries]]
        name = "dev"
        shell = "/bin/zsh"
        cwd = "/work"
        env_allowlist = ["LANG"]
        theme = "dracula"
        [a11y]
        atspi_bridge = true
        include_ime = false
        max_nodes = 128
        [motion]
        reduced = true
        scale_percent = 0
        [cursor]
        shape = "bar"
        blink = false
        [quake]
        enabled = true
        width_percent = 60
        height_percent = 30
        top = false
        [broadcast]
        enabled = true
        max_panes = 3
        [export]
        max_bytes = 2048
        path = "/tmp/scroll.txt"
        [ssh_panel]
        enabled = true
        helper = "/opt/corvnox-ssh"
        allow_spawn = true
        timeout_ms = 500
        [plugins]
        enabled = true
        max_surfaces = 2
        max_widgets = 4
        surfaces = ["status", "overlay"]
        [shortcuts]
        enabled = true
        [[shortcuts.bindings]]
        action = "NewTab"
        keys = "Ctrl+Shift+Y"
        [gallery]
        live_preview = false
        max_skins = 8
        "#,
    )
    .expect("feature config");
    assert_eq!((cfg.blocks.max_blocks, cfg.restore.max_tabs), (32, 4));
    assert_eq!(cfg.links.allowed_schemes, ["irc"]);
    assert_eq!(
        (cfg.profiles.entries.len(), cfg.cursor.shape),
        (1, CursorShape::Bar)
    );
    assert_eq!(cfg.shortcuts.bindings.len(), 1);
    let text = toml::to_string(&cfg).expect("serialize");
    assert_eq!(WindowConfig::parse(&text).expect("roundtrip"), cfg);
}
