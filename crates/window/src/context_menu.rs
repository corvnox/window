// SPDX-License-Identifier: GPL-3.0-or-later

//! Software-rendered terminal context menu.

use corvnox_render::{CellMetrics, GlyphRasterizer, Rgb8};
use winit::dpi::{PhysicalPosition, PhysicalSize};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MenuAction {
    Copy,
    Paste,
    SelectScreen,
}

const ITEMS: [(MenuAction, &str); 3] = [
    (MenuAction::Copy, "Copy"),
    (MenuAction::Paste, "Paste"),
    (MenuAction::SelectScreen, "Select screen"),
];

#[derive(Clone, Copy)]
struct Rect {
    x: usize,
    y: usize,
    w: usize,
    h: usize,
}

pub(crate) struct ContextMenu {
    rect: Rect,
    row_height: usize,
    cw: usize,
    ch: usize,
    hovered: Option<MenuAction>,
    copy_enabled: bool,
    bg: u32,
    fg: u32,
    accent: u32,
}

impl ContextMenu {
    pub(crate) fn new(
        position: PhysicalPosition<f64>,
        size: PhysicalSize<u32>,
        metrics: CellMetrics,
        copy_enabled: bool,
        colors: (Rgb8, Rgb8, Rgb8),
    ) -> Option<Self> {
        if !position.x.is_finite() || !position.y.is_finite() {
            return None;
        }

        let cw = metrics.cell_width().clamp(6, 24) as usize;
        let ch = metrics.cell_height().clamp(10, 48) as usize;
        let row_height = ch + 12;
        let w = 13 * cw + 22;
        let h = ITEMS.len() * row_height + 2;
        let max_x = (size.width as usize).checked_sub(w)?;
        let max_y = (size.height as usize).checked_sub(h)?;

        let (bg, fg, accent) = colors;

        Some(Self {
            rect: Rect {
                x: (position.x.max(0.0) as usize).min(max_x),
                y: (position.y.max(0.0) as usize).min(max_y),
                w,
                h,
            },
            row_height,
            cw,
            ch,
            hovered: None,
            copy_enabled,
            bg: mix(pack(bg), pack(fg), 22),
            fg: pack(fg),
            accent: pack(accent),
        })
    }

    pub(crate) fn action_at(&self, position: PhysicalPosition<f64>) -> Option<MenuAction> {
        let x = position.x - (self.rect.x + 1) as f64;
        let y = position.y - (self.rect.y + 1) as f64;

        if !x.is_finite()
            || !y.is_finite()
            || x < 0.0
            || y < 0.0
            || x >= (self.rect.w - 2) as f64
            || y >= (self.rect.h - 2) as f64
        {
            return None;
        }

        let action = ITEMS.get(y as usize / self.row_height)?.0;

        if action == MenuAction::Copy && !self.copy_enabled {
            None
        } else {
            Some(action)
        }
    }

    pub(crate) fn hover(&mut self, position: Option<PhysicalPosition<f64>>) -> bool {
        let next = position.and_then(|point| self.action_at(point));

        if next == self.hovered {
            return false;
        }

        self.hovered = next;
        true
    }

    pub(crate) fn paint(
        &self,
        buffer: &mut [u32],
        stride: usize,
        mut font: Option<&mut dyn GlyphRasterizer>,
    ) {
        if stride == 0 {
            return;
        }

        fill(buffer, stride, self.rect, mix(self.bg, self.accent, 150));

        for (row, (action, label)) in ITEMS.iter().copied().enumerate() {
            let rect = Rect {
                x: self.rect.x + 1,
                y: self.rect.y + 1 + row * self.row_height,
                w: self.rect.w - 2,
                h: self.row_height,
            };

            let bg = if self.hovered == Some(action) {
                mix(self.bg, self.accent, 70)
            } else {
                self.bg
            };

            let fg = if action == MenuAction::Copy && !self.copy_enabled {
                mix(bg, self.fg, 90)
            } else {
                self.fg
            };

            fill(buffer, stride, rect, bg);

            for (col, character) in label.chars().enumerate() {
                let cell = Rect {
                    x: rect.x + 10 + col * self.cw,
                    y: rect.y + 6,
                    w: self.cw,
                    h: self.ch,
                };

                let mut encoded = [0; 4];
                let text = character.encode_utf8(&mut encoded);

                let mask = font
                    .as_deref_mut()
                    .and_then(|source| source.rasterize(text, cell.w as u32, cell.h as u32, false));

                if let Some(mask) = mask.filter(|mask| mask.len() == cell.w * cell.h) {
                    paint_mask(buffer, stride, cell, mask, (bg, fg));
                } else {
                    paint_bitmap(buffer, stride, cell, character, fg);
                }
            }
        }
    }
}

fn pack(color: Rgb8) -> u32 {
    (u32::from(color.r) << 16) | (u32::from(color.g) << 8) | u32::from(color.b)
}

