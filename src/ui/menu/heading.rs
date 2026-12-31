// SPDX-License-Identifier: GPL-3.0-or-later

//! System-font menu heading layout.

use crate::panes::Rect;
use crate::ui::UiFont;

use super::group::MenuGroup;

/// Laid-out top-level menu heading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeadingLayout {
    /// Index into [`menu_groups`].
    pub index: usize,
    /// Heading rectangle in window pixels.
    pub rect: Rect,
}

/// Lays out modern menu headings with the system UI font.
///
/// [`menu_groups`]: super::menu_groups
#[must_use]
pub fn heading_layout(
    font: &mut UiFont,
    bar: Rect,
    groups: &[&MenuGroup],
    scale: f32,
) -> Vec<HeadingLayout> {
    let mut headings = Vec::new();
    if groups.is_empty() || bar.width == 0 || bar.height == 0 {
        return headings;
    }
    let pad = (10.0 * scale).round().max(6.0) as i32;
    let gap = (2.0 * scale).round().max(1.0) as i32;
    let mut cursor_x = bar.x as i32 + (4.0 * scale).round().max(2.0) as i32;
    let max_x = (bar.x + bar.width) as i32 - pad;
    for (index, group) in groups.iter().enumerate() {
        let width = font.measure(group.title) as i32 + pad * 2;
        if cursor_x + width > max_x {
            break;
        }
        headings.push(HeadingLayout {
            index,
            rect: Rect::new(cursor_x as u32, bar.y, width as u32, bar.height),
        });
        cursor_x += width + gap;
    }
    headings
}
