// SPDX-License-Identifier: GPL-3.0-or-later

//! Menu entry resolution for a group.

use corvnox_skins::{MenuEntry, SkinDefinition, SkinId, SkinRegistry};

use super::group::MenuGroup;

/// Resolves the skin menu entries listed by `group` through `registry`.
///
/// Built-in skins keep their registry menu ordering; custom skins use the
/// canonical `MenuCommand::ALL` ordering exposed by the registry.
#[must_use]
pub fn entries_for_group(
    registry: &SkinRegistry,
    definition: &SkinDefinition,
    group: &MenuGroup,
) -> Vec<MenuEntry> {
    let all = registry
        .menu_entries(&definition.name)
        .unwrap_or_else(|| corvnox_skins::menu_entries(SkinId::Kitty));
    group
        .commands
        .iter()
        .filter_map(|command| all.iter().find(|entry| entry.command == *command).copied())
        .collect()
}
