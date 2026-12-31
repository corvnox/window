// SPDX-License-Identifier: GPL-3.0-or-later

//! Scrollbar pointer hit-testing and offset mapping.

use super::model::Scrollbar;

impl Scrollbar {
    /// Starts a drag when `(x, y)` lies on the scrollbar hit area.
    ///
    /// Returns the grab offset inside the thumb and an optional immediate jump
    /// when the press landed on the track outside the thumb.
    #[must_use]
    pub fn begin_drag(&self, x: f64, y: f64) -> Option<(f64, Option<usize>)> {
        if !x.is_finite()
            || !y.is_finite()
            || x < f64::from(self.x)
            || x >= f64::from(self.x + self.width)
            || y < f64::from(self.top)
            || y >= f64::from(self.top + self.height)
        {
            return None;
        }
        let local = y - f64::from(self.thumb_top);
        if local >= 0.0 && local < f64::from(self.thumb_height) {
            return Some((local, None));
        }
        let grab = f64::from(self.thumb_height) / 2.0;
        Some((grab, self.offset_at(y, grab)))
    }

    /// Maps a pointer `y` and thumb grab offset to a viewport offset.
    #[must_use]
    pub fn offset_at(&self, y: f64, grab: f64) -> Option<usize> {
        if !y.is_finite() || !grab.is_finite() || self.limit == 0 {
            return None;
        }
        let travel = self.height.checked_sub(self.thumb_height)?;
        if travel == 0 {
            return Some(0);
        }
        let position = (y - grab - f64::from(self.top))
            .round()
            .clamp(0.0, f64::from(travel)) as u32;
        let numerator = self.limit as u128 * u128::from(travel - position) + u128::from(travel) / 2;
        let offset = numerator / u128::from(travel);
        Some((offset as usize).min(self.limit))
    }
}
