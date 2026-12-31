// SPDX-License-Identifier: GPL-3.0-or-later

//! Bounded profile loader from config entries and a regular-file directory.

use std::path::{Path, PathBuf};

use crate::config::{ProfileEntryConfig, ProfilesConfig};

use super::model::{Profile, Profiles};
use super::paths::default_profiles_dir;

/// Loads validated profiles from embedded entries then `[profiles].directory`
/// (or the default XDG directory). Invalid/oversized/secret-like files are
/// skipped; scanning is non-recursive and ignores symlinks.
#[must_use]
pub fn load_profiles(config: &ProfilesConfig) -> Profiles {
    if !config.enabled {
        return Profiles::default();
    }
    let mut entries = Vec::new();
    let mut names = Vec::new();
    for entry in &config.entries {
        if entries.len() >= config.max_profiles {
            break;
        }
        if let Some(profile) = Profile::from_entry(entry)
            && !names.contains(&profile.name)
        {
            names.push(profile.name.clone());
            entries.push(profile);
        }
    }
    let dir = config
        .directory
        .as_deref()
        .map(PathBuf::from)
        .or_else(default_profiles_dir);
    if let Some(dir) = dir {
        load_dir(&dir, config, &mut names, &mut entries);
    }
    Profiles::new(entries)
}

fn load_dir(dir: &Path, config: &ProfilesConfig, names: &mut Vec<String>, out: &mut Vec<Profile>) {
    let Ok(read) = std::fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = read
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().and_then(|ext| ext.to_str()) == Some("toml"))
        .collect();
    paths.sort();
    for path in paths {
        if out.len() >= config.max_profiles {
            break;
        }
        let Ok(meta) = std::fs::symlink_metadata(&path) else {
            continue;
        };
        if !meta.file_type().is_file() || meta.len() > config.max_file_bytes as u64 {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(&path) else {
            continue;
        };
        let Ok(entry) = toml::from_str::<ProfileEntryConfig>(&text) else {
            continue;
        };
        let stem = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .map(str::to_owned);
        let entry = ProfileEntryConfig {
            name: stem.unwrap_or(entry.name),
            ..entry
        };
        if let Some(profile) = Profile::from_entry(&entry)
            && !names.contains(&profile.name)
            && !out.iter().any(|existing| existing.name == profile.name)
        {
            names.push(profile.name.clone());
            out.push(profile);
        }
    }
}
