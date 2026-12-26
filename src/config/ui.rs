// SPDX-License-Identifier: GPL-3.0-or-later

//! Logical-pixel chrome, skin, module, font and titlebar schema pieces.

use corvnox_skins::{ModuleId, ModuleSet, SkinId, default_modules};
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// Per-module explicit overrides (`[ui.modules]`).
///
/// Unset (`None`) entries inherit the defaults of the selected skin, so
/// switching skins adopts that skin's module layout; explicit booleans pin a
/// module on or off regardless of the skin.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ModuleConfig {
    /// Client-side titlebar module.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub titlebar: Option<bool>,
    /// Tab strip module.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tab_bar: Option<bool>,
    /// Actionable menu bar module.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub menu_bar: Option<bool>,
    /// Bottom status bar module.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status_bar: Option<bool>,
    /// Left side panel module.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sidebar: Option<bool>,
}

/// UI chrome dimensions in logical pixels (scaled by window DPI).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct UiConfig {
    /// Tab strip height; 0 hides the strip visually.
    pub tab_bar_height: u32,
    /// Gap around/between panes.
    pub pane_gap: u32,
    /// Inactive pane border thickness.
    pub pane_border: u32,
    /// Active pane focus border thickness.
    pub focus_border: u32,
    /// Maximum tab slot width in logical pixels.
    pub tab_width: u32,
    /// Interchangeable UI skin (`macos-terminal`, `iterm2`, `kitty`,
    /// `powershell`).
    #[serde(
        deserialize_with = "deserialize_skin",
        serialize_with = "serialize_skin"
    )]
    pub skin: SkinId,
    /// Attachable/detachable module overrides.
    pub modules: ModuleConfig,
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            tab_bar_height: 28,
            pane_gap: 2,
            pane_border: 1,
            focus_border: 2,
            tab_width: 180,
            skin: SkinId::default(),
            modules: ModuleConfig::default(),
        }
    }
}

impl UiConfig {
    /// Resolves the attached modules: skin defaults overridden by explicit
    /// configuration entries.
    #[must_use]
    pub fn resolved_modules(&self) -> ModuleSet {
        let mut set = default_modules(self.skin);
        for (id, value) in self.module_overrides() {
            if let Some(enabled) = value {
                if enabled {
                    set.attach(id);
                } else {
                    set.detach(id);
                }
            }
        }
        set
    }

    /// Whether `module` is attached in the resolved module set.
    #[must_use]
    pub fn module_enabled(&self, module: ModuleId) -> bool {
        self.resolved_modules().contains(module)
    }

    /// Sets an explicit module override.
    pub fn set_module(&mut self, module: ModuleId, enabled: bool) {
        match module {
            ModuleId::Titlebar => self.modules.titlebar = Some(enabled),
            ModuleId::TabBar => self.modules.tab_bar = Some(enabled),
            ModuleId::MenuBar => self.modules.menu_bar = Some(enabled),
            ModuleId::StatusBar => self.modules.status_bar = Some(enabled),
            ModuleId::Sidebar => self.modules.sidebar = Some(enabled),
        }
    }

    /// Toggles a module override and returns its new effective state.
    pub fn toggle_module(&mut self, module: ModuleId) -> bool {
        let next = !self.module_enabled(module);
        self.set_module(module, next);
        next
    }

    fn module_overrides(&self) -> [(ModuleId, Option<bool>); 5] {
        [
            (ModuleId::Titlebar, self.modules.titlebar),
            (ModuleId::TabBar, self.modules.tab_bar),
            (ModuleId::MenuBar, self.modules.menu_bar),
            (ModuleId::StatusBar, self.modules.status_bar),
            (ModuleId::Sidebar, self.modules.sidebar),
        ]
    }
}

fn deserialize_skin<'de, D>(deserializer: D) -> Result<SkinId, D::Error>
where
    D: Deserializer<'de>,
{
    let value = String::deserialize(deserializer)?;
    value.parse::<SkinId>().map_err(serde::de::Error::custom)
}

fn serialize_skin<S>(skin: &SkinId, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    serializer.serialize_str(skin.as_str())
}

/// System font and fallback terminal font options (`[font]`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FontConfig {
    /// Font size in logical pixels used for system font rasterization and
    /// metrics; the built-in bitmap fallback keeps its own cell geometry.
    pub size: u32,
    /// Use the system monospace font engine when available; false keeps the
    /// built-in bitmap font. The deprecated top-level `use_system_font` key
    /// overrides this value when present.
    pub use_system: bool,
}

impl Default for FontConfig {
    fn default() -> Self {
        Self {
            size: 16,
            use_system: true,
        }
    }
}

/// Window decoration strategy.
///
/// - `native`: ask the compositor for server-side decorations and draw no
///   titlebar.
/// - `custom`: request no decorations and draw a client-side titlebar strip
///   with minimize, maximize and close hit targets.
/// - `hidden`: request no decorations and draw neither titlebar nor native
///   frame; the tab strip starts at the top edge.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TitlebarMode {
    /// Compositor-provided decorations.
    #[default]
    Native,
    /// Built-in client-side titlebar strip.
    Custom,
    /// No titlebar and no decorations.
    Hidden,
}

impl TitlebarMode {
    /// Every mode in settings display order.
    pub const ALL: [Self; 3] = [Self::Native, Self::Custom, Self::Hidden];

    /// Stable lowercase token used in configuration and settings UI.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Native => "native",
            Self::Custom => "custom",
            Self::Hidden => "hidden",
        }
    }

    /// Next mode, wrapping from [`Self::Hidden`] to [`Self::Native`].
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Native => Self::Custom,
            Self::Custom => Self::Hidden,
            Self::Hidden => Self::Native,
        }
    }

    /// Previous mode, wrapping from [`Self::Native`] to [`Self::Hidden`].
    #[must_use]
    pub const fn previous(self) -> Self {
        match self {
            Self::Native => Self::Hidden,
            Self::Custom => Self::Native,
            Self::Hidden => Self::Custom,
        }
    }

    /// Whether the host draws its own titlebar strip.
    #[must_use]
    pub const fn is_custom(self) -> bool {
        matches!(self, Self::Custom)
    }
}

impl std::fmt::Display for TitlebarMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}
