// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_skins::{SkinDefinition, SkinId};

use crate::config::skin::{DEFAULT_SKIN_NAME, build_registry, cycle_skin_name, resolve_skin};

#[test]
fn resolve_skin_falls_back_to_kitty_with_warning() {
    let mut custom = SkinDefinition::from(SkinId::Kitty);
    custom.name = String::from("aurora");
    let (registry, warnings) = build_registry([custom]);
    assert!(warnings.is_empty());

    let (definition, warning) = resolve_skin(&registry, "aurora");
    assert_eq!(definition.name, "aurora");
    assert!(warning.is_none());

    let (alias, warning) = resolve_skin(&registry, "mac");
    assert_eq!(alias.name, "macos-terminal");
    assert!(warning.is_none());

    let (fallback, warning) = resolve_skin(&registry, "ghost");
    assert_eq!(fallback.name, DEFAULT_SKIN_NAME);
    assert!(
        warning
            .as_deref()
            .is_some_and(|text| text.contains("ghost"))
    );
}

#[test]
fn cycle_skin_name_wraps_and_handles_unknown_and_aliases() {
    let names: Vec<String> = ["macos-terminal", "iterm2", "kitty", "powershell", "aurora"]
        .into_iter()
        .map(String::from)
        .collect();
    assert_eq!(
        cycle_skin_name("kitty", &names, true).as_deref(),
        Some("powershell")
    );
    assert_eq!(
        cycle_skin_name("powershell", &names, true).as_deref(),
        Some("aurora")
    );
    assert_eq!(
        cycle_skin_name("aurora", &names, true).as_deref(),
        Some("macos-terminal")
    );
    assert_eq!(
        cycle_skin_name("macos-terminal", &names, false).as_deref(),
        Some("aurora")
    );
    assert_eq!(
        cycle_skin_name("mac", &names, true).as_deref(),
        Some("iterm2")
    );
    assert_eq!(
        cycle_skin_name("ghost", &names, true).as_deref(),
        Some("powershell")
    );
    assert_eq!(cycle_skin_name("kitty", &[], true), None);
}
