// SPDX-License-Identifier: GPL-3.0-or-later

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use corvnox_skins::{SkinId, SkinRegistry};

use super::{MAX_SKIN_FILE_BYTES, load_registry_from_dir};

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(tag: &str) -> Self {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |duration| duration.as_nanos());
        let path = std::env::temp_dir().join(format!(
            "corvnox-window-skins-{tag}-{}-{nanos}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("create temp skins dir");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }

    fn write(&self, name: &str, contents: &str) {
        fs::write(self.path.join(name), contents).expect("write temp skin");
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn names(registry: &SkinRegistry) -> Vec<String> {
    registry
        .list()
        .iter()
        .map(|definition| definition.name.clone())
        .collect()
}

#[test]
fn loader_is_sorted_bounded_and_skips_bad_entries() {
    let dir = TempDir::new("dir");
    dir.write("b.toml", "name = \"beta\"\n");
    dir.write("a.toml", "name = \"aurora\"\n");
    dir.write("bad.toml", "name = [\n");
    dir.write("kitty.toml", "name = \"kitty\"\n");
    dir.write("notes.txt", "name = \"ignored\"\n");
    fs::create_dir_all(dir.path().join("nested")).expect("nested dir");
    fs::write(dir.path().join("nested/c.toml"), "name = \"nested\"\n").expect("nested skin");
    let big = format!("name = \"big\"\n# {}\n", "x".repeat(MAX_SKIN_FILE_BYTES));
    dir.write("big.toml", &big);
    #[cfg(unix)]
    std::os::unix::fs::symlink(dir.path().join("a.toml"), dir.path().join("link.toml"))
        .expect("symlink skin");

    let (registry, warnings) = load_registry_from_dir(dir.path());
    assert_eq!(
        names(&registry),
        [
            "macos-terminal",
            "iterm2",
            "kitty",
            "powershell",
            "aurora",
            "beta"
        ]
    );
    assert!(warnings.iter().any(|line| line.contains("bad.toml")));
    assert!(warnings.iter().any(|line| line.contains("kitty.toml")));
    assert!(warnings.iter().any(|line| line.contains("big.toml")));
    #[cfg(unix)]
    assert!(warnings.iter().any(|line| line.contains("link.toml")));

    let missing = dir.path().join("missing");
    let (builtin_only, missing_warnings) = load_registry_from_dir(&missing);
    assert_eq!(builtin_only.len(), SkinId::ALL.len());
    assert!(missing_warnings.is_empty());
}

#[test]
fn loader_caps_file_count_deterministically() {
    let dir = TempDir::new("cap");
    for index in 0..70 {
        let name = format!("s{index:02}");
        dir.write(&format!("{name}.toml"), &format!("name = \"{name}\"\n"));
    }
    let (registry, warnings) = load_registry_from_dir(dir.path());
    let loaded = names(&registry);
    assert_eq!(loaded.len(), 64);
    assert_eq!(loaded[4], "s00");
    assert_eq!(loaded[63], "s59");
    assert!(warnings.iter().any(|line| line.contains("64")));
}
