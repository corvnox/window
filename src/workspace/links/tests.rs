// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::LinksConfig;

use super::*;

#[test]
fn policy_sanitizes_and_allowlists_schemes() {
    let config = LinksConfig::default();
    let policy = LinkPolicy::from_config(&config);
    assert!(policy.requires_confirmation());
    assert_eq!(
        policy.accept("https://example.com/a\u{1b}[31m\u{200b}"),
        Some("https://example.com/a[31m".into())
    );
    assert!(policy.accept("file:///etc/passwd").is_none());
    assert!(policy.accept("javascript:alert(1)").is_none());
    assert!(policy.accept("https://example.com/\u{200b}").is_some());
    assert!(policy.accept("1bad:test").is_none());
    let mut disabled = config.clone();
    disabled.enabled = false;
    assert!(
        LinkPolicy::from_config(&disabled)
            .accept("https://x")
            .is_none()
    );
    let mut custom = config;
    custom.allowed_schemes = vec!["irc".into()];
    assert!(
        LinkPolicy::from_config(&custom)
            .accept("IRC://server")
            .is_some()
    );
}

#[test]
fn hover_and_link_context_menu() {
    let policy = LinkPolicy::from_config(&LinksConfig::default());
    let mut hover = LinkHover::default();
    assert!(!hover.underline(&policy));
    hover.set(Some("https://example.com".into()));
    assert!(hover.underline(&policy));
    assert_eq!(hover.uri(), Some("https://example.com"));
    hover.clear();
    assert!(link_menu_items(None).is_empty());
    let items = link_menu_items(Some("https://example.com"));
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].0, LinkMenuAction::Open);
}
