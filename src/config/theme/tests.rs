// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_kernel::{Terminal, TerminalConfig};
use corvnox_types::Rgb8;

use crate::config::WindowConfig;

#[test]
fn named_palette_overrides_reach_kernel_and_preserve_missing_defaults() {
    let config = WindowConfig::parse(include_str!("../../../examples/dex-cs.conf")).unwrap();
    let colors = config.theme.terminal_colors();
    assert_eq!(colors.ansi[4], Some(Rgb8::new(0x8a, 0xa9, 0xff)));
    assert_eq!(colors.ansi[1], None);
    let kernel = Terminal::with_colors(TerminalConfig::new(8, 2), colors);
    let defaults = Terminal::new(TerminalConfig::new(8, 2));
    assert_eq!(
        kernel.screen().palette_color(4),
        Rgb8::new(0x8a, 0xa9, 0xff)
    );
    assert_eq!(
        kernel.screen().palette_color(1),
        defaults.screen().palette_color(1)
    );
    assert_eq!(kernel.screen().default_bg(), Rgb8::new(0x15, 0x15, 0x21));
    let serialized = toml::to_string(&config).unwrap();
    assert_eq!(
        WindowConfig::parse(&serialized).unwrap().theme,
        config.theme
    );
}

#[test]
fn rejects_unknown_palette_names_and_invalid_colors() {
    assert!(WindowConfig::parse("[theme.palette]\nunknown = \"#010203\"").is_err());
    assert!(WindowConfig::parse("[theme.palette]\nred = \"invalid\"").is_err());
}
