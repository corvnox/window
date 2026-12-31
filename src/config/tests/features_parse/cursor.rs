// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::{CursorShape, CursorStyle, WindowConfig};

#[test]
fn cursor_table_parses_and_roundtrips() {
    let cfg = WindowConfig::parse(
        r#"
        [cursor]
        shape = "bar"
        blink = false
        style = "expand"
        blink_period_ms = 600
        "#,
    )
    .expect("cursor config");
    assert_eq!(cfg.cursor.shape, CursorShape::Bar);
    assert_eq!(cfg.cursor.style, CursorStyle::Expand);
    assert_eq!(cfg.cursor.blink_period_ms, 600);
    assert!(!cfg.cursor.blink);
    let text = toml::to_string(&cfg).expect("serialize");
    assert_eq!(WindowConfig::parse(&text).expect("roundtrip"), cfg);
}
