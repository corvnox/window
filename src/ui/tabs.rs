// SPDX-License-Identifier: GPL-3.0-or-later

//! Visual tab strip geometry and hit-testing.

use corvnox_skins::{AccentPosition, TabSpec, TabStyle};

use crate::config::TabsConfig;
use crate::panes::Rect;

use super::{indicator_metrics, indicator_reserve};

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

/// Inputs shared by tab strip painting and mouse hit-testing.
#[derive(Clone, Debug)]
pub struct TabBarLayoutSpec {
    /// Full tab strip rectangle in window pixels.
    pub bar: Rect,
    /// Number of tabs to lay out.
    pub count: usize,
    /// Index of the active tab.
    pub active: usize,
    /// Maximum logical tab width from `[ui].tab_width`.
    pub max_tab_width: u32,
    /// `[ui.tabs]` configuration (padding and button visibility).
    pub tabs: TabsConfig,
    /// Active skin tab spec.
    pub tab_spec: TabSpec,
    /// `[ui].tab_indicator` override.
    pub indicator_override: Option<AccentPosition>,
    /// DPI scale factor.
    pub scale: f32,
    /// Height of the tab font in physical pixels.
    pub font_height: u32,
}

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

/// Corner radius in physical pixels for a tab shape style.
#[must_use]
pub fn tab_radius(style: TabStyle, scale: f32) -> f32 {
    match style {
        TabStyle::MacRounded => 7.0 * scale,
        TabStyle::ItermFlat => 5.0 * scale,
        TabStyle::KittyCompact => 6.0 * scale,
        TabStyle::WindowsSlanted => 5.0 * scale,
    }
    .max(2.5)
}

/// Computes the shared physical-pixel layout of the tab strip.
///
/// The new-tab button reserves space at the right edge when
/// `[ui.tabs].show_new_button` is enabled; tab slots use the remaining width
/// and never overlap it. Close buttons appear when both
/// `[ui.tabs].show_close_button` and `skin.tabs.show_close` are enabled.
#[must_use]
pub fn layout_tab_bar(spec: &TabBarLayoutSpec) -> TabBarGeometry {
    let bar = spec.bar;
    if bar.width == 0 || bar.height == 0 {
        return TabBarGeometry {
            bar,
            ..TabBarGeometry::default()
        };
    }
    let scale = if spec.scale.is_finite() && spec.scale > 0.0 {
        spec.scale
    } else {
        1.0
    };
    let indicator = spec.indicator_override.unwrap_or(spec.tab_spec.accent);
    let reserve = indicator_reserve(indicator, scale);
    let min_pill_h = spec
        .font_height
        .saturating_add(reserve)
        .max(scale_px(6, scale));
    let max_top_inset = bar.height.saturating_sub(min_pill_h) / 2;
    let top_inset = scale_px(spec.tabs.padding_y, scale).min(max_top_inset);
    let pill_top = bar.y.saturating_add(top_inset);
    let pill_height = bar
        .height
        .saturating_sub(top_inset.saturating_mul(2))
        .max(min_pill_h)
        .min(bar.height);
    let pad_x = scale_px(spec.tabs.padding_x, scale);
    let button_gap = scale_px(6, scale);
    let new_button =
        if spec.tabs.show_new_button && pill_height > 0 && bar.width > pad_x.saturating_mul(2) {
            let right = bar.x.saturating_add(bar.width).saturating_sub(pad_x);
            let x = right.saturating_sub(pill_height);
            (x >= bar.x.saturating_add(pad_x)).then_some(Rect::new(
                x,
                pill_top,
                pill_height,
                pill_height,
            ))
        } else {
            None
        };
    let content_right = match new_button {
        Some(button) => button.x.saturating_sub(bar.x).saturating_sub(button_gap),
        None => bar.width.saturating_sub(pad_x),
    };
    let usable = content_right.saturating_sub(pad_x);
    let mut layout_spec = spec.tab_spec;
    layout_spec.max_width = spec.max_tab_width;
    let skin_slots = if spec.count > 0 && usable > 0 {
        corvnox_skins::layout_tabs(
            usable,
            spec.count,
            spec.active,
            &layout_spec,
            bar.height,
            f64::from(scale),
        )
    } else {
        Vec::new()
    };
    let metrics = indicator_metrics(indicator, scale);
    let text_area_h = pill_height.saturating_sub(reserve);
    let (text_area_top, text_area_height) = match indicator {
        AccentPosition::Bottom => (pill_top, text_area_h),
        AccentPosition::Top => (pill_top.saturating_add(reserve), text_area_h),
        _ => (pill_top, pill_height),
    };
    let close_size = scale_px(20, scale).max(14).min(pill_height.max(1));
    let close_margin = scale_px(4, scale).max(2);
    let close_gap = scale_px(4, scale).max(2);
    let right_pad = scale_px(6, scale).max(2);
    let close_threshold = close_size
        .saturating_add(close_margin)
        .saturating_add(scale_px(8, scale).max(4));
    let show_close = spec.tabs.show_close_button && spec.tab_spec.show_close;
    let slots = skin_slots
        .into_iter()
        .map(|slot| {
            let visible = slot.width > 0 && slot.x < usable;
            let slot_width = if visible {
                slot.width.min(usable.saturating_sub(slot.x))
            } else {
                0
            };
            let tx = bar.x.saturating_add(pad_x).saturating_add(slot.x);
            if slot_width == 0 {
                return TabSlotGeometry {
                    active: slot.active,
                    ..TabSlotGeometry::default()
                };
            }
            let slot_rect = Rect::new(tx, bar.y, slot_width, bar.height);
            let pill = Rect::new(tx, pill_top, slot_width, pill_height);
            let close = if show_close && slot_width > close_threshold {
                let x = tx
                    .saturating_add(slot_width)
                    .saturating_sub(close_margin)
                    .saturating_sub(close_size);
                let y = pill_top.saturating_add(pill_height.saturating_sub(close_size) / 2);
                Some(Rect::new(x, y, close_size, close_size))
            } else {
                None
            };
            let text_x = tx
                .saturating_add(metrics.base_pad)
                .saturating_add(metrics.dot_space);
            let text_right = close.map_or(
                tx.saturating_add(slot_width).saturating_sub(right_pad),
                |rect| rect.x.saturating_sub(close_gap),
            );
            let text_width = text_right.saturating_sub(text_x);
            TabSlotGeometry {
                slot: slot_rect,
                pill,
                text: Rect::new(text_x, text_area_top, text_width, text_area_height),
                close,
                active: slot.active,
            }
        })
        .collect();
    TabBarGeometry {
        bar,
        slots,
        new_button,
        pill_top,
        pill_height,
    }
}

