// SPDX-License-Identifier: GPL-3.0-or-later

//! Frame-view validation and per-id GPU texture cache.

mod encode;
mod texture;
mod upload;
mod validate;
mod view_cache;

#[cfg(test)]
mod tests;

pub use validate::{is_visible, validate_view};
pub(crate) use view_cache::ViewCache;
