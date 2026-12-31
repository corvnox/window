// SPDX-License-Identifier: GPL-3.0-or-later

//! Scrollbar layout construction.

use crate::config::{ScrollbarConfig, ScrollbarMode};
use crate::panes::Rect;

use super::model::{CORNER_INSET_LOGICAL, LINE_HIT_LOGICAL, Scrollbar, TRACK_INSET_LOGICAL};
use super::scale::scaled;

impl Scrollbar {
    /// Builds a scrollbar for `area`, hiding it without scrollback, space or
    /// when `[ui.scrollbar].mode = "hidden"`.
    #[must_use]
    pub fn new(
        area: Rect,
        rows: usize,
        limit: usize,
        offset: usize,
        scale: f64,
        config: &ScrollbarConfig,
    ) -> Option<Self> {
        if rows == 0 || limit == 0 || config.mode == ScrollbarMode::Hidden {
            return None;
        }
        let scale = if scale.is_finite() && scale > 0.0 {
            scale
        } else {
            1.0
        };
        let bar_mode = config.mode == ScrollbarMode::Bar;
        let logical_width = if bar_mode {
            config.bar_width
        } else {
            config.line_width
        };
        let visual_width = scaled(f64::from(logical_width), scale, 1, 128);
        let margin = scaled(f64::from(config.margin), scale, 0, 128);
        if area.width < visual_width.saturating_add(margin) {
            return None;
        }
        let edge = scaled(CORNER_INSET_LOGICAL, scale, 1, area.height / 2);
        let height = area.height.checked_sub(edge.saturating_mul(2))?;
        if height < 2 {
            return None;
        }
        let min_thumb = scaled(f64::from(config.min_thumb), scale, 4, area.height);
        let min_thumb = min_thumb.min(height - 1).max(1);
        let right = area.x + area.width;
        let (x, width, rail_x, rail_width) = if bar_mode {
            let inset = scaled(TRACK_INSET_LOGICAL, scale, 1, (visual_width / 2).max(1));
            let x = right - margin - visual_width;
            (
                x,
                visual_width,
                x + inset,
                visual_width.saturating_sub(inset.saturating_mul(2)).max(1),
            )
        } else {
            let hit = visual_width
                .max(scaled(LINE_HIT_LOGICAL, scale, 6, 24))
                .min(area.width);
            let line_x = right - margin - visual_width;
            let centered = line_x.saturating_sub(hit.saturating_sub(visual_width) / 2);
            let x = centered.min(right - hit).max(area.x);
            (x, hit, line_x, visual_width)
        };
        let top = area.y.checked_add(edge)?;
        let total = limit as u128 + rows as u128;
        let thumb_height = ((u128::from(height) * rows as u128) / total) as u32;
        let thumb_height = thumb_height.clamp(min_thumb, height - 1);
        let travel = height - thumb_height;
        let offset = offset.min(limit);
        let position = limit - offset;
        let thumb_top = top
            + ((u128::from(travel) * position as u128 + limit as u128 / 2) / limit as u128) as u32;
        Some(Self {
            mode: config.mode,
            x,
            top,
            width,
            height,
            rail_x,
            rail_width,
            thumb_top,
            thumb_height,
            limit,
            offset,
        })
    }
}
