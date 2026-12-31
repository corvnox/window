// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab strip background, per-slot painting loop and new-tab button.

use corvnox_skins::{AccentPosition, SkinDefinition};

use crate::config::{TabsConfig, parse_hex_color};
use crate::panes::Rect;
use crate::ui::{
    Canvas, Color, TabBarLayoutSpec, TabColorOverride, UiFont, layout_tab_bar, tab_radius,
};

use super::new_tab_button::paint_new_tab_button;
use super::palette::Palette;
use super::tab_slot::paint_tab_slot;

#[allow(clippy::too_many_arguments)]
pub(super) fn paint_tab_bar(
    canvas: &mut Canvas,
    colors: &Palette,
    font: &mut UiFont,
    bar: Rect,
    skin: &SkinDefinition,
    scale: f32,
    tab_titles: &[String],
    active: usize,
    tab_width_config: u32,
    tabs: TabsConfig,
    tab_colors: &[TabColorOverride],
    indicator_override: Option<AccentPosition>,
) {
    let strip_bg = tabs
        .strip_bg
        .as_deref()
        .and_then(parse_hex_color)
        .map(|[r, g, b]| Color::rgb(r, g, b))
        .unwrap_or(colors.chrome_bg);
    let base_global = TabColorOverride::from_config(&tabs);
    let x = bar.x as i32;
    let y = bar.y as i32;
    let w = bar.width as i32;
    let h = bar.height as i32;
    canvas.fill_rect(x, y, w, h, strip_bg);
    canvas.fill_rect(x, y + h - 1, w, 1, colors.hairline.with_alpha(110));
    let spec = skin.tabs;
    let font_height = font.height();
    let geometry = layout_tab_bar(&TabBarLayoutSpec {
        bar,
        count: tab_titles.len(),
        active,
        max_tab_width: tab_width_config,
        tabs,
        tab_spec: spec,
        indicator_override,
        scale,
        font_height,
    });
    let radius = tab_radius(spec.style, scale);
    let indicator = indicator_override.unwrap_or(spec.accent);
    let close_thickness = (1.4 * scale).max(1.2);
    for (index, slot) in geometry.slots.iter().enumerate() {
        paint_tab_slot(
            canvas,
            colors,
            font,
            slot,
            tab_titles,
            index,
            tab_colors,
            base_global,
            indicator,
            radius,
            close_thickness,
            scale,
        );
    }
    if let Some(button) = geometry.new_button {
        paint_new_tab_button(canvas, colors, button, radius, scale);
    }
}
