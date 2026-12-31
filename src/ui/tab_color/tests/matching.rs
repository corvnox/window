// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::TabsConfig;
use crate::ui::Color;

use super::super::glob::glob_matches;
use super::super::{TabColorOverride, TabColorRules};
use super::fixtures::rule;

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