fn mix(bg: u32, fg: u32, alpha: u8) -> u32 {
    let a = u32::from(alpha);
    let mut result = 0;

    for shift in [0, 8, 16] {
        let b = (bg >> shift) & 255;
        let f = (fg >> shift) & 255;
        result |= ((b * (255 - a) + f * a) / 255) << shift;
    }

    result
}

fn fill(buffer: &mut [u32], stride: usize, rect: Rect, color: u32) {
    if stride == 0 {
        return;
    }

    for row in buffer.chunks_mut(stride).skip(rect.y).take(rect.h) {
        let start = rect.x.min(row.len());
        let end = (rect.x + rect.w).min(row.len());
        row[start..end].fill(color);
    }
}

fn paint_mask(buffer: &mut [u32], stride: usize, rect: Rect, mask: &[u8], colors: (u32, u32)) {
    for (row, coverage) in buffer
        .chunks_mut(stride)
        .skip(rect.y)
        .take(rect.h)
        .zip(mask.chunks(rect.w))
    {
        let start = rect.x.min(row.len());
        let end = (rect.x + rect.w).min(row.len());

        for (pixel, &alpha) in row[start..end].iter_mut().zip(coverage) {
            *pixel = mix(colors.0, colors.1, alpha);
        }
    }
}

fn paint_bitmap(buffer: &mut [u32], stride: usize, rect: Rect, character: char, color: u32) {
    let pattern: [u8; 7] = match character.to_ascii_uppercase() {
        'A' => [14, 17, 17, 31, 17, 17, 17],
        'C' => [14, 17, 16, 16, 16, 17, 14],
        'E' => [31, 16, 16, 30, 16, 16, 31],
        'L' => [16, 16, 16, 16, 16, 16, 31],
        'N' => [17, 25, 21, 19, 17, 17, 17],
        'O' => [14, 17, 17, 17, 17, 17, 14],
        'P' => [30, 17, 17, 30, 16, 16, 16],
        'R' => [30, 17, 17, 30, 20, 18, 17],
        'S' => [15, 16, 16, 14, 1, 1, 30],
        'T' => [31, 4, 4, 4, 4, 4, 4],
        'Y' => [17, 17, 10, 4, 4, 4, 4],
        _ => [0; 7],
    };

    let scale = (rect.w / 5).min(rect.h / 7).max(1);
    let x = rect.x + (rect.w - 5 * scale) / 2;
    let y = rect.y + (rect.h - 7 * scale) / 2;

    for (row, bits) in pattern.into_iter().enumerate() {
        for col in 0..5 {
            if bits & (1 << (4 - col)) != 0 {
                fill(
                    buffer,
                    stride,
                    Rect {
                        x: x + col * scale,
                        y: y + row * scale,
                        w: scale,
                        h: scale,
                    },
                    color,
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn menu(copy_enabled: bool) -> ContextMenu {
        ContextMenu::new(
            PhysicalPosition::new(399.0, 239.0),
            PhysicalSize::new(400, 240),
            CellMetrics::DEFAULT,
            copy_enabled,
            (
                Rgb8::new(21, 21, 33),
                Rgb8::new(255, 255, 255),
                Rgb8::new(196, 167, 231),
            ),
        )
        .unwrap()
    }

    fn item(menu: &ContextMenu, row: usize) -> PhysicalPosition<f64> {
        PhysicalPosition::new(
            (menu.rect.x + 5) as f64,
            (menu.rect.y + 5 + row * menu.row_height) as f64,
        )
    }

    #[test]
    fn menu_stays_inside_window() {
        let menu = menu(true);
        assert!(menu.rect.x + menu.rect.w <= 400);
        assert!(menu.rect.y + menu.rect.h <= 240);
    }

    #[test]
    fn menu_hit_testing_and_disabled_copy() {
        let disabled = menu(false);
        assert_eq!(disabled.action_at(item(&disabled, 0)), None);
        assert_eq!(
            disabled.action_at(item(&disabled, 1)),
            Some(MenuAction::Paste),
        );
        assert_eq!(
            disabled.action_at(item(&disabled, 2)),
            Some(MenuAction::SelectScreen),
        );
        assert_eq!(disabled.action_at(PhysicalPosition::new(0.0, 0.0)), None,);

        let enabled = menu(true);
        assert_eq!(enabled.action_at(item(&enabled, 0)), Some(MenuAction::Copy),);
    }

    #[test]
    fn menu_hover_only_redraws_on_change() {
        let mut menu = menu(true);
        let point = item(&menu, 1);

        assert!(menu.hover(Some(point)));
        assert!(!menu.hover(Some(point)));
        assert!(menu.hover(None));
    }

    #[test]
    fn menu_overlay_preserves_outside_pixels() {
        let menu = menu(true);
        let mut buffer = vec![0x00112233; 400 * 240];

        menu.paint(&mut buffer, 400, None);

        assert_eq!(buffer[0], 0x00112233);
        assert_ne!(buffer[menu.rect.y * 400 + menu.rect.x], 0x00112233,);
        assert!(buffer.contains(&0x00ffffff));
    }
}
