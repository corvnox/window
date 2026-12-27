// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded loader for the user skins directory and registry builder.

use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use corvnox_skins::{SkinDefinition, SkinRegistry};

/// Maximum number of `*.toml` skin files accepted from the user directory.
pub const MAX_SKIN_FILES: usize = 64;

/// Maximum size in bytes of one custom skin TOML file (64 KiB).
pub const MAX_SKIN_FILE_BYTES: usize = 64 * 1024;

/// Hard cap on directory entries inspected before sorting candidates.
const MAX_DIR_ENTRIES: usize = 4096;

/// Default user skins directory: `$XDG_CONFIG_HOME/corvnox/skins` or
/// `$HOME/.config/corvnox/skins`.
#[must_use]
pub fn default_skins_dir() -> Option<PathBuf> {
    if let Some(dir) = std::env::var_os("XDG_CONFIG_HOME").filter(|value| !value.is_empty()) {
        return Some(PathBuf::from(dir).join("corvnox").join("skins"));
    }
    std::env::var_os("HOME")
        .filter(|value| !value.is_empty())
        .map(|home| {
            PathBuf::from(home)
                .join(".config")
                .join("corvnox")
                .join("skins")
        })
}

/// Builds a registry seeded with the four built-ins plus `definitions`.
///
/// Registration uses the explicit `SkinRegistry` duplicate/capacity policy:
/// invalid, duplicate (including built-in names) and over-capacity entries are
/// rejected and reported as warning strings, never overriding earlier skins.
#[must_use]
pub fn build_registry(
    definitions: impl IntoIterator<Item = SkinDefinition>,
) -> (SkinRegistry, Vec<String>) {
    let mut registry = SkinRegistry::builtin();
    let mut warnings = Vec::new();
    for definition in definitions {
        let name = definition.name.clone();
        if let Err(error) = registry.register(definition) {
            warnings.push(format!("skipped skin {name:?}: {error}"));
        }
    }
    (registry, warnings)
}

/// Loads the default user skins directory from the environment.
///
/// Missing directories are normal and yield only the built-ins.
#[must_use]
pub fn load_default_registry() -> (SkinRegistry, Vec<String>) {
    match default_skins_dir() {
        Some(dir) => load_registry_from_dir(&dir),
        None => (SkinRegistry::builtin(), Vec::new()),
    }
}

/// Loads top-level `*.toml` regular files from `dir` in sorted order.
///
/// No recursion or symlink following is performed. Files larger than
/// [`MAX_SKIN_FILE_BYTES`] or beyond [`MAX_SKIN_FILES`] are ignored; invalid,
/// duplicate, unreadable or non-UTF-8 files are skipped with warnings.
#[must_use]
pub fn load_registry_from_dir(dir: &Path) -> (SkinRegistry, Vec<String>) {
    let mut registry = SkinRegistry::builtin();
    let mut warnings = Vec::new();
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            return (registry, warnings);
        }
        Err(error) => {
            warnings.push(format!(
                "cannot read skins directory {}: {error}",
                dir.display()
            ));
            return (registry, warnings);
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
    for path in paths {
        match load_skin_file(&path) {
            Ok(definition) => {
                if let Err(error) = registry.register(definition) {
                    warnings.push(format!("skipped skin {}: {error}", path.display()));
                }
            }
            Err(message) => {
                warnings.push(format!("skipped skin {}: {message}", path.display()));
            }
        }
    }
    (registry, warnings)
}

fn load_skin_file(path: &Path) -> Result<SkinDefinition, String> {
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
    super::dto::parse_skin(&text).map_err(|error| format!("invalid skin: {error}"))
}
