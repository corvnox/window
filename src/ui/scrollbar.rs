// SPDX-License-Identifier: GPL-3.0-or-later

//! Read-only scrollbar geometry and canvas overlay.
//!
//! Geometry adapted from the `lnn882700-code` window contribution.

use crate::config::{ScrollbarConfig, ScrollbarMode};
use crate::panes::Rect;
use crate::ui::{Canvas, Color};

const CORNER_INSET_LOGICAL: f64 = 6.0;
const TRACK_INSET_LOGICAL: f64 = 2.0;
const LINE_HIT_LOGICAL: f64 = 10.0;

/// Scrollbar geometry for one pane viewport.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Scrollbar {
    mode: ScrollbarMode,
    x: u32,
    top: u32,
    width: u32,
    height: u32,
    rail_x: u32,
    rail_width: u32,
    thumb_top: u32,
    thumb_height: u32,
    limit: usize,
    offset: usize,
}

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

    /// Paints the configured rail and thumb onto the chrome canvas.
    pub fn paint(&self, canvas: &mut Canvas, background: Color, accent: Color, dragging: bool) {
        let x = self.rail_x as f32;
        let y = self.top as f32;
        let width = self.rail_width as f32;
        let height = self.height as f32;
        let radius = width / 2.0;
        let thumb_y = self.thumb_top as f32;
        let thumb_height = self.thumb_height as f32;
        if self.mode == ScrollbarMode::Line {
            let thumb = accent.with_alpha(if dragging { 255 } else { 200 });
            canvas.rounded_rect(x, thumb_y, width, thumb_height, radius, thumb);
            return;
        }
        let track = background.mix(accent, 26).with_alpha(150);
        let thumb = background
            .mix(accent, if dragging { 100 } else { 72 })
            .with_alpha(235);
        canvas.rounded_rect(x, y, width, height, radius, track);
        canvas.rounded_rect(x, thumb_y, width, thumb_height, radius, thumb);
    }
}

fn scaled(logical: f64, scale: f64, min: u32, max: u32) -> u32 {
    let max = max.max(min);
    if !logical.is_finite() || logical <= 0.0 || scale <= 0.0 {
        return min;
    }
    let value = (logical * scale).round();
    if value.is_finite() {
        (value.min(f64::from(max)) as u32).max(min)
    } else {
        min
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(mode: ScrollbarMode) -> ScrollbarConfig {
        ScrollbarConfig {
            mode,
            ..ScrollbarConfig::default()
        }
    }

    fn bar(offset: usize) -> Scrollbar {
        Scrollbar::new(
            Rect::new(100, 50, 480, 300),
            24,
            100,
            offset,
            1.0,
            &config(ScrollbarMode::Bar),
        )
        .expect("scrollbar")
    }

    #[test]
    fn thumb_tracks_history_endpoints() {
        let oldest = bar(100);
        let live = bar(0);
        assert_eq!(oldest.thumb_top, oldest.top);
        assert_eq!(live.thumb_top + live.thumb_height, live.top + live.height);
        assert_eq!(live.offset_at(0.0, 0.0), Some(100));
        assert_eq!(live.offset_at(500.0, 0.0), Some(0));
    }

    #[test]
    fn pressing_thumb_preserves_exact_offset() {
        let bar = bar(37);
        let point = (f64::from(bar.x + 3), f64::from(bar.thumb_top + 4));
        assert_eq!(bar.begin_drag(point.0, point.1), Some((4.0, None)));
    }

    #[test]
    fn clicking_track_jumps_and_rejects_outside() {
        let bar = bar(0);
        assert_eq!(bar.begin_drag(0.0, 10.0), None);
        let (_, offset) = bar
            .begin_drag(f64::from(bar.x + 3), f64::from(bar.top))
            .expect("track press");
        assert_eq!(offset, Some(100));
    }

    #[test]
    fn scrollbar_hidden_without_history_space_or_hidden_mode() {
        let rect = Rect::new(0, 0, 480, 300);
        assert!(Scrollbar::new(rect, 24, 0, 0, 1.0, &config(ScrollbarMode::Line)).is_none());
        assert!(
            Scrollbar::new(
                Rect::new(0, 0, 1, 1),
                24,
                100,
                0,
                1.0,
                &config(ScrollbarMode::Line)
            )
            .is_none()
        );
        assert!(Scrollbar::new(rect, 0, 100, 0, 1.0, &config(ScrollbarMode::Line)).is_none());
        assert!(Scrollbar::new(rect, 24, 100, 0, 1.0, &config(ScrollbarMode::Hidden)).is_none());
    }

    #[test]
    fn default_line_is_minimal_with_wider_hit_target() {
        let line = Scrollbar::new(
            Rect::new(100, 50, 480, 300),
            24,
            100,
            0,
            1.0,
            &ScrollbarConfig::default(),
        )
        .expect("line");
        assert!(line.width > line.rail_width);
        assert_eq!(line.rail_width, 2);
        assert_eq!(line.rail_x + line.rail_width, 100 + 480 - 2);
        assert!(
            line.begin_drag(f64::from(line.x + 1), f64::from(line.top))
                .is_some()
        );
    }

    #[test]
    fn custom_geometry_scales_with_scale_and_config() {
        let mut cfg = config(ScrollbarMode::Bar);
        cfg.bar_width = 20;
        cfg.margin = 10;
        cfg.min_thumb = 40;
        let bar = Scrollbar::new(Rect::new(100, 50, 480, 300), 24, 100, 0, 1.0, &cfg).expect("bar");
        assert_eq!(bar.width, 20);
        assert_eq!(bar.rail_x + bar.rail_width, 100 + 480 - 10 - 2);
        assert!(bar.thumb_height >= 40);
    }

    #[test]
    fn paint_draws_inside_pane_gutter_only() {
        for (mode, expect_track) in [(ScrollbarMode::Line, false), (ScrollbarMode::Bar, true)] {
            let bar = Scrollbar::new(Rect::new(100, 50, 480, 300), 24, 100, 0, 1.0, &config(mode))
                .expect("bar");
            let mut canvas = Canvas::new(640, 400);
            bar.paint(
                &mut canvas,
                Color::rgb(21, 21, 33),
                Color::rgb(196, 167, 231),
                false,
            );
            assert_eq!(canvas.pixel(0, 0), Some(Color::TRANSPARENT));
            assert_eq!(
                canvas.pixel(bar.rail_x - 1, bar.top),
                Some(Color::TRANSPARENT)
            );
            assert_ne!(
                canvas.pixel(bar.rail_x + bar.rail_width / 2, bar.thumb_top),
                Some(Color::TRANSPARENT)
            );
            if expect_track {
                assert_ne!(
                    canvas.pixel(bar.rail_x + bar.rail_width / 2, bar.top),
                    Some(Color::TRANSPARENT)
                );
            } else {
                assert_eq!(
                    canvas.pixel(bar.rail_x + bar.rail_width / 2, bar.top),
                    Some(Color::TRANSPARENT)
                );
            }
        }
    }
}
