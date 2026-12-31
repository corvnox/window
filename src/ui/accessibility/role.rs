// SPDX-License-Identifier: GPL-3.0-or-later

//! Accessibility node roles.

use std::fmt;

/// Semantic role of an accessibility node, mapped to an AT-SPI role later.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    /// Top-level application window.
    Window,
    /// Grouping container without direct interaction.
    Panel,
    /// Related controls grouped together.
    Group,
    /// Container for selectable tabs.
    TabList,
    /// One selectable tab.
    Tab,
    /// Content panel controlled by the selected tab.
    TabPanel,
    /// Terminal emulator surface receiving keyboard input.
    Terminal,
    /// Read-only text block.
    Text,
    /// Status line describing window state.
    Status,
    /// Modal or non-modal dialog.
    Dialog,
    /// Push button.
    Button,
    /// Toggleable check box.
    CheckBox,
    /// Mutually exclusive radio button.
    RadioButton,
    /// Menu container.
    Menu,
    /// Single menu entry.
    MenuItem,
    /// Toolbar container.
    Toolbar,
}

impl Role {
    /// Lowercase stable token used in text dumps and role mapping.
    #[must_use]
    pub const fn as_str(&self) -> &'static str {
        match self {
            Self::Window => "window",
            Self::Panel => "panel",
            Self::Group => "group",
            Self::TabList => "tab_list",
            Self::Tab => "tab",
            Self::TabPanel => "tab_panel",
            Self::Terminal => "terminal",
            Self::Text => "text",
            Self::Status => "status",
            Self::Dialog => "dialog",
            Self::Button => "button",
            Self::CheckBox => "check_box",
            Self::RadioButton => "radio_button",
            Self::Menu => "menu",
            Self::MenuItem => "menu_item",
            Self::Toolbar => "toolbar",
        }
    }
}

impl fmt::Display for Role {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}
