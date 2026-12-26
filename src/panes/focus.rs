// SPDX-License-Identifier: GPL-3.0-or-later

//! Active-pane focus and stable in-order focus traversal.

use super::layout::{PaneError, PaneId, PaneLayout};

impl PaneLayout {
    /// Returns the currently active pane.
    #[must_use]
    pub const fn active(&self) -> PaneId {
        self.active
    }

    /// Sets the active pane if it belongs to the layout.
    pub fn set_active(&mut self, pane: PaneId) -> Result<(), PaneError> {
        if self.contains(pane) {
            self.active = pane;
            Ok(())
        } else {
            Err(PaneError::PaneNotFound(pane))
        }
    }

    /// Focuses the next pane in in-order order, wrapping around.
    ///
    /// Returns the new active pane; a single-pane layout is unchanged.
    pub fn focus_next(&mut self) -> PaneId {
        self.focus_step(true)
    }

    /// Focuses the previous pane in in-order order, wrapping around.
    ///
    /// Returns the new active pane; a single-pane layout is unchanged.
    pub fn focus_previous(&mut self) -> PaneId {
        self.focus_step(false)
    }

    fn focus_step(&mut self, forward: bool) -> PaneId {
        let order: Vec<PaneId> = self.panes().collect();
        let len = order.len();
        if len <= 1 {
            return self.active;
        }
        let position = order.iter().position(|id| *id == self.active).unwrap_or(0);
        let index = if forward {
            (position + 1) % len
        } else {
            (position + len - 1) % len
        };
        self.active = order.get(index).copied().unwrap_or(self.active);
        self.active
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panes::Axis;

    #[test]
    fn focus_cycles_in_stable_in_order() {
        let (a, b, c) = (PaneId::new(1), PaneId::new(2), PaneId::new(3));
        let mut layout = PaneLayout::new(a);
        layout.split(a, b, Axis::Horizontal, 0.5).expect("split");
        layout.split(a, c, Axis::Vertical, 0.5).expect("split");
        assert_eq!(layout.active(), a);
        assert_eq!(layout.focus_next(), c);
        assert_eq!(layout.focus_next(), b);
        assert_eq!(layout.focus_next(), a);
        assert_eq!(layout.focus_previous(), b);
        assert_eq!(layout.focus_previous(), c);
        assert_eq!(layout.focus_previous(), a);
        assert_eq!(layout.set_active(c), Ok(()));
        assert_eq!(layout.active(), c);
        assert_eq!(
            layout.set_active(PaneId::new(9)),
            Err(PaneError::PaneNotFound(PaneId::new(9)))
        );
        assert_eq!(layout.active(), c);
        let mut single = PaneLayout::new(a);
        assert_eq!(single.focus_next(), a);
        assert_eq!(single.focus_previous(), a);
    }
}
