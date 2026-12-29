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

use std::fmt;
use std::path::{Path, PathBuf};

mod clipboard;
mod effects;
mod persist;
pub mod reload;
pub mod skin;
mod theme;
mod ui;

use serde::{Deserialize, Serialize};

pub use clipboard::ClipboardConfig;
pub use corvnox_skins::{ModuleId, ModuleSet, SkinDefinition, SkinId, SkinRegistry};
pub use effects::{EffectsConfig, is_valid_shader_name};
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

/// Configuration load/parse/validation failure.
#[derive(Debug)]
pub struct ConfigError {
    message: String,
}

impl ConfigError {
    pub(crate) fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ConfigError {}

/// Window-local configuration applied by the desktop host.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct WindowConfig {
    /// Fallback cell width in logical pixels (used without a system font).
    pub cell_width: u32,
    /// Fallback cell height in logical pixels (used without a system font).
    pub cell_height: u32,
    /// Terminal surface padding in logical pixels (all sides).
    pub padding: u32,
    /// Initial terminal columns.
    pub initial_cols: u32,
    /// Initial terminal rows.
    pub initial_rows: u32,
    /// Window title (non-empty, no control characters).
    pub title: String,
    /// Scrollback lines requested for sessions.
    pub scrollback_lines: usize,
    /// Chrome dimensions.
    pub ui: UiConfig,
    /// Theme preset selection and resolved color tokens.
    pub theme: ThemeConfig,
    /// System font options.
    pub font: FontConfig,
    /// Clipboard protocol policy (`[clipboard]`); OSC 52 write/read are denied
    /// by default.
    pub clipboard: ClipboardConfig,
    /// Post-processing effects configuration (`[effects]`).
    pub effects: EffectsConfig,
    /// Deprecated top-level alias for `[font].use_system`; when present it
    /// overrides the `[font]` value.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub use_system_font: Option<bool>,
    /// Window decoration strategy.
    pub titlebar_mode: TitlebarMode,
    /// Window opacity in `0.2..=1.0`; values below 1.0 request a transparent
    /// window and are applied through the surface alpha mode when supported.
    pub opacity: f32,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            cell_width: 8,
            cell_height: 16,
            padding: 10,
            initial_cols: 120,
            initial_rows: 36,
            title: "Corvnox Terminal".to_owned(),
            scrollback_lines: 10_000,
            ui: UiConfig::default(),
            theme: ThemeConfig::default(),
            font: FontConfig::default(),
            clipboard: ClipboardConfig::default(),
            effects: EffectsConfig::default(),
            use_system_font: None,
            titlebar_mode: TitlebarMode::Native,
            opacity: 1.0,
        }
    }
}

impl WindowConfig {
    /// Pixel size of the initial grid including terminal padding.
    #[must_use]
    pub fn initial_size(&self) -> (u32, u32) {
        let pad = self.padding.saturating_mul(2);
        (
            self.initial_cols
                .saturating_mul(self.cell_width)
                .saturating_add(pad),
            self.initial_rows
                .saturating_mul(self.cell_height)
                .saturating_add(pad),
        )
    }

    /// Effective system-font preference (`use_system_font` alias wins).
    #[must_use]
    pub fn system_font_enabled(&self) -> bool {
        self.use_system_font.unwrap_or(self.font.use_system)
    }

    /// Updates the effective system-font preference, clearing the alias.
    pub fn set_system_font(&mut self, enabled: bool) {
        self.use_system_font = None;
        self.font.use_system = enabled;
    }

    /// Parses and validates a TOML document.
    pub fn parse(text: &str) -> Result<Self, ConfigError> {
        let config: Self = toml::from_str(text)
            .map_err(|error| ConfigError::new(format!("invalid TOML: {error}")))?;
        config.validate()?;
        Ok(config)
    }

