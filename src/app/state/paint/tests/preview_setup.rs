// SPDX-License-Identifier: GPL-3.0-or-later

//! Skin preview rendering setup and PPM encoding.

use crate::app::state::render::PaneItem;
use crate::config::{SkinRegistry, TitlebarMode, UiConfig};
use crate::panes::PaneId;
use crate::ui::{Canvas, ChromeGeometry, Color, UiFont, UiTheme};

use super::super::panes::paint_panes;
use super::super::theme_palette;
use super::preview_bars::paint_preview_bars;
use super::preview_sidebar::paint_preview_sidebar;

pub(crate) fn preview_ppm(canvas: &Canvas) -> Vec<u8> {
    let mut out = format!("P6\n{} {}\n255\n", canvas.width(), canvas.height()).into_bytes();
    for pixel in canvas.rgba().as_chunks::<4>().0 {
        out.extend_from_slice(&pixel[..3]);
    }
    out
}

pub(crate) fn render_skin_preview(
    registry: &SkinRegistry,
    name: &str,
    indicator: Option<&str>,
) -> Canvas {
    let (width, height) = (900_u32, 560_u32);
    let ui_config = UiConfig {
        skin: name.to_owned(),
        tab_bar_height: 36,
        tab_indicator: indicator.map(str::to_owned),
        ..UiConfig::default()
    };
    let chrome =
        ChromeGeometry::from_config_with_registry(&ui_config, TitlebarMode::Custom, 1.0, registry);
    let theme = UiTheme::from_config(&crate::config::ThemeConfig::default());
    let colors = theme_palette(theme);
    let mut canvas = Canvas::new(width, height);
    canvas.fill_rect(
        0,
        0,
        width as i32,
        height as i32,
        Color::from_rgb(theme.background),
    );
    let mut font = UiFont::system(13.0, 1.0);
    let mut small = UiFont::system(11.0, 1.0);
    let content = chrome.content_rect(width, height);
    paint_panes(
        &mut canvas,
        &colors,
        &[PaneItem {
            id: PaneId::new(1),
            inner: content,
            active: true,
        }],
        1.0,
        Color::from_rgb(theme.background),
        &chrome,
    );
    let titles = vec![String::from("Tab 1"), String::from("Tab 2")];
    paint_preview_bars(
        &mut canvas,
        &colors,
        &chrome,
        &mut font,
        &mut small,
        &titles,
        &ui_config,
        width,
        height,
    );
    paint_preview_sidebar(
        &mut canvas,
        &colors,
        &chrome,
        &mut font,
        &mut small,
        &titles,
        width,
        height,
    );
    canvas
}
