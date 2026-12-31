// SPDX-License-Identifier: GPL-3.0-or-later

//! Cursor blink option mapping tests.

use corvnox_render::CursorBlink;

use crate::config::{CursorStyle, WindowConfig};

use super::render_options;

#[test]
fn cursor_style_maps_to_render_options() {
    let mut config = WindowConfig::default();
    assert_eq!(render_options(&config).cursor_blink, CursorBlink::Compress);
    config.cursor.style = CursorStyle::Blink;
    assert_eq!(render_options(&config).cursor_blink, CursorBlink::Blink);
    config.cursor.style = CursorStyle::Expand;
    assert_eq!(render_options(&config).cursor_blink, CursorBlink::Expand);
    config.cursor.style = CursorStyle::Steady;
    assert_eq!(render_options(&config).cursor_blink, CursorBlink::Steady);
}

#[test]
fn legacy_blink_false_and_reduced_motion_force_steady() {
    let mut config = WindowConfig::default();
    config.cursor.blink = false;
    assert_eq!(render_options(&config).cursor_blink, CursorBlink::Steady);
    config.cursor.blink = true;
    config.motion.reduced = true;
    assert_eq!(render_options(&config).cursor_blink, CursorBlink::Steady);
}
