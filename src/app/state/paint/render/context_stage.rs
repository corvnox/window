// SPDX-License-Identifier: GPL-3.0-or-later

//! Context menu painting stage.

use crate::app::state::AppState;
use crate::ui::{Canvas, ContextMenuColors};

use super::super::palette::Palette;

impl AppState {
    pub(super) fn paint_context_stage(&mut self, canvas: &mut Canvas, colors: &Palette) {
        let context_menu = self.context_menu_model();
        let context_menu_hover = self.context_menu.and_then(|state| state.hovered);
        if let Some(context_menu) = context_menu {
            let menu_colors = ContextMenuColors {
                panel: colors.panel,
                foreground: colors.fg,
                muted: colors.muted,
                accent: colors.accent,
                shadow: colors.shadow,
                border: colors.hairline,
            };
            context_menu.paint(
                canvas,
                &mut self.ui_small,
                menu_colors,
                self.scale,
                context_menu_hover,
            );
        }
    }
}
