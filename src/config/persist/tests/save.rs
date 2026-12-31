// SPDX-License-Identifier: GPL-3.0-or-later

use std::fs;

use super::temp_dir::{TempDir, sample};
use crate::config::WindowConfig;
use crate::config::persist::save_atomic;

#[test]
fn saves_roundtrips_and_creates_parent_directories() {
    let dir = TempDir::new("create");
    let path = dir.join("nested/corvnox/window.conf");
    let config = sample();
    save_atomic(&path, &config).expect("save config");
    let text = fs::read_to_string(&path).expect("read saved config");
    let parsed = WindowConfig::parse(&text).expect("parse saved config");
    assert_eq!(parsed, config);
    let entries: Vec<_> = fs::read_dir(path.parent().expect("parent"))
        .expect("read parent")
        .map(|entry| entry.expect("entry").file_name())
        .collect();
    assert_eq!(entries, vec![std::ffi::OsString::from("window.conf")]);
}

#[test]
fn replaces_existing_file_without_leaving_temp_files() {
    let dir = TempDir::new("replace");
    let path = dir.join("window.conf");
    fs::write(&path, "title = \"Old\"\n").expect("seed config");
    let config = sample();
    save_atomic(&path, &config).expect("replace config");
    let parsed = WindowConfig::parse(&fs::read_to_string(&path).expect("read"))
        .expect("parse replaced config");
    assert_eq!(parsed.title, "Saved");
    assert_eq!(parsed.padding, 14);
    assert_eq!(parsed.clipboard, config.clipboard);
    assert_eq!(fs::read_dir(&dir.path).expect("read dir").count(), 1);
}
