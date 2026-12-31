// SPDX-License-Identifier: GPL-3.0-or-later

use std::fs;

use super::reloaded::expect_reloaded;
use super::temp_file::TempFile;
use crate::config::WindowConfig;
use crate::config::reload::{ConfigWatcher, ReloadResult};

#[test]
fn invalid_toml_reports_error_and_keeps_last_good_state() {
    let file = TempFile::new("invalid");
    file.write("title = \"Good\"\n");
    let mut watcher = ConfigWatcher::new_at(file.path());

    let good = expect_reloaded(&mut watcher);
    assert_eq!(good.title, "Good");
    let good_len = watcher.last_len();
    let good_modified = watcher.last_modified();
    assert!(good_len.is_some());

    file.write("title = \n");
    match watcher.poll() {
        ReloadResult::Error(error) => {
            let message = error.to_string();
            assert!(
                message.contains("invalid TOML"),
                "unexpected error: {message}"
            );
        }
        other => panic!("expected Error, got {other:?}"),
    }
    // The failed read does not become the new baseline.
    assert_eq!(watcher.last_len(), good_len);
    assert_eq!(watcher.last_modified(), good_modified);
    assert!(matches!(watcher.poll(), ReloadResult::Error(_)));

    // Fixing the file recovers, even after repeated errors.
    file.write("title = \"Recovered\"\ncell_width = 11\n");
    let recovered = expect_reloaded(&mut watcher);
    assert_eq!(recovered.title, "Recovered");
    assert_eq!(recovered.cell_width, 11);
    assert!(watcher.poll().is_unchanged());
}

#[test]
fn validation_error_is_reported_as_config_error() {
    let file = TempFile::new("validation");
    file.write("cell_width = 0\n");
    let mut watcher = ConfigWatcher::new_at(file.path());
    match watcher.poll() {
        ReloadResult::Error(error) => {
            assert!(
                error.to_string().contains("cell_width"),
                "unexpected error: {error}"
            );
        }
        other => panic!("expected Error, got {other:?}"),
    }
    assert_eq!(watcher.last_len(), None);
    // Nothing was loaded, so the next poll still reports the error.
    assert!(matches!(watcher.poll(), ReloadResult::Error(_)));

    file.write("cell_width = 9\n");
    assert_eq!(expect_reloaded(&mut watcher).cell_width, 9);
    assert!(watcher.poll().is_unchanged());
}

#[test]
fn deleting_file_reloads_defaults_once_then_unchanged() {
    let file = TempFile::new("delete");
    file.write("title = \"Custom\"\n");
    let mut watcher = ConfigWatcher::new_at(file.path());
    assert_eq!(expect_reloaded(&mut watcher).title, "Custom");
    assert!(watcher.last_len().is_some());

    fs::remove_file(file.path()).expect("remove temp config");
    match watcher.poll() {
        ReloadResult::Reloaded(config) => assert_eq!(config, WindowConfig::default()),
        other => panic!("expected defaults after delete, got {other:?}"),
    }
    assert_eq!(watcher.last_modified(), None);
    assert_eq!(watcher.last_len(), None);
    assert!(watcher.poll().is_unchanged());

    // Recreating the file loads it again after the missing state.
    file.write("title = \"Back\"\n");
    assert_eq!(expect_reloaded(&mut watcher).title, "Back");
    assert!(watcher.poll().is_unchanged());
}
