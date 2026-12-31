// SPDX-License-Identifier: GPL-3.0-or-later

//! Modern anti-aliased chrome, module and modal overlay painting.
//!
//! Everything visual outside terminal pixels is composed into one full-window
//! straight-alpha [`Canvas`] uploaded as an overlay view over the cached pane
//! surfaces. Shapes are anti-aliased rounded rectangles, circles, lines and
//! soft shadows; text uses the system sans-serif UI font through [`UiFont`].

mod cache;
mod control_icon;
mod dropdown;
mod menu_bar;
mod new_tab_button;
mod overlays;
mod palette;
mod panes;
mod render;
mod sidebar;
mod sidebar_modules;
mod sidebar_sections;
mod sidebar_tabs;
mod signature;
mod status_bar;
mod tab_bar;
mod tab_slot;
mod text;
mod titlebar;
mod titlebar_controls;

#[cfg(test)]
mod tests;

pub(crate) use palette::Palette;
#[cfg(test)]
pub(crate) use palette::theme_palette;
pub(crate) use text::{Align, center_y, draw_text};
