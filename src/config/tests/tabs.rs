// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::WindowConfig;

#[test]
fn tabs_defaults_parse_and_validate() {
    let defaults = WindowConfig::default();
    assert_eq!(defaults.ui.tabs.font_size, 13);
    assert_eq!(defaults.ui.tabs.padding_x, 14);
    assert_eq!(defaults.ui.tabs.padding_y, 5);
    assert!(defaults.ui.tabs.strip_bg.is_none());
    assert!(defaults.ui.tabs.active_bg.is_none());
    assert!(defaults.ui.tabs.active_fg.is_none());
    assert!(defaults.ui.tabs.inactive_bg.is_none());
    assert!(defaults.ui.tabs.inactive_fg.is_none());
    assert!(defaults.ui.tabs.accent.is_none());
    let parsed = WindowConfig::parse(concat!(
        "[ui.tabs]\n",
        "font_size = 18\npadding_x = 16\npadding_y = 6\n",
        "strip_bg = \"#101010\"\nactive_bg = \"#202020\"\n",
        "active_fg = \"#f0f0f0\"\ninactive_bg = \"#303030\"\n",
        "inactive_fg = \"#909090\"\naccent = \"#e6b84c\"\n",
    ))
    .expect("tabs config");
    assert_eq!(parsed.ui.tabs.font_size, 18);
    assert_eq!(parsed.ui.tabs.padding_x, 16);
    assert_eq!(parsed.ui.tabs.padding_y, 6);
    assert_eq!(parsed.ui.tabs.strip_bg.as_deref(), Some("#101010"));
    assert_eq!(parsed.ui.tabs.active_bg.as_deref(), Some("#202020"));
    assert_eq!(parsed.ui.tabs.active_fg.as_deref(), Some("#f0f0f0"));
    assert_eq!(parsed.ui.tabs.inactive_bg.as_deref(), Some("#303030"));
    assert_eq!(parsed.ui.tabs.inactive_fg.as_deref(), Some("#909090"));
    assert_eq!(parsed.ui.tabs.accent.as_deref(), Some("#e6b84c"));
    let with_rules = WindowConfig::parse(
        r##"
        [ui.tabs]
        active_bg = "#101010"
        [[ui.tabs.color_rules]]
        match_title = "logs*"
        match_cwd = "/srv/*"
        active_bg = "#202020"
        accent = "#ff8800"
        [[ui.tabs.color_rules]]
        match_cwd = "/tmp/*"
        inactive_fg = "#909090"
        "##,
    )
    .expect("color rules");
    assert_eq!(with_rules.ui.tabs.color_rules.len(), 2);
    assert_eq!(
        with_rules.ui.tabs.color_rules[0].match_title.as_deref(),
        Some("logs*")
    );
    assert_eq!(
        with_rules.ui.tabs.color_rules[0].match_cwd.as_deref(),
        Some("/srv/*")
    );
    assert_eq!(
        with_rules.ui.tabs.color_rules[0].active_bg.as_deref(),
        Some("#202020")
    );
    assert_eq!(
        with_rules.ui.tabs.color_rules[1].inactive_fg.as_deref(),
        Some("#909090")
    );
    for bad in [
        "[ui.tabs]\nfont_size = 5\n",
        "[ui.tabs]\nfont_size = 65\n",
        "[ui.tabs]\npadding_x = 129\n",
        "[ui.tabs]\npadding_y = 65\n",
        "[ui.tabs]\nactive_bg = \"red\"\n",
        "[ui.tabs]\naccent = \"#fff\"\n",
        "[ui.tabs]\n[[ui.tabs.color_rules]]\nactive_bg = \"#101010\"\n",
        "[ui.tabs]\n[[ui.tabs.color_rules]]\nmatch_title = \"x\"\nactive_bg = \"nope\"\n",
        "[ui.tabs]\n[[ui.tabs.color_rules]]\nmatch_title = \"\"\n",
    ] {
        assert!(WindowConfig::parse(bad).is_err(), "{bad}");
    }
}
