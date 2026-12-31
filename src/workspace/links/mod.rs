// SPDX-License-Identifier: GPL-3.0-or-later

//! Hyperlink policy, hover state and context menu link actions.

mod hover;
mod menu;
mod policy;
mod sanitize;

#[cfg(test)]
mod tests;

pub use hover::LinkHover;
pub use menu::{LinkMenuAction, link_menu_items};
pub use policy::LinkPolicy;
pub use sanitize::{MAX_LINK_URI_CHARS, sanitize_link_uri};
