// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded read and parse of one skin file.

use std::fs::{self, File};
use std::io::Read;
use std::path::Path;

use corvnox_skins::SkinDefinition;

use super::paths::MAX_SKIN_FILE_BYTES;

pub(super) fn load_skin_file(path: &Path) -> Result<SkinDefinition, String> {
    let metadata =
        fs::symlink_metadata(path).map_err(|error| format!("cannot read metadata: {error}"))?;
    if !metadata.file_type().is_file() {
        return Err(String::from(
            "not a regular file (symlinks are not followed)",
        ));
    }
    if metadata.len() > MAX_SKIN_FILE_BYTES as u64 {
        return Err(format!("file exceeds {MAX_SKIN_FILE_BYTES} bytes"));
    }
    let file = File::open(path).map_err(|error| format!("cannot open: {error}"))?;
    let mut reader = file.take((MAX_SKIN_FILE_BYTES as u64).saturating_add(1));
    let mut bytes = Vec::new();
    reader
        .read_to_end(&mut bytes)
        .map_err(|error| format!("cannot read: {error}"))?;
    if bytes.len() > MAX_SKIN_FILE_BYTES {
        return Err(format!("file exceeds {MAX_SKIN_FILE_BYTES} bytes"));
    }
    let text = String::from_utf8(bytes).map_err(|_| String::from("file is not valid UTF-8"))?;
    super::super::dto::parse_skin(&text).map_err(|error| format!("invalid skin: {error}"))
}
