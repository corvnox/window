// SPDX-License-Identifier: GPL-3.0-or-later

//! Visual chrome geometry, overlays, accessibility model and theme tokens.

pub mod accessibility;
pub mod overlay;
pub mod palette;
mod paste_confirm;
pub mod settings;

mod canvas;
mod chrome;
mod context_menu;
mod font;
mod highlight;
mod indicator;
mod menu;
mod screen_source;
mod scrollbar;
pub(crate) mod search;
mod selection;
mod tab_color;
mod tabs;
mod text;
mod theme;
mod titlebar;

pub use canvas::{Canvas, Color};
pub use chrome::{ChromeGeometry, TITLEBAR_HEIGHT};
pub use context_menu::{ContextMenu, ContextMenuAction, ContextMenuColors};
pub use font::UiFont;
pub use highlight::{SelectionColors, paint_selection};
pub(crate) use indicator::{indicator_metrics, indicator_reserve, paint_active_indicator};
pub use menu::{
    DropdownItemLayout, DropdownLayout, HeadingLayout, MenuGroup, MenuItemRect, dropdown_layout,
    entries_for_group, heading_layout, layout_menu, menu_groups,
};
pub use overlay::{OverlayOutcome, OverlayState};
pub use palette::{COMMANDS, Command, PaletteState};
pub use paste_confirm::PasteConfirmState;
pub use screen_source::ScreenSource;
pub use scrollbar::Scrollbar;
pub use selection::{Selection, SelectionSource};
pub use settings::{SettingsField, SettingsState};
pub use tab_color::{TabColorOverride, TabColorRules};
pub use tabs::{
    TabBarGeometry, TabBarHit, TabBarLayoutSpec, TabSlotGeometry, TabVisual, layout_tab_bar,
    layout_tabs, tab_radius,
};
pub use text::{UiImage, render_text, render_text_fit, text_height, text_width};
pub use theme::{UiTheme, mix};
pub use titlebar::{TitlebarButton, TitlebarGeometry, TitlebarHit};
