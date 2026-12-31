// SPDX-License-Identifier: GPL-3.0-or-later

//! Per-tab color overrides and rule color parsing.

use crate::config::{TabColorRuleConfig, TabsConfig, parse_hex_color};
use crate::ui::Color;

/// Optional color overrides for one tab (active/inactive fill, text, accent).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TabColorOverride {
    /// Active tab background.
    pub active_bg: Option<Color>,
    /// Active tab foreground.
    pub active_fg: Option<Color>,
    /// Inactive tab background.
    pub inactive_bg: Option<Color>,
    /// Inactive tab foreground.
    pub inactive_fg: Option<Color>,
    /// Active-tab indicator/accent.
    pub accent: Option<Color>,
}

impl TabColorOverride {
    /// Parses the global `[ui.tabs]` color fields; invalid colors are ignored.
    #[must_use]
    pub fn from_config(tabs: &TabsConfig) -> Self {
        Self {
            active_bg: parse_color(&tabs.active_bg),
            active_fg: parse_color(&tabs.active_fg),
            inactive_bg: parse_color(&tabs.inactive_bg),
            inactive_fg: parse_color(&tabs.inactive_fg),
            accent: parse_color(&tabs.accent),
        }
    }

    /// Builds overrides from one configured rule.
    #[must_use]
    pub fn from_rule(rule: &TabColorRuleConfig) -> Self {
        Self {
            active_bg: parse_color(&rule.active_bg),
            active_fg: parse_color(&rule.active_fg),
            inactive_bg: parse_color(&rule.inactive_bg),
            inactive_fg: parse_color(&rule.inactive_fg),
            accent: parse_color(&rule.accent),
        }
    }

    /// Applies every `Some` field from `other` on top of `self`.
    pub fn apply(&mut self, other: &Self) {
        if other.active_bg.is_some() {
            self.active_bg = other.active_bg;
        }
        if other.active_fg.is_some() {
            self.active_fg = other.active_fg;
        }
        if other.inactive_bg.is_some() {
            self.inactive_bg = other.inactive_bg;
        }
        if other.inactive_fg.is_some() {
            self.inactive_fg = other.inactive_fg;
        }
        if other.accent.is_some() {
            self.accent = other.accent;
        }
    }
}

fn parse_color(value: &Option<String>) -> Option<Color> {
    value
        .as_deref()
        .and_then(parse_hex_color)
        .map(|[r, g, b]| Color::rgb(r, g, b))
}
