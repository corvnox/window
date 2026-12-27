// SPDX-License-Identifier: GPL-3.0-or-later

//! Pure layout for the actionable menu bar module.

use corvnox_skins::{MenuCommand, MenuEntry, SkinDefinition, SkinId, SkinRegistry};

use crate::panes::Rect;
use crate::ui::{UiFont, text_height, text_width};

/// One laid-out menu bar button in window pixels.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MenuItemRect {
    /// Index into the skin menu entry slice.
    pub index: usize,
    /// Button rectangle.
    pub rect: Rect,
}

/// Lays out menu bar buttons left to right at `scale`, clipping to `width`.
#[must_use]
pub fn layout_menu(
    entries: &[MenuEntry],
    width: u32,
    height: u32,
    scale: u32,
) -> Vec<MenuItemRect> {
    if entries.is_empty() || width == 0 || height == 0 {
        return Vec::new();
    }
    let scale = scale.clamp(1, 8);
    let pad = (6 * scale).max(1);
    let gap = (2 * scale).max(1);
    let text_h = text_height(scale);
    let y = height.saturating_sub(text_h) / 2;
    let mut items = Vec::new();
    let mut x = 0_u32;
    for (index, entry) in entries.iter().enumerate() {
        if x >= width {
            break;
        }
        let label_w = text_width(entry.label, scale);
        let slot = label_w.saturating_add(pad.saturating_mul(2)).max(1);
        let available = width.saturating_sub(x);
        let w = slot.min(available).max(1);
        items.push(MenuItemRect {
            index,
            rect: Rect::new(x, y, w, height),
        });
        x = x.saturating_add(slot).saturating_add(gap);
    }
    items
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::panes::Rect;

    fn entries() -> &'static [MenuEntry] {
        corvnox_skins::menu_entries(corvnox_skins::SkinId::Kitty)
    }

    #[test]
    fn lays_out_items_with_padding_and_clips_to_width() {
        let items = layout_menu(entries(), 400, 24, 1);
        assert!(!items.is_empty());
        assert_eq!(items[0].rect.x, 0);
        assert!(items[0].rect.y > 0);
        assert_eq!(items[0].rect.height, 24);
        for pair in items.windows(2) {
            assert!(pair[1].rect.x > pair[0].rect.x);
        }
        for item in &items {
            assert!(item.rect.x.saturating_add(item.rect.width) <= 400);
        }
        let all = layout_menu(entries(), 100_000, 24, 1);
        assert_eq!(all.len(), entries().len());
    }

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

    #[test]
    fn empty_inputs_produce_no_items() {
        assert!(layout_menu(&[], 400, 24, 1).is_empty());
        assert!(layout_menu(entries(), 0, 24, 1).is_empty());
        assert!(layout_menu(entries(), 400, 0, 1).is_empty());
        let wide = layout_menu(entries(), 4, 24, 1);
        assert!(wide.iter().all(|item| item.rect.x + item.rect.width <= 4));
        let _ = Rect::new(0, 0, 1, 1);
    }
}

/// One top-level menu heading with the commands shown in its dropdown.
#[derive(Clone, Copy, Debug)]
pub struct MenuGroup {
    /// Visible heading label.
    pub title: &'static str,
    /// Commands listed in the dropdown, in order.
    pub commands: &'static [MenuCommand],
}

static GROUPS: [MenuGroup; 12] = [
    MenuGroup {
        title: "File",
        commands: &[
            MenuCommand::NewTab,
            MenuCommand::CloseTab,
            MenuCommand::Quit,
        ],
    },
    MenuGroup {
        title: "Shell",
        commands: &[
            MenuCommand::NewTab,
            MenuCommand::NextTab,
            MenuCommand::PreviousTab,
            MenuCommand::CloseTab,
        ],
    },
    MenuGroup {
        title: "Edit",
        commands: &[MenuCommand::Copy, MenuCommand::Paste],
    },
    MenuGroup {
        title: "View",
        commands: &[
            MenuCommand::TogglePalette,
            MenuCommand::OpenSettings,
            MenuCommand::ToggleFullscreen,
        ],
    },
    MenuGroup {
        title: "Tabs",
        commands: &[
            MenuCommand::NewTab,
            MenuCommand::CloseTab,
            MenuCommand::NextTab,
            MenuCommand::PreviousTab,
        ],
    },
    MenuGroup {
        title: "Layout",
        commands: &[
            MenuCommand::SplitVertical,
            MenuCommand::SplitHorizontal,
            MenuCommand::ClosePane,
        ],
    },
    MenuGroup {
        title: "Panes",
        commands: &[
            MenuCommand::SplitVertical,
            MenuCommand::SplitHorizontal,
            MenuCommand::ClosePane,
        ],
    },
    MenuGroup {
        title: "Interface",
        commands: &[MenuCommand::NextSkin, MenuCommand::PreviousSkin],
    },
    MenuGroup {
        title: "Modules",
        commands: &[
            MenuCommand::ToggleTabBar,
            MenuCommand::ToggleMenuBar,
            MenuCommand::ToggleStatusBar,
            MenuCommand::ToggleSidebar,
        ],
    },
    MenuGroup {
        title: "Window",
        commands: &[
            MenuCommand::ToggleFullscreen,
            MenuCommand::NextTab,
            MenuCommand::PreviousTab,
        ],
    },
    MenuGroup {
        title: "iTerm2",
        commands: &[
            MenuCommand::NextSkin,
            MenuCommand::PreviousSkin,
            MenuCommand::OpenSettings,
            MenuCommand::Quit,
        ],
    },
    MenuGroup {
        title: "Help",
        commands: &[MenuCommand::OpenSettings, MenuCommand::Quit],
    },
];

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

