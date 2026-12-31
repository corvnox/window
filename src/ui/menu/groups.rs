// SPDX-License-Identifier: GPL-3.0-or-later

//! Skin heading to menu group resolution.

use corvnox_skins::SkinDefinition;

use super::catalog::GROUPS;
use super::group::MenuGroup;

fn group_for_title(title: &str) -> Option<&'static MenuGroup> {
    GROUPS
        .iter()
        .find(|group| group.title.eq_ignore_ascii_case(title))
}

/// Top-level menu groups in the definition's configured heading order.
///
/// Headings are matched case-insensitively against the built-in group
/// definitions; unknown headings are skipped.
#[must_use]
pub fn menu_groups(definition: &SkinDefinition) -> Vec<&'static MenuGroup> {
    definition
        .menu_labels
        .iter()
        .filter_map(|title| group_for_title(title))
        .collect()
}
