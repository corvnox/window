// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::WindowConfig;

use super::super::SettingsField;
use super::fixtures::{opened, select};

#[test]
fn feature_toggles_edit_new_config_keys_and_validate() {
    let mut state = opened(&WindowConfig::default());
    for (field, check) in [
        (SettingsField::BlocksEnabled, 0),
        (SettingsField::LinksEnabled, 1),
        (SettingsField::NotificationsEnabled, 2),
        (SettingsField::RestoreEnabled, 3),
        (SettingsField::QuakeEnabled, 4),
        (SettingsField::BroadcastEnabled, 5),
        (SettingsField::CopyModeEnabled, 6),
        (SettingsField::ProfilesEnabled, 7),
        (SettingsField::A11yEnabled, 8),
        (SettingsField::GalleryLivePreview, 9),
        (SettingsField::SshEnabled, 10),
        (SettingsField::PluginsEnabled, 11),
        (SettingsField::ShortcutsEnabled, 12),
        (SettingsField::ShellIntegrationEnabled, 13),
        (SettingsField::PanesPerPaneZoom, 14),
        (SettingsField::ExportEnabled, 15),
        (SettingsField::TabPinBlocksClose, 16),
        (SettingsField::CursorBlink, 17),
        (SettingsField::MotionReduced, 18),
    ] {
        select(&mut state, field);
        let before = state.value_label();
        assert!(state.toggle(), "field {check}");
        assert_ne!(state.value_label(), before, "field {check}");
        let _ = state.toggle();
        assert_eq!(state.value_label(), before, "field {check}");
        state.adjust(1);
        assert_eq!(state.value_label(), before, "adjust no-op {check}");
    }
    let draft = state.commit();
    assert!(draft.validate().is_ok());
}

#[test]
fn committing_new_features_draft_keeps_roundtrip_valid() {
    let mut state = opened(&WindowConfig::default());
    select(&mut state, SettingsField::RestoreEnabled);
    assert!(state.toggle());
    select(&mut state, SettingsField::QuakeEnabled);
    assert!(state.toggle());
    let draft = state.commit();
    assert!(draft.restore.enabled);
    assert!(draft.quake.enabled);
    let text = toml::to_string(&draft).expect("serialize");
    let parsed = WindowConfig::parse(&text).expect("parse");
    assert_eq!(parsed.restore, draft.restore);
    assert_eq!(parsed.quake, draft.quake);
}
