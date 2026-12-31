// SPDX-License-Identifier: GPL-3.0-or-later

//! Terminal cell grid sizing from window chrome geometry.

use winit::window::Window;

use crate::config::{SkinRegistry, WindowConfig};
use crate::ui::ChromeGeometry;

use super::super::state::{load_skins, metrics_and_glyphs};

pub(super) struct GridGeometry {
    pub scale: f64,
    pub skins: SkinRegistry,
    pub cols: u16,
    pub rows: u16,
}

pub(super) fn compute(window: &Window, config: &WindowConfig) -> GridGeometry {
    let scale = window.scale_factor();
    let skins = load_skins();
    let (metrics, _) = metrics_and_glyphs(config, scale, 0);
    let chrome =
        ChromeGeometry::from_config_with_registry(&config.ui, config.titlebar_mode, scale, &skins);
    let size = window.inner_size();
    let content = chrome.content_rect(size.width, size.height);
    let inset = chrome
        .pane_gap
        .saturating_add(chrome.pane_border)
        .saturating_add(metrics.padding());
    let cols = ((content.width.saturating_sub(inset.saturating_mul(2))) / metrics.cell_width())
        .max(1) as u16;
    let rows = ((content.height.saturating_sub(inset.saturating_mul(2))) / metrics.cell_height())
        .max(1) as u16;
    GridGeometry {
        scale,
        skins,
        cols,
        rows,
    }
}
