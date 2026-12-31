// SPDX-License-Identifier: GPL-3.0-or-later

use crate::config::{ProfileEntryConfig, ProfilesConfig};

use super::*;

fn temp_dir(name: &str) -> std::path::PathBuf {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_nanos());
    let dir = std::env::temp_dir().join(format!(
        "corvnox-profiles-{name}-{}-{nanos}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[test]
fn profiles_load_embedded_and_directory_and_reject_secrets() {
    let dir = temp_dir("load");
    std::fs::write(
        dir.join("work.toml"),
        "shell = \"/bin/zsh\"\ncwd = \"/work\"\nenv_allowlist = [\"LANG\"]\n",
    )
    .unwrap();
    std::fs::write(
        dir.join("secret.toml"),
        "shell = \"/bin/sh\"\npassword = \"hunter2\"\n",
    )
    .unwrap();
    std::fs::write(dir.join("bad.toml"), "shell = \"bad\\u{1b}\"\n").unwrap();
    std::fs::write(dir.join("ignored.txt"), "shell = \"/bin/sh\"\n").unwrap();
    let config = ProfilesConfig {
        directory: Some(dir.to_string_lossy().into_owned()),
        max_profiles: 4,
        entries: vec![ProfileEntryConfig {
            name: "embedded".into(),
            shell: "/bin/bash".into(),
            cwd: Some("/home".into()),
            env_allowlist: vec!["LANG".into()],
            theme: Some("dracula".into()),
        }],
        ..ProfilesConfig::default()
    };
    let profiles = load_profiles(&config);
    assert_eq!(profiles.len(), 2);
    assert_eq!(profiles.get(0).unwrap().name, "embedded");
    assert_eq!(profiles.get(1).unwrap().name, "work");
    assert_eq!(profiles.get(1).unwrap().cwd.as_deref(), Some("/work"));
    assert_eq!(Profiles::cycle(1, 2), 0);
    assert_eq!(Profiles::cycle(0, 0), 0);
    let disabled = ProfilesConfig {
        enabled: false,
        ..config
    };
    assert!(load_profiles(&disabled).is_empty());
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn profile_validation_rejects_secret_env_and_bad_names() {
    let mut entry = ProfileEntryConfig::default();
    assert!(validate_profile(&entry).is_some());
    assert_eq!(Profile::from_entry(&entry).unwrap().env_values().len(), 0);
    entry.env_allowlist = vec!["API_TOKEN".into()];
    assert!(validate_profile(&entry).is_none());
    entry.env_allowlist = vec!["1BAD".into()];
    assert!(validate_profile(&entry).is_none());
    entry.env_allowlist.clear();
    entry.name = "bad name".into();
    assert!(validate_profile(&entry).is_none());
    entry.name = "ok".into();
    entry.cwd = Some("bad\u{1b}".into());
    assert!(validate_profile(&entry).is_none());
}
