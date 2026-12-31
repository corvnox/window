// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab strip layout orchestration.

use super::super::geometry::TabBarGeometry;
use super::super::scale::scale_px;
use super::super::spec::TabBarLayoutSpec;
use super::frame::frame;
use super::slots::{SlotContext, build_slot};

/// Computes the shared physical-pixel layout of the tab strip.
///
/// The new-tab button reserves space at the right edge when
/// `[ui.tabs].show_new_button` is enabled; tab slots use the remaining width
/// and never overlap it. Close buttons appear when both
/// `[ui.tabs].show_close_button` and `skin.tabs.show_close` are enabled.
#[must_use]
pub fn layout_tab_bar(spec: &TabBarLayoutSpec) -> TabBarGeometry {
    let bar = spec.bar;
    let Some(frame) = frame(spec) else {
        return TabBarGeometry {
            bar,
            ..TabBarGeometry::default()
        };
    };
    let mut layout_spec = spec.tab_spec;
    layout_spec.max_width = spec.max_tab_width;
    let skin_slots = if spec.count > 0 && frame.usable > 0 {
        corvnox_skins::layout_tabs(
            frame.usable,
            spec.count,
            spec.active,
            &layout_spec,
            bar.height,
            f64::from(frame.scale),
        )
    } else {
        Vec::new()
    };
    let close_size = scale_px(20, frame.scale)
        .max(14)
        .min(frame.pill_height.max(1));
    let close_margin = scale_px(4, frame.scale).max(2);
    let close_gap = scale_px(4, frame.scale).max(2);
    let right_pad = scale_px(6, frame.scale).max(2);
    let close_threshold = close_size
        .saturating_add(close_margin)
        .saturating_add(scale_px(8, frame.scale).max(4));
    let ctx = SlotContext {
        bar_x: bar.x,
        bar_y: bar.y,
        bar_height: bar.height,
        pad_x: frame.pad_x,
        pill_top: frame.pill_top,
        pill_height: frame.pill_height,
        text_area_top: frame.text_area_top,
        text_area_height: frame.text_area_height,
        base_pad: frame.base_pad,
        dot_space: frame.dot_space,
        close_size,
        close_margin,
        close_gap,
        right_pad,
        close_threshold,
        show_close: spec.tabs.show_close_button && spec.tab_spec.show_close,
    };
    let slots = skin_slots
        .into_iter()
        .map(|slot| build_slot(slot, frame.usable, &ctx))
        .collect();
    TabBarGeometry {
        bar,
        slots,
        new_button: frame.new_button,
        pill_top: frame.pill_top,
        pill_height: frame.pill_height,
    }
}