/// Laid-out top-level menu heading.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HeadingLayout {
    /// Index into [`menu_groups`].
    pub index: usize,
    /// Heading rectangle in window pixels.
    pub rect: Rect,
}

/// Lays out modern menu headings with the system UI font.
#[must_use]
pub fn heading_layout(
    font: &mut UiFont,
    bar: Rect,
    groups: &[&MenuGroup],
    scale: f32,
) -> Vec<HeadingLayout> {
    let mut headings = Vec::new();
    if groups.is_empty() || bar.width == 0 || bar.height == 0 {
        return headings;
    }
    let pad = (10.0 * scale).round().max(6.0) as i32;
    let gap = (2.0 * scale).round().max(1.0) as i32;
    let mut cursor_x = bar.x as i32 + (4.0 * scale).round().max(2.0) as i32;
    let max_x = (bar.x + bar.width) as i32 - pad;
    for (index, group) in groups.iter().enumerate() {
        let width = font.measure(group.title) as i32 + pad * 2;
        if cursor_x + width > max_x {
            break;
        }
        headings.push(HeadingLayout {
            index,
            rect: Rect::new(cursor_x as u32, bar.y, width as u32, bar.height),
        });
        cursor_x += width + gap;
    }
    headings
}

/// Laid-out dropdown item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DropdownItemLayout {
    /// Entry metadata.
    pub entry: MenuEntry,
    /// Item rectangle in window pixels.
    pub rect: Rect,
}

/// Laid-out dropdown panel and its items.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DropdownLayout {
    /// Panel rectangle in window pixels.
    pub panel: Rect,
    /// Item rectangles in entry order.
    pub items: Vec<DropdownItemLayout>,
}

/// Lays out a dropdown panel below `anchor`, clamped into the window.
#[must_use]
pub fn dropdown_layout(
    font: &mut UiFont,
    small: &mut UiFont,
    anchor: Rect,
    entries: &[MenuEntry],
    window_width: u32,
    window_height: u32,
    scale: f32,
) -> DropdownLayout {
    let pad = (10.0 * scale).round().max(6.0) as u32;
    let row_h = (30.0 * scale).round().max(22.0) as u32;
    let gap = (10.0 * scale).round().max(6.0) as u32;
    let mut max_label = 0_u32;
    let mut max_shortcut = 0_u32;
    for entry in entries {
        max_label = max_label.max(font.measure(entry.label));
        max_shortcut = max_shortcut.max(small.measure(entry.shortcut));
    }
    let content_w = max_label
        .saturating_add(if max_shortcut > 0 {
            max_shortcut + gap
        } else {
            0
        })
        .max(160);
    let panel_w = content_w.saturating_add(pad * 2).max(180);
    let panel_w = panel_w.min(window_width.max(1));
    let panel_h = row_h
        .saturating_mul(u32::try_from(entries.len()).unwrap_or(u32::MAX))
        .saturating_add(pad * 2)
        .min(window_height.max(1));
    let x = anchor.x.min(window_width.saturating_sub(panel_w));
    let below = anchor.y.saturating_add(anchor.height).saturating_add(4);
    let y = if below.saturating_add(panel_h) <= window_height {
        below
    } else {
        window_height.saturating_sub(panel_h)
    };
    let panel = Rect::new(x, y, panel_w, panel_h);
    let mut items = Vec::with_capacity(entries.len());
    for (index, entry) in entries.iter().enumerate() {
        let item_y = panel
            .y
            .saturating_add(pad)
            .saturating_add(row_h.saturating_mul(index as u32));
        if item_y.saturating_add(row_h) > panel.y.saturating_add(panel_h) {
            break;
        }
        items.push(DropdownItemLayout {
            entry: *entry,
            rect: Rect::new(
                panel.x.saturating_add(pad / 2),
                item_y,
                panel.width.saturating_sub(pad),
                row_h,
            ),
        });
    }
    DropdownLayout { panel, items }
}
