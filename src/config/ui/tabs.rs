// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab strip and per-tab color rule schema (`[ui.tabs]`).

use serde::{Deserialize, Serialize};

/// Maximum `[[ui.tabs.color_rules]]` entries.
pub const MAX_TAB_COLOR_RULES: usize = 64;
/// Maximum characters in a tab color rule match pattern.
pub const MAX_TAB_MATCH_PATTERN_CHARS: usize = 128;

/// Per-tab color rule keyed by title/cwd wildcard matchers (`[[ui.tabs.color_rules]]`).
///
/// A rule must define at least `match_title` or `match_cwd`; when both are
/// present both must match. `*` matches any sequence and `?` one character.
/// Title matching is ASCII case-insensitive; cwd matching is case-sensitive.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TabColorRuleConfig {
    /// Optional wildcard pattern matched against the tab title.
    pub match_title: Option<String>,
    /// Optional wildcard pattern matched against the active pane cwd.
    pub match_cwd: Option<String>,
    /// Optional active tab background (`#rrggbb`).
    pub active_bg: Option<String>,
    /// Optional active tab foreground (`#rrggbb`).
    pub active_fg: Option<String>,
    /// Optional inactive tab background (`#rrggbb`).
    pub inactive_bg: Option<String>,
    /// Optional inactive tab foreground (`#rrggbb`).
    pub inactive_fg: Option<String>,
    /// Optional active-tab indicator/accent (`#rrggbb`).
    pub accent: Option<String>,
}

/// Tab strip typography, padding, buttons and optional color overrides (`[ui.tabs]`).
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct TabsConfig {
    /// Show the tab strip and its buttons (default true).
    pub enabled: bool,
    /// Tab label font size in logical pixels (`6..=64`).
    pub font_size: u32,
    /// Logical horizontal padding from the tab strip edges (`0..=128`).
    pub padding_x: u32,
    /// Logical vertical padding from the tab strip edges (`0..=64`).
    pub padding_y: u32,
    /// Show the new-tab action button in the tab strip.
    pub show_new_button: bool,
    /// Show per-tab close buttons.
    pub show_close_button: bool,
    /// Optional tab strip background (`#rrggbb`); default theme chrome background.
    pub strip_bg: Option<String>,
    /// Optional active tab background (`#rrggbb`); default theme panel.
    pub active_bg: Option<String>,
    /// Optional active tab text (`#rrggbb`); default theme foreground.
    pub active_fg: Option<String>,
    /// Optional inactive tab background (`#rrggbb`); default recessed panel.
    pub inactive_bg: Option<String>,
    /// Optional inactive tab text (`#rrggbb`); default muted foreground.
    pub inactive_fg: Option<String>,
    /// Optional active-tab indicator/accent (`#rrggbb`); default theme accent.
    pub accent: Option<String>,
    /// Ordered per-tab color rules; later matching rules override earlier
    /// fields, and a manual per-tab override wins over every rule.
    pub color_rules: Vec<TabColorRuleConfig>,
}

impl Default for TabsConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            font_size: 13,
            padding_x: 14,
            padding_y: 5,
            show_new_button: true,
            show_close_button: true,
            strip_bg: None,
            active_bg: None,
            active_fg: None,
            inactive_bg: None,
            inactive_fg: None,
            accent: None,
            color_rules: Vec::new(),
        }
    }
}
