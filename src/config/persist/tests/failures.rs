// SPDX-License-Identifier: GPL-3.0-or-later

use std::fs;

use super::temp_dir::{TempDir, sample};
use crate::config::WindowConfig;
use crate::config::persist::save_atomic;

#[test]
fn invalid_config_keeps_last_good_file_and_no_temp_file() {
    let dir = TempDir::new("invalid");
    let path = dir.join("window.conf");
    let original = "title = \"Last Good\"\n";
    fs::write(&path, original).expect("seed config");
    let bad = WindowConfig {
        cell_width: 0,
        ..WindowConfig::default()
    };
    let error = save_atomic(&path, &bad).expect_err("invalid config rejected");
    assert!(error.to_string().contains("cell_width"));
    assert_eq!(fs::read_to_string(&path).expect("read original"), original);
    assert_eq!(fs::read_dir(&dir.path).expect("read dir").count(), 1);
}

#[test]
fn rename_failure_removes_temp_and_keeps_destination() {
    let dir = TempDir::new("failure");
    let destination = dir.join("window.conf");
    fs::create_dir(&destination).expect("create blocking directory");
    let error = save_atomic(&destination, &sample()).expect_err("directory target fails");
    assert!(error.to_string().contains("cannot write"));
    assert!(destination.is_dir());
    let entries: Vec<_> = fs::read_dir(&dir.path)
        .expect("read dir")
        .map(|entry| entry.expect("entry").file_name())
        .collect();
    assert_eq!(entries, vec![std::ffi::OsString::from("window.conf")]);
}

#[test]
fn parent_directory_failure_is_reported() {
    let dir = TempDir::new("parent");
    let blocker = dir.join("blocker");
    fs::write(&blocker, "not a directory").expect("write blocker");
    let path = blocker.join("window.conf");
    let error = save_atomic(&path, &sample()).expect_err("parent failure");
    assert!(error.to_string().contains("cannot create config directory"));
    assert_eq!(
        fs::read_to_string(&blocker).expect("blocker intact"),
        "not a directory"
    );
}
