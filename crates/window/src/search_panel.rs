// SPDX-License-Identifier: GPL-3.0-or-later

//! Themed search panel.

use corvnox_render::{CellMetrics, GlyphRasterizer, Rgb8};
use winit::dpi::{PhysicalPosition, PhysicalSize};

use crate::overlay::{Rect, fill, mix, pack, paint_text};
use crate::scrollbar::SCROLLBAR_WIDTH;
use crate::search::SearchState;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum SearchAction {
    Prev,
    Next,
    Close,
}

pub(crate) struct SearchPanel {
    rect: Rect,
    cw: usize,
    ch: usize,
    row_height: usize,
}

impl SearchPanel {
    pub(crate) fn new(
        size: PhysicalSize<u32>,
        metrics: CellMetrics,
        scrollbar: bool,
    ) -> Option<Self> {
        let gutter = if scrollbar { SCROLLBAR_WIDTH } else { 0 };
        let available = size.width.saturating_sub(gutter) as usize;

        let cw = metrics.cell_width().clamp(6, 12) as usize;
        let ch = metrics.cell_height().clamp(10, 24) as usize;
        let row_height = ch + 12;

        let w = available.checked_sub(16)?.min(480);
        let h = row_height * 2 + 2;

        if w < 340 || (size.height as usize) < h + 16 {
            return None;
        }

        Some(Self {
            rect: Rect {
                x: available - w - 8,
                y: 8,
                w,
                h,
            },
            cw,
            ch,
            row_height,
        })
    }

    fn buttons(&self) -> [(Rect, SearchAction, &'static str); 3] {
        let y = self.rect.y + 3 + self.row_height;
        let h = self.row_height - 4;
        let w = 4 * self.cw + 12;
        let close_w = 5 * self.cw + 12;

        let close = Rect {
            x: self.rect.x + self.rect.w - 8 - close_w,
            y,
            w: close_w,
            h,
        };

        let next = Rect {
            x: close.x - 6 - w,
            y,
            w,
            h,
        };

        let prev = Rect {
            x: next.x - 6 - w,
            y,
            w,
            h,
        };

        [
            (prev, SearchAction::Prev, "Prev"),
            (next, SearchAction::Next, "Next"),
            (close, SearchAction::Close, "Close"),
        ]
    }

    pub(crate) fn contains(&self, point: PhysicalPosition<f64>) -> bool {
        contains(self.rect, point)
    }

    pub(crate) fn action_at(&self, point: PhysicalPosition<f64>) -> Option<SearchAction> {
        self.buttons()
            .into_iter()
            .find(|(rect, _, _)| contains(*rect, point))
            .map(|(_, action, _)| action)
    }
}

fn contains(rect: Rect, point: PhysicalPosition<f64>) -> bool {
    point.x >= rect.x as f64
        && point.x < (rect.x + rect.w) as f64
        && point.y >= rect.y as f64
        && point.y < (rect.y + rect.h) as f64
}

pub(crate) struct SearchOverlay<'a> {
    pub(crate) panel: SearchPanel,
    pub(crate) state: &'a SearchState,
    pub(crate) pointer: Option<PhysicalPosition<f64>>,
    pub(crate) colors: (Rgb8, Rgb8, Rgb8),
}

impl SearchOverlay<'_> {
    pub(crate) fn paint(
        self,
        buffer: &mut [u32],
        stride: usize,
        mut font: Option<&mut dyn GlyphRasterizer>,
    ) {
        let panel = self.panel;
        let (bg, fg, accent) = self.colors;
        let bg = pack(bg);
        let fg = pack(fg);
        let accent = pack(accent);
        let surface = mix(bg, fg, 22);

        fill(buffer, stride, panel.rect, mix(bg, accent, 160));

        fill(
            buffer,
            stride,
            Rect {
                x: panel.rect.x + 1,
                y: panel.rect.y + 1,
                w: panel.rect.w - 2,
                h: panel.rect.h - 2,
            },
            surface,
        );

        let max = ((panel.rect.w - 20) / panel.cw).saturating_sub(7);
        let count = self.state.query().chars().count();

        let shown = if count > max {
            let tail: String = self
                .state
                .query()
                .chars()
                .skip(count - max.saturating_sub(3))
                .collect();

            format!("...{tail}")
        } else {
            self.state.query().to_owned()
        };

        let query = format!("Find: {shown}|");

        paint_text(
            buffer,
            stride,
            Rect {
                x: panel.rect.x + 10,
                y: panel.rect.y + 7,
                w: panel.cw,
                h: panel.ch,
            },
            &query,
            (surface, fg),
            &mut font,
        );

        let buttons = panel.buttons();
        let status_width = buttons[0].0.x.saturating_sub(panel.rect.x + 16);

        let status: String = self
            .state
            .status()
            .chars()
            .take(status_width / panel.cw)
            .collect();

        paint_text(
            buffer,
            stride,
            Rect {
                x: panel.rect.x + 10,
                y: panel.rect.y + panel.row_height + 7,
                w: panel.cw,
                h: panel.ch,
            },
            &status,
            (surface, accent),
            &mut font,
        );

        for (rect, _, label) in buttons {
            let hovered = self.pointer.is_some_and(|point| contains(rect, point));

            let button_bg = mix(surface, accent, if hovered { 95 } else { 40 });

            fill(buffer, stride, rect, button_bg);

            paint_text(
                buffer,
                stride,
                Rect {
                    x: rect.x + 6,
                    y: rect.y + 4,
                    w: panel.cw,
                    h: panel.ch,
                },
                label,
                (button_bg, fg),
                &mut font,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn panel() -> SearchPanel {
        SearchPanel::new(PhysicalSize::new(480, 300), CellMetrics::DEFAULT, true).unwrap()
    }

    #[test]
    fn search_panel_respects_scrollbar() {
        let panel = panel();

        assert!(panel.rect.x + panel.rect.w <= 480 - SCROLLBAR_WIDTH as usize,);
    }

    #[test]
    fn search_panel_detects_buttons() {
        let panel = panel();

        for (rect, action, _) in panel.buttons() {
            let point = PhysicalPosition::new((rect.x + 1) as f64, (rect.y + 1) as f64);

            assert!(panel.contains(point));
            assert_eq!(panel.action_at(point), Some(action));
        }

        assert!(!panel.contains(PhysicalPosition::new(0.0, 0.0)));
    }
}
