// SPDX-License-Identifier: GPL-3.0-or-later

//! Titlebar geometry storage and queries.

use super::super::buttons::TitlebarButton;
use super::super::hit::TitlebarHit;
use crate::panes::Rect;

/// Physical-pixel geometry of the custom titlebar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TitlebarGeometry {
    pub(super) rect: Rect,
    pub(super) buttons: [(TitlebarButton, Rect); 3],
    pub(super) title: Rect,
    pub(super) drag: Rect,
}

impl TitlebarGeometry {
    /// Full titlebar strip rectangle.
    #[must_use]
    pub const fn rect(&self) -> Rect {
        self.rect
    }

    /// Rectangle of one window control button.
    #[must_use]
    pub fn button_rect(&self, button: TitlebarButton) -> Rect {
        self.buttons
            .iter()
            .find(|(candidate, _)| *candidate == button)
            .map(|(_, rect)| *rect)
            .unwrap_or(Rect::new(self.rect.x, self.rect.y, 0, 0))
    }

    /// Every button with its rectangle.
    #[must_use]
    pub const fn buttons(&self) -> [(TitlebarButton, Rect); 3] {
        self.buttons
    }

    /// Title text area.
    #[must_use]
    pub const fn title_rect(&self) -> Rect {
        self.title
    }

    /// Draggable area (in addition to the title rect).
    #[must_use]
    pub const fn drag_rect(&self) -> Rect {
        self.drag
    }

    /// Whether the titlebar covers window point `(x, y)`.
    #[must_use]
    pub fn contains(&self, x: f64, y: f64) -> bool {
        self.rect.contains_point(x, y)
    }

    /// Hit-tests window point `(x, y)`.
    #[must_use]
    pub fn hit(&self, x: f64, y: f64) -> TitlebarHit {
        if !self.rect.contains_point(x, y) {
            return TitlebarHit::Outside;
        }
        for (button, rect) in self.buttons {
            if rect.contains_point(x, y) {
                return TitlebarHit::Button(button);
            }
        }
        TitlebarHit::Drag
    }
}
