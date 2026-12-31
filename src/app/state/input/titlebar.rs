// SPDX-License-Identifier: GPL-3.0-or-later

//! Custom titlebar geometry, hover tracking and double-click detection.

use std::time::{Duration, Instant};

use winit::dpi::PhysicalPosition;

use crate::app::state::AppState;
use crate::ui::{TitlebarGeometry, TitlebarHit};

const DOUBLE_CLICK_WINDOW: Duration = Duration::from_millis(400);
const DOUBLE_CLICK_DISTANCE: f64 = 6.0;

impl AppState {
    /// Titlebar hit geometry for the current window size, when drawn.
    pub(crate) fn titlebar_geometry(&self) -> Option<TitlebarGeometry> {
        let width = self.window.inner_size().width;
        TitlebarGeometry::from_definition(
            width,
            self.chrome.titlebar_height,
            self.chrome.menu_bar_height,
            &self.chrome.skin,
            self.scale,
        )
    }

    /// Whether the cursor point lies on the custom titlebar strip.
    #[must_use]
    pub(crate) fn titlebar_contains(&self, position: PhysicalPosition<f64>) -> bool {
        self.titlebar_geometry()
            .is_some_and(|geometry| geometry.contains(position.x, position.y))
    }

    /// Updates which titlebar button is hovered; marks the frame dirty on change.
    pub(crate) fn update_titlebar_hover(&mut self, position: PhysicalPosition<f64>) {
        let hovered = if self.overlays.is_open() {
            None
        } else {
            self.titlebar_geometry().and_then(|geometry| {
                match geometry.hit(position.x, position.y) {
                    TitlebarHit::Button(button) => Some(button),
                    TitlebarHit::Drag | TitlebarHit::Outside => None,
                }
            })
        };
        if hovered != self.titlebar_hover {
            self.titlebar_hover = hovered;
            self.dirty = true;
        }
    }
}

pub(super) fn is_double_click(
    previous: Option<(Instant, PhysicalPosition<f64>)>,
    now: Instant,
    position: PhysicalPosition<f64>,
) -> bool {
    let Some((when, then)) = previous else {
        return false;
    };
    if !position.x.is_finite() || !position.y.is_finite() {
        return false;
    }
    now.checked_duration_since(when)
        .is_some_and(|elapsed| elapsed <= DOUBLE_CLICK_WINDOW)
        && (position.x - then.x).abs() <= DOUBLE_CLICK_DISTANCE
        && (position.y - then.y).abs() <= DOUBLE_CLICK_DISTANCE
}
