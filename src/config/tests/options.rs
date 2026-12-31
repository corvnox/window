// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::{ScrollbarMode, WindowConfig, parse_hex_color};

#[test]
fn scrollbar_defaults_parse_and_validate() {
    let defaults = WindowConfig::default();
    assert_eq!(defaults.ui.scrollbar.mode, ScrollbarMode::Line);
    assert_eq!(defaults.ui.scrollbar.line_width, 2);
    assert_eq!(defaults.ui.scrollbar.bar_width, 12);
    assert_eq!(defaults.ui.scrollbar.margin, 2);
    assert_eq!(defaults.ui.scrollbar.min_thumb, 24);
    let parsed = WindowConfig::parse(
        "[ui.scrollbar]\nmode = \"hidden\"\nline_width = 5\nbar_width = 16\nmargin = 4\nmin_thumb = 32\n",
    )
    .expect("scrollbar config");
    assert_eq!(parsed.ui.scrollbar.mode, ScrollbarMode::Hidden);
    assert_eq!(parsed.ui.scrollbar.line_width, 5);
    assert_eq!(parsed.ui.scrollbar.bar_width, 16);
    assert_eq!(parsed.ui.scrollbar.margin, 4);
    assert_eq!(parsed.ui.scrollbar.min_thumb, 32);
    assert!(WindowConfig::parse("[ui.scrollbar]\nmode = \"weird\"\n").is_err());
    for bad in [
        "[ui.scrollbar]\nline_width = 0\n",
        "[ui.scrollbar]\nline_width = 17\n",
        "[ui.scrollbar]\nbar_width = 2\n",
        "[ui.scrollbar]\nbar_width = 65\n",
        "[ui.scrollbar]\nmargin = 65\n",
        "[ui.scrollbar]\nmin_thumb = 3\n",
        "[ui.scrollbar]\nmin_thumb = 257\n",
    ] {
        assert!(WindowConfig::parse(bad).is_err(), "{bad}");
    }
}

#[test]
fn focus_ring_and_indicator_options_parse() {
    let cfg = WindowConfig::parse("[ui]\nfocus_ring = true\ntab_indicator = \"dot\"\n")
        .expect("ui options");
    assert!(cfg.ui.focus_ring);
    assert_eq!(cfg.ui.tab_indicator.as_deref(), Some("dot"));
    let cfg = WindowConfig::parse("[ui]\nfocus_ring = false\n").expect("ring off");
    assert!(!cfg.ui.focus_ring);
}

#[test]
fn tab_indicator_override_parses_and_rejects_bad_values() {
    let cfg = WindowConfig::parse("[ui]\ntab_indicator = \"dot\"\n").expect("dot");
    assert_eq!(cfg.ui.tab_indicator.as_deref(), Some("dot"));
    let cfg = WindowConfig::parse("[ui]\ntab_indicator = \"line\"\n").expect("line alias");
    assert_eq!(cfg.ui.tab_indicator.as_deref(), Some("line"));
    let cfg = WindowConfig::parse("[ui]\ntab_indicator = \"none\"\n").expect("none");
    assert_eq!(cfg.ui.tab_indicator.as_deref(), Some("none"));
    assert!(WindowConfig::parse("[ui]\ntab_indicator = \"triangle\"\n").is_err());
}

#[test]
fn hex_colors_parse() {
    assert_eq!(parse_hex_color("#0c0c0c"), Some([12, 12, 12]));
    assert_eq!(parse_hex_color("#FF8800"), Some([255, 136, 0]));
    assert_eq!(parse_hex_color("ff8800"), None);
    assert_eq!(parse_hex_color("#fff"), None);
}
