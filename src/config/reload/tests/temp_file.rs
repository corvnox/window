// SPDX-License-Identifier: GPL-3.0-or-later

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

pub(super) struct TempFile {
    path: PathBuf,
}

impl TempFile {
    pub(super) fn new(tag: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .map_or(0, |duration| duration.as_nanos());
        let path = std::env::temp_dir().join(format!(
            "corvnox-window-reload-{tag}-{}-{nanos}.conf",
            std::process::id()
        ));
        let _ = fs::remove_file(&path);
        Self { path }
    }

    pub(super) fn path(&self) -> &Path {
        &self.path
    }

    pub(super) fn write(&self, contents: &str) {
        fs::write(&self.path, contents).expect("write temp config");
    }
}

impl Drop for TempFile {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}
