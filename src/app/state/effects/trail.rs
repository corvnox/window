// SPDX-License-Identifier: GPL-3.0-or-later

//! Cursor trail tracking across frames.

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
