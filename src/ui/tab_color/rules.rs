// SPDX-License-Identifier: GPL-3.0-or-later

//! Compiled tab color rule set and per-tab resolution.

use crate::config::TabsConfig;

use super::overrides::TabColorOverride;
use super::rule::CompiledRule;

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
