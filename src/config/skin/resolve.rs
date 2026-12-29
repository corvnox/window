// SPDX-License-Identifier: GPL-3.0-or-later

//! Runtime skin-name validation and registry lookup with kitty fallback.

use corvnox_skins::{MAX_SKIN_NAME_LEN, SkinDefinition, SkinId, SkinRegistry};

/// Built-in skin used when a configured skin name cannot be resolved.
pub const DEFAULT_SKIN_NAME: &str = "kitty";

/// Whether `name` is a syntactically valid skin id.
///
/// Valid ids are `1..=MAX_SKIN_NAME_LEN` bytes of lowercase ASCII `[a-z0-9_-]`
/// and start and end with an alphanumeric character.
#[must_use]
pub fn is_valid_skin_name(name: &str) -> bool {
    if name.is_empty() || name.len() > MAX_SKIN_NAME_LEN {
        return false;
    }
    let allowed = |byte: u8| {
        byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-' || byte == b'_'
    };
    if !name.bytes().all(allowed) {
        return false;
    }
    let first = name.as_bytes()[0];
    let last = name.as_bytes()[name.len() - 1];
    first.is_ascii_alphanumeric() && last.is_ascii_alphanumeric()
}

/// Cycles through `names` (built-ins then custom), wrapping at both ends.
///
/// Unknown `current` values resolve through [`SkinId`] aliases, then `kitty`,
/// then the first entry; returns `None` only for an empty list.
#[must_use]
pub fn cycle_skin_name(current: &str, names: &[String], forward: bool) -> Option<String> {
    if names.is_empty() {
        return None;
    }
    let canonical = current.parse::<SkinId>().ok().map(SkinId::as_str);
    let index = names
        .iter()
        .position(|name| name == current)
        .or_else(|| canonical.and_then(|alias| names.iter().position(|name| name == alias)))
        .or_else(|| names.iter().position(|name| name == DEFAULT_SKIN_NAME))
        .unwrap_or(0);
    let len = names.len();
    let next = if forward {
        (index + 1) % len
    } else {
        (index + len - 1) % len
    };
    Some(names[next].clone())
}

/// Resolves `name` in `registry`, returning the definition and an optional
/// warning when the name is unknown.
///
/// Exact custom and built-in names win; built-in aliases parsed by
/// [`SkinId::from_str`] map to their canonical built-in entry. Unknown names
/// fall back to built-in `kitty` with a warning string and never panic.
#[must_use]
pub fn resolve_skin(registry: &SkinRegistry, name: &str) -> (SkinDefinition, Option<String>) {
    if let Some(definition) = registry.get(name) {
        return (definition.clone(), None);
    }
    if let Ok(id) = name.parse::<SkinId>()
        && let Some(definition) = registry.get(id.as_str())
    {
        return (definition.clone(), None);
    }
    let fallback = registry
        .get(DEFAULT_SKIN_NAME)
        .cloned()
        .or_else(|| {
            registry
                .list()
                .first()
                .map(|definition| (*definition).clone())
        })
        .unwrap_or_else(|| SkinDefinition::from(SkinId::Kitty));
    let warning = format!("unknown skin {name:?}; falling back to {:?}", fallback.name);
    (fallback, Some(warning))
}
