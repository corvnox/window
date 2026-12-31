// SPDX-License-Identifier: GPL-3.0-or-later

//! Manual per-tab color override cycling (wins over color rules).

use crate::ui::{Color, TabColorOverride};

const PALETTE: [[u8; 3]; 5] = [
    [0xE6, 0xB8, 0x4C],
    [0x7A, 0xA2, 0xF7],
    [0x8B, 0xD4, 0x9C],
    [0xE0, 0x7A, 0x8F],
    [0xB4, 0x8E, 0xE8],
];

/// Advances the manual override to the next palette color, or clears it after
/// the last entry. Disabled config returns `None` and clears any override.
#[must_use]
pub fn next_manual_color(
    current: Option<TabColorOverride>,
    enabled: bool,
) -> Option<TabColorOverride> {
    if !enabled {
        return None;
    }
    let index = current
        .and_then(|overrides| overrides.accent)
        .and_then(|color| {
            PALETTE
                .iter()
                .position(|[r, g, b]| color == Color::rgb(*r, *g, *b))
        })
        .map_or(0, |index| (index + 1) % (PALETTE.len() + 1));
    if index >= PALETTE.len() {
        return None;
    }
    let [r, g, b] = PALETTE[index];
    let accent = Color::rgb(r, g, b);
    Some(TabColorOverride {
        active_bg: Some(Color::rgb(r / 5, g / 5, b / 5)),
        active_fg: Some(Color::rgb(0xF5, 0xF5, 0xF5)),
        inactive_bg: Some(Color::rgb(r / 8, g / 8, b / 8)),
        inactive_fg: Some(Color::rgb(0xC8, 0xC8, 0xC8)),
        accent: Some(accent),
    })
}
