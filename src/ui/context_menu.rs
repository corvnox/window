// SPDX-License-Identifier: GPL-3.0-or-later

//! Read-only context menu geometry and canvas overlay.
//!
//! Adapted from the `lnn882700-code` window contribution.

use crate::panes::Rect;
use crate::ui::{Canvas, Color, UiFont};

/// Action selected from the terminal context menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ContextMenuAction {
    /// Copy the current selection.
    Copy,
    /// Paste from the system clipboard through the paste-protection flow.
    Paste,
    /// Select the entire visible screen.
    SelectScreen,
    /// Search history and live text in the active pane.
    FindHistory,
}

const ITEMS: [(ContextMenuAction, &str); 4] = [
    (ContextMenuAction::Copy, "Copy"),
    (ContextMenuAction::Paste, "Paste"),
    (ContextMenuAction::SelectScreen, "Select screen"),
    (ContextMenuAction::FindHistory, "Find..."),
];

/// Theme colors used to paint a context menu.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContextMenuColors {
    /// Panel background.
    pub panel: Color,
    /// Enabled label color.
    pub foreground: Color,
    /// Disabled label color.
    pub muted: Color,
    /// Hover/selection accent.
    pub accent: Color,
    /// Panel shadow.
    pub shadow: Color,
    /// Panel border.
    pub border: Color,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Item {
    action: ContextMenuAction,
    rect: Rect,
}

/// Laid-out terminal context menu in window pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContextMenu {
    panel: Rect,
    items: [Item; 4],
    row_height: u32,
    pad_x: u32,
    copy_enabled: bool,
}

impl ContextMenu {
    /// Builds a context menu anchored at `(x, y)` and clamped to the window.
    #[must_use]
    pub fn new(
        x: f64,
        y: f64,
        width: u32,
        height: u32,
        font: &mut UiFont,
        copy_enabled: bool,
        scale: f64,
    ) -> Option<Self> {
        if !x.is_finite() || !y.is_finite() || width == 0 || height == 0 {
            return None;
        }
        let scale = if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        };
        let inset = scaled(4.0, scale, 2, 12);
        let pad_x = scaled(12.0, scale, 6, 36);
        let row_height = font.height().saturating_add(scaled(10.0, scale, 6, 28));
        let max_label = ITEMS
            .iter()
            .map(|(_, label)| font.measure(label))
            .max()
            .unwrap_or(0);
        let menu_width = max_label
            .saturating_add(pad_x.saturating_mul(2))
            .max(scaled(148.0, scale, 90, 420))
            .min(width);
        let menu_height = row_height
            .saturating_mul(ITEMS.len() as u32)
            .saturating_add(inset.saturating_mul(2))
            .min(height);
        let max_x = width.saturating_sub(menu_width);
        let max_y = height.saturating_sub(menu_height);
        let panel_x = x.clamp(0.0, f64::from(max_x)) as u32;
        let panel_y = y.clamp(0.0, f64::from(max_y)) as u32;
        let item_width = menu_width.saturating_sub(inset.saturating_mul(2));
        let items = std::array::from_fn(|index| Item {
            action: ITEMS[index].0,
            rect: Rect::new(
                panel_x.saturating_add(inset),
                panel_y
                    .saturating_add(inset)
                    .saturating_add(row_height.saturating_mul(index as u32)),
                item_width,
                row_height,
            ),
        });
        let panel = Rect::new(panel_x, panel_y, menu_width, menu_height);
        Some(Self {
            panel,
            items,
            row_height,
            pad_x,
            copy_enabled,
        })
    }

    /// Panel rectangle in window pixels.
    #[must_use]
    pub const fn panel(&self) -> Rect {
        self.panel
    }

    /// Whether `(x, y)` lies inside the menu panel.
    #[must_use]
    pub fn contains(&self, x: f64, y: f64) -> bool {
        self.panel.contains_point(x, y)
    }

    /// Action under `(x, y)`, ignoring disabled items.
    #[must_use]
    pub fn action_at(&self, x: f64, y: f64) -> Option<ContextMenuAction> {
        if !self.contains(x, y) {
            return None;
        }
        let item = self
            .items
            .iter()
            .find(|item| item.rect.contains_point(x, y))?;
        if item.action == ContextMenuAction::Copy && !self.copy_enabled {
            None
        } else {
            Some(item.action)
        }
    }

    /// Paints the panel, hovered row and labels using `font`.
    pub fn paint(
        &self,
        canvas: &mut Canvas,
        font: &mut UiFont,
        colors: ContextMenuColors,
        scale: f64,
        hovered: Option<ContextMenuAction>,
    ) {
        let scale = if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        };
        let radius = (10.0 * scale).round().max(4.0) as f32;
        let panel = self.panel;
        let (x, y, w, h) = (
            panel.x as f32,
            panel.y as f32,
            panel.width as f32,
            panel.height as f32,
        );
        canvas.shadow(
            x,
            y + (6.0 * scale) as f32,
            w,
            h,
            radius,
            (18.0 * scale).round().max(6.0) as f32,
            colors.shadow.with_alpha(180),
        );
        canvas.rounded_rect(x, y, w, h, radius, colors.panel);
        canvas.rounded_rect_stroke(
            x,
            y,
            w,
            h,
            radius,
            (1.0 * scale).max(1.0) as f32,
            colors.border.with_alpha(150),
        );
        let row_radius = (6.0 * scale).round().max(3.0) as f32;
        for (item, (_, label)) in self.items.iter().zip(ITEMS.iter()) {
            let hovered_row = hovered == Some(item.action) && self.enabled(item.action);
            if hovered_row {
                canvas.rounded_rect(
                    item.rect.x as f32,
                    item.rect.y as f32,
                    item.rect.width as f32,
                    item.rect.height as f32,
                    row_radius,
                    colors.panel.mix(colors.accent, 18),
                );
            }
            let color = if self.enabled(item.action) {
                if hovered_row {
                    colors.foreground.mix(colors.accent, 18)
                } else {
                    colors.foreground
                }
            } else {
                colors.muted
            };
            let text_x = item.rect.x.saturating_add(self.pad_x) as i32;
            let text_y = item.rect.y
                + item
                    .rect
                    .height
                    .saturating_sub(font.height())
                    .saturating_div(2);
            let max_width = item.rect.width.saturating_sub(self.pad_x.saturating_mul(2));
            canvas.text(font, label, text_x, text_y as i32, color, max_width);
        }
    }

    fn enabled(&self, action: ContextMenuAction) -> bool {
        action != ContextMenuAction::Copy || self.copy_enabled
    }
}

