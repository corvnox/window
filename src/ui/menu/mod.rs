// SPDX-License-Identifier: GPL-3.0-or-later

//! Pure layout for the actionable menu bar module.

mod bar;
mod catalog;
mod dropdown;
mod entries;
mod group;
mod groups;
mod heading;
#[cfg(test)]
mod tests;

pub use bar::{MenuItemRect, layout_menu};
pub use dropdown::{DropdownItemLayout, DropdownLayout, dropdown_layout};
pub use entries::entries_for_group;
pub use group::MenuGroup;
pub use groups::menu_groups;
pub use heading::{HeadingLayout, heading_layout};
