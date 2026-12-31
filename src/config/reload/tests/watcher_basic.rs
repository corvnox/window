// SPDX-License-Identifier: GPL-3.0-or-later

use std::fs;

use super::reloaded::expect_reloaded;
use super::temp_file::TempFile;
use crate::config::WindowConfig;
use crate::config::reload::{ConfigWatcher, ReloadResult};

#[test]
fn watcher_without_path_uses_defaults() {
    let mut watcher = ConfigWatcher::new();
    assert_eq!(watcher, ConfigWatcher::default());
    assert_eq!(watcher.path(), None);
    assert_eq!(watcher.last_modified(), None);
    assert_eq!(watcher.last_len(), None);
    match watcher.poll() {
        ReloadResult::Reloaded(config) => assert_eq!(config, WindowConfig::default()),
        other => panic!("expected defaults, got {other:?}"),
    }
    assert!(watcher.poll().is_unchanged());
    assert!(watcher.poll().config().is_none());
    assert!(watcher.poll().error().is_none());
}

#[test]
fn missing_file_reloads_defaults_once_then_unchanged() {
    let file = TempFile::new("missing");
    let mut watcher = ConfigWatcher::new_at(file.path());
    assert_eq!(watcher.path(), Some(file.path()));
    assert_eq!(watcher.last_len(), None);

    match watcher.poll() {
        ReloadResult::Reloaded(config) => assert_eq!(config, WindowConfig::default()),
        other => panic!("expected defaults, got {other:?}"),
    }
    assert_eq!(watcher.last_modified(), None);
    assert_eq!(watcher.last_len(), None);
    assert!(watcher.poll().is_unchanged());

    // Creating the file is observed as a change.
    file.write("title = \"Created\"\n");
    let created = expect_reloaded(&mut watcher);
    assert_eq!(created.title, "Created");
    assert_eq!(
        watcher.last_len(),
        Some(fs::metadata(file.path()).expect("meta").len())
    );
    assert!(watcher.poll().is_unchanged());
}

#[test]
fn initial_load_unchanged_then_content_change() {
    let file = TempFile::new("modify");
    file.write("title = \"First\"\ncell_width = 9\n");
    let mut watcher = ConfigWatcher::new_at(file.path());

    let first = expect_reloaded(&mut watcher);
    assert_eq!(first.title, "First");
    assert_eq!(first.cell_width, 9);
    assert_eq!(first.cell_height, WindowConfig::default().cell_height);
    assert!(watcher.last_modified().is_some() || watcher.last_len().is_some());
    assert_eq!(
        watcher.last_len(),
        Some(fs::metadata(file.path()).expect("meta").len())
    );
    assert!(matches!(watcher.poll(), ReloadResult::Unchanged));

    // Longer content guarantees a size change even on coarse mtime clocks.
    file.write("title = \"Second configuration with a longer title\"\ncell_width = 12\n");
    let second = expect_reloaded(&mut watcher);
    assert_eq!(second.title, "Second configuration with a longer title");
    assert_eq!(second.cell_width, 12);
    assert_eq!(second.cell_height, first.cell_height);
    assert!(watcher.poll().is_unchanged());
}
