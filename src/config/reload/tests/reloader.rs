// SPDX-License-Identifier: GPL-3.0-or-later

use super::reloaded::expect_reloaded;
use super::temp_file::TempFile;
use crate::config::reload::{ConfigReloader, ConfigWatcher, ReloadEvent};

#[test]
fn reloader_applies_valid_configs_and_keeps_last_good_on_error() {
    let file = TempFile::new("reloader");
    file.write("title = \"One\"\n");
    let mut watcher = ConfigWatcher::new_at(file.path());
    let first = expect_reloaded(&mut watcher);
    let mut reloader = ConfigReloader::new(watcher, first.clone());
    assert_eq!(reloader.current(), &first);
    assert_eq!(reloader.last_error(), None);

    match reloader.poll() {
        ReloadEvent::Unchanged => {}
        other => panic!("expected Unchanged, got {other:?}"),
    }

    file.write("title = \"Two\"\ncell_width = 11\n");
    match reloader.poll() {
        ReloadEvent::Applied(config) => {
            assert_eq!(config.title, "Two");
            assert_eq!(config.cell_width, 11);
            assert_eq!(reloader.current(), &config);
        }
        other => panic!("expected Applied, got {other:?}"),
    }

    file.write("title = \n");
    match reloader.poll() {
        ReloadEvent::Error {
            message,
            first_report,
        } => {
            assert!(message.contains("invalid TOML"), "{message}");
            assert!(first_report);
            assert_eq!(reloader.last_error(), Some(message.as_str()));
        }
        other => panic!("expected Error, got {other:?}"),
    }
    // Last good config survives the failed reload.
    assert_eq!(reloader.current().title, "Two");
    assert_eq!(reloader.current().cell_width, 11);
    match reloader.poll() {
        ReloadEvent::Error {
            first_report,
            message,
        } => {
            assert!(!first_report);
            assert!(message.contains("invalid TOML"));
        }
        other => panic!("expected repeated Error, got {other:?}"),
    }

    file.write("title = \"Three\"\n");
    match reloader.poll() {
        ReloadEvent::Applied(config) => {
            assert_eq!(config.title, "Three");
            assert_eq!(reloader.last_error(), None);
        }
        other => panic!("expected recovery, got {other:?}"),
    }
}
