// SPDX-License-Identifier: GPL-3.0-or-later

//! Skin-driven titlebar geometry construction.

use corvnox_skins::{
    SkinDefinition, SkinId, button_rects, titlebar_drag_rect, titlebar_title_rect,
};

use super::super::buttons::TitlebarButton;
use super::state::TitlebarGeometry;
use crate::panes::Rect;

impl TitlebarGeometry {
    /// Builds geometry for a built-in skin at `y` offset (menu bar above) and
    /// DPI `scale`, with controls placed on the skin's configured side.
    #[must_use]
    pub fn from_skin(
        window_width: u32,
        titlebar_height: u32,
        y: u32,
        skin: SkinId,
        scale: f64,
    ) -> Option<Self> {
        Self::from_definition(
            window_width,
            titlebar_height,
            y,
            &SkinDefinition::from(skin),
            scale,
        )
    }

    /// Builds geometry for a built-in or custom [`SkinDefinition`] at `y`
    /// offset (menu bar above) and DPI `scale`.
    ///
    /// Uses the definition's titlebar controls and shared `corvnox_skins`
    /// button/region layout helpers.
    #[must_use]
    pub fn from_definition(
        window_width: u32,
        titlebar_height: u32,
        y: u32,
        definition: &SkinDefinition,
        scale: f64,
    ) -> Option<Self> {
        if window_width == 0 || titlebar_height == 0 {
            return None;
        }
        let controls = definition.titlebar.controls;
        let mut buttons = [(TitlebarButton::Minimize, Rect::new(0, y, 0, 0)); 3];
        for (slot, (button, rect)) in
            buttons
                .iter_mut()
                .zip(button_rects(window_width, titlebar_height, controls, scale))
        {
            *slot = (
                TitlebarButton::from_skin(button),
                Rect::new(rect.x, rect.y.saturating_add(y), rect.width, rect.height),
            );
        }
        let title = titlebar_title_rect(window_width, titlebar_height, controls, scale);
        let drag = titlebar_drag_rect(window_width, titlebar_height, controls, scale);
        Some(Self {
            rect: Rect::new(0, y, window_width, titlebar_height),
            buttons,
            title: Rect::new(
                title.x,
                title.y.saturating_add(y),
                title.width,
                title.height,
            ),
            drag: Rect::new(drag.x, drag.y.saturating_add(y), drag.width, drag.height),
        })
    }
}
