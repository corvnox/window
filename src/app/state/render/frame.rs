// SPDX-License-Identifier: GPL-3.0-or-later

//! Application frame rendering and presentation entry point.

use crate::app::state::AppState;
use crate::effects::EffectFrame;
use crate::error::WindowError;

use super::views::build_views;

impl AppState {
    /// Renders chrome + all visible panes of the active tab and presents with wgpu.
    pub fn render(&mut self) -> Result<(), WindowError> {
        let options = crate::app::state::config::render_options(&self.config);
        if self.renderer.options() != options {
            self.renderer.set_options(options);
            self.invalidate_all_panes();
        }
        let size = self.window.inner_size();
        let content = self.chrome.content_rect(size.width, size.height);
        let panes = self.pane_items(content);
        let selection = self.active_selection();
        let cursor_phase = self.cursor_blink_phase();
        let force_cursor = self.cursor_animation_active();
        let rendered = self.render_pane_surfaces(&panes, selection, cursor_phase, force_cursor)?;
        let canvas_dirty = self.ensure_chrome_canvas(size.width, size.height, &panes);
        let effect_frame = if self.gpu.has_effects() {
            let (now_ms, now_seconds) = self.effects_now();
            self.update_cursor_trail(now_ms, now_seconds);
            self.build_effect_frame(now_ms, now_seconds)
        } else {
            EffectFrame::default()
        };
        let views = build_views(
            &self.tabs[self.active],
            self.chrome_canvas.as_ref(),
            &panes,
            &rendered,
            size.width,
            size.height,
            canvas_dirty,
        );
        self.gpu.set_background_color(self.ui_theme.background);
        self.gpu.present_views_with_frame(&views, &effect_frame)?;
        self.frames = self.frames.saturating_add(1);
        self.dirty = false;
        if self.smoke && self.frames >= 2 && self.smoke_seen {
            println!("WINDOW_SMOKE_OK frames={}", self.frames);
        }
        Ok(())
    }
}
