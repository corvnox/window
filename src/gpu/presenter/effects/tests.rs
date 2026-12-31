// SPDX-License-Identifier: GPL-3.0-or-later

//! Effect stage unit tests.

use crate::config::EffectsConfig;

use super::EffectStage;

#[test]
fn config_enabled_requires_enabled_flag_and_non_empty_shaders() {
    assert!(!EffectStage::config_enabled(&EffectsConfig::default()));
    assert!(!EffectStage::config_enabled(&EffectsConfig {
        enabled: false,
        shaders: vec!["x-trail".to_owned()],
        ..EffectsConfig::default()
    }));
    assert!(!EffectStage::config_enabled(&EffectsConfig {
        enabled: true,
        shaders: Vec::new(),
        ..EffectsConfig::default()
    }));
    assert!(EffectStage::config_enabled(&EffectsConfig {
        enabled: true,
        shaders: vec!["x-trail".to_owned()],
        ..EffectsConfig::default()
    }));
}

#[test]
fn default_stage_holds_no_chain_or_deadline() {
    let mut stage = EffectStage::default();
    assert!(!stage.has_effects());
    assert!(!stage.is_active());
    assert_eq!(stage.deadline_ms(), None);
    stage.resize(320, 200);
    assert!(!stage.has_effects());
}
