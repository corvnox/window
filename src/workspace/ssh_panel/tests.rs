// SPDX-License-Identifier: GPL-3.0-or-later

use std::path::PathBuf;

use crate::config::SshPanelConfig;

use super::*;

#[cfg(unix)]
fn fake_helper(dir: &std::path::Path, name: &str, body: &str) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let path = dir.join(name);
    std::fs::write(&path, body).unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path
}

#[cfg(unix)]
fn temp_dir(name: &str) -> PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let dir =
        std::env::temp_dir().join(format!("corvnox-ssh-{name}-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn ssh_panel_capabilities_default_disabled_and_hidden_without_helper() {
    let config = SshPanelConfig::default();
    let panel = SshPanel::initialize(&config);
    assert!(!panel.is_enabled() && !panel.is_visible());
    assert!(!panel.can_spawn() && !panel.can_network() && !panel.can_connect());
    assert!(list_profiles(&config).is_err());
    assert!(conn(&config, "prod").is_none());
    let missing = SshPanelConfig {
        enabled: true,
        helper: "/nonexistent/corvnox-ssh".into(),
        ..SshPanelConfig::default()
    };
    assert!(!SshPanel::initialize(&missing).is_visible());
    assert!(detect_helper("/nonexistent/corvnox-ssh").is_none());
}

#[cfg(unix)]
#[test]
fn fake_helper_lists_shows_connects_and_times_out() {
    let dir = temp_dir("fake");
    let helper = fake_helper(
        &dir,
        "corvnox-ssh",
        "#!/bin/sh\ncase \"$1\" in\nlist) printf 'prod\\nstaging\\nbad name\\nprod\\n' ;;\nshow) printf 'host=example\\n\\033[31m\\n' ;;\n*) exit 9 ;;\nesac\n",
    );
    let helper_str = helper.to_string_lossy().into_owned();
    let mut config = SshPanelConfig {
        enabled: true,
        helper: helper_str,
        allow_spawn: true,
        allow_network: true,
        ..SshPanelConfig::default()
    };
    assert!(detect_helper(&config.helper).is_some());
    let profiles = list_profiles(&config).expect("list");
    assert_eq!(profiles.len(), 2);
    assert_eq!(profiles[0].name, "prod");
    assert_eq!(profiles[1].name, "staging");
    let detail = show_profile(&config, "prod").expect("show");
    assert!(detail.contains("host=example"));
    assert!(!detail.contains('\u{1b}'));
    assert_eq!(
        conn(&config, "prod"),
        Some(vec!["connect".to_owned(), "prod".to_owned()])
    );
    assert!(conn(&config, "../bad").is_none());

    let mut panel = SshPanel::initialize(&config);
    assert!(panel.is_visible());
    assert!(panel.set_profiles(profiles));
    assert_eq!(panel.selected().unwrap().name, "prod");
    assert_eq!(panel.next_profile().unwrap().name, "staging");

    config.allow_network = false;
    assert!(show_profile(&config, "prod").is_err());
    assert!(conn(&config, "prod").is_none());
    config.allow_network = true;
    config.allow_spawn = false;
    assert!(list_profiles(&config).is_err());

    let slow = fake_helper(&dir, "slow", "#!/bin/sh\nsleep 2\n");
    let timeout_config = SshPanelConfig {
        enabled: true,
        helper: slow.to_string_lossy().into_owned(),
        allow_spawn: true,
        timeout_ms: 100,
        ..SshPanelConfig::default()
    };
    assert!(list_profiles(&timeout_config).is_err());
    let _ = std::fs::remove_dir_all(dir);
}
