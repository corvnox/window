// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::TabsConfig;
use crate::ui::Color;

use super::super::{TabColorOverride, TabColorRules};
use super::fixtures::rule;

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
