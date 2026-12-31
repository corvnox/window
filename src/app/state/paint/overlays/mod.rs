// SPDX-License-Identifier: GPL-3.0-or-later

//! Modal overlay panel painting for palette, settings and paste confirmation.

mod palette_overlay;
mod palette_panel;
mod palette_rows;
mod palette_search;
mod settings_overlay;
mod settings_panel;
mod settings_rows;

pub(super) use palette_overlay::paint_palette_overlay;
pub(super) use settings_overlay::paint_settings_overlay;
