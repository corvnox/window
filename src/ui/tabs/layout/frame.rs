// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab strip frame metrics shared by slot layout.

use crate::panes::Rect;
use crate::ui::{indicator_metrics, indicator_reserve};

use super::super::scale::scale_px;
use super::super::spec::TabBarLayoutSpec;
use super::controls::new_button;

pub(super) struct TabFrame {
    pub(super) scale: f32,
    pub(super) pill_top: u32,
    pub(super) pill_height: u32,
    pub(super) pad_x: u32,
    pub(super) usable: u32,
    pub(super) new_button: Option<Rect>,
    pub(super) text_area_top: u32,
    pub(super) text_area_height: u32,
    pub(super) base_pad: u32,
    pub(super) dot_space: u32,
}

pub(super) fn frame(spec: &TabBarLayoutSpec) -> Option<TabFrame> {
    let bar = spec.bar;
    if bar.width == 0 || bar.height == 0 {
        return None;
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
    let new_button = new_button(bar, pad_x, pill_top, pill_height, spec.tabs.show_new_button);
    let content_right = match new_button {
        Some(button) => button.x.saturating_sub(bar.x).saturating_sub(button_gap),
        None => bar.width.saturating_sub(pad_x),
    };
    let usable = content_right.saturating_sub(pad_x);
    let metrics = indicator_metrics(indicator, scale);
    let text_area_h = pill_height.saturating_sub(reserve);
    let (text_area_top, text_area_height) = match indicator {
        corvnox_skins::AccentPosition::Bottom => (pill_top, text_area_h),
        corvnox_skins::AccentPosition::Top => (pill_top.saturating_add(reserve), text_area_h),
        _ => (pill_top, pill_height),
    };
    Some(TabFrame {
        scale,
        pill_top,
        pill_height,
        pad_x,
        usable,
        new_button,
        text_area_top,
        text_area_height,
        base_pad: metrics.base_pad,
        dot_space: metrics.dot_space,
    })
}