    /// Validates all cross-field invariants without touching the filesystem.
    pub fn validate(&self) -> Result<(), ConfigError> {
        let checks: [(&str, u64, u64, u64); 8] = [
            ("cell_width", self.cell_width.into(), 1, 256),
            ("cell_height", self.cell_height.into(), 1, 256),
            ("padding", self.padding.into(), 0, 1024),
            ("initial_cols", self.initial_cols.into(), 1, 4096),
            ("initial_rows", self.initial_rows.into(), 1, 2048),
            (
                "scrollback_lines",
                self.scrollback_lines as u64,
                0,
                1_000_000,
            ),
            ("ui.tab_bar_height", self.ui.tab_bar_height.into(), 0, 512),
            ("font.size", self.font.size.into(), 6, 128),
        ];
        for (name, value, min, max) in checks {
            if value < min || value > max {
                return Err(ConfigError::new(format!(
                    "{name} must be in {min}..={max}, got {value}"
                )));
            }
        }
        if let Some(indicator) = &self.ui.tab_indicator
            && indicator.parse::<corvnox_skins::AccentPosition>().is_err()
        {
            return Err(ConfigError::new(format!(
                "ui.tab_indicator must be none, top, bottom/line or dot, got {indicator:?}"
            )));
        }
        for (name, value, min, max) in [
            ("ui.pane_gap", self.ui.pane_gap, 0, 128),
            ("ui.pane_border", self.ui.pane_border, 0, 64),
            ("ui.focus_border", self.ui.focus_border, 0, 64),
            ("ui.tab_width", self.ui.tab_width, 1, 4096),
            (
                "ui.scrollbar.line_width",
                self.ui.scrollbar.line_width,
                1,
                16,
            ),
            ("ui.scrollbar.bar_width", self.ui.scrollbar.bar_width, 3, 64),
            ("ui.scrollbar.margin", self.ui.scrollbar.margin, 0, 64),
            (
                "ui.scrollbar.min_thumb",
                self.ui.scrollbar.min_thumb,
                4,
                256,
            ),
            ("ui.tabs.font_size", self.ui.tabs.font_size, 6, 64),
            ("ui.tabs.padding_x", self.ui.tabs.padding_x, 0, 128),
            ("ui.tabs.padding_y", self.ui.tabs.padding_y, 0, 64),
        ] {
            if value < min || value > max {
                return Err(ConfigError::new(format!(
                    "{name} must be in {min}..={max}, got {value}"
                )));
            }
        }
        if !self.opacity.is_finite() || !(0.2..=1.0).contains(&self.opacity) {
            return Err(ConfigError::new(format!(
                "opacity must be in 0.2..=1.0, got {}",
                self.opacity
            )));
        }
        if !self.ui.window.opacity.is_finite() || !(0.0..=1.0).contains(&self.ui.window.opacity) {
            return Err(ConfigError::new(format!(
                "ui.window.opacity must be in 0.0..=1.0, got {}",
                self.ui.window.opacity
            )));
        }
        if self.effects.shaders.len() > effects::MAX_EFFECT_SHADERS {
            return Err(ConfigError::new(format!(
                "effects.shaders must have at most {} entries, got {}",
                effects::MAX_EFFECT_SHADERS,
                self.effects.shaders.len()
            )));
        }
        for shader in &self.effects.shaders {
            if !is_valid_shader_name(shader) {
                return Err(ConfigError::new(format!(
                    "effects.shaders entry must be 1..={} chars of [A-Za-z0-9._-] without path separators or '..', got {shader:?}",
                    effects::MAX_SHADER_NAME_LEN
                )));
            }
        }
        if !(1..=1000).contains(&self.effects.animation_step_ms) {
            return Err(ConfigError::new(format!(
                "effects.animation_step_ms must be in 1..=1000, got {}",
                self.effects.animation_step_ms
            )));
        }
        if self.title.is_empty()
            || self.title.chars().count() > 256
            || self.title.chars().any(char::is_control)
        {
            return Err(ConfigError::new("title must be 1..=256 printable chars"));
        }
        if !skin::is_valid_skin_name(&self.ui.skin) {
            return Err(ConfigError::new(format!(
                "ui.skin must be 1..={} lowercase ascii [a-z0-9_-] id, got {:?}",
                corvnox_skins::MAX_SKIN_NAME_LEN,
                self.ui.skin
            )));
        }
        if let Some(family) = &self.font.family {
            validate_font_text("font.family", family, 128)?;
        }
        if let Some(path) = &self.font.path {
            validate_font_text("font.path", path, 512)?;
        }
        for (name, color) in [
            ("ui.tabs.strip_bg", &self.ui.tabs.strip_bg),
            ("ui.tabs.active_bg", &self.ui.tabs.active_bg),
            ("ui.tabs.active_fg", &self.ui.tabs.active_fg),
            ("ui.tabs.inactive_bg", &self.ui.tabs.inactive_bg),
            ("ui.tabs.inactive_fg", &self.ui.tabs.inactive_fg),
            ("ui.tabs.accent", &self.ui.tabs.accent),
        ] {
            if let Some(value) = color
                && parse_hex_color(value).is_none()
            {
                return Err(ConfigError::new(format!(
                    "{name} must be #rrggbb, got {value:?}"
                )));
            }
        }
        if self.ui.tabs.color_rules.len() > ui::MAX_TAB_COLOR_RULES {
            return Err(ConfigError::new(format!(
                "ui.tabs.color_rules must have at most {} entries, got {}",
                ui::MAX_TAB_COLOR_RULES,
                self.ui.tabs.color_rules.len()
            )));
        }
        for (index, rule) in self.ui.tabs.color_rules.iter().enumerate() {
            if rule.match_title.is_none() && rule.match_cwd.is_none() {
                return Err(ConfigError::new(format!(
                    "ui.tabs.color_rules[{index}] needs match_title and/or match_cwd"
                )));
            }
            for (name, pattern) in [
                ("match_title", &rule.match_title),
                ("match_cwd", &rule.match_cwd),
            ] {
                if let Some(pattern) = pattern
                    && (pattern.is_empty()
                        || pattern.chars().count() > ui::MAX_TAB_MATCH_PATTERN_CHARS
                        || pattern.chars().any(char::is_control))
                {
                    return Err(ConfigError::new(format!(
                        "ui.tabs.color_rules[{index}].{name} must be 1..={} printable chars",
                        ui::MAX_TAB_MATCH_PATTERN_CHARS
                    )));
                }
            }
            for (name, color) in [
                ("active_bg", &rule.active_bg),
                ("active_fg", &rule.active_fg),
                ("inactive_bg", &rule.inactive_bg),
                ("inactive_fg", &rule.inactive_fg),
                ("accent", &rule.accent),
            ] {
                if let Some(value) = color
                    && parse_hex_color(value).is_none()
                {
                    return Err(ConfigError::new(format!(
                        "ui.tabs.color_rules[{index}].{name} must be #rrggbb, got {value:?}"
                    )));
                }
            }
        }
        for (name, color) in [
            ("theme.background", &self.theme.background),
            ("theme.foreground", &self.theme.foreground),
            ("theme.cursor", &self.theme.cursor),
            ("theme.ui_background", &self.theme.ui_background),
            ("theme.ui_foreground", &self.theme.ui_foreground),
            ("theme.border", &self.theme.border),
            ("theme.focus", &self.theme.focus),
            ("theme.selection_bg", &self.theme.selection_bg),
            ("theme.selection_fg", &self.theme.selection_fg),
        ] {
            if parse_hex_color(color).is_none() {
                return Err(ConfigError::new(format!(
                    "{name} must be #rrggbb, got {color:?}"
                )));
            }
        }
        for (name, value) in &self.theme.palette {
            if !theme::ANSI_NAMES.contains(&name.as_str()) || parse_hex_color(value).is_none() {
                return Err(ConfigError::new(format!(
                    "theme.palette.{name} must be a named ANSI color with #rrggbb value"
                )));
            }
        }
        Ok(())
    }
}

