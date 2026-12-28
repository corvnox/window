// SPDX-License-Identifier: GPL-3.0-or-later

//! Read-only scrollbar geometry and software overlay.

use corvnox_render::Rgb8;
use winit::dpi::{PhysicalPosition, PhysicalSize};

pub(crate) const SCROLLBAR_WIDTH: u32 = 12;

const INSET: u32 = 2;
const MIN_THUMB: u32 = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Scrollbar {
    x: u32,
    top: u32,
    height: u32,
    thumb_top: u32,
    thumb_height: u32,
    limit: usize,
}

impl Scrollbar {
    pub(crate) fn new(
        size: PhysicalSize<u32>,
        rows: usize,
        limit: usize,
        offset: usize,
    ) -> Option<Self> {
        if rows == 0 || limit == 0 {
            return None;
        }

        let x = size.width.checked_sub(SCROLLBAR_WIDTH)?;
        let height = size.height.checked_sub(INSET * 2)?;

        if height <= MIN_THUMB {
            return None;
        }

        let total = limit as u128 + rows as u128;

        let thumb_height = ((u128::from(height) * rows as u128) / total) as u32;

        let thumb_height = thumb_height.clamp(MIN_THUMB, height - 1);
        let travel = height - thumb_height;
        let offset = offset.min(limit);
        let position = limit - offset;

        let thumb_top = INSET
            + ((u128::from(travel) * position as u128 + limit as u128 / 2) / limit as u128) as u32;

        Some(Self {
            x,
            top: INSET,
            height,
            thumb_top,
            thumb_height,
            limit,
        })
    }

    pub(crate) fn begin_drag(&self, point: PhysicalPosition<f64>) -> Option<(f64, Option<usize>)> {
        if !point.x.is_finite()
            || !point.y.is_finite()
            || point.x < f64::from(self.x)
            || point.x >= f64::from(self.x + SCROLLBAR_WIDTH)
            || point.y < f64::from(self.top)
            || point.y >= f64::from(self.top + self.height)
        {
            return None;
        }

        let local = point.y - f64::from(self.thumb_top);

        if local >= 0.0 && local < f64::from(self.thumb_height) {
            return Some((local, None));
        }

        let grab = f64::from(self.thumb_height) / 2.0;
        Some((grab, self.offset_at(point.y, grab)))
    }

    pub(crate) fn offset_at(&self, y: f64, grab: f64) -> Option<usize> {
        if !y.is_finite() || !grab.is_finite() {
            return None;
        }

        let travel = self.height - self.thumb_height;

        let position = (y - grab - f64::from(self.top))
            .round()
            .clamp(0.0, f64::from(travel)) as u32;

        let offset = (self.limit as u128 * u128::from(travel - position) + u128::from(travel) / 2)
            / u128::from(travel);

        Some(offset as usize)
    }

    pub(crate) fn paint(
        &self,
        buffer: &mut [u32],
        stride: usize,
        background: Rgb8,
        accent: Rgb8,
        dragging: bool,
    ) {
        let x = self.x + INSET;
        let width = SCROLLBAR_WIDTH - INSET * 2;

        fill(
            buffer,
            stride,
            (x, self.top, width, self.height),
            mix(background, accent, 35),
        );

        fill(
            buffer,
            stride,
            (x, self.thumb_top, width, self.thumb_height),
            mix(background, accent, if dragging { 255 } else { 190 }),
        );
    }
}

fn mix(bg: Rgb8, fg: Rgb8, alpha: u8) -> u32 {
    let a = u32::from(alpha);

    let channel = |b: u8, f: u8| (u32::from(b) * (255 - a) + u32::from(f) * a) / 255;

    (channel(bg.r, fg.r) << 16) | (channel(bg.g, fg.g) << 8) | channel(bg.b, fg.b)
}

fn fill(buffer: &mut [u32], stride: usize, rect: (u32, u32, u32, u32), color: u32) {
    if stride == 0 {
        return;
    }

    let (x, y, w, h) = rect;

    for row in buffer.chunks_mut(stride).skip(y as usize).take(h as usize) {
        let start = (x as usize).min(row.len());
        let end = (x.saturating_add(w) as usize).min(row.len());

        row[start..end].fill(color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bar(offset: usize) -> Scrollbar {
        Scrollbar::new(PhysicalSize::new(480, 300), 24, 100, offset).unwrap()
    }

    #[test]
    fn thumb_tracks_history_endpoints() {
        let oldest = bar(100);
        let live = bar(0);

        assert_eq!(oldest.thumb_top, oldest.top);
        assert_eq!(live.thumb_top + live.thumb_height, live.top + live.height,);
        assert_eq!(live.offset_at(0.0, 0.0), Some(100));
        assert_eq!(live.offset_at(500.0, 0.0), Some(0));
    }

    #[test]
    fn pressing_thumb_preserves_exact_offset() {
        let bar = bar(37);
        let point = PhysicalPosition::new(f64::from(bar.x + 3), f64::from(bar.thumb_top + 4));

        assert_eq!(bar.begin_drag(point), Some((4.0, None)));
    }

    #[test]
    fn clicking_track_jumps_and_rejects_outside() {
        let bar = bar(0);

        assert_eq!(bar.begin_drag(PhysicalPosition::new(0.0, 10.0)), None,);

        let (_, offset) = bar
            .begin_drag(PhysicalPosition::new(f64::from(bar.x + 3), 2.0))
            .unwrap();

        assert_eq!(offset, Some(100));
    }

    #[test]
    fn scrollbar_hidden_without_history() {
        assert!(Scrollbar::new(PhysicalSize::new(480, 300), 24, 0, 0,).is_none());

        assert!(Scrollbar::new(PhysicalSize::new(1, 1), 24, 100, 0,).is_none());
    }

    #[test]
    fn scrollbar_preserves_terminal_pixels() {
        let bar = bar(0);
        let mut pixels = vec![0x00151521; 480 * 300];

        bar.paint(
            &mut pixels,
            480,
            Rgb8::new(21, 21, 33),
            Rgb8::new(196, 167, 231),
            false,
        );

        assert_eq!(pixels[0], 0x00151521);
        let row = bar.top as usize * 480;
        assert_eq!(pixels[row + bar.x as usize - 1], 0x00151521,);

        assert_ne!(pixels[row + bar.x as usize + 2], 0x00151521,);
    }
}
