// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-frame effect input construction and cursor trail updates.

use corvnox_render::{FrameView, KernelView};

use crate::app::state::AppState;
use crate::effects::{EffectEvent, EffectFrame};

use super::event::color_to_linear;
use super::geometry::{cursor_cell_rect, rect_to_uv_edges};

impl AppState {
    /// Builds the per-frame effect inputs from current cursor/trail state.
    pub(crate) fn build_effect_frame(&self, now_ms: u64, now_seconds: f32) -> EffectFrame {
        let mouse_x = if self.cursor.x.is_finite() {
            self.cursor.x as f32
        } else {
            0.0
        };
        let mouse_y = if self.cursor.y.is_finite() {
            self.cursor.y as f32
        } else {
            0.0
        };
        EffectFrame {
            now_ms,
            timestamp: now_seconds,
            cursor_color: color_to_linear(self.ui_theme.cursor, 1.0),
            cursor_trail_color: color_to_linear(self.ui_theme.focus, 0.9),
            cursor_trail_edge: self.cursor_trail.edge().unwrap_or([0.0; 4]),
            cursor_trail_prev_edge: self.cursor_trail.prev_edge().unwrap_or([0.0; 4]),
            cursor_trail_change_time: self.cursor_trail.change_time(),
            mouse_pos: [mouse_x, mouse_y],
        }
    }

    /// Window-UV rectangle of the active pane cursor, or `None` when hidden,
    /// scrolled back or off-screen.
    pub(crate) fn active_cursor_trail_edge(&self) -> Option<[f32; 4]> {
        let size = self.window.inner_size();
        let tab = self.active_tab();
        let active = tab.layout.active();
        let session = tab.sessions.get(&active)?;
        if tab.scroll_offset(active) > 0 {
            return None;
        }
        let terminal = session.pane().terminal();
        let view = KernelView::from_terminal(terminal);
        let cursor = view.cursor();
        if !cursor.visible {
            return None;
        }
        if cursor.position.row >= view.rows() || cursor.position.col >= view.cols() {
            return None;
        }
        let frame = self.active_pane_inner_rect()?;
        let metrics = self.metrics;
        let rect = cursor_cell_rect(
            frame,
            metrics,
            cursor.position.row,
            cursor.position.col,
            cursor.style,
        )?;
        rect_to_uv_edges(rect, size.width, size.height)
    }

    /// Updates the trail tracker and emits `CursorTrailMove` on changes.
    pub(crate) fn update_cursor_trail(&mut self, now_ms: u64, now_seconds: f32) -> bool {
        let edge = self.active_cursor_trail_edge();
        if !self.cursor_trail.update(edge, now_seconds) {
            return false;
        }
        self.gpu
            .effects_event(now_ms, &EffectEvent::CursorTrailMove);
        true
    }
}
