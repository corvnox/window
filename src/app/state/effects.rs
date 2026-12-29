// SPDX-License-Identifier: GPL-3.0-or-later

//! Cursor trail tracking, effect frame construction and scheduling helpers.
//!
//! Cursor rectangles are derived from the active pane's terminal cursor cell
//! in window pixels and converted to top-left-origin UV edges
//! `[min_x, max_x, max_y, min_y]`, matching the `x-trail` shader contract.
//! The trail tracker keeps the current and previous edges plus a monotonic
//! change timestamp in seconds (`<= 0` disables the trail effect).

use std::time::{Duration, Instant};

use corvnox_render::{CellMetrics, FrameView as RenderFrameView, KernelView, Rgb8};

use crate::effects::{EffectEvent, EffectFrame, srgb8_to_linear};
use crate::panes::Rect;

use super::AppState;

/// Combines the base event-loop wake deadline with the effects scheduler
/// deadline. Returns `(wake, redraw)`; `redraw` is `true` when an effects
/// deadline is due now and a redraw must be requested. Without effects the
/// base deadline is returned unchanged, so idle loops do not spin at the
/// animation step rate.
pub(crate) fn next_effects_wake(
    now: Instant,
    base: Instant,
    deadline: Option<Instant>,
) -> (Instant, bool) {
    let mut wake = base;
    let mut redraw = false;
    if let Some(deadline) = deadline {
        if deadline <= now {
            redraw = true;
            let retry = now + Duration::from_millis(1);
            if retry < wake {
                wake = retry;
            }
        } else if deadline < wake {
            wake = deadline;
        }
    }
    (wake, redraw)
}

/// Tracks the active cursor trail rectangle across frames.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct CursorTrailTracker {
    edge: Option<[f32; 4]>,
    prev_edge: Option<[f32; 4]>,
    change_time: f32,
    initialized: bool,
}

impl CursorTrailTracker {
    /// Clears all trail state (config reload, disable or pane change).
    pub(crate) fn clear(&mut self) {
        *self = Self::default();
    }

    /// Updates the current cursor edge (or `None` when the cursor is hidden).
    ///
    /// Returns `true` when the cursor moved/changed and an
    /// `EffectEvent::CursorTrailMove` should be emitted.
    pub(crate) fn update(&mut self, edge: Option<[f32; 4]>, now_seconds: f32) -> bool {
        let had_state = self.initialized;
        self.initialized = true;
        let changed = match (self.edge, edge) {
            (Some(old), Some(new)) => !edges_equal(old, new),
            (None, Some(_)) | (Some(_), None) => true,
            (None, None) => false,
        };
        if !changed {
            return false;
        }
        let Some(new_edge) = edge else {
            self.edge = None;
            self.prev_edge = None;
            return false;
        };
        let previous = self.edge;
        self.prev_edge = previous;
        self.edge = Some(new_edge);
        if !had_state {
            return false;
        }
        self.change_time = if now_seconds.is_finite() && now_seconds > 0.0 {
            now_seconds
        } else {
            self.change_time.max(0.000_001)
        };
        true
    }

    /// Current cursor edge in UV `[min_x, max_x, max_y, min_y]`.
    pub(crate) const fn edge(&self) -> Option<[f32; 4]> {
        self.edge
    }

    /// Previous cursor edge in UV `[min_x, max_x, max_y, min_y]`.
    pub(crate) const fn prev_edge(&self) -> Option<[f32; 4]> {
        self.prev_edge
    }

    /// Monotonic trail change timestamp in seconds (`0` while inactive).
    pub(crate) const fn change_time(&self) -> f32 {
        self.change_time
    }
}

fn edges_equal(a: [f32; 4], b: [f32; 4]) -> bool {
    a.iter()
        .zip(b.iter())
        .all(|(left, right)| (left - right).abs() <= 1.0e-6)
}