fn validate_font_text(name: &str, value: &str, max_chars: usize) -> Result<(), ConfigError> {
    if value.trim().is_empty()
        || value.chars().count() > max_chars
        || value.chars().any(char::is_control)
    {
        return Err(ConfigError::new(format!(
            "{name} must be 1..={max_chars} printable chars"
        )));
    }
    Ok(())
}

/// Parses `#rrggbb` into RGB channels.
#[must_use]
pub fn parse_hex_color(value: &str) -> Option<[u8; 3]> {
    let hex = value.strip_prefix('#')?;
    if hex.len() != 6 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return None;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some([r, g, b])
}

/// Default configuration path: `$XDG_CONFIG_HOME/corvnox/window.conf` or
/// `$HOME/.config/corvnox/window.conf`.
#[must_use]
pub fn default_path() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("XDG_CONFIG_HOME").filter(|value| !value.is_empty()) {
        return Some(PathBuf::from(dir).join("corvnox/window.conf"));
    }
    std::env::var_os("HOME")
        .filter(|value| !value.is_empty())
        .map(|home| PathBuf::from(home).join(".config/corvnox/window.conf"))
}

/// Loads a config path or defaults when the path is `None`/missing.
pub fn load(path: Option<&Path>) -> Result<WindowConfig, ConfigError> {
    let Some(path) = path else {
        return Ok(WindowConfig::default());
    };
    match std::fs::read_to_string(path) {
        Ok(text) => WindowConfig::parse(&text),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(WindowConfig::default()),
        Err(error) => Err(ConfigError::new(format!(
            "cannot read {}: {error}",
            path.display()
        ))),
    }
}

