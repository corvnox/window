// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::PluginsConfig;

use super::*;

fn widget(id: &str, label: &str, action: Option<&str>) -> SurfaceWidget {
    SurfaceWidget {
        id: id.into(),
        label: label.into(),
        action: action.map(str::to_owned),
        capability: if action.is_some() {
            WidgetCapability::Action
        } else {
            WidgetCapability::Label
        },
    }
}

#[test]
fn registry_enforces_limits_and_sanitizes() {
    let config = PluginsConfig {
        enabled: true,
        max_surfaces: 2,
        max_widgets: 2,
        surfaces: vec!["status".into(), "overlay".into(), "bogus".into()],
    };
    let registry = PluginRegistry::from_config(&config);
    assert_eq!(registry.len(), 2);
    assert!(registry.surfaces().iter().all(|s| s.widgets.len() == 1));

    let good = PluginSurface {
        plugin: "demo".into(),
        kind: SurfaceKind::Sidebar,
        widgets: vec![widget("w1", "Label\u{1b}", Some("ToggleCopyMode"))],
    };
    let mut small = PluginRegistry {
        enabled: true,
        max_surfaces: 2,
        max_widgets: 2,
        surfaces: Vec::new(),
    };
    assert!(small.register(good.clone()));
    assert_eq!(small.surfaces()[0].plugin, "demo");
    assert_eq!(small.surfaces()[0].widgets[0].label, "Label");
    assert!(!small.register(good));

    let bad_action = PluginSurface {
        plugin: "bad".into(),
        kind: SurfaceKind::Status,
        widgets: vec![widget("a", "A", Some("Bad Action"))],
    };
    assert!(!small.register(bad_action));
    let too_many = PluginSurface {
        plugin: "other".into(),
        kind: SurfaceKind::Overlay,
        widgets: vec![
            widget("a", "A", None),
            widget("b", "B", None),
            widget("c", "C", None),
        ],
    };
    assert!(!small.register(too_many));

    let mut disabled = PluginRegistry::from_config(&PluginsConfig::default());
    assert!(!disabled.enabled());
    assert!(disabled.is_empty());
    assert!(!disabled.register(PluginSurface {
        plugin: "x".into(),
        kind: SurfaceKind::Status,
        widgets: vec![widget("a", "A", None)],
    }));
}