/// Computes the painted cursor rectangle in window pixels for a cell.
///
/// `frame` is the destination rectangle of the pane surface in window pixels
/// (already including chrome, pane, gap and border offsets). The rectangle is
/// clipped to `frame` and `None` is returned when nothing remains visible.
pub(crate) fn cursor_cell_rect(
    frame: Rect,
    metrics: CellMetrics,
    row: usize,
    col: usize,
    style: u8,
) -> Option<Rect> {
    let row = u32::try_from(row).ok()?;
    let col = u32::try_from(col).ok()?;
    let cell_x = col.checked_mul(metrics.cell_width())?;
    let cell_y = row.checked_mul(metrics.cell_height())?;
    let x = frame
        .x
        .checked_add(metrics.padding())?
        .checked_add(cell_x)?;
    let y = frame
        .y
        .checked_add(metrics.padding())?
        .checked_add(cell_y)?;
    let width = metrics.cell_width();
    let height = metrics.cell_height();
    let rect = match style {
        3 | 4 => {
            let line_height = if height > 1 { 2 } else { 1 };
            Rect::new(
                x,
                y.saturating_add(height.saturating_sub(line_height)),
                width,
                line_height,
            )
        }
        5 | 6 => {
            let bar_width = if width >= 4 { 2 } else { 1 };
            Rect::new(x, y, bar_width, height)
        }
        _ => Rect::new(x, y, width, height),
    };
    clip_rect(rect, frame)
}

fn clip_rect(rect: Rect, frame: Rect) -> Option<Rect> {
    let frame_x1 = frame.x.checked_add(frame.width)?;
    let frame_y1 = frame.y.checked_add(frame.height)?;
    let rect_x1 = rect.x.checked_add(rect.width)?;
    let rect_y1 = rect.y.checked_add(rect.height)?;
    let x0 = rect.x.max(frame.x);
    let y0 = rect.y.max(frame.y);
    let x1 = rect_x1.min(frame_x1);
    let y1 = rect_y1.min(frame_y1);
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    Some(Rect::new(x0, y0, x1 - x0, y1 - y0))
}

/// Converts a window-pixel rectangle to UV edges
/// `[min_x, max_x, max_y, min_y]` with a top-left origin.
pub(crate) fn rect_to_uv_edges(
    rect: Rect,
    window_width: u32,
    window_height: u32,
) -> Option<[f32; 4]> {
    if window_width == 0 || window_height == 0 || rect.width == 0 || rect.height == 0 {
        return None;
    }
    let width = f64::from(window_width);
    let height = f64::from(window_height);
    let x0 = (f64::from(rect.x) / width).clamp(0.0, 1.0);
    let x1 = ((f64::from(rect.x) + f64::from(rect.width)) / width).clamp(0.0, 1.0);
    let y0 = (f64::from(rect.y) / height).clamp(0.0, 1.0);
    let y1 = ((f64::from(rect.y) + f64::from(rect.height)) / height).clamp(0.0, 1.0);
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    Some([x0 as f32, x1 as f32, y1 as f32, y0 as f32])
}

/// Parses a `user:<name>` effect event name.
pub(crate) fn user_effect_event(name: &str) -> Option<EffectEvent> {
    let token = format!("user:{name}");
    EffectEvent::parse(&token).ok()
}

fn color_to_linear(color: Rgb8, alpha: f32) -> [f32; 4] {
    srgb8_to_linear([color.r, color.g, color.b], alpha)
}