/// Loads the default config file, or defaults when absent.
pub fn load_default() -> Result<WindowConfig, ConfigError> {
    load(default_path().as_deref())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_and_samples_parse() {
        let cfg = WindowConfig::parse("").expect("empty TOML is defaults");
        assert_eq!(cfg.cell_width, 8);
        assert_eq!(cfg.padding, 10);
        assert!(!cfg.ui.focus_ring);
        assert_eq!(cfg.ui.tab_bar_height, 36);
        assert_eq!(cfg.theme.preset, ThemePreset::Berlin);
        assert_eq!(cfg.theme.background, "#000000");
        assert_eq!(cfg.theme.foreground, "#cccccc");
        assert_eq!(cfg.theme.focus, "#ffffff");
        assert_eq!(cfg.theme.selection_bg, "#333333");
        assert_eq!(cfg.theme.selection_fg, "#ffffff");
        assert_eq!(cfg.font.size, 12);
        assert_eq!(cfg.font.family, None);
        assert_eq!(cfg.font.path, None);
        assert!(cfg.system_font_enabled());
        assert_eq!(cfg.titlebar_mode, TitlebarMode::Native);
        assert!((cfg.opacity - 1.0).abs() < f32::EPSILON);
        let cfg = WindowConfig::parse(
            r##"
            cell_width = 10
            title = "Mi terminal"
            titlebar_mode = "custom"
            opacity = 0.75
            [font]
            size = 18
            use_system = false
            [ui]
            tab_bar_height = 32
            pane_gap = 4
            tab_width = 220
            [theme]
            background = "#101010"
            focus = "#ff8800"
            selection_bg = "#112233"
            selection_fg = "#ddeeff"
            "##,
        )
        .expect("valid TOML");
        assert_eq!(cfg.cell_width, 10);
        assert_eq!(cfg.title, "Mi terminal");
        assert_eq!(cfg.titlebar_mode, TitlebarMode::Custom);
        assert!((cfg.opacity - 0.75).abs() < f32::EPSILON);
        assert_eq!(cfg.font.size, 18);
        assert!(!cfg.system_font_enabled());
        assert_eq!(cfg.ui.tab_bar_height, 32);
        assert_eq!(cfg.ui.pane_gap, 4);
        assert_eq!(cfg.ui.tab_width, 220);
        assert_eq!(cfg.theme.background, "#101010");
        assert_eq!(cfg.theme.focus, "#ff8800");
        assert_eq!(cfg.theme.selection_bg, "#112233");
        assert_eq!(cfg.theme.selection_fg, "#ddeeff");
    }

    #[test]
    fn rejects_unknown_keys_and_bad_values() {
        assert!(WindowConfig::parse("nope = 1").is_err());
        assert!(WindowConfig::parse("cell_width = 0").is_err());
        assert!(WindowConfig::parse("[theme]\nbackground = \"red\"").is_err());
        assert!(WindowConfig::parse("[theme]\nselection_bg = \"blue\"").is_err());
        assert!(WindowConfig::parse("[theme]\nselection_fg = \"#fff\"").is_err());
        assert!(WindowConfig::parse("title = \"bad\\nname\"").is_err());
        assert!(WindowConfig::parse("[ui]\npane_gap = 999").is_err());
        assert!(WindowConfig::parse("[ui]\nunknown = true").is_err());
        assert!(WindowConfig::parse("[font]\nsize = 2").is_err());
        assert!(WindowConfig::parse("[font]\nsize = 999").is_err());
        assert!(WindowConfig::parse("[font]\nnope = 1").is_err());
        assert!(WindowConfig::parse("[font]\nfamily = \"\"").is_err());
        assert!(WindowConfig::parse("[font]\nfamily = \"   \"").is_err());
        assert!(WindowConfig::parse("[font]\nfamily = \"bad\\nname\"").is_err());
        assert!(WindowConfig::parse(&format!("[font]\nfamily = \"{}\"", "x".repeat(129))).is_err());
        assert!(WindowConfig::parse("[font]\npath = \"\"").is_err());
        assert!(WindowConfig::parse("[font]\npath = \"/tmp/bad\\u{7}\"").is_err());
        assert!(WindowConfig::parse(&format!("[font]\npath = \"{}\"", "/".repeat(513))).is_err());
        assert!(WindowConfig::parse("titlebar_mode = \"floating\"").is_err());
        assert!(WindowConfig::parse("opacity = 0.1").is_err());
        assert!(WindowConfig::parse("opacity = 1.5").is_err());
        assert!(WindowConfig::parse("opacity = nan").is_err());
    }

    #[test]
    fn theme_presets_resolve_and_overrides_take_precedence() {
        let cfg = WindowConfig::parse("[theme]\npreset = \"dracula\"\n").expect("dracula");
        assert_eq!(cfg.theme.preset, ThemePreset::Dracula);
        assert_eq!(cfg.theme, ThemePreset::Dracula.theme());
        assert_eq!(cfg.theme.background, "#282a36");
        assert_eq!(cfg.theme.focus, "#bd93f9");

        let cfg = WindowConfig::parse(
            "[theme]\npreset = \"solarized-dark\"\nbackground = \"#010203\"\nfocus = \"#abcdef\"\n",
        )
        .expect("solarized with overrides");
        assert_eq!(cfg.theme.preset, ThemePreset::SolarizedDark);
        assert_eq!(cfg.theme.background, "#010203");
        assert_eq!(cfg.theme.focus, "#abcdef");
        assert_eq!(cfg.theme.foreground, "#839496");
        assert_eq!(cfg.theme.ui_background, "#073642");

        let cfg = WindowConfig::parse("[theme]\npreset = \"london\"\n").expect("london");
        assert_eq!(cfg.theme.preset, ThemePreset::London);
        assert_eq!(cfg.theme.background, "#ffffff");
        assert_eq!(cfg.theme.foreground, "#333333");

        let cfg = WindowConfig::parse("[theme]\npreset = \"berlin\"\n").expect("berlin");
        assert_eq!(cfg.theme.preset, ThemePreset::Berlin);
        assert_eq!(cfg.theme.background, "#000000");
        let cfg = WindowConfig::parse("[theme]\npreset = \"light\"\n").expect("light alias");
        assert_eq!(cfg.theme.preset, ThemePreset::London);
        let cfg = WindowConfig::parse("[theme]\npreset = \"default\"\n").expect("default alias");
        assert_eq!(cfg.theme.preset, ThemePreset::Berlin);

        assert!(WindowConfig::parse("[theme]\npreset = \"neon\"").is_err());
        assert!(WindowConfig::parse("[theme]\npreset = \"light\"\nbackground = \"nope\"").is_err());
        assert!(WindowConfig::parse("[theme]\npreset = \"darcula\"\n").is_ok());
    }

    #[test]
    fn every_preset_token_is_valid_and_cycling_wraps() {
        for preset in ThemePreset::ALL {
            let theme = preset.theme();
            assert_eq!(theme.preset, preset);
            for color in [
                &theme.background,
                &theme.foreground,
                &theme.cursor,
                &theme.ui_background,
                &theme.ui_foreground,
                &theme.border,
                &theme.focus,
                &theme.selection_bg,
                &theme.selection_fg,
            ] {
                assert!(parse_hex_color(color).is_some(), "{preset:?}: {color}");
            }
            assert_eq!(preset.next().previous(), preset);
            assert_eq!(preset.as_str().parse::<ThemePreset>(), Ok(preset));
        }
        assert_eq!(ThemePreset::SolarizedDark.next(), ThemePreset::Berlin);
        assert_eq!(ThemePreset::Berlin.previous(), ThemePreset::SolarizedDark);
        assert_eq!(ThemePreset::Berlin.next(), ThemePreset::London);
        assert_eq!(ThemePreset::London.next(), ThemePreset::Dracula);
        assert_eq!("default".parse::<ThemePreset>(), Ok(ThemePreset::Berlin));
        assert_eq!("light".parse::<ThemePreset>(), Ok(ThemePreset::London));
        assert_eq!("dracula".parse::<ThemePreset>(), Ok(ThemePreset::Dracula));
        assert_eq!(
            "Solarized_Dark".parse::<ThemePreset>(),
            Ok(ThemePreset::SolarizedDark)
        );
        assert!("neon".parse::<ThemePreset>().is_err());
        let mut theme = ThemeConfig::default();
        assert_eq!(theme, ThemePreset::Berlin.theme());
        theme.apply_preset(ThemePreset::London);
        assert_eq!(theme, ThemePreset::London.theme());
    }

    #[test]
    fn font_use_system_alias_overrides_table() {
        let cfg = WindowConfig::parse("[font]\nuse_system = false\n").expect("font false");
        assert!(!cfg.system_font_enabled());
        let cfg = WindowConfig::parse("use_system_font = false\n[font]\nuse_system = true\n")
            .expect("alias false overrides");
        assert!(!cfg.system_font_enabled());
        let cfg = WindowConfig::parse("use_system_font = true\n[font]\nuse_system = false\n")
            .expect("alias true overrides");
        assert!(cfg.system_font_enabled());

        let mut cfg = WindowConfig::default();
        cfg.set_system_font(false);
        assert!(!cfg.system_font_enabled());
        assert_eq!(cfg.use_system_font, None);
        assert!(!cfg.font.use_system);
        cfg.set_system_font(true);
        assert!(cfg.system_font_enabled());
        assert!(cfg.font.use_system);
    }

    #[test]
    fn font_family_and_path_parse_and_validate() {
        let cfg = WindowConfig::parse(
            "[font]\nfamily = \"JetBrains Mono\"\npath = \"/usr/share/fonts/TTF/DejaVuSansMono.ttf\"\n",
        )
        .expect("valid font selection");
        assert_eq!(cfg.font.family.as_deref(), Some("JetBrains Mono"));
        assert_eq!(
            cfg.font.path.as_deref(),
            Some("/usr/share/fonts/TTF/DejaVuSansMono.ttf")
        );
        let serialized = toml::to_string(&cfg).expect("serialize");
        let roundtrip = WindowConfig::parse(&serialized).expect("roundtrip");
        assert_eq!(roundtrip.font, cfg.font);
        let defaults = WindowConfig::parse("[font]\nfamily = \"\"\n");
        assert!(defaults.is_err());
        let max_family = "f".repeat(128);
        assert!(WindowConfig::parse(&format!("[font]\nfamily = \"{max_family}\"\n")).is_ok());
        let max_path = format!("/{}", "p".repeat(511));
        assert!(WindowConfig::parse(&format!("[font]\npath = \"{max_path}\"\n")).is_ok());
    }

    #[test]
    fn titlebar_modes_and_opacity_parse_and_cycle() {
        for mode in TitlebarMode::ALL {
            let cfg = WindowConfig::parse(&format!("titlebar_mode = \"{mode}\"\n"))
                .unwrap_or_else(|error| panic!("{mode}: {error}"));
            assert_eq!(cfg.titlebar_mode, mode);
            assert_eq!(mode.next().previous(), mode);
            assert!(!mode.as_str().is_empty());
        }
        assert!(TitlebarMode::Custom.is_custom());
        assert!(!TitlebarMode::Hidden.is_custom());
        assert_eq!(TitlebarMode::Native.next(), TitlebarMode::Custom);
        assert_eq!(TitlebarMode::Native.previous(), TitlebarMode::Hidden);

        for opacity in [0.2, 0.5, 1.0] {
            let cfg = WindowConfig::parse(&format!("opacity = {opacity}\n")).expect("opacity");
            assert!((cfg.opacity - opacity).abs() < 1.0e-6);
        }
    }

    #[test]
    fn tabs_defaults_parse_and_validate() {
        let defaults = WindowConfig::default();
        assert_eq!(defaults.ui.tabs.font_size, 13);
        assert_eq!(defaults.ui.tabs.padding_x, 14);
        assert_eq!(defaults.ui.tabs.padding_y, 5);
        assert!(defaults.ui.tabs.strip_bg.is_none());
        assert!(defaults.ui.tabs.active_bg.is_none());
        assert!(defaults.ui.tabs.active_fg.is_none());
        assert!(defaults.ui.tabs.inactive_bg.is_none());
        assert!(defaults.ui.tabs.inactive_fg.is_none());
        assert!(defaults.ui.tabs.accent.is_none());
        let parsed = WindowConfig::parse(concat!(
            "[ui.tabs]\n",
            "font_size = 18\npadding_x = 16\npadding_y = 6\n",
            "strip_bg = \"#101010\"\nactive_bg = \"#202020\"\n",
            "active_fg = \"#f0f0f0\"\ninactive_bg = \"#303030\"\n",
            "inactive_fg = \"#909090\"\naccent = \"#e6b84c\"\n",
        ))
        .expect("tabs config");
        assert_eq!(parsed.ui.tabs.font_size, 18);
        assert_eq!(parsed.ui.tabs.padding_x, 16);
        assert_eq!(parsed.ui.tabs.padding_y, 6);
        assert_eq!(parsed.ui.tabs.strip_bg.as_deref(), Some("#101010"));
        assert_eq!(parsed.ui.tabs.active_bg.as_deref(), Some("#202020"));
        assert_eq!(parsed.ui.tabs.active_fg.as_deref(), Some("#f0f0f0"));
        assert_eq!(parsed.ui.tabs.inactive_bg.as_deref(), Some("#303030"));
        assert_eq!(parsed.ui.tabs.inactive_fg.as_deref(), Some("#909090"));
        assert_eq!(parsed.ui.tabs.accent.as_deref(), Some("#e6b84c"));
        let with_rules = WindowConfig::parse(
            r##"
            [ui.tabs]
            active_bg = "#101010"
            [[ui.tabs.color_rules]]
            match_title = "logs*"
            match_cwd = "/srv/*"
            active_bg = "#202020"
            accent = "#ff8800"
            [[ui.tabs.color_rules]]
            match_cwd = "/tmp/*"
            inactive_fg = "#909090"
            "##,
        )
        .expect("color rules");
        assert_eq!(with_rules.ui.tabs.color_rules.len(), 2);
        assert_eq!(
            with_rules.ui.tabs.color_rules[0].match_title.as_deref(),
            Some("logs*")
        );
        assert_eq!(
            with_rules.ui.tabs.color_rules[0].match_cwd.as_deref(),
            Some("/srv/*")
        );
        assert_eq!(
            with_rules.ui.tabs.color_rules[0].active_bg.as_deref(),
            Some("#202020")
        );
        assert_eq!(
            with_rules.ui.tabs.color_rules[1].inactive_fg.as_deref(),
            Some("#909090")
        );
        for bad in [
            "[ui.tabs]\nfont_size = 5\n",
            "[ui.tabs]\nfont_size = 65\n",
            "[ui.tabs]\npadding_x = 129\n",
            "[ui.tabs]\npadding_y = 65\n",
            "[ui.tabs]\nactive_bg = \"red\"\n",
            "[ui.tabs]\naccent = \"#fff\"\n",
            "[ui.tabs]\n[[ui.tabs.color_rules]]\nactive_bg = \"#101010\"\n",
            "[ui.tabs]\n[[ui.tabs.color_rules]]\nmatch_title = \"x\"\nactive_bg = \"nope\"\n",
            "[ui.tabs]\n[[ui.tabs.color_rules]]\nmatch_title = \"\"\n",
        ] {
            assert!(WindowConfig::parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn scrollbar_defaults_parse_and_validate() {
        let defaults = WindowConfig::default();
        assert_eq!(defaults.ui.scrollbar.mode, ScrollbarMode::Line);
        assert_eq!(defaults.ui.scrollbar.line_width, 2);
        assert_eq!(defaults.ui.scrollbar.bar_width, 12);
        assert_eq!(defaults.ui.scrollbar.margin, 2);
        assert_eq!(defaults.ui.scrollbar.min_thumb, 24);
        let parsed = WindowConfig::parse(
            "[ui.scrollbar]\nmode = \"hidden\"\nline_width = 5\nbar_width = 16\nmargin = 4\nmin_thumb = 32\n",
        )
        .expect("scrollbar config");
        assert_eq!(parsed.ui.scrollbar.mode, ScrollbarMode::Hidden);
        assert_eq!(parsed.ui.scrollbar.line_width, 5);
        assert_eq!(parsed.ui.scrollbar.bar_width, 16);
        assert_eq!(parsed.ui.scrollbar.margin, 4);
        assert_eq!(parsed.ui.scrollbar.min_thumb, 32);
        assert!(WindowConfig::parse("[ui.scrollbar]\nmode = \"weird\"\n").is_err());
        for bad in [
            "[ui.scrollbar]\nline_width = 0\n",
            "[ui.scrollbar]\nline_width = 17\n",
            "[ui.scrollbar]\nbar_width = 2\n",
            "[ui.scrollbar]\nbar_width = 65\n",
            "[ui.scrollbar]\nmargin = 65\n",
            "[ui.scrollbar]\nmin_thumb = 3\n",
            "[ui.scrollbar]\nmin_thumb = 257\n",
        ] {
            assert!(WindowConfig::parse(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn focus_ring_and_indicator_options_parse() {
        let cfg = WindowConfig::parse("[ui]\nfocus_ring = true\ntab_indicator = \"dot\"\n")
            .expect("ui options");
        assert!(cfg.ui.focus_ring);
        assert_eq!(cfg.ui.tab_indicator.as_deref(), Some("dot"));
        let cfg = WindowConfig::parse("[ui]\nfocus_ring = false\n").expect("ring off");
        assert!(!cfg.ui.focus_ring);
    }

    #[test]
    fn tab_indicator_override_parses_and_rejects_bad_values() {
        let cfg = WindowConfig::parse("[ui]\ntab_indicator = \"dot\"\n").expect("dot");
        assert_eq!(cfg.ui.tab_indicator.as_deref(), Some("dot"));
        let cfg = WindowConfig::parse("[ui]\ntab_indicator = \"line\"\n").expect("line alias");
        assert_eq!(cfg.ui.tab_indicator.as_deref(), Some("line"));
        let cfg = WindowConfig::parse("[ui]\ntab_indicator = \"none\"\n").expect("none");
        assert_eq!(cfg.ui.tab_indicator.as_deref(), Some("none"));
        assert!(WindowConfig::parse("[ui]\ntab_indicator = \"triangle\"\n").is_err());
    }

    #[test]
    fn skin_and_module_overrides_parse_and_resolve() {
        let cfg = WindowConfig::parse(
            "[ui]\nskin = \"iterm2\"\n[ui.modules]\nmenu_bar = false\nsidebar = true\n",
        )
        .expect("skin config");
        assert_eq!(cfg.ui.skin, "iterm2");
        let modules = cfg.ui.resolved_modules();
        assert!(!modules.contains(ModuleId::MenuBar));
        assert!(modules.contains(ModuleId::StatusBar));
        assert!(modules.contains(ModuleId::Sidebar));
        assert!(modules.contains(ModuleId::TabBar));

        let default_iterm =
            WindowConfig::parse("[ui]\nskin = \"iterm2\"\n").expect("default skin config");
        assert!(default_iterm.ui.module_enabled(ModuleId::MenuBar));
        assert!(default_iterm.ui.module_enabled(ModuleId::StatusBar));
        assert!(!default_iterm.ui.module_enabled(ModuleId::Sidebar));

        let kitty = WindowConfig::default();
        assert_eq!(kitty.ui.skin, "kitty");
        assert!(kitty.ui.module_enabled(ModuleId::TabBar));
        assert!(!kitty.ui.module_enabled(ModuleId::MenuBar));

        // Custom names are syntactically accepted in config; unknown names
        // resolve to kitty at runtime, so resolved_modules keeps kitty defaults.
        let custom = WindowConfig::parse("[ui]\nskin = \"neon\"\n").expect("custom name accepted");
        assert_eq!(custom.ui.skin, "neon");
        assert!(custom.ui.module_enabled(ModuleId::TabBar));
        assert!(!custom.ui.module_enabled(ModuleId::MenuBar));
        assert!(WindowConfig::parse("[ui.modules]\nnope = true\n").is_err());
        for invalid in ["", "Kitty", "bad name", "-bad", "bad-", "bad/name", "bad!"] {
            let text = format!("[ui]\nskin = \"{invalid}\"\n");
            assert!(WindowConfig::parse(&text).is_err(), "{invalid:?}");
        }
        let too_long = "x".repeat(65);
        assert!(WindowConfig::parse(&format!("[ui]\nskin = \"{too_long}\"\n")).is_err());
        for skin in SkinId::ALL {
            let text = format!("[ui]\nskin = \"{}\"\n", skin.as_str());
            let parsed = WindowConfig::parse(&text).expect("all skins parse");
            assert_eq!(parsed.ui.skin, skin.as_str());
        }
        let serialized = toml::to_string(&kitty).expect("serialize");
        let roundtrip = WindowConfig::parse(&serialized).expect("roundtrip");
        assert_eq!(roundtrip.ui.skin, "kitty");
    }

    #[test]
    fn window_appearance_rendering_tabs_and_effects_defaults() {
        let cfg = WindowConfig::default();
        assert_eq!(cfg.ui.window.background, BackgroundMode::Solid);
        assert!((cfg.ui.window.opacity - 1.0).abs() < f32::EPSILON);
        assert!(!cfg.ui.window.blur);
        assert!(!cfg.ui.window.transparent_cells);
        assert!(cfg.ui.window.transparency.respect_reduced_transparency);
        assert_eq!(
            cfg.ui.window.transparency.fallback,
            TransparencyFallback::Solid
        );
        assert_eq!(cfg.ui.window.transparency.prefer, None);
        assert!(!cfg.ui.rendering.prefer_font);
        assert!(cfg.ui.rendering.box_drawing);
        assert!(cfg.ui.rendering.block_elements);
        assert!(cfg.ui.rendering.braille);
        assert!(cfg.ui.tabs.enabled);
        assert!(cfg.ui.tabs.show_new_button);
        assert!(cfg.ui.tabs.show_close_button);
        assert!(cfg.effects.enabled);
        assert!(cfg.effects.shaders.is_empty());
        assert!(cfg.effects.shader_dir.is_none());
        assert!(cfg.effects.allow_user_shaders);
        assert_eq!(cfg.effects.animation_step_ms, 8);

        let parsed = WindowConfig::parse("").expect("empty TOML defaults");
        assert_eq!(parsed.ui.window, cfg.ui.window);
        assert_eq!(parsed.ui.rendering, cfg.ui.rendering);
        assert!(parsed.ui.tabs.enabled);
        assert!(parsed.ui.tabs.show_new_button);
        assert!(parsed.ui.tabs.show_close_button);
        assert_eq!(parsed.effects, cfg.effects);
    }

    #[test]
    fn window_appearance_rendering_tabs_and_effects_parse() {
        let cfg = WindowConfig::parse(
            r#"
            [ui.window]
            background = "acrylic"
            opacity = 0.65
            blur = true
            transparent_cells = true
            [ui.window.transparency]
            respect_reduced_transparency = false
            fallback = "dim"
            prefer = "mica"
            [ui.rendering]
            prefer_font = true
            box_drawing = false
            block_elements = false
            braille = false
            [ui.tabs]
            enabled = false
            show_new_button = false
            show_close_button = false
            [effects]
            enabled = false
            shaders = ["crt", "glow.v2", "scan-lines_1"]
            shader_dir = "/tmp/shaders"
            allow_user_shaders = false
            animation_step_ms = 16
            "#,
        )
        .expect("valid new options");
        assert_eq!(cfg.ui.window.background, BackgroundMode::Acrylic);
        assert!((cfg.ui.window.opacity - 0.65).abs() < 1.0e-6);
        assert!(cfg.ui.window.blur);
        assert!(cfg.ui.window.transparent_cells);
        assert!(!cfg.ui.window.transparency.respect_reduced_transparency);
        assert_eq!(
            cfg.ui.window.transparency.fallback,
            TransparencyFallback::Dim
        );
        assert_eq!(
            cfg.ui.window.transparency.prefer,
            Some(BackgroundMode::Mica)
        );
        assert!(cfg.ui.rendering.prefer_font);
        assert!(!cfg.ui.rendering.box_drawing);
        assert!(!cfg.ui.rendering.block_elements);
        assert!(!cfg.ui.rendering.braille);
        assert!(!cfg.ui.tabs.enabled);
        assert!(!cfg.ui.tabs.show_new_button);
        assert!(!cfg.ui.tabs.show_close_button);
        assert!(!cfg.effects.enabled);
        assert_eq!(cfg.effects.shaders, ["crt", "glow.v2", "scan-lines_1"]);
        assert_eq!(
            cfg.effects.shader_dir.as_deref(),
            Some(std::path::Path::new("/tmp/shaders"))
        );
        assert!(!cfg.effects.allow_user_shaders);
        assert_eq!(cfg.effects.animation_step_ms, 16);

        let serialized = toml::to_string(&cfg).expect("serialize");
        let roundtrip = WindowConfig::parse(&serialized).expect("roundtrip");
        assert_eq!(roundtrip.ui.window, cfg.ui.window);
        assert_eq!(roundtrip.ui.rendering, cfg.ui.rendering);
        assert_eq!(roundtrip.ui.tabs, cfg.ui.tabs);
        assert_eq!(roundtrip.effects, cfg.effects);

        for mode in BackgroundMode::ALL {
            let text = format!("[ui.window]\nbackground = \"{}\"\n", mode.as_str());
            let parsed = WindowConfig::parse(&text).expect("background mode");
            assert_eq!(parsed.ui.window.background, mode);
        }
        for fallback in TransparencyFallback::ALL {
            let text = format!(
                "[ui.window.transparency]\nfallback = \"{}\"\n",
                fallback.as_str()
            );
            let parsed = WindowConfig::parse(&text).expect("fallback mode");
            assert_eq!(parsed.ui.window.transparency.fallback, fallback);
        }
    }

    #[test]
    fn rejects_invalid_window_rendering_and_effects_options() {
        for bad in [
            "[ui.window]\nopacity = -0.1\n",
            "[ui.window]\nopacity = 1.1\n",
            "[ui.window]\nopacity = nan\n",
            "[ui.window]\nbackground = \"neon\"\n",
            "[ui.window.transparency]\nfallback = \"blur\"\n",
            "[ui.window.transparency]\nprefer = \"solid-ish\"\n",
            "[ui.window]\nunknown = true\n",
            "[ui.window.transparency]\nunknown = true\n",
            "[ui.rendering]\nunknown = true\n",
            "[ui.tabs]\nunknown = true\n",
            "[effects]\nunknown = true\n",
            "[effects]\nanimation_step_ms = 0\n",
            "[effects]\nanimation_step_ms = 1001\n",
            "[effects]\nshaders = [\"\"]\n",
            "[effects]\nshaders = [\"../escape\"]\n",
            "[effects]\nshaders = [\"foo/bar\"]\n",
            "[effects]\nshaders = [\"foo\\\\bar\"]\n",
            "[effects]\nshaders = [\"bad name\"]\n",
            "[effects]\nshaders = [\"bad!name\"]\n",
            "[effects]\nshaders = [\"a..b\"]\n",
        ] {
            assert!(WindowConfig::parse(bad).is_err(), "{bad}");
        }
        let too_long = format!("[effects]\nshaders = [\"{}\"]\n", "a".repeat(65));
        assert!(WindowConfig::parse(&too_long).is_err());
        let max_name = format!("[effects]\nshaders = [\"{}\"]\n", "a".repeat(64));
        assert!(WindowConfig::parse(&max_name).is_ok());
        let too_many = (0..17)
            .map(|index| format!("\"s{index}\""))
            .collect::<Vec<_>>()
            .join(", ");
        assert!(WindowConfig::parse(&format!("[effects]\nshaders = [{too_many}]\n")).is_err());
        let max_many = (0..16)
            .map(|index| format!("\"s{index}\""))
            .collect::<Vec<_>>()
            .join(", ");
        assert!(WindowConfig::parse(&format!("[effects]\nshaders = [{max_many}]\n")).is_ok());
    }

    #[test]
    fn hex_colors_parse() {
        assert_eq!(parse_hex_color("#0c0c0c"), Some([12, 12, 12]));
        assert_eq!(parse_hex_color("#FF8800"), Some([255, 136, 0]));
        assert_eq!(parse_hex_color("ff8800"), None);
        assert_eq!(parse_hex_color("#fff"), None);
    }
}
