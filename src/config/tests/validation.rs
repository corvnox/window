// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::WindowConfig;

#[test]
fn rejects_unknown_keys_and_bad_values() {
    assert!(WindowConfig::parse("nope = 1").is_err());
    assert!(WindowConfig::parse("cell_width = 0").is_err());
    assert!(WindowConfig::parse("[theme]\nbackground = \"red\"").is_err());
    assert!(WindowConfig::parse("[theme]\nselection_bg = \"blue\"").is_err());
    assert!(WindowConfig::parse("[theme]\nselection_fg = \"#fff\"").is_err());
    assert!(WindowConfig::parse("title = \"bad\\nname\"").is_err());
    assert!(WindowConfig::parse("[ui]\npane_gap = 999").is_err());
    assert!(WindowConfig::parse("[ui]\nunknown = true").is_err());
    assert!(WindowConfig::parse("[font]\nsize = 2").is_err());
    assert!(WindowConfig::parse("[font]\nsize = 999").is_err());
    assert!(WindowConfig::parse("[font]\nnope = 1").is_err());
    assert!(WindowConfig::parse("[font]\nfamily = \"\"").is_err());
    assert!(WindowConfig::parse("[font]\nfamily = \"   \"").is_err());
    assert!(WindowConfig::parse("[font]\nfamily = \"bad\\nname\"").is_err());
    assert!(WindowConfig::parse(&format!("[font]\nfamily = \"{}\"", "x".repeat(129))).is_err());
    assert!(WindowConfig::parse("[font]\npath = \"\"").is_err());
    assert!(WindowConfig::parse("[font]\npath = \"/tmp/bad\\u{7}\"").is_err());
    assert!(WindowConfig::parse(&format!("[font]\npath = \"{}\"", "/".repeat(513))).is_err());
    assert!(WindowConfig::parse("titlebar_mode = \"floating\"").is_err());
    assert!(WindowConfig::parse("opacity = 0.1").is_err());
    assert!(WindowConfig::parse("opacity = 1.5").is_err());
    assert!(WindowConfig::parse("opacity = nan").is_err());
}

#[test]
fn rejects_invalid_window_rendering_and_effects_options() {
    for bad in [
        "[ui.window]\nopacity = -0.1\n",
        "[ui.window]\nopacity = 1.1\n",
        "[ui.window]\nopacity = nan\n",
        "[ui.window]\nbackground = \"neon\"\n",
        "[ui.window.transparency]\nfallback = \"blur\"\n",
        "[ui.window.transparency]\nprefer = \"solid-ish\"\n",
        "[ui.window]\nunknown = true\n",
        "[ui.window.transparency]\nunknown = true\n",
        "[ui.rendering]\nunknown = true\n",
        "[ui.tabs]\nunknown = true\n",
        "[effects]\nunknown = true\n",
        "[effects]\nanimation_step_ms = 0\n",
        "[effects]\nanimation_step_ms = 1001\n",
        "[effects]\nshaders = [\"\"]\n",
        "[effects]\nshaders = [\"../escape\"]\n",
        "[effects]\nshaders = [\"foo/bar\"]\n",
        "[effects]\nshaders = [\"foo\\\\bar\"]\n",
        "[effects]\nshaders = [\"bad name\"]\n",
        "[effects]\nshaders = [\"bad!name\"]\n",
        "[effects]\nshaders = [\"a..b\"]\n",
    ] {
        assert!(WindowConfig::parse(bad).is_err(), "{bad}");
    }
    let too_long = format!("[effects]\nshaders = [\"{}\"]\n", "a".repeat(65));
    assert!(WindowConfig::parse(&too_long).is_err());
    let max_name = format!("[effects]\nshaders = [\"{}\"]\n", "a".repeat(64));
    assert!(WindowConfig::parse(&max_name).is_ok());
    let too_many = (0..17)
        .map(|index| format!("\"s{index}\""))
        .collect::<Vec<_>>()
        .join(", ");
    assert!(WindowConfig::parse(&format!("[effects]\nshaders = [{too_many}]\n")).is_err());
    let max_many = (0..16)
        .map(|index| format!("\"s{index}\""))
        .collect::<Vec<_>>()
        .join(", ");
    assert!(WindowConfig::parse(&format!("[effects]\nshaders = [{max_many}]\n")).is_ok());
}
