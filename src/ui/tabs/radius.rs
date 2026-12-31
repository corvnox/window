// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab corner radius by skin style.

use corvnox_skins::TabStyle;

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
