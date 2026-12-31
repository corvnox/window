// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_skins::{SkinDefinition, SkinId, SkinRegistry};

use crate::config::skin::build_registry;

fn names(registry: &SkinRegistry) -> Vec<String> {
    registry
        .list()
        .iter()
        .map(|definition| definition.name.clone())
        .collect()
}

#[test]
fn build_registry_keeps_builtins_first_and_rejects_duplicates() {
    let mut first = SkinDefinition::from(SkinId::Kitty);
    first.name = String::from("aurora");
    let mut duplicate = SkinDefinition::from(SkinId::Kitty);
    duplicate.name = String::from("aurora");
    let mut builtin_name = SkinDefinition::from(SkinId::Kitty);
    builtin_name.name = String::from("kitty");
    let (registry, warnings) = build_registry([first, duplicate, builtin_name]);
    assert_eq!(
        names(&registry),
        ["macos-terminal", "iterm2", "kitty", "powershell", "aurora"]
    );
    assert_eq!(warnings.len(), 2);
    assert!(warnings.iter().any(|line| line.contains("aurora")));
    assert!(warnings.iter().any(|line| line.contains("kitty")));
}
