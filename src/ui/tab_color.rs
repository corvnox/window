// SPDX-License-Identifier: GPL-3.0-or-later

//! Pure per-tab color rule compilation and resolution.
//!
//! Precedence is: global `[ui.tabs]` color overrides, then every matching
//! `[[ui.tabs.color_rules]]` entry in order (later rules override individual
//! fields), then a manual per-tab override. Resolution produces straight RGBA
//! [`Color`] overrides; painting applies theme/skin fallbacks for missing
//! fields.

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

#[derive(Clone, Debug, PartialEq, Eq)]
struct CompiledRule {
    match_title: Option<Vec<char>>,
    match_cwd: Option<Vec<char>>,
    colors: TabColorOverride,
}

impl CompiledRule {
    fn compile(rule: &TabColorRuleConfig) -> Option<Self> {
        if rule.match_title.is_none() && rule.match_cwd.is_none() {
            return None;
        }
        let match_title = rule
            .match_title
            .as_deref()
            .map(|pattern| pattern.chars().map(|ch| ch.to_ascii_lowercase()).collect());
        let match_cwd = rule
            .match_cwd
            .as_deref()
            .map(|pattern| pattern.chars().collect());
        Some(Self {
            match_title,
            match_cwd,
            colors: TabColorOverride::from_rule(rule),
        })
    }

    fn matches(&self, title_lower: &str, cwd: Option<&str>) -> bool {
        if let Some(pattern) = &self.match_title
            && !glob_matches(pattern, title_lower)
        {
            return false;
        }
        if let Some(pattern) = &self.match_cwd {
            let Some(cwd) = cwd else {
                return false;
            };
            if !glob_matches(pattern, cwd) {
                return false;
            }
        }
        true
    }
}

/// Compiled tab color rules ready for per-tab resolution.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TabColorRules {
    rules: Vec<CompiledRule>,
}

impl TabColorRules {
    /// Compiles the rules from `[ui.tabs]`; invalid entries are skipped.
    #[must_use]
    pub fn from_config(tabs: &TabsConfig) -> Self {
        let rules = tabs
            .color_rules
            .iter()
            .filter_map(CompiledRule::compile)
            .collect();
        Self { rules }
    }

    /// Number of compiled rules.
    #[must_use]
    pub fn len(&self) -> usize {
        self.rules.len()
    }

    /// Whether there are no compiled rules.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    /// Resolves the effective color overrides for one tab.
    ///
    /// `base` holds the global `[ui.tabs]` overrides; matching rules are
    /// applied in configuration order and `manual` is applied last.
    #[must_use]
    pub fn resolve(
        &self,
        base: &TabColorOverride,
        title: &str,
        cwd: Option<&str>,
        manual: &TabColorOverride,
    ) -> TabColorOverride {
        let mut resolved = *base;
        if !self.rules.is_empty() {
            let title_lower: String = title.chars().map(|ch| ch.to_ascii_lowercase()).collect();
            for rule in &self.rules {
                if rule.matches(&title_lower, cwd) {
                    resolved.apply(&rule.colors);
                }
            }
        }
        resolved.apply(manual);
        resolved
    }
}

