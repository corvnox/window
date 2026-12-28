// SPDX-License-Identifier: GPL-3.0-or-later

//! Desktop scrollback offset and fractional wheel accumulation.

#[derive(Default)]
pub(crate) struct Viewport {
    offset: usize,
    remainder: f64,
}

impl Viewport {
    pub(crate) fn offset(&self) -> usize {
        self.offset
    }

    pub(crate) fn set_offset(&mut self, offset: usize, limit: usize) -> bool {
        self.remainder = 0.0;
        let next = offset.min(limit);
        let changed = self.offset != next;
        self.offset = next;
        changed
    }

    pub(crate) fn reset(&mut self) -> bool {
        self.remainder = 0.0;
        core::mem::take(&mut self.offset) != 0
    }

    pub(crate) fn scroll(&mut self, delta: f64, limit: usize) -> bool {
        if limit == 0 {
            return self.reset();
        }

        if !delta.is_finite() {
            return false;
        }

        let before = self.offset;
        let total = self.remainder + delta;
        let whole = total.trunc();
        self.remainder = total - whole;

        if whole > 0.0 {
            self.offset = self.offset.saturating_add(whole as usize);
        } else if whole < 0.0 {
            self.offset = self.offset.saturating_sub((-whole) as usize);
        }

        self.offset = self.offset.min(limit);

        if (self.offset == 0 && self.remainder < 0.0)
            || (self.offset == limit && self.remainder > 0.0)
        {
            self.remainder = 0.0;
        }

        self.offset != before
    }

    pub(crate) fn update_output(&mut self, old_history: usize, new_history: usize, limit: usize) {
        if self.offset != 0 {
            self.offset = self
                .offset
                .saturating_add(new_history.saturating_sub(old_history))
                .min(limit);
        }

        if self.offset == 0 {
            self.remainder = 0.0;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn direct_offset_clamps_and_resets_remainder() {
        let mut viewport = Viewport::default();

        assert!(!viewport.scroll(0.75, 10));
        assert!(!viewport.set_offset(0, 10));
        assert!(!viewport.scroll(0.5, 10));

        assert!(viewport.set_offset(100, 10));
        assert_eq!(viewport.offset(), 10);
        assert!(viewport.set_offset(0, 10));
    }

    #[test]
    fn wheel_accumulates_and_clamps() {
        let mut viewport = Viewport::default();

        assert!(!viewport.scroll(0.5, 10));
        assert!(viewport.scroll(0.5, 10));
        assert_eq!(viewport.offset(), 1);

        assert!(viewport.scroll(100.0, 10));
        assert_eq!(viewport.offset(), 10);

        assert!(viewport.scroll(-100.0, 10));
        assert_eq!(viewport.offset(), 0);
    }

    #[test]
    fn output_preserves_history_position_when_possible() {
        let mut viewport = Viewport::default();
        viewport.scroll(2.0, 5);
        viewport.update_output(5, 7, 7);
        assert_eq!(viewport.offset(), 4);

        viewport.update_output(7, 7, 0);
        assert_eq!(viewport.offset(), 0);
    }
}
