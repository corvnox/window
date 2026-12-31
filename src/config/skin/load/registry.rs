// SPDX-License-Identifier: GPL-3.0-or-later

//! Registry construction from definitions and the default skins directory.

use corvnox_skins::{SkinDefinition, SkinRegistry};

use super::dir::load_registry_from_dir;
use super::paths::default_skins_dir;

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
