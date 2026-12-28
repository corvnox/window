// SPDX-License-Identifier: GPL-3.0-or-later

//! Shared software overlay drawing primitives.

use corvnox_render::{GlyphRasterizer, Rgb8};

#[derive(Clone, Copy)]
pub(crate) struct Rect {
    pub(crate) x: usize,
    pub(crate) y: usize,
    pub(crate) w: usize,
    pub(crate) h: usize,
}

pub(crate) fn pack(color: Rgb8) -> u32 {
    (u32::from(color.r) << 16) | (u32::from(color.g) << 8) | u32::from(color.b)
}

pub(crate) fn mix(bg: u32, fg: u32, alpha: u8) -> u32 {
    let a = u32::from(alpha);
    let mut result = 0;

    for shift in [0, 8, 16] {
        let b = (bg >> shift) & 255;
        let f = (fg >> shift) & 255;
        result |= ((b * (255 - a) + f * a) / 255) << shift;
    }

    result
}

pub(crate) fn fill(buffer: &mut [u32], stride: usize, rect: Rect, color: u32) {
    if stride == 0 {
        return;
    }

    for row in buffer.chunks_mut(stride).skip(rect.y).take(rect.h) {
        let start = rect.x.min(row.len());
        let end = (rect.x + rect.w).min(row.len());
        row[start..end].fill(color);
    }
}

pub(crate) fn paint_mask(
    buffer: &mut [u32],
    stride: usize,
    rect: Rect,
    mask: &[u8],
    colors: (u32, u32),
) {
    for (row, coverage) in buffer
        .chunks_mut(stride)
        .skip(rect.y)
        .take(rect.h)
        .zip(mask.chunks(rect.w))
    {
        let start = rect.x.min(row.len());
        let end = (rect.x + rect.w).min(row.len());

        for (pixel, &alpha) in row[start..end].iter_mut().zip(coverage) {
            *pixel = mix(colors.0, colors.1, alpha);
        }
    }
}

pub(crate) fn paint_bitmap(
    buffer: &mut [u32],
    stride: usize,
    rect: Rect,
    character: char,
    color: u32,
) {
    let pattern: [u8; 7] = match character.to_ascii_uppercase() {
        'A' => [14, 17, 17, 31, 17, 17, 17],
        'C' => [14, 17, 16, 16, 16, 17, 14],
        'E' => [31, 16, 16, 30, 16, 16, 31],
        'L' => [16, 16, 16, 16, 16, 16, 31],
        'N' => [17, 25, 21, 19, 17, 17, 17],
        'O' => [14, 17, 17, 17, 17, 17, 14],
        'P' => [30, 17, 17, 30, 16, 16, 16],
        'R' => [30, 17, 17, 30, 20, 18, 17],
        'S' => [15, 16, 16, 14, 1, 1, 30],
        'T' => [31, 4, 4, 4, 4, 4, 4],
        'Y' => [17, 17, 10, 4, 4, 4, 4],
        'B' => [30, 17, 17, 30, 17, 17, 30],
        'D' => [30, 17, 17, 17, 17, 17, 30],
        'F' => [31, 16, 16, 30, 16, 16, 16],
        'G' => [14, 17, 16, 23, 17, 17, 14],
        'H' => [17, 17, 17, 31, 17, 17, 17],
        'I' => [14, 4, 4, 4, 4, 4, 14],
        'J' => [7, 2, 2, 2, 18, 18, 12],
        'K' => [17, 18, 20, 24, 20, 18, 17],
        'M' => [17, 27, 21, 21, 17, 17, 17],
        'Q' => [14, 17, 17, 17, 21, 18, 13],
        'U' => [17, 17, 17, 17, 17, 17, 14],
        'V' => [17, 17, 17, 17, 17, 10, 4],
        'W' => [17, 17, 17, 21, 21, 27, 17],
        'X' => [17, 17, 10, 4, 10, 17, 17],
        'Z' => [31, 1, 2, 4, 8, 16, 31],
        '0' => [14, 17, 19, 21, 25, 17, 14],
        '1' => [4, 12, 4, 4, 4, 4, 14],
        '2' => [14, 17, 1, 2, 4, 8, 31],
        '3' => [30, 1, 1, 14, 1, 1, 30],
        '4' => [2, 6, 10, 18, 31, 2, 2],
        '5' => [31, 16, 16, 30, 1, 1, 30],
        '6' => [14, 16, 16, 30, 17, 17, 14],
        '7' => [31, 1, 2, 4, 8, 8, 8],
        '8' => [14, 17, 17, 14, 17, 17, 14],
        '9' => [14, 17, 17, 15, 1, 1, 14],
        ':' => [0, 4, 4, 0, 4, 4, 0],
        '/' => [1, 1, 2, 4, 8, 16, 16],
        '.' => [0, 0, 0, 0, 0, 4, 4],
        '-' => [0, 0, 0, 31, 0, 0, 0],
        '|' => [4, 4, 4, 4, 4, 4, 4],
        '*' => [0, 21, 14, 31, 14, 21, 0],
        ' ' => [0; 7],
        _ => [14, 17, 1, 2, 4, 0, 4],
    };

    let scale = (rect.w / 5).min(rect.h / 7).max(1);
    let x = rect.x + (rect.w - 5 * scale) / 2;
    let y = rect.y + (rect.h - 7 * scale) / 2;

    for (row, bits) in pattern.into_iter().enumerate() {
        for col in 0..5 {
            if bits & (1 << (4 - col)) != 0 {
                fill(
                    buffer,
                    stride,
                    Rect {
                        x: x + col * scale,
                        y: y + row * scale,
                        w: scale,
                        h: scale,
                    },
                    color,
                );
            }
        }
    }
}

pub(crate) fn paint_text(
    buffer: &mut [u32],
    stride: usize,
    cell: Rect,
    text: &str,
    colors: (u32, u32),
    font: &mut Option<&mut dyn GlyphRasterizer>,
) {
    for (col, character) in text.chars().enumerate() {
        let rect = Rect {
            x: cell.x + col * cell.w,
            ..cell
        };

        let mut encoded = [0; 4];
        let value = character.encode_utf8(&mut encoded);

        let mask = font
            .as_deref_mut()
            .and_then(|source| source.rasterize(value, rect.w as u32, rect.h as u32, false));

        if let Some(mask) = mask.filter(|mask| mask.len() == rect.w * rect.h) {
            paint_mask(buffer, stride, rect, mask, colors);
        } else {
            paint_bitmap(buffer, stride, rect, character, colors.1);
        }
    }
}
