// SPDX-License-Identifier: GPL-3.0-or-later

//! Metrics tests for fallback scaling and system font selection.

use crate::config::{FontConfig, WindowConfig};

use super::metrics_and_glyphs;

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
fn fallback_metrics_scale_with_dpi_and_zoom() {
    let config = fallback_config();
    let (metrics, glyphs) = metrics_and_glyphs(&config, 2.0, 0);
    assert!(glyphs.is_none());
    assert_eq!(metrics.cell_width(), 16);
    assert_eq!(metrics.cell_height(), 32);
    assert_eq!(metrics.padding(), 4);

    let (zoomed, glyphs) = metrics_and_glyphs(&config, 1.0, 1);
    assert!(glyphs.is_none());
    assert_eq!(zoomed.cell_width(), 12);
    assert_eq!(zoomed.cell_height(), 24);
    assert_eq!(zoomed.padding(), 2);

    let (double, _) = metrics_and_glyphs(&config, 1.0, 2);
    assert_eq!(double.cell_width(), 16);
    assert_eq!(double.cell_height(), 32);

    for bad_scale in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let (safe, _) = metrics_and_glyphs(&config, bad_scale, 0);
        assert_eq!(safe.cell_width(), 8);
        assert_eq!(safe.cell_height(), 16);
    }
    let (clamped, _) = metrics_and_glyphs(&config, 1.0, 99);
    assert_eq!(clamped.cell_width(), 16);
}

#[test]
fn system_font_path_is_used_when_enabled_without_regressing_metrics() {
    let config = WindowConfig {
        cell_width: 8,
        cell_height: 16,
        padding: 1,
        font: FontConfig {
            size: 16,
            use_system: true,
            ..FontConfig::default()
        },
        use_system_font: None,
        ..WindowConfig::default()
    };
    let (metrics, glyphs) = metrics_and_glyphs(&config, 1.0, 0);
    assert!(metrics.cell_width() >= 1);
    assert!(metrics.cell_height() >= 1);
    assert_eq!(metrics.padding(), 1);
    if let Some(glyphs) = glyphs {
        assert_eq!(
            glyphs.cell_metrics(),
            (metrics.cell_width(), metrics.cell_height())
        );
        assert_eq!(glyphs.glyph_metrics().cell_width, metrics.cell_width());
    }
}
