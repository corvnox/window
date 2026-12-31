// SPDX-License-Identifier: GPL-3.0-or-later

//! Directory scan and registry population.

use std::path::Path;

use corvnox_skins::SkinRegistry;

use super::file::load_skin_file;
use super::scan::collect_candidates;

/// Loads top-level `*.toml` regular files from `dir` in sorted order.
///
/// No recursion or symlink following is performed. Files larger than
/// [`MAX_SKIN_FILE_BYTES`](super::MAX_SKIN_FILE_BYTES) or beyond
/// [`MAX_SKIN_FILES`](super::MAX_SKIN_FILES) are ignored; invalid,
/// duplicate, unreadable or non-UTF-8 files are skipped with warnings.
#[must_use]
pub fn load_registry_from_dir(dir: &Path) -> (SkinRegistry, Vec<String>) {
    let mut registry = SkinRegistry::builtin();
    let mut warnings = Vec::new();
    for path in collect_candidates(dir, &mut warnings) {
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
