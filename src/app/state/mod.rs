// SPDX-License-Identifier: GPL-3.0-or-later

//! Mutable app state: tabs, split panes, session pumping, input and frames.

mod a11y;
mod app_state;
mod clipboard;
mod config;
mod context_menu;
mod cursor_anim;
mod effects;
mod events;
mod graphics;
mod ids;
mod input;
mod mouse;
mod notify_paint;
mod paint;
mod pane_frame;
mod paste_paint;
mod pump;
mod render;
mod scrollbar;
mod search;
mod skin;
mod tab;
mod tab_buttons;
mod tabs;
mod viewport;
mod workspace;

pub use app_state::AppState;
pub(crate) use config::metrics_and_glyphs;
pub(crate) use effects::next_effects_wake;
pub(crate) use skin::load_skins;
pub(crate) use tab::Tab;
