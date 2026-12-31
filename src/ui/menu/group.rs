// SPDX-License-Identifier: GPL-3.0-or-later

//! Top-level menu group definition.

use corvnox_skins::MenuCommand;

/// One top-level menu heading with the commands shown in its dropdown.
#[derive(Clone, Copy, Debug)]
pub struct MenuGroup {
    /// Visible heading label.
    pub title: &'static str,
    /// Commands listed in the dropdown, in order.
    pub commands: &'static [MenuCommand],
}