impl AppState {
    /// Monotonic effects clock `(milliseconds, seconds)` since state creation.
    pub(super) fn effects_now(&self) -> (u64, f32) {
        let elapsed = self.effect_epoch.elapsed();
        let millis = u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX);
        (millis, elapsed.as_secs_f32())
    }

    /// Emits an animation event to the loaded effect chain.
    pub(super) fn emit_effect_event(&mut self, event: &EffectEvent) {
        if !self.gpu.has_effects() {
            return;
        }
        let (now_ms, _) = self.effects_now();
        self.gpu.effects_event(now_ms, event);
    }

    /// Emits `user:<name>` to the effect chain, returning `false` for invalid
    /// names or when effects are not loaded.
    pub fn emit_user_effect_event(&mut self, name: &str) -> bool {
        let Some(event) = user_effect_event(name) else {
            return false;
        };
        if !self.gpu.has_effects() {
            return false;
        }
        self.emit_effect_event(&event);
        true
    }

    /// Whether any effect animation group is currently active.
    #[must_use]
    pub fn effects_active(&self) -> bool {
        self.gpu.effects_active()
    }

    /// Next instant at which the effect scheduler needs a frame.
    #[must_use]
    pub fn effects_deadline(&self) -> Option<Instant> {
        let millis = self.gpu.effects_deadline_ms()?;
        self.effect_epoch.checked_add(Duration::from_millis(millis))
    }

    /// Builds the per-frame effect inputs from current cursor/trail state.
    pub(super) fn build_effect_frame(&self, now_ms: u64, now_seconds: f32) -> EffectFrame {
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
    pub(super) fn active_cursor_trail_edge(&self) -> Option<[f32; 4]> {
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
    pub(super) fn update_cursor_trail(&mut self, now_ms: u64, now_seconds: f32) -> bool {
        let edge = self.active_cursor_trail_edge();
        if !self.cursor_trail.update(edge, now_seconds) {
            return false;
        }
        self.gpu
            .effects_event(now_ms, &EffectEvent::CursorTrailMove);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use corvnox_types::CellPos;

    fn metrics() -> CellMetrics {
        CellMetrics::new(8, 16, 2).expect("metrics")
    }

    #[test]
    fn cursor_cell_rect_includes_chrome_frame_and_padding() {
        let frame = Rect::new(12, 48, 400, 300);
        let block = cursor_cell_rect(frame, metrics(), 2, 3, 0).expect("block");
        assert_eq!(block, Rect::new(12 + 2 + 24, 48 + 2 + 32, 8, 16));

        let underline = cursor_cell_rect(frame, metrics(), 0, 0, 3).expect("underline");
        assert_eq!(
            underline,
            Rect::new(12 + 2, 48 + 2 + 14, 8, 2),
            "underline sits at the cell bottom"
        );

        let bar = cursor_cell_rect(frame, metrics(), 0, 0, 5).expect("bar");
        assert_eq!(bar, Rect::new(12 + 2, 48 + 2, 2, 16));
    }

    #[test]
    fn cursor_cell_rect_clips_to_frame_and_rejects_off_screen_cells() {
        let frame = Rect::new(10, 20, 20, 20);
        let clipped = cursor_cell_rect(frame, metrics(), 0, 2, 0).expect("clipped");
        assert_eq!(clipped, Rect::new(10 + 2 + 16, 20 + 2, 2, 16));
        assert!(cursor_cell_rect(frame, metrics(), 0, 3, 0).is_none());
        assert!(cursor_cell_rect(Rect::new(0, 0, 0, 10), metrics(), 0, 0, 0).is_none());
        let huge = cursor_cell_rect(frame, metrics(), usize::MAX, usize::MAX, 0);
        assert!(huge.is_none());
    }

    #[test]
    fn rect_to_uv_edges_uses_top_left_origin_and_xyzw_order() {
        let rect = Rect::new(400, 300, 40, 80);
        let edges = rect_to_uv_edges(rect, 800, 600).expect("edges");
        assert!((edges[0] - 0.5).abs() < 1.0e-6, "min_x");
        assert!((edges[1] - 0.55).abs() < 1.0e-6, "max_x");
        assert!((edges[2] - 0.633_333).abs() < 1.0e-5, "max_y");
        assert!((edges[3] - 0.5).abs() < 1.0e-6, "min_y");
        assert!(rect_to_uv_edges(Rect::new(0, 0, 10, 10), 0, 600).is_none());
        assert!(rect_to_uv_edges(Rect::new(0, 0, 0, 10), 800, 600).is_none());
        assert!(rect_to_uv_edges(Rect::new(900, 700, 10, 10), 800, 600).is_none());
    }

    #[test]
    fn tracker_emits_move_only_after_initial_edge_and_updates_history() {
        let mut tracker = CursorTrailTracker::default();
        assert!(!tracker.update(Some([0.1, 0.2, 0.3, 0.1]), 0.5));
        assert_eq!(
            tracker.change_time(),
            0.0,
            "first edge only seeds the track"
        );
        assert!(!tracker.update(Some([0.1, 0.2, 0.3, 0.1]), 1.0));
        assert!(tracker.update(Some([0.2, 0.3, 0.4, 0.2]), 1.25));
        assert_eq!(tracker.edge(), Some([0.2, 0.3, 0.4, 0.2]));
        assert_eq!(tracker.prev_edge(), Some([0.1, 0.2, 0.3, 0.1]));
        assert!((tracker.change_time() - 1.25).abs() < 1.0e-6);

        assert!(tracker.update(Some([0.25, 0.35, 0.45, 0.25]), 1.5));
        assert_eq!(tracker.prev_edge(), Some([0.2, 0.3, 0.4, 0.2]));
        assert!((tracker.change_time() - 1.5).abs() < 1.0e-6);
    }

    #[test]
    fn tracker_hides_without_event_and_reemits_when_visible_again() {
        let mut tracker = CursorTrailTracker::default();
        tracker.update(Some([0.1, 0.2, 0.3, 0.1]), 0.5);
        tracker.update(Some([0.2, 0.3, 0.4, 0.2]), 1.0);
        assert!(!tracker.update(None, 1.5));
        assert_eq!(tracker.edge(), None);
        assert_eq!(tracker.prev_edge(), None);
        assert!(tracker.update(Some([0.3, 0.4, 0.5, 0.3]), 2.0));
        assert_eq!(tracker.edge(), Some([0.3, 0.4, 0.5, 0.3]));
        assert_eq!(tracker.prev_edge(), None);
        assert!((tracker.change_time() - 2.0).abs() < 1.0e-6);
    }

    #[test]
    fn tracker_clear_resets_state_and_sanitizes_clock() {
        let mut tracker = CursorTrailTracker::default();
        tracker.update(Some([0.1, 0.2, 0.3, 0.1]), 0.0);
        let moved = tracker.update(Some([0.2, 0.3, 0.4, 0.2]), -1.0);
        assert!(moved);
        assert!(tracker.change_time() > 0.0);
        tracker.clear();
        assert_eq!(tracker, CursorTrailTracker::default());
        assert_eq!(tracker.change_time(), 0.0);
    }

    #[test]
    fn effects_wake_keeps_idle_loop_and_honors_future_and_due_deadlines() {
        let now = Instant::now();
        let base = now + Duration::from_millis(500);
        let (wake, redraw) = next_effects_wake(now, base, None);
        assert_eq!(wake, base, "no effects must keep the normal idle wake");
        assert!(!redraw);

        let future = now + Duration::from_millis(8);
        let (wake, redraw) = next_effects_wake(now, base, Some(future));
        assert_eq!(wake, future, "future animation step becomes the wake");
        assert!(!redraw);

        let later = now + Duration::from_millis(40);
        let base_soon = now + Duration::from_millis(2);
        let (wake, redraw) = next_effects_wake(now, base_soon, Some(later));
        assert_eq!(wake, base_soon, "an imminent reload is never delayed");
        assert!(!redraw);

        let due = now;
        let (wake, redraw) = next_effects_wake(now, base, Some(due));
        assert!(redraw, "a due animation step requests a redraw");
        assert_eq!(wake, now + Duration::from_millis(1));
    }

    #[test]
    fn user_event_names_validate_and_emit_payload() {
        assert_eq!(
            user_effect_event("demo"),
            Some(EffectEvent::User("demo".to_owned()))
        );
        assert_eq!(
            user_effect_event("demo.event-2"),
            Some(EffectEvent::User("demo.event-2".to_owned()))
        );
        assert!(user_effect_event("").is_none());
        assert!(user_effect_event("bad name").is_none());
        assert!(user_effect_event("../escape").is_none());
    }

    #[test]
    fn cursor_view_position_and_style_feed_rect_conversion() {
        // Pure check mirroring active_cursor_trail_edge: a 800x600 window with
        // a pane inner rect offset by chrome places the cursor cell in UV.
        let inner = Rect::new(10, 40, 780, 550);
        let rect = cursor_cell_rect(inner, metrics(), 2, 3, 0).expect("rect");
        let edges = rect_to_uv_edges(rect, 800, 600).expect("edges");
        assert!((edges[0] - (10.0 + 2.0 + 24.0) / 800.0).abs() < 1.0e-6);
        assert!((edges[1] - (10.0 + 2.0 + 32.0) / 800.0).abs() < 1.0e-6);
        assert!((edges[2] - (40.0 + 2.0 + 32.0 + 16.0) / 600.0).abs() < 1.0e-6);
        assert!((edges[3] - (40.0 + 2.0 + 32.0) / 600.0).abs() < 1.0e-6);
        // CursorView struct sanity used by the app state path.
        let cursor =
            corvnox_render::CursorView::new(CellPos::new(2, 3), 0, Rgb8::new(1, 2, 3), true);
        assert_eq!(cursor.position, CellPos::new(2, 3));
    }
}