fn scale_px(logical: u32, scale: f32) -> u32 {
    let value = (f64::from(logical) * f64::from(scale)).round();
    if value.is_finite() && value > 0.0 {
        value.min(f64::from(u32::MAX)) as u32
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use corvnox_skins::{SkinDefinition, SkinId};

    fn kitty_spec(bar: Rect, count: usize, tabs: TabsConfig, skin_close: bool) -> TabBarLayoutSpec {
        let mut skin = SkinDefinition::from(SkinId::Kitty);
        skin.tabs.show_close = skin_close;
        TabBarLayoutSpec {
            bar,
            count,
            active: 0,
            max_tab_width: 180,
            tabs,
            tab_spec: skin.tabs,
            indicator_override: None,
            scale: 1.0,
            font_height: 16,
        }
    }

    #[test]
    fn lays_out_tabs_until_window_edge() {
        let tabs = layout_tabs(800, 3, 1, 180, 28);
        assert_eq!(tabs.len(), 3);
        assert!(tabs[1].active);
        assert_eq!((tabs[0].x, tabs[0].width, tabs[0].height), (0, 180, 28));
        assert_eq!(tabs[2].x, 360);
        assert!(layout_tabs(800, 0, 0, 180, 28).is_empty());
    }

    #[test]
    fn new_button_reserves_right_space_without_overlapping_slots() {
        let bar = Rect::new(0, 0, 800, 36);
        let geometry = layout_tab_bar(&kitty_spec(bar, 3, TabsConfig::default(), true));
        let button = geometry.new_button.expect("new button shown");
        assert_eq!(button.width, button.height);
        assert_eq!(button.x + button.width, 800 - 14);
        assert_eq!(button.y, geometry.pill_top);
        let mut visible = 0;
        for slot in &geometry.slots {
            if slot.pill.width > 0 {
                visible += 1;
                assert!(slot.pill.x + slot.pill.width <= button.x);
                assert!(slot.slot.x + slot.slot.width <= button.x);
                assert_eq!(slot.slot.y, bar.y);
                assert_eq!(slot.slot.height, bar.height);
            }
        }
        assert_eq!(visible, 3);
        let hit = geometry.hit(
            f64::from(button.x) + f64::from(button.width) / 2.0,
            f64::from(button.y) + f64::from(button.height) / 2.0,
        );
        assert_eq!(hit, Some(TabBarHit::NewTab));
    }

    #[test]
    fn hiding_new_button_lets_slots_use_full_width() {
        let bar = Rect::new(0, 0, 800, 36);
        let tabs = TabsConfig {
            show_new_button: false,
            ..TabsConfig::default()
        };
        let geometry = layout_tab_bar(&kitty_spec(bar, 3, tabs, true));
        assert!(geometry.new_button.is_none());
        for slot in &geometry.slots {
            assert!(slot.pill.width > 0);
            assert!(slot.pill.x + slot.pill.width <= bar.width - 14);
        }
    }

    #[test]
    fn close_buttons_follow_config_and_skin() {
        let bar = Rect::new(0, 0, 800, 36);
        let hidden_config = TabsConfig {
            show_close_button: false,
            ..TabsConfig::default()
        };
        let hidden = layout_tab_bar(&kitty_spec(bar, 3, hidden_config, true));
        assert!(hidden.slots.iter().all(|slot| slot.close.is_none()));
        let skin_hidden = layout_tab_bar(&kitty_spec(bar, 3, TabsConfig::default(), false));
        assert!(skin_hidden.slots.iter().all(|slot| slot.close.is_none()));
        let shown = layout_tab_bar(&kitty_spec(bar, 3, TabsConfig::default(), true));
        for slot in &shown.slots {
            let close = slot.close.expect("close button shown");
            assert!(close.width >= 14 && close.height >= 14);
            assert!(close.x >= slot.pill.x);
            assert!(close.x + close.width <= slot.pill.x + slot.pill.width);
            assert!(close.y >= slot.pill.y);
            assert!(close.y + close.height <= slot.pill.y + slot.pill.height);
            assert!(slot.text.x + slot.text.width <= close.x);
        }
    }

    #[test]
    fn hit_testing_distinguishes_new_close_tab_and_outside() {
        let bar = Rect::new(0, 60, 800, 36);
        let mut spec = kitty_spec(bar, 3, TabsConfig::default(), true);
        spec.active = 1;
        let geometry = layout_tab_bar(&spec);
        let button = geometry.new_button.expect("new button");
        assert_eq!(
            geometry.hit(f64::from(button.x) + 1.0, f64::from(button.y) + 1.0),
            Some(TabBarHit::NewTab)
        );
        let close = geometry.slots[2].close.expect("close button");
        assert_eq!(
            geometry.hit(
                f64::from(close.x) + f64::from(close.width) / 2.0,
                f64::from(close.y) + f64::from(close.height) / 2.0
            ),
            Some(TabBarHit::Close(2))
        );
        let slot = geometry.slots[1].slot;
        assert_eq!(
            geometry.hit(
                f64::from(slot.x) + 2.0,
                f64::from(slot.y) + f64::from(slot.height) / 2.0
            ),
            Some(TabBarHit::Tab(1))
        );
        assert_eq!(geometry.hit(2.0, 59.0), None);
        assert_eq!(geometry.hit(799.0, 61.0), None);
    }

    #[test]
    fn overflowing_slots_stay_indexed_and_unhit() {
        let bar = Rect::new(0, 0, 100, 36);
        let tabs = TabsConfig {
            show_new_button: false,
            ..TabsConfig::default()
        };
        let geometry = layout_tab_bar(&kitty_spec(bar, 3, tabs, true));
        assert_eq!(geometry.slots.len(), 3);
        assert!(geometry.slots[0].pill.width > 0);
        assert_eq!(geometry.slots[1].pill.width, 0);
        assert!(geometry.slots[2].close.is_none());
        assert_eq!(geometry.hit(99.0, 18.0), None);
    }
}
