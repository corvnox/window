// SPDX-License-Identifier: GPL-3.0-or-later

//! Compiled tab color matching rule.

use crate::config::TabColorRuleConfig;

use super::glob::glob_matches;
use super::overrides::TabColorOverride;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct CompiledRule {
    match_title: Option<Vec<char>>,
    match_cwd: Option<Vec<char>>,
    pub(super) colors: TabColorOverride,
}

impl CompiledRule {
    pub(super) fn compile(rule: &TabColorRuleConfig) -> Option<Self> {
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

    pub(super) fn matches(&self, title_lower: &str, cwd: Option<&str>) -> bool {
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