fn glob_matches(pattern: &[char], text: &str) -> bool {
    let chars: Vec<char> = text.chars().collect();
    let mut pattern_index = 0_usize;
    let mut text_index = 0_usize;
    let mut star_index = None;
    let mut star_text_index = 0_usize;
    while text_index < chars.len() {
        if pattern_index < pattern.len()
            && (pattern[pattern_index] == '?' || pattern[pattern_index] == chars[text_index])
        {
            pattern_index += 1;
            text_index += 1;
        } else if pattern_index < pattern.len() && pattern[pattern_index] == '*' {
            star_index = Some(pattern_index);
            star_text_index = text_index;
            pattern_index += 1;
        } else if let Some(star) = star_index {
            pattern_index = star + 1;
            star_text_index += 1;
            text_index = star_text_index;
        } else {
            return false;
        }
    }
    while pattern_index < pattern.len() && pattern[pattern_index] == '*' {
        pattern_index += 1;
    }
    pattern_index == pattern.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(title: Option<&str>, cwd: Option<&str>) -> TabColorRuleConfig {
        TabColorRuleConfig {
            match_title: title.map(str::to_owned),
            match_cwd: cwd.map(str::to_owned),
            ..TabColorRuleConfig::default()
        }
    }

    #[test]
    fn glob_matches_star_question_and_bounds() {
        let pattern: Vec<char> = "log*".chars().collect();
        assert!(glob_matches(&pattern, "logs"));
        assert!(glob_matches(&pattern, "log"));
        assert!(!glob_matches(&pattern, "catalog"));
        let pattern: Vec<char> = "a?c".chars().collect();
        assert!(glob_matches(&pattern, "abc"));
        assert!(!glob_matches(&pattern, "ac"));
        let pattern: Vec<char> = "*".chars().collect();
        assert!(glob_matches(&pattern, ""));
        let pattern: Vec<char> = "".chars().collect();
        assert!(glob_matches(&pattern, ""));
        assert!(!glob_matches(&pattern, "x"));
        let pattern: Vec<char> = "/srv/*/logs".chars().collect();
        assert!(glob_matches(&pattern, "/srv/app/logs"));
        assert!(!glob_matches(&pattern, "/srv/app/bin"));
    }

    #[test]
    fn rules_merge_in_order_and_manual_override_wins() {
        let mut first = rule(Some("logs*"), None);
        first.active_bg = Some("#101010".to_owned());
        first.accent = Some("#111111".to_owned());
        let mut second = rule(Some("*logs*"), None);
        second.active_bg = Some("#202020".to_owned());
        second.active_fg = Some("#f0f0f0".to_owned());
        let tabs = TabsConfig {
            color_rules: vec![first, second],
            ..TabsConfig::default()
        };
        let compiled = TabColorRules::from_config(&tabs);
        assert_eq!(compiled.len(), 2);
        let base = TabColorOverride::default();
        let resolved = compiled.resolve(&base, "LOGS app", None, &base);
        assert_eq!(resolved.active_bg, Some(Color::rgb(0x20, 0x20, 0x20)));
        assert_eq!(resolved.active_fg, Some(Color::rgb(0xf0, 0xf0, 0xf0)));
        assert_eq!(resolved.accent, Some(Color::rgb(0x11, 0x11, 0x11)));
        let manual = TabColorOverride {
            accent: Some(Color::rgb(1, 2, 3)),
            ..TabColorOverride::default()
        };
        let resolved = compiled.resolve(&base, "logs", None, &manual);
        assert_eq!(resolved.accent, Some(Color::rgb(1, 2, 3)));
    }

    #[test]
    fn both_matchers_are_required_and_cwd_is_case_sensitive() {
        let mut rule = rule(Some("build"), Some("/srv/*"));
        rule.active_bg = Some("#010203".to_owned());
        let tabs = TabsConfig {
            color_rules: vec![rule],
            ..TabsConfig::default()
        };
        let compiled = TabColorRules::from_config(&tabs);
        let base = TabColorOverride::default();
        assert_eq!(
            compiled
                .resolve(&base, "build", Some("/srv/app"), &base)
                .active_bg,
            Some(Color::rgb(1, 2, 3))
        );
        assert_eq!(
            compiled
                .resolve(&base, "build", Some("/SRV/app"), &base)
                .active_bg,
            None
        );
        assert_eq!(
            compiled.resolve(&base, "build", None, &base).active_bg,
            None
        );
        assert_eq!(
            compiled
                .resolve(&base, "other", Some("/srv/app"), &base)
                .active_bg,
            None
        );
    }

    #[test]
    fn invalid_rules_and_colors_are_ignored() {
        let empty = rule(None, None);
        let mut bad_color = rule(Some("x"), None);
        bad_color.active_bg = Some("not-a-color".to_owned());
        let tabs = TabsConfig {
            color_rules: vec![empty, bad_color],
            ..TabsConfig::default()
        };
        let compiled = TabColorRules::from_config(&tabs);
        assert_eq!(compiled.len(), 1);
        let base = TabColorOverride::default();
        let resolved = compiled.resolve(&base, "x", None, &base);
        assert_eq!(resolved.active_bg, None);
    }

    #[test]
    fn global_config_colors_are_parsed() {
        let tabs = TabsConfig {
            strip_bg: Some("#000000".to_owned()),
            active_bg: Some("#303030".to_owned()),
            active_fg: Some("#ffffff".to_owned()),
            inactive_bg: Some("#101010".to_owned()),
            inactive_fg: Some("#909090".to_owned()),
            accent: Some("#e6b84c".to_owned()),
            ..TabsConfig::default()
        };
        let overrides = TabColorOverride::from_config(&tabs);
        assert_eq!(overrides.active_bg, Some(Color::rgb(0x30, 0x30, 0x30)));
        assert_eq!(overrides.active_fg, Some(Color::rgb(255, 255, 255)));
        assert_eq!(overrides.inactive_bg, Some(Color::rgb(0x10, 0x10, 0x10)));
        assert_eq!(overrides.inactive_fg, Some(Color::rgb(0x90, 0x90, 0x90)));
        assert_eq!(overrides.accent, Some(Color::rgb(0xe6, 0xb8, 0x4c)));
    }
}
