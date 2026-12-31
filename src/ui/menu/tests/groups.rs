// SPDX-License-Identifier: GPL-3.0-or-later

use corvnox_skins::{MenuCommand, SkinDefinition, SkinId, SkinRegistry};

use crate::panes::Rect;
use crate::ui::UiFont;

use super::super::{dropdown_layout, entries_for_group, heading_layout, menu_groups};

#[test]
fn groups_follow_skin_headings_and_resolve_entries() {
    let registry = SkinRegistry::builtin();
    for skin in SkinId::ALL {
        let definition = SkinDefinition::from(skin);
        let groups = menu_groups(&definition);
        assert!(!groups.is_empty(), "{skin:?}");
        for group in &groups {
            let entries = entries_for_group(&registry, &definition, group);
            assert!(!entries.is_empty(), "{} on {skin:?}", group.title);
            assert_eq!(entries.len(), group.commands.len());
        }
    }
    let mac = menu_groups(&SkinDefinition::from(SkinId::MacOsTerminal));
    assert_eq!(mac[0].title, "File");
    assert!(mac.iter().any(|group| group.title == "Interface"));
}

#[test]
fn custom_skin_headings_skip_unknown_and_use_canonical_entries() {
    let registry = SkinRegistry::builtin();
    let mut definition = SkinDefinition::from(SkinId::Kitty);
    definition.name = String::from("aurora");
    definition.menu_labels = vec![
        String::from("Unknown"),
        String::from("Edit"),
        String::from("Help"),
    ];
    let groups = menu_groups(&definition);
    assert_eq!(
        groups.iter().map(|group| group.title).collect::<Vec<_>>(),
        ["Edit", "Help"]
    );
    let edit = entries_for_group(&registry, &definition, groups[0]);
    assert!(edit.iter().any(|entry| entry.command == MenuCommand::Copy));
    assert!(edit.iter().any(|entry| entry.command == MenuCommand::Paste));
}

#[test]
fn modern_headings_and_dropdown_layout_fit_small_windows() {
    let mut font = UiFont::system(13.0, 1.0);
    let mut small = UiFont::system(11.0, 1.0);
    let registry = SkinRegistry::builtin();
    let skin = SkinDefinition::from(SkinId::MacOsTerminal);
    let groups = menu_groups(&skin);
    let bar = Rect::new(0, 0, 800, 24);
    let headings = heading_layout(&mut font, bar, &groups, 1.0);
    assert!(!headings.is_empty());
    for heading in &headings {
        assert!(heading.rect.x + heading.rect.width <= 800);
    }
    let entries = entries_for_group(&registry, &skin, groups[0]);
    let anchor = headings[0].rect;
    let layout = dropdown_layout(&mut font, &mut small, anchor, &entries, 800, 600, 1.0);
    assert!(layout.panel.x + layout.panel.width <= 800);
    assert!(layout.panel.y + layout.panel.height <= 600);
    assert_eq!(layout.items.len(), entries.len());
    // Narrow/tiny window clamps rather than overflowing.
    let tiny = dropdown_layout(&mut font, &mut small, anchor, &entries, 40, 30, 1.0);
    assert!(tiny.panel.x + tiny.panel.width <= 40);
    assert!(tiny.panel.y + tiny.panel.height <= 30);
}
