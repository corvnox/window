// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab strip geometry structures and hit-testing.

use crate::panes::Rect;

/// One tab's physical-pixel rectangles inside the strip.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TabSlotGeometry {
    /// Full-height clickable slot.
    pub slot: Rect,
    /// Painted rounded pill.
    pub pill: Rect,
    /// Available title text rectangle.
    pub text: Rect,
    /// Close button rectangle when enabled and wide enough.
    pub close: Option<Rect>,
    /// Whether this slot is the active tab.
    pub active: bool,
}

/// Shared physical-pixel geometry for the whole tab strip.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TabBarGeometry {
    /// Tab strip rectangle.
    pub bar: Rect,
    /// One slot per tab, in tab order.
    pub slots: Vec<TabSlotGeometry>,
    /// New-tab button rectangle when shown.
    pub new_button: Option<Rect>,
    /// Top of the tab pills in window pixels.
    pub pill_top: u32,
    /// Height of the tab pills in window pixels.
    pub pill_height: u32,
}

/// Result of hit-testing a point against the tab strip.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TabBarHit {
    /// The new-tab button.
    NewTab,
    /// A tab's close button.
    Close(usize),
    /// A tab slot (activates the tab).
    Tab(usize),
}

impl TabBarGeometry {
    /// Hit-tests a window-space point against buttons, close icons and slots.
    #[must_use]
    pub fn hit(&self, x: f64, y: f64) -> Option<TabBarHit> {
        if self
            .new_button
            .is_some_and(|rect| rect.contains_point(x, y))
        {
            return Some(TabBarHit::NewTab);
        }
        for (index, slot) in self.slots.iter().enumerate() {
            if slot.close.is_some_and(|rect| rect.contains_point(x, y)) {
                return Some(TabBarHit::Close(index));
            }
        }
        self.slots
            .iter()
            .enumerate()
            .find(|(_, slot)| slot.slot.contains_point(x, y))
            .map(|(index, _)| TabBarHit::Tab(index))
    }
}
