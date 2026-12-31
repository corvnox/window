// SPDX-License-Identifier: GPL-3.0-or-later

//! Tab metadata, rename, pin, reorder, color, detach and overflow models.

mod color;
mod detach;
mod menu;
mod meta;
mod quick;
mod rename;
mod strip;

#[cfg(test)]
mod tests;

pub use color::next_manual_color;
pub use detach::{DetachPlan, plan_detach};
pub use menu::{TabMenuAction, tab_menu_items};
pub use meta::{can_close_tab, move_tab_index, pin_index, sanitize_tab_title, toggle_pin};
pub use quick::QuickSelector;
pub use rename::RenameInput;
pub use strip::{QuickSelectorHit, TabOverflow, quick_selector_layout};
