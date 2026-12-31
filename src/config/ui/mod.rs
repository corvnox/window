// SPDX-License-Identifier: GPL-3.0-or-later

//! Logical-pixel chrome, skin, module, font and titlebar schema pieces.

mod config;
mod font;
mod module;
mod rendering;
mod resolve;
mod scrollbar;
mod tabs;
mod titlebar;
mod window;

pub use config::UiConfig;
pub use font::FontConfig;
pub use module::ModuleConfig;
pub use rendering::RenderingConfig;
pub use scrollbar::{ScrollbarConfig, ScrollbarMode};
pub(super) use tabs::{MAX_TAB_COLOR_RULES, MAX_TAB_MATCH_PATTERN_CHARS};
pub use tabs::{TabColorRuleConfig, TabsConfig};
pub use titlebar::TitlebarMode;
pub use window::{
    BackgroundMode, TransparencyConfig, TransparencyFallback, WindowAppearanceConfig,
};
