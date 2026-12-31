// SPDX-License-Identifier: GPL-3.0-or-later

//! Internal role to AT-SPI role token mapping.

use crate::ui::accessibility::Role;

/// Maps an internal accessibility role to an AT-SPI-style role token.
#[must_use]
pub const fn atspi_role(role: Role) -> &'static str {
    match role {
        Role::Window => "frame",
        Role::Panel => "panel",
        Role::Group => "grouping",
        Role::TabList => "page tab list",
        Role::Tab => "page tab",
        Role::TabPanel => "panel",
        Role::Terminal => "terminal",
        Role::Text => "label",
        Role::Status => "status bar",
        Role::Dialog => "dialog",
        Role::Button => "push button",
        Role::CheckBox => "check box",
        Role::RadioButton => "radio button",
        Role::Menu => "menu",
        Role::MenuItem => "menu item",
        Role::Toolbar => "tool bar",
    }
}
