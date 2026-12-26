// SPDX-License-Identifier: GPL-3.0-or-later

//! Visual tab strip geometry.

/// One tab slot in window pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TabVisual {
    /// X coordinate.
    pub x: u32,
    /// Y coordinate.
    pub y: u32,
    /// Tab width.
    pub width: u32,
    /// Tab height.
    pub height: u32,
    /// Whether this is the active tab.
    pub active: bool,
}

/// Lays out tab slots from the left edge; width is capped per tab.
#[must_use]
pub fn layout_tabs(
    window_width: u32,
    count: usize,
    active: usize,
    max_tab_width: u32,
    height: u32,
) -> Vec<TabVisual> {
    if count == 0 || window_width == 0 || height == 0 {
        return Vec::new();
    }
    let slot = (window_width / count as u32)
        .min(max_tab_width.max(1))
        .max(1);
    (0..count)
        .map(|index| TabVisual {
            x: (index as u32).saturating_mul(slot),
            y: 0,
            width: slot,
            height,
            active: index == active,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lays_out_tabs_until_window_edge() {
        let tabs = layout_tabs(800, 3, 1, 180, 28);
        assert_eq!(tabs.len(), 3);
        assert!(tabs[1].active);
        assert_eq!((tabs[0].x, tabs[0].width, tabs[0].height), (0, 180, 28));
        assert_eq!(tabs[2].x, 360);
        assert!(layout_tabs(800, 0, 0, 180, 28).is_empty());
    }
}
