// SPDX-License-Identifier: GPL-3.0-or-later

//! Logical-pixel chrome, skin, module, font and titlebar schema pieces.

use corvnox_skins::{ModuleId, ModuleSet, SkinId, default_modules};
use serde::{Deserialize, Serialize};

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
/// Scrollbar presentation style.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScrollbarMode {
    /// No visible scrollbar; wheel/touchpad scrolling still works.
    Hidden,
    /// Minimal thin accent line with a wider invisible drag target (default).
    #[default]
    Line,
    /// Track plus thumb bar with the configured bar width.
    Bar,
}

impl ScrollbarMode {
    /// Every mode in settings/cycling order.
    pub const ALL: [Self; 3] = [Self::Hidden, Self::Line, Self::Bar];

    /// Stable lowercase token used in configuration and settings UI.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Hidden => "hidden",
            Self::Line => "line",
            Self::Bar => "bar",
        }
    }

    /// Next preset in cycle order.
    #[must_use]
    pub const fn next(self) -> Self {
        match self {
            Self::Hidden => Self::Line,
            Self::Line => Self::Bar,
            Self::Bar => Self::Hidden,
        }
    }

    /// Previous preset in cycle order.
    #[must_use]
    pub const fn previous(self) -> Self {
        match self {
            Self::Hidden => Self::Bar,
            Self::Line => Self::Hidden,
            Self::Bar => Self::Line,
        }
    }
}

/// Scrollbar presentation geometry (`[ui.scrollbar]`).
///
/// Colors are derived from the active theme (`background` and `focus` accent),
/// so skins/theme presets keep styling the bar. Defaults to the minimal line
/// style; `mode = "hidden"` removes the bar while keeping natural wheel and
/// touchpad scrolling.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ScrollbarConfig {
    /// Presentation mode: `hidden`, `line` (default) or `bar`.
    pub mode: ScrollbarMode,
    /// Logical thickness of the `line` thumb/rail (`1..=16`).
    pub line_width: u32,
    /// Logical thickness of the `bar` track/thumb (`3..=64`).
    pub bar_width: u32,
    /// Logical gap between the bar and the pane right edge (`0..=64`).
    pub margin: u32,
    /// Logical minimum thumb length (`4..=256`).
    pub min_thumb: u32,
}

impl Default for ScrollbarConfig {
    fn default() -> Self {
        Self {
            mode: ScrollbarMode::Line,
            line_width: 2,
            bar_width: 12,
            margin: 2,
            min_thumb: 24,
        }
    }
}

/// Tab strip typography and edge padding (`[ui.tabs]`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TabsConfig {
    /// Tab label font size in logical pixels (`6..=64`).
    pub font_size: u32,
    /// Logical horizontal padding from the tab strip edges (`0..=128`).
    pub padding_x: u32,
    /// Logical vertical padding from the tab strip edges (`0..=64`).
    pub padding_y: u32,
}

impl Default for TabsConfig {
    fn default() -> Self {
        Self {
            font_size: 13,
            padding_x: 14,
            padding_y: 5,
        }
    }
}

/// UI chrome dimensions and module/scrollbar preferences (`[ui]`).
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
    /// Draw the accent focus ring/glow around the active pane (off by default).
    pub focus_ring: bool,
    /// Maximum tab slot width in logical pixels.
    pub tab_width: u32,
    /// Interchangeable UI skin id: a built-in name (`macos-terminal`,
    /// `iterm2`, `kitty`, `powershell`) or a custom `[a-z0-9_-]` name loaded
    /// from the user skins directory.
    pub skin: String,
    /// Optional active-tab indicator override: `none`, `top`, `bottom`/`line`,
    /// or `dot`. `None` inherits the selected skin's `tabs.accent`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tab_indicator: Option<String>,
    /// Attachable/detachable module overrides.
    pub modules: ModuleConfig,
    /// Scrollbar presentation and geometry (`[ui.scrollbar]`).
    pub scrollbar: ScrollbarConfig,
    /// Tab strip typography and padding (`[ui.tabs]`).
    pub tabs: TabsConfig,
}

impl Default for UiConfig {
    fn default() -> Self {
        Self {
            tab_bar_height: 36,
            pane_gap: 2,
            pane_border: 0,
            focus_border: 2,
            focus_ring: false,
            tab_width: 180,
            skin: String::from("kitty"),
            tab_indicator: None,
            modules: ModuleConfig::default(),
            scrollbar: ScrollbarConfig::default(),
            tabs: TabsConfig::default(),
        }
    }
}

impl UiConfig {
    /// Resolves the attached modules: built-in/default skin defaults overridden
    /// by explicit configuration entries.
    ///
    /// Custom or unknown names fall back to kitty's defaults here; the app
    /// layer resolves custom skins through [`crate::config::SkinRegistry`] and
    /// applies the same overrides with [`Self::resolved_modules_with_defaults`].
    #[must_use]
    pub fn resolved_modules(&self) -> ModuleSet {
        let skin = self.skin.parse::<SkinId>().unwrap_or_default();
        self.resolved_modules_with_defaults(default_modules(skin))
    }

    /// Applies explicit `[ui.modules]` overrides on top of `defaults`.
    #[must_use]
    pub fn resolved_modules_with_defaults(&self, defaults: ModuleSet) -> ModuleSet {
        let mut set = defaults;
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

/// System font and fallback terminal font options (`[font]`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FontConfig {
    /// Font size in logical pixels used for system font rasterization and
    /// metrics; the built-in bitmap fallback keeps its own cell geometry.
    pub size: u32,
    /// Use the system monospace font engine when available; false keeps the
    /// built-in bitmap font. The deprecated top-level `use_system_font` key
    /// overrides this value when present.
    pub use_system: bool,
    /// Optional font family preference matched case-insensitively against
    /// system filenames and family names; falls back to system discovery when
    /// unset, unmatched, or unloadable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub family: Option<String>,
    /// Optional explicit TTF/OTF/TTC font file path; takes precedence over
    /// `family` and falls back to system discovery when unloadable.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

impl Default for FontConfig {
    fn default() -> Self {
        Self {
            size: 12,
            use_system: true,
            family: None,
            path: None,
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
