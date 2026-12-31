// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded directory candidate discovery.

use std::fs;
use std::path::{Path, PathBuf};

use super::paths::{MAX_DIR_ENTRIES, MAX_SKIN_FILES};

pub(super) fn collect_candidates(dir: &Path, warnings: &mut Vec<String>) -> Vec<PathBuf> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Vec::new(),
        Err(error) => {
            warnings.push(format!(
                "cannot read skins directory {}: {error}",
                dir.display()
            ));
            return Vec::new();
        }
    };
    let mut paths = Vec::new();
    for (index, entry) in entries.enumerate() {
        if index >= MAX_DIR_ENTRIES {
            warnings.push(format!(
                "skins directory {} has too many entries; ignoring the rest",
                dir.display()
            ));
            break;
        }
        let entry = match entry {
            Ok(entry) => entry,
            Err(error) => {
                warnings.push(format!(
                    "cannot read entry in skins directory {}: {error}",
                    dir.display()
                ));
                continue;
            }
        };
        let path = entry.path();
        if path.extension().and_then(|extension| extension.to_str()) != Some("toml") {
            continue;
        }
        match entry.file_type() {
            Ok(file_type) if file_type.is_file() => paths.push(path),
            Ok(file_type) if file_type.is_symlink() => {
                warnings.push(format!("skipped symlink skin file {}", path.display()));
            }
            Ok(_) => {}
            Err(error) => warnings.push(format!("cannot inspect {}: {error}", path.display())),
        }
    }
    paths.sort();
    if paths.len() > MAX_SKIN_FILES {
        let ignored = paths.len() - MAX_SKIN_FILES;
        warnings.push(format!(
            "skins directory {} exceeds {MAX_SKIN_FILES} files; ignoring {ignored}",
            dir.display()
        ));
        paths.truncate(MAX_SKIN_FILES);
    }
    paths
}
