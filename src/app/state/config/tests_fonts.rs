// SPDX-License-Identifier: GPL-3.0-or-later

//! Font path and family precedence tests.

use crate::config::{FontConfig, WindowConfig};
use crate::fonts_bridge::WindowGlyphs;

use super::metrics_and_glyphs;

#[test]
fn explicit_path_and_family_select_fonts_and_invalid_path_falls_back() {
    let Some(system) = WindowGlyphs::system(16.0) else {
        return;
    };
    let system_path = system.primary_path().to_path_buf();
    let mut config = WindowConfig {
        cell_width: 8,
        cell_height: 16,
        padding: 1,
        font: FontConfig {
            size: 16,
            use_system: true,
            path: Some(system_path.to_string_lossy().into_owned()),
            family: Some("definitely-no-such-family".to_owned()),
        },
        use_system_font: None,
        ..WindowConfig::default()
    };
    let (metrics, glyphs) = metrics_and_glyphs(&config, 1.0, 0);
    let glyphs = glyphs.expect("explicit path should load");
    assert_eq!(glyphs.primary_path(), system_path.as_path());
    assert_eq!(
        (metrics.cell_width(), metrics.cell_height()),
        glyphs.cell_metrics()
    );
    assert_eq!(metrics.padding(), 1);

    let stem = system_path
        .file_stem()
        .and_then(|value| value.to_str())
        .unwrap_or_default()
        .to_owned();
    config.font.path = None;
    config.font.family = Some(stem);
    let (metrics, glyphs) = metrics_and_glyphs(&config, 1.0, 0);
    let glyphs = glyphs.expect("family should match the discovered font");
    assert!(glyphs.primary_path().is_file());
    assert_eq!(
        (metrics.cell_width(), metrics.cell_height()),
        glyphs.cell_metrics()
    );

    config.font.path = Some("/definitely/not/a/real/font.ttf".to_owned());
    config.font.family = Some("definitely-no-such-family".to_owned());
    let (metrics, glyphs) = metrics_and_glyphs(&config, 1.0, 0);
    if let Some(glyphs) = glyphs {
        assert_eq!(
            (metrics.cell_width(), metrics.cell_height()),
            glyphs.cell_metrics()
        );
    } else {
        assert_eq!((metrics.cell_width(), metrics.cell_height()), (8, 16));
    }
}
