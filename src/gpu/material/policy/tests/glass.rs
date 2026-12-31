// SPDX-License-Identifier: GPL-3.0-or-later

//! Glass-selection policy tests.

use crate::config::{BackgroundMode, TransparencyFallback as ConfigTransparencyFallback};
use corvnox_platform::window_material::{WindowMaterial, resolve_material};

use super::super::{glass_for_config, material_request};
use super::fixtures::{config, platform_with};

#[test]
fn glass_follows_material_or_explicit_blur_with_transparency() {
    let mut cfg = config();
    let blur = resolve_material(material_request(&cfg), platform_with(true, true, false));
    assert!(!glass_for_config(&cfg, blur));

    cfg.ui.window.background = BackgroundMode::Blur;
    let expected = resolve_material(material_request(&cfg), platform_with(true, true, false));
    assert_eq!(expected.applied, WindowMaterial::Blur);
    assert!(glass_for_config(&cfg, expected));

    cfg.ui.window.background = BackgroundMode::Solid;
    cfg.ui.window.opacity = 0.6;
    cfg.ui.window.blur = true;
    let fallback = resolve_material(material_request(&cfg), platform_with(true, false, false));
    assert_eq!(fallback.applied, WindowMaterial::Solid);
    assert!(glass_for_config(&cfg, fallback));

    let reduced = resolve_material(material_request(&cfg), platform_with(true, true, true));
    assert!(reduced.reduced_transparency);
    assert_eq!(reduced.applied, WindowMaterial::Solid);
    assert!(!glass_for_config(&cfg, reduced));
    cfg.ui.window.transparency.fallback = ConfigTransparencyFallback::Dim;
    let reduced_dim = resolve_material(material_request(&cfg), platform_with(true, true, true));
    assert!(reduced_dim.reduced_transparency);
    assert_eq!(reduced_dim.applied, WindowMaterial::Transparent);
    assert!(!glass_for_config(&cfg, reduced_dim));
}