fn scaled(logical: f64, scale: f64, min: u32, max: u32) -> u32 {
    let value = (logical * scale).round();
    if value.is_finite() && value >= 1.0 {
        (value.min(f64::from(max)) as u32).max(min.min(max))
    } else {
        min.min(max).max(1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn menu(copy_enabled: bool) -> ContextMenu {
        let mut font = UiFont::system(13.0, 1.0);
        ContextMenu::new(200.0, 100.0, 800, 600, &mut font, copy_enabled, 1.0).expect("menu")
    }

    fn center(rect: Rect) -> (f64, f64) {
        (
            f64::from(rect.x) + f64::from(rect.width) / 2.0,
            f64::from(rect.y) + f64::from(rect.height) / 2.0,
        )
    }

    #[test]
    fn clamps_to_window_edges() {
        let mut font = UiFont::system(13.0, 1.0);
        let edge = ContextMenu::new(900.0, 700.0, 800, 600, &mut font, true, 1.0).expect("menu");
        let panel = edge.panel();
        assert!(panel.x + panel.width <= 800);
        assert!(panel.y + panel.height <= 600);
        assert!(ContextMenu::new(f64::NAN, 0.0, 800, 600, &mut font, true, 1.0).is_none());
        assert!(ContextMenu::new(0.0, 0.0, 0, 600, &mut font, true, 1.0).is_none());
    }

    #[test]
    fn hit_testing_respects_disabled_copy() {
        let enabled = menu(true);
        let disabled = menu(false);
        let first = enabled.items[0].rect;
        assert_eq!(
            enabled.action_at(center(first).0, center(first).1),
            Some(ContextMenuAction::Copy)
        );
        assert_eq!(disabled.action_at(center(first).0, center(first).1), None);
        let paste = enabled.items[1].rect;
        assert_eq!(
            enabled.action_at(center(paste).0, center(paste).1),
            Some(ContextMenuAction::Paste)
        );
        let select = enabled.items[2].rect;
        assert_eq!(
            enabled.action_at(center(select).0, center(select).1),
            Some(ContextMenuAction::SelectScreen)
        );
        let find = enabled.items[3].rect;
        assert_eq!(
            disabled.action_at(center(find).0, center(find).1),
            Some(ContextMenuAction::FindHistory)
        );
        assert_eq!(enabled.action_at(0.0, 0.0), None);
    }

    #[test]
    fn paint_draws_panel_inside_bounds() {
        let menu = menu(true);
        let mut font = UiFont::system(13.0, 1.0);
        let mut canvas = Canvas::new(800, 600);
        let colors = ContextMenuColors {
            panel: Color::rgb(30, 30, 40),
            foreground: Color::rgb(230, 230, 230),
            muted: Color::rgb(120, 120, 120),
            accent: Color::rgb(196, 167, 231),
            shadow: Color::rgba(0, 0, 0, 130),
            border: Color::rgb(90, 90, 110),
        };
        menu.paint(
            &mut canvas,
            &mut font,
            colors,
            1.0,
            Some(ContextMenuAction::Paste),
        );
        assert_eq!(canvas.pixel(0, 0), Some(Color::TRANSPARENT));
        let panel = menu.panel();
        assert_eq!(
            canvas.pixel(panel.x + panel.width / 2, panel.y + 2),
            Some(colors.panel)
        );
    }
}
