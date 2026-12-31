// SPDX-License-Identifier: GPL-3.0-or-later

//! Text fitting, alignment and centered-row drawing helpers.

use crate::ui::{Canvas, Color, UiFont};

#[derive(Clone, Copy)]
pub(crate) enum Align {
    Left,
    Center,
    Right,
}

pub(super) fn fit_text(font: &mut UiFont, text: &str, max_width: u32) -> String {
    if max_width == 0 || text.is_empty() {
        return String::new();
    }
    if font.measure(text) <= max_width {
        return text.to_owned();
    }
    let mut chars: Vec<char> = text.chars().collect();
    let ellipsis = '…';
    loop {
        while chars.last().is_some_and(|ch| *ch == ' ') {
            chars.pop();
        }
        if chars.is_empty() {
            return String::new();
        }
        let mut candidate: String = chars.iter().collect();
        candidate.push(ellipsis);
        if font.measure(&candidate) <= max_width {
            return candidate;
        }
        chars.pop();
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_text(
    canvas: &mut Canvas,
    font: &mut UiFont,
    text: &str,
    x: i32,
    y: i32,
    color: Color,
    max_width: u32,
    align: Align,
) -> u32 {
    let fitted = fit_text(font, text, max_width);
    if fitted.is_empty() {
        return 0;
    }
    let width = font.measure(&fitted);
    let dx = match align {
        Align::Left => x,
        Align::Center => x + (max_width as i32 - width as i32) / 2,
        Align::Right => x + max_width as i32 - width as i32,
    };
    canvas.text(font, &fitted, dx.max(x), y, color, max_width)
}

pub(crate) fn center_y(top: i32, height: u32, font: &UiFont) -> i32 {
    top + ((height as i32 - font.height() as i32) / 2).max(0)
}
