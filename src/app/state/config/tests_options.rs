// SPDX-License-Identifier: GPL-3.0-or-later

//! Chrome geometry and render option toggle tests.

use corvnox_render::{CellMetrics, CursorBlink, RenderOptions, SoftwareRenderer};

use crate::config::{FontConfig, TitlebarMode, UiConfig, WindowConfig};
use crate::ui::ChromeGeometry;

use super::render_options;

fn fallback_config() -> WindowConfig {
    WindowConfig {
        cell_width: 8,
        cell_height: 16,
        padding: 2,
        font: FontConfig {
            size: 15,
            use_system: false,
            ..FontConfig::default()
        },
        use_system_font: None,
        ..WindowConfig::default()
    }
}

#[test]
fn chrome_geometry_tracks_titlebar_mode() {
    let config = WindowConfig {
        ui: UiConfig::default(),
        titlebar_mode: TitlebarMode::Custom,
        ..WindowConfig::default()
    };
    let chrome = ChromeGeometry::from_config(&config.ui, config.titlebar_mode, 1.0);
    assert!(chrome.titlebar_height > 0);
    let native = ChromeGeometry::from_config(&config.ui, TitlebarMode::Native, 1.0);
    assert_eq!(native.titlebar_height, 0);
}

#[test]
fn render_options_track_ui_rendering_toggles() {
    let mut config = fallback_config();
    assert_eq!(
        render_options(&config),
        RenderOptions {
            prefer_font: false,
            box_drawing: true,
            block_elements: true,
            braille: true,
            cursor_blink: CursorBlink::Compress,
        }
    );
    config.ui.rendering.prefer_font = true;
    config.ui.rendering.box_drawing = false;
    config.ui.rendering.block_elements = false;
    config.ui.rendering.braille = false;
    assert_eq!(
        render_options(&config),
        RenderOptions {
            prefer_font: true,
            box_drawing: false,
            block_elements: false,
            braille: false,
            cursor_blink: CursorBlink::Compress,
        }
    );
    let renderer = SoftwareRenderer::with_options(CellMetrics::DEFAULT, render_options(&config));
    assert_eq!(renderer.options(), render_options(&config));
}
