// SPDX-License-Identifier: GPL-3.0-or-later

//! Titlebar window control hover backgrounds, dots and icons.

use corvnox_skins::{ControlStyle, SkinDefinition};

use crate::ui::{Canvas, Color, TitlebarButton, TitlebarGeometry};

use super::control_icon::paint_control_icon;
use super::palette::Palette;

pub(super) fn paint_titlebar_controls(
    canvas: &mut Canvas,
    colors: &Palette,
    geometry: TitlebarGeometry,
    skin: &SkinDefinition,
    scale: f32,
    hover: Option<TitlebarButton>,
) {
    let spec = skin.titlebar;
    let controls = spec.controls;
    for (index, (button, button_rect)) in geometry.buttons().into_iter().enumerate() {
        if button_rect.width == 0 || button_rect.height == 0 {
            continue;
        }
        let hovered = hover == Some(button) && index < 3;
        let bx = button_rect.x as f32;
        let by = button_rect.y as f32;
        let bw = button_rect.width as f32;
        let bh = button_rect.height as f32;
        let cx = bx + bw / 2.0;
        let cy = by + bh / 2.0;
        let icon_thickness = (1.5 * scale).max(1.3);
        match controls.style {
            ControlStyle::TrafficLights | ControlStyle::Dots => {
                let (fill, icon_color) = if controls.style == ControlStyle::TrafficLights {
                    let fill = match button {
                        TitlebarButton::Minimize => Color::rgb(254, 188, 46),
                        TitlebarButton::Maximize => Color::rgb(40, 200, 64),
                        TitlebarButton::Close => Color::rgb(255, 95, 86),
                    };
                    (fill, Color::rgba(40, 25, 15, 230))
                } else {
                    let fill = if hovered { colors.accent } else { colors.muted };
                    (fill, colors.chrome_bg)
                };
                let radius = (bw.min(bh) / 2.0).max(3.0);
                canvas.circle(
                    cx,
                    cy,
                    radius + 0.6,
                    Color::rgba(0, 0, 0, if colors.light { 55 } else { 110 }),
                );
                canvas.circle(
                    cx,
                    cy,
                    radius,
                    if hovered {
                        fill.mix(Color::WHITE, 18)
                    } else {
                        fill
                    },
                );
                if hovered || controls.style == ControlStyle::Dots {
                    paint_control_icon(
                        canvas,
                        button,
                        cx,
                        cy,
                        radius * 0.9,
                        icon_thickness,
                        icon_color,
                    );
                }
            }
            ControlStyle::Glyphs => {
                let hover_bg = if hovered {
                    colors.accent.with_alpha(46)
                } else {
                    Color::TRANSPARENT
                };
                if hovered {
                    canvas.rounded_rect(
                        bx + scale,
                        by + scale,
                        (bw - 2.0 * scale).max(1.0),
                        (bh - 2.0 * scale).max(1.0),
                        (5.0 * scale).max(3.0),
                        hover_bg,
                    );
                }
                let color = if hovered { colors.fg } else { colors.muted };
                let size = (bw.min(bh) * 0.23).max(2.5);
                paint_control_icon(canvas, button, cx, cy, size, icon_thickness, color);
            }
        }
    }
}
