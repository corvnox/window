// SPDX-License-Identifier: GPL-3.0-or-later

//! TOML window configuration: window, UI chrome, font and theme values.
//!
//! File path: `$XDG_CONFIG_HOME/corvnox/window.conf` or
//! `$HOME/.config/corvnox/window.conf` (TOML syntax). Missing file uses
//! defaults; unknown keys, invalid numbers/colors and out-of-range values are
//! rejected with typed errors.
//!
//! Top-level window keys: `cell_width`, `cell_height`, `padding`,
//! `initial_cols`, `initial_rows`, `title`, `scrollback_lines`,
//! `titlebar_mode`, `opacity`, the deprecated `use_system_font` alias, and the
//! `[font]` (`size`, `use_system`, `family`, `path`), `[ui]` (including `skin`
//! `[ui.modules]`, `[ui.scrollbar]` and `[ui.tabs]`), `[theme]` and `[clipboard]` (`osc52_write`,
//! `osc52_read`, `copy_on_select`, `right_click_paste`, all default `false`)
//! tables. User-defined declarative skins
//! are loaded as top-level `*.toml` files from `$XDG_CONFIG_HOME/corvnox/skins`
//! or `$HOME/.config/corvnox/skins` (see [`skin`]).

mod clipboard;
mod effects;
mod error;
pub mod features;
mod hex;
mod paths;
mod persist;
pub mod reload;
pub mod skin;
mod theme;
mod ui;
mod window;

#[cfg(test)]
mod tests;

pub use clipboard::ClipboardConfig;
pub use corvnox_skins::{ModuleId, ModuleSet, SkinDefinition, SkinId, SkinRegistry};
pub use effects::{EffectsConfig, is_valid_shader_name};
pub use error::ConfigError;
pub use features::{
    A11yConfig, BlocksConfig, BroadcastConfig, CopyModeConfig, CursorConfig, CursorShape,
    CursorStyle, ExportConfig, GalleryConfig, LinksConfig, MotionConfig, NotificationsConfig,
    PanesConfig, PluginsConfig, ProfileEntryConfig, ProfilesConfig, QuakeConfig, RestoreConfig,
    SearchConfig, ShellIntegrationConfig, ShortcutBindingConfig, ShortcutsConfig, SshPanelConfig,
    TabBehaviorConfig,
};
pub use hex::parse_hex_color;
pub use paths::{default_path, load, load_default};
pub use persist::save_atomic;
pub use reload::{ConfigReloader, ConfigWatcher, ReloadEvent, ReloadResult};
pub use skin::{
    DEFAULT_SKIN_NAME, build_registry, cycle_skin_name, default_skins_dir, is_valid_skin_name,
    load_default_registry, load_registry_from_dir, parse_skin, resolve_skin,
};
pub use theme::{ThemeConfig, ThemePreset};
pub use ui::{
    BackgroundMode, FontConfig, ModuleConfig, RenderingConfig, ScrollbarConfig, ScrollbarMode,
    TabColorRuleConfig, TabsConfig, TitlebarMode, TransparencyConfig, TransparencyFallback,
    UiConfig, WindowAppearanceConfig,
};
pub use window::WindowConfig;
