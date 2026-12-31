// SPDX-License-Identifier: GPL-3.0-or-later

//! Modal overlay painting stage (palette, settings, paste confirmation).

use crate::app::state::AppState;
use crate::app::state::notify_paint;
use crate::app::state::paste_paint;
use crate::ui::Canvas;

use super::super::overlays::{paint_palette_overlay, paint_settings_overlay};
use super::super::palette::Palette;

impl AppState {
    pub(super) fn paint_overlay_stage(
        &mut self,
        canvas: &mut Canvas,
        width: u32,
        height: u32,
        colors: &Palette,
        scale: f32,
    ) {
        if self.workspace.confirm.is_open() {
            let summary = self.workspace.confirm.summary().to_owned();
            notify_paint::paint_confirm_overlay(
                canvas,
                colors,
                &mut self.ui_font,
                &mut self.ui_small,
                width,
                height,
                &summary,
                scale,
            );
            return;
        }
        if self.workspace.notifications.is_visible() {
            let center = self.workspace.notifications.clone();
            notify_paint::paint_notifications_overlay(
                canvas,
                colors,
                &mut self.ui_font,
                &mut self.ui_small,
                width,
                height,
                &center,
                scale,
            );
            return;
        }
        if self.overlays.palette_open() {
            let palette = self.overlays.palette.clone();
            paint_palette_overlay(
                canvas,
                colors,
                &mut self.ui_font,
                &mut self.ui_small,
                width,
                height,
                &palette,
                scale,
            );
        } else if self.overlays.settings_open() {
            let settings = self.overlays.settings.clone();
            paint_settings_overlay(
                canvas,
                colors,
                &mut self.ui_font,
                &mut self.ui_small,
                width,
                height,
                &settings,
                scale,
            );
        } else if self.overlays.paste_open() {
            let paste = self.overlays.paste.clone();
            paste_paint::paint_paste_overlay(
                canvas,
                colors,
                &mut self.ui_font,
                &mut self.ui_small,
                width,
                height,
                &paste,
                scale,
            );
        }
    }
}
