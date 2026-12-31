// SPDX-License-Identifier: GPL-3.0-or-later

//! Search match results and viewport location.

use corvnox_kernel::Screen;

pub(super) type Point = (usize, usize);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SearchMatch {
    pub(crate) start: Point,
    pub(crate) end: Point,
}

impl SearchMatch {
    pub(super) fn locate(self, screen: &Screen) -> Option<usize> {
        let size = screen.size();
        let limit = screen.scrollback_len();
        let total = limit.saturating_add(size.rows);

        if screen.alt_active()
            || size.rows == 0
            || size.cols == 0
            || self.start.0 >= total
            || self.end.0 >= total
            || self.start.1 >= size.cols
            || self.end.1 >= size.cols
        {
            return None;
        }

        let desired_top = self.start.0.saturating_sub(size.rows / 2);
        Some(limit.saturating_sub(desired_top))
    }
}

#[derive(Default)]
pub(crate) struct SearchResults {
    pub(crate) matches: Vec<SearchMatch>,
    pub(crate) total: usize,
}
